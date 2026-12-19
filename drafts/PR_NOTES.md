# Note per le descrizioni delle PR (C2Q-CONTENT)

## PR 3 (mappa, enigmi, save_moves)
- Branch: vale-puzzles + vale-art-tiles (unire prima di aprire). Dopo zone ENGINE e PR 4 ART.
- Scrivere: Stone Scribe usa sprite proprio (stone_scribe) da PR 4; statua = scribe_statue.
- save_moves.toml layout = 2: richiede il loader della PR salvataggi v2 di ENGINE.

## PR 5 (mostri, escape_min, homing_thread)
- Branch: vale-monsters. Sfondi nelle tabelle degli incontri (fonte unica; notte = "<nome>_night").
- Scrivere: il controllo "troppo presto" copre solo Burrowtusk, Stiltwader e Crag Ram; Mossback e Barkstag
  sono giusti al livello della zona ma una squadra della zona prima li batte comunque.
- Stiltwader: niente colpi alla fila dietro (il motore non ha file); ruolo = Wing Cloak a finestre.
- Aggiungere: escape_min 0.35 + 0.25 a tentativo in formulas.toml, homing_thread economico da Brannock, scaglioni negozi.

## Stato 2026-12-19 (sera)
- PR 3 = branch c2q-content/vale-zones (666324a, main 4afd32a unito). Aspetta la correzione di walk_to in tests/play.rs (PR 2 di ENGINE).
- Descrizione PR 3: Pascolo alto solo riva nord, Brughiera a sud-est; prova BFS rive (0 caselle fuori posto); Stone Scribe provvisorio no (ora ha sprite suo); save_moves layout 2.
- #92 aspetta la #94; poi merge di main su richiesta.
- ART: mulino, muretti, reeds in arrivo (id da fissare); pecore e albero da frutto facoltativi.

## Vale grande APPROVATA (coordinatore, delega Tommaso) — ordine PR: 1 nomi boss, 2 taratura, 3 mappa
- Taratura: test 70-90% al minimo, >=90% a +1, traversata 75-97% con metà cure usate, KO prima mossa <=15%, mai sterminio.
- Attrito: erba 10, locanda 12, accampamenti 20/35/50. Test: homing_thread in vendita da Brannock senza condizioni e costa meno dell'accampamento più economico (20).
- Incontri: steps 18/16/14/15/13, path 0.5 (lo fa ART). Passo overworld 8 frame (ENGINE): tempo tra battaglie su erba
  oggi 22x5=110 frame, proposta 18x8=144 (+31%); zone 20x5=100 -> 16x8=128; Bosco 16x5=80 -> 13x8=104. Non è pesante: in passi più incontri, in tempo un po' meno di oggi.
- Mappa: 128x96, test densità 10 passi e 20 passi in CI.

## 2026-12-19, nota del coordinatore (via CODE2QUEST)
- I muretti (drystone_h/v) non devono tagliare forzieri né rive.
- Test: ogni forziere, cartello o segreto ha accanto una casella percorribile raggiungibile via BFS dall'ingresso.
- Test: nessun muretto sopra una casella di riva.
- #97 è in main (6666dd5): ow_mill, drystone, reeds, sheep, apple_tree disponibili.

## 0.1.3: dungeon-muro (rinviato dalla 0.1.2, 2026-12-19)
- Simulatore del percorso della storia: passi sulla Vale grande tra le tappe (Thornwick, Oswin, Cunicoli, Archivio), incontri = passi/steps per tile, PE delle tabelle, compagni che entrano.
- Misure: livello d'arrivo ai Cunicoli e all'Archivio; il minimo del dungeon a +1/+2; battaglie e minuti per colmare (X s a battaglia); prezzo dell'equipaggiamento migliore rispetto all'oro di quelle battaglie; traversata al livello d'arrivo <= 50%.
- Avvisi: un PNG o un cartello; [[zones]] su tutta la mappa per i Cunicoli e archive_gate (livello consigliato già calcolato dal motore). Da chiarire con ENGINE per i piani generati.

## PR Thornwick + notte (0.1.2), da ricordare
- Ponte della Valle (21,10)-(21,13) da rifare con le tile di ART (parapetti, pali, spalle); passaggio largo 1 come oggi. Da confermare con Tommaso; se intendeva il pontile di Nell (8,21)-(9,21), cambia solo la posizione.
- Immagini prima/dopo: Thornwick intero e zona del ponte, anche in ~/Desktop/Code2Quest-storia/content/ (AAAA-MM-GG_branch_nome.png).
- Porte: door_round per paglia e ardesia, door per la fattoria (37,20).

## Nell's dock (agreed 2026-12-19)
ART's long jetty on row 21: dock_h x4-6, dock_h_shore (7,21), cobble from (8,21); dock_rail x4-6 on
row 20, dock_rope x4-6 on row 22, sand at (7,20) and (7,22). The pond keeps its sandy west shore.
Nell (10,20) and the schedule test spots stay reachable. Needs ART's dock tiles in main; render
before/after images once they land.

## Animals (from CODE2QUEST, 2026-12-19)
ART's #104 brings the sprites (hens, cat, dog, sheep, crow, butterflies, fish) with poses and night
sleep, not their placement. In this PR: a few hens by the farm, the dog near Dunstan, the cat at the
inn, the sheep inside the pen (x36-39, y23 is the open ground inside it). Also some on vale.toml
(crows, butterflies, fish in the water). Check every animal spot is inside walkable ground and away
from NPC spots and test coordinates.
