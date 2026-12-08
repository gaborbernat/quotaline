`quotaline-tui` now hands its polling lease to other Quotaline front ends before it exits, so they take over at once
instead of after the lease expires. It also reports a crashed engine or worker with the panic message instead of losing
it behind the restored terminal.
