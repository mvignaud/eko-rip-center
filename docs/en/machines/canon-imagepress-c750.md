# Canon imagePRESS C750

## What the RIP does

The Canon imagePRESS C750 is a sheet-fed digital press. The RIP prepares the job itself and
sends the press a finished PDF over IPP: imposition (grid, saddle-stitch booklet with creep,
signatures, cut and stack), composition (chapters starting on the right, blank pages, tab
dividers, mixed papers, page numbering), variable data (mail merge by range or sample), then
the operator's options: duplex, paper tray, media type, finishing, output bin.

The RIP never guesses a tray or finishing name: it asks the press (the **probe**) and only
sends what the press reports. An option missing from the list is refused before sending.

> [!NOTE]
> This machine is being integrated: sending has not yet been tried on the real press. Report
> anything unexpected with **Report a problem…** in the client.

## Connect

Network, fixed IP, **IPP** connection: the press address, port 631 and the queue path (for
example `/ipp/print`). The exact path is the one the press reports.

## On the machine

The press must be on, idle, and accept PDF jobs over the network. Paper trays (including the
extra paper supply) and the finishing module are read by the probe: nothing to type by hand.

## In the RIP

1. Add the machine: model **Canon imagePRESS C750**, **IPP** connection.
2. Probe the press (`GET /api/machines/<id>/sonde`): the RIP lists its sizes, trays, media
   types, finishing options and consumables.
3. Prepare the job (`POST /api/presses/apercu`): the composed and imposed PDF opens for
   review, with the page ranges that change paper.
4. Keep a typical job's settings under a name (`PUT /api/presses/modeles/<name>`: sheet, composition, imposition, options) and reuse them with `"modele": "<name>"`; the request can override any setting.
4b. Check the PDF before preparing it (`POST /api/presses/controle`: `travail`, optional `feuille`, `livret`): encrypted or empty PDF, pages without size or of different formats, missing bleed. The RIP answers `constats` and `bloquant`.
5. Check the options (`POST /api/machines/<id>/presse/verifier`), then send
   (`POST /api/machines/<id>/presse/envoyer`).
6. Follow the sends (`GET /api/presses/journal`, filter `?machine=<id>`): the last 200, with time, job, page count and outcome (`envoye` sent, `refuse` if the press lacks the requested options, `echec` if it cannot be reached).

## Check

`nc -vz <ip> 631` from the server, then the probe: a readable answer proves the press speaks
IPP and takes the PDF directly.

## Common trouble

- **"The press does not answer or refuses the probe"**: wrong address, port 631 or queue path,
  or the press is off.
- **"The press does not report support for what was asked"**: a tray, size, finishing or
  duplex mode missing from the probe list; pick one the press reports.
- **Different paper per page range refused**: the press does not report page overrides;
  prepare two jobs, or remove the imposition.
