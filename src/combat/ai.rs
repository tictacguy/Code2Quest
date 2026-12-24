//! Enemy decisions by utility scoring. Each profile weighs the same candidate actions
//! differently; a little noise keeps fights from being predictable without being random.

use super::{Aim, Battle, Command, Side};
use crate::content::{Behavior, Content, SkillKind, Status, Target};

pub fn choose(b: &mut Battle, actor: usize, content: &Content) -> Command {
    let me = &b.units[actor];
    let behavior = me.behavior.unwrap_or(Behavior::Aggressive);
    let foes = b.living(Side::Party);
    let friends = b.living(Side::Enemy);
    if foes.is_empty() {
        return Command::Defend;
    }
    let hp_frac = f64::from(me.hp) / f64::from(me.max_hp.max(1));
    let focus = b.adapt.focus_target(actor).filter(|t| b.units[*t].alive());

    let mut candidates: Vec<(f64, Command)> = Vec::new();
    let actions = if me.actions.is_empty() {
        vec![crate::content::EnemyAction {
            skill: "attack".into(),
            weight: 1.0,
        }]
    } else {
        me.actions.clone()
    };

    for a in &actions {
        match a.skill.as_str() {
            "attack" => {
                for &t in &foes {
                    let s = a.weight * target_score(b, behavior, t, focus);
                    candidates.push((s, Command::Attack(t)));
                }
            }
            "defend" => {
                let mut s = a.weight * 0.3;
                if matches!(behavior, Behavior::Defensive) && hp_frac < 0.5 {
                    s *= 4.0;
                }
                candidates.push((s, Command::Defend));
            }
            "flee" => {
                let alone = friends.len() == 1;
                let s = if matches!(behavior, Behavior::Opportunistic) && alone && hp_frac < 0.35 {
                    a.weight * 3.0
                } else {
                    0.0
                };
                candidates.push((s, Command::Escape));
            }
            id => {
                let Some(skill) = content.skills.get(id) else {
                    continue;
                };
                if me.mp < skill.mp || (!skill.runes.is_empty() && me.has(Status::Silence)) {
                    continue;
                }
                let base = a.weight;
                match skill.kind {
                    SkillKind::Heal => {
                        if let Some(&t) = friends
                            .iter()
                            .min_by_key(|i| b.units[**i].hp * 100 / b.units[**i].max_hp.max(1))
                        {
                            let frac =
                                f64::from(b.units[t].hp) / f64::from(b.units[t].max_hp.max(1));
                            if frac < 0.6 {
                                let mut s = base * (1.6 - frac) * 2.0;
                                if matches!(behavior, Behavior::Healer | Behavior::Support) {
                                    s *= 2.0;
                                }
                                let aim = if skill.target == Target::AllAllies {
                                    Aim::AllAllies
                                } else {
                                    Aim::One(t)
                                };
                                candidates.push((s, Command::Skill(id.into(), aim)));
                            }
                        }
                    }
                    SkillKind::Buff => {
                        let Some(buff) = &skill.buff else { continue };
                        if buff.stages > 0 {
                            let pool = if skill.target == Target::SelfOnly {
                                vec![actor]
                            } else {
                                friends.clone()
                            };
                            if let Some(&t) =
                                pool.iter().find(|i| b.units[**i].stage(buff.stat) <= 0)
                            {
                                let mut s = base * 0.8;
                                if matches!(
                                    behavior,
                                    Behavior::Support | Behavior::Tactical | Behavior::Defensive
                                ) {
                                    s *= 1.8;
                                }
                                let aim = if skill.target == Target::AllAllies {
                                    Aim::AllAllies
                                } else {
                                    Aim::One(t)
                                };
                                candidates.push((s, Command::Skill(id.into(), aim)));
                            }
                        } else {
                            let strongest = foes
                                .iter()
                                .copied()
                                .max_by_key(|i| b.units[*i].attack.max(b.units[*i].magic));
                            if let Some(t) = strongest
                                && b.units[t].stage(buff.stat) > -2
                            {
                                let mut s = base * 0.8;
                                if matches!(behavior, Behavior::Support | Behavior::Tactical) {
                                    s *= 1.8;
                                }
                                let aim = if skill.target == Target::AllEnemies {
                                    Aim::AllEnemies
                                } else {
                                    Aim::One(t)
                                };
                                candidates.push((s, Command::Skill(id.into(), aim)));
                            }
                        }
                    }
                    SkillKind::Inflict => {
                        let Some(sc) = &skill.status else { continue };
                        let fresh: Vec<usize> = foes
                            .iter()
                            .copied()
                            .filter(|t| !b.units[*t].has(sc.status))
                            .collect();
                        if let Some(&t) = fresh
                            .iter()
                            .max_by_key(|t| (target_score(b, behavior, **t, focus) * 100.0) as i64)
                        {
                            let mut s = base * 0.9;
                            if matches!(
                                behavior,
                                Behavior::Tactical | Behavior::Caster | Behavior::Support
                            ) {
                                s *= 1.5;
                            }
                            let aim = if skill.target == Target::AllEnemies {
                                Aim::AllEnemies
                            } else {
                                Aim::One(t)
                            };
                            candidates.push((s, Command::Skill(id.into(), aim)));
                        }
                    }
                    // Nothing to snatch: it does something else.
                    SkillKind::StealGold if b.purse == 0 => continue,
                    _ => {
                        let mut s = base;
                        if matches!(behavior, Behavior::Caster) && skill.kind == SkillKind::Magical
                        {
                            s *= 1.6;
                        }
                        if matches!(behavior, Behavior::Aggressive)
                            && skill.kind == SkillKind::Physical
                        {
                            s *= 1.3;
                        }
                        if skill.target == Target::AllEnemies || skill.target == Target::SelfOnly {
                            let aim = if skill.target == Target::AllEnemies {
                                Aim::AllEnemies
                            } else {
                                Aim::One(actor)
                            };
                            let mult = if skill.target == Target::AllEnemies {
                                1.0 + 0.15 * foes.len() as f64
                            } else {
                                1.0
                            };
                            candidates.push((s * mult, Command::Skill(id.into(), aim)));
                        } else {
                            for &t in &foes {
                                candidates.push((
                                    s * target_score(b, behavior, t, focus),
                                    Command::Skill(id.into(), Aim::One(t)),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    if candidates.is_empty() {
        return Command::Attack(foes[0]);
    }
    let mut best = 0;
    let mut best_score = f64::MIN;
    for (i, (score, _)) in candidates.iter().enumerate() {
        let noisy = score * (0.8 + 0.4 * b.rng.unit());
        if noisy > best_score {
            best_score = noisy;
            best = i;
        }
    }
    candidates.swap_remove(best).1
}

/// How attractive a party member is as a target for this profile.
fn target_score(b: &Battle, behavior: Behavior, t: usize, focus: Option<usize>) -> f64 {
    let u = &b.units[t];
    let frac = f64::from(u.hp) / f64::from(u.max_hp.max(1));
    let mut s = 1.0;
    match behavior {
        Behavior::Ambusher => s += (1.0 - frac) * 1.5 + if u.defense < 10 { 0.5 } else { 0.0 },
        Behavior::Opportunistic => {
            s += (1.0 - frac) * 2.0;
            if !u.statuses.is_empty() {
                s += 0.8;
            }
        }
        Behavior::Tactical => s += f64::from(u.magic.max(u.spirit)) / 20.0,
        Behavior::Aggressive => s += f64::from(u.attack) / 40.0,
        _ => {}
    }
    if Some(t) == focus {
        s *= 2.5;
    }
    s
}
