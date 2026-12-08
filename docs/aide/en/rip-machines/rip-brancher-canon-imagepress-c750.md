---
titre: Connect the Canon imagePRESS C750 press
description: Connect the Canon imagePRESS C750 over IPP so the RIP sends it imposed PDFs, with paper tray and finishing.
sous_rubrique: rip-machines
position: 8
mots_cles: canon, imagepress, c750, digital press, ipp, imposition, booklet, finishing, paper tray
slug: rip-connect-canon-imagepress-c750
traduction_de: rip-brancher-canon-imagepress-c750
---

The Canon imagePRESS C750 is a sheet-fed digital press. The RIP prepares the job (imposition, composition, variable data) and sends it a finished PDF over IPP.

## Before you start

You need an administrator account and the press switched on, idle, and connected to the server's network with a fixed address.

## Steps

1. Reserve a fixed address for the press on your router.
2. In the client, open **Administration…**, the **System** view (*Système*), the **Machines** section, and click **Add a machine** (*Ajouter une machine*).
3. Choose the model **Canon imagePRESS C750 (sheet-fed press)**.
4. Under **Connection**, choose **IPP**, enter the press address, port 631 and the queue path, then click **Save**.
5. Probe the press: the RIP lists its sizes, paper trays, media types, finishing options and consumables.
6. Prepare the job, review the composed PDF, check the options and send.

## Good to know

- The RIP only sends what the press reports: a tray, size or finishing missing from the probe is refused before sending.
- A different paper for a page range (cover, appendices) only works on a press that reports it, and without imposition.
- This press is being integrated: report anything unexpected with **Report a problem…**.
- "The press does not answer": check the address, port 631 and the queue path.

## See also

- [Add a machine to the RIP](rip-ajouter-une-machine.md)
- [Choose a machine's connection](rip-choisir-la-connexion-d-une-machine.md)
- [Know the supported machines](rip-connaitre-les-machines-prises-en-charge.md)
