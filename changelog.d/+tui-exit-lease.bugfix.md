`quotaline-tui` now hands its polling lease to the GNOME Shell extension and other open dashboards before it exits, so
they poll at once instead of after the lease expires.
