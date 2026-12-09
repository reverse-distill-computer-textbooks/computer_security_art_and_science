# D · Virtual Machines

## D.1 Separate guest state from host state

A virtual machine exposes a simulated machine-level interface to a guest while its resources are backed by a host. Enumerate what the host and guest control separately. Files shared explicitly through a host integration do not acquire isolation merely because a guest accesses them.

## D.2 Define what the monitor mediates

A monitor allocates resources and enforces boundaries among guests; its design and configuration are part of the trusted base. Review management access separately from guest access. Workload isolation provides less benefit if all guest administration uses one broadly shared credential.

### D.2.1 Keep privilege relative to a boundary

The highest guest privilege need not permit control of physical hardware or other guests. Identify where privileged actions are mediated and which features are enabled. Test authorized guest administration and host management as distinct roles, using benign actions with expected permission outcomes.

### D.2.2 Control shared resource assignment

Devices, CPU time, memory and storage may be shared or dedicated. Passthrough features change which mediation applies, so require a specific operational need and review. Set resource budgets where one workload should not monopolize capacity needed by others.

### D.2.3 Trace address translation through each layer

Guest virtual memory is interpreted through guest mappings and host-controlled translations. The host must keep its own allocations consistent when pages move or are reused. A correct guest page table cannot replace the monitor’s job of enforcing that backing memory belongs to the guest.

## D.3 Check isolation assumptions on a benign setup

Two guests use separate virtual disks but an administrator maps the same host folder into both. May a shared file be visible in both? Yes. Remove the optional share or narrow its access if isolation is required, and verify the revised configuration with harmless data.

