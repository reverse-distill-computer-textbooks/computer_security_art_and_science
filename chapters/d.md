# D · Virtual Machines

A virtual machine (VM) lets one physical computer behave like several isolated ones. Security uses it for separation (chapter 18's confinement problem, chapter 29's system security), sandboxing and analysis, and as a small trusted base.

**Learning outcomes.** After this appendix you can:

- describe the structure of a virtualized system and distinguish Type 1 and Type 2 monitors;
- state the three Popek-Goldberg properties, define privileged and sensitive instructions, and state the virtualization theorem;
- trace trap-and-emulate for a privileged guest instruction, and explain why classic x86 broke it;
- compare binary translation, paravirtualization and hardware-assisted virtualization;
- trace an address through guest and host translations, including shadow and nested page tables;
- evaluate the security benefits and limits of VM isolation.

## D.1 Separate guest state from host state

A **virtual machine monitor** (VMM, or *hypervisor*) is software that presents each guest with an interface that looks like the bare hardware: processor, memory, devices. Each **virtual machine** runs its own operating system (the *guest*) and applications. The guest believes it controls the machine; the VMM actually owns the physical resources.

- **Type 1** runs directly on the hardware (IBM VM/370, Xen, VMware ESXi, Hyper-V). Its trusted base is just the VMM, which can be small.
- **Type 2** runs as a program on a host OS (VirtualBox, VMware Workstation). The host OS becomes part of the trusted base.

Guest state (virtual registers, guest page tables, virtual disks) is separate from host state (real registers, real page tables, the VMM's own memory). Write down which side controls each resource. Anything the administrator explicitly shares, such as a host folder mounted into a guest, is outside the isolation boundary: the guest reaches it through a deliberate channel.

## D.2 Define what the monitor mediates

The VMM is a reference monitor for physical resources: it allocates them, multiplexes them, and enforces boundaries between guests. Its code and its management interface are therefore part of the trusted computing base; a shared administrator credential for all guests erodes the isolation the VMM provides.

**Popek and Goldberg (1974)** defined a VMM by three properties:

1. **Equivalence (fidelity):** a program runs under the VMM with the same effect as on the real machine, except for timing and resource availability.
2. **Resource control (safety):** the VMM is in complete control of the virtualized resources; a guest cannot access a resource not allocated to it.
3. **Efficiency:** a statistically dominant fraction of guest instructions execute directly on the hardware, without VMM intervention. (This excludes pure emulators.)

Their model is a "third-generation" machine with a supervisor mode and a user mode, memory relocation (a base and bounds register), and a trap mechanism that transfers control to the supervisor.

### D.2.1 Keep privilege relative to a boundary

**Instruction classes.**

- A **privileged** instruction traps when executed in user mode and does not trap in supervisor mode.
- A **control-sensitive** instruction attempts to change the configuration of system resources (the mode, the relocation register, interrupt state, I/O).
- A **behaviour-sensitive** instruction's effect depends on the configuration: on the current mode or on where in real memory the program is located.
- **Sensitive** = control-sensitive or behaviour-sensitive. Everything else is *innocuous*.

**Theorem 1 (virtualizability).** For any conventional third-generation computer, a VMM can be constructed if the set of sensitive instructions is a subset of the set of privileged instructions.

*Why (trap and emulate).* Run the guest, including its kernel, in user mode. Innocuous instructions execute directly (efficiency). Every sensitive instruction is privileged, so it traps to the VMM, which emulates its effect on the *virtual* state of that guest, for example on a virtual interrupt flag or a virtual relocation register composed with the guest's real allocation (resource control). Because nothing sensitive escapes the trap, the guest cannot observe or change real configuration, and the emulation makes its behaviour equivalent (fidelity).

Two related results: **Theorem 2** gives recursive virtualizability (a VMM running under itself) for a virtualizable machine on which a VMM without timing dependencies can be built. **Theorem 3**: a *hybrid* VMM, which interprets every instruction executed in virtual supervisor mode and runs only virtual user mode directly, exists if the user-sensitive instructions are a subset of the privileged instructions.

**Ring compression.** The VMM keeps the most privileged mode for itself, so guest modes are mapped onto less privileged physical modes, sometimes two guest modes onto one physical mode. The VMM must still keep the virtual modes distinct, or the guest kernel loses protection from its own user programs.

**Classic x86 violated Theorem 1.** About 17 instructions were sensitive but not privileged (an analysis published in 2000 listed them). Examples:

- `POPF` in user mode silently *ignores* an attempt to change the interrupt-enable flag instead of trapping, so a deprivileged guest kernel's "disable interrupts" just fails.
- `SGDT`, `SIDT`, `SLDT` and `SMSW` read system-table locations or mode bits in user mode without trapping, so a guest can see the real configuration rather than its virtual one.
- `PUSHF`, and reading the code-segment selector, reveal the true privilege level.

**Three workarounds.**

| Technique | Idea | Cost / trade-off |
|---|---|---|
| Binary translation | The VMM scans guest kernel code before it runs and rewrites sensitive instructions into calls to the VMM; user code runs directly | Unmodified guests; complex VMM |
| Paravirtualization | The guest OS is modified to call the VMM explicitly (*hypercalls*) instead of executing sensitive instructions (Xen's original design) | Fast and simple VMM; needs guest source changes |
| Hardware assistance | Intel VT-x and AMD-V add a new "root" mode for the VMM; guests run in "non-root" mode with their own rings, and configured events cause a *VM exit* to the VMM | Unmodified guests, simpler VMM; exits are costly |

#### Worked example 1: is this toy architecture virtualizable?

| Instruction | Effect | Traps in user mode? | Sensitive? |
|---|---|---|---|
| ADD | arithmetic | no | no |
| LOADBASE | set relocation register | yes | yes (control) |
| SETMODE | change mode | yes | yes (control) |
| READMODE | return current mode | no | yes (behaviour) |
| HALT | stop processor | yes | yes (control) |

READMODE is sensitive but not privileged, so Theorem 1 does not apply: a guest kernel running in user mode would read "user" and might take the wrong branch, violating equivalence. Fixes: make READMODE trap in user mode (hardware change), have the guest call the VMM instead (paravirtualization), or translate it.

#### Worked example 2: tracing trap and emulate

A guest kernel, running in physical user mode, executes LOADBASE to switch to a process whose memory starts at guest-physical address 0x2000.

1. The CPU is in user mode and LOADBASE is privileged, so it traps to the VMM.
2. The VMM decodes the instruction and checks its virtual state: the guest is in *virtual* supervisor mode, so the instruction is legal for the guest. (Had a guest user program executed it, the VMM would reflect the trap into the guest kernel, as real hardware would.)
3. The VMM records 0x2000 as the guest's virtual base register, then loads the *real* base register with the guest's real allocation start plus 0x2000, after checking that the result stays inside the guest's allocation.
4. The VMM advances the guest's program counter and resumes it in user mode.

The guest observes exactly the effect real hardware would give, yet never touched the real register.

### D.2.2 Control shared resource assignment

- **CPU:** the VMM time-slices processors among guests, saving and restoring each guest's virtual registers, and delivers *virtual* interrupts.
- **Memory:** partitioned among guests (see D.2.3); some VMMs over-commit and reclaim pages, which must not let one guest see another's old data.
- **Disks:** each guest gets a virtual disk, for example a file or a slice of a physical disk (IBM VM/370 called these *minidisks*). The VMM translates block numbers and checks bounds on every access.
- **Devices:** emulated (VMM imitates a common device; most mediation, slowest), paravirtual drivers (efficient shared-memory queues), or **passthrough** (guest drives the real device). A passthrough device can perform DMA into any physical memory unless an **IOMMU** (Intel VT-d, AMD-Vi) restricts it to that guest's memory, so passthrough changes which mediation applies and needs specific justification.
- **Budgets:** quotas on CPU, memory and I/O protect availability (chapter 7): one guest must not starve the others.

### D.2.3 Trace address translation through each layer

There are three address spaces:

```text
guest virtual (GVA) --guest page table--> guest physical (GPA) --VMM map--> host physical (HPA)
```

The guest controls the first mapping, but only the VMM may decide which host frames belong to the guest. A correct guest page table cannot replace that check.

- **Shadow page tables (software).** The VMM builds, for each guest address space, a table mapping GVA directly to HPA and points the real MMU at it. It write-protects the guest's own page tables so that every guest update traps, and then updates the shadow entry. Correct, but every page-table write costs a trap.
- **Nested (two-dimensional) paging (hardware: Intel EPT, AMD NPT).** The MMU walks the guest table and then the VMM's table for every guest-physical address it touches. No traps on guest page-table writes, but a TLB miss is expensive: with an n-level guest table and an m-level host table, a walk can need (n + 1)(m + 1) − 1 memory references; 4 and 4 give 24.

#### Worked example 3: a shadow-table update

Pages are 4 KB (offset = low 12 bits). The guest maps virtual page 0x5 to guest frame 0x2; the VMM gave guest frame 0x2 the host frame 0x9.

1. The shadow entry is page 0x5 → host frame 0x9. GVA 0x5123 = page 0x5, offset 0x123, so the MMU produces HPA 0x9123. ✓
2. The guest now remaps page 0x5 to guest frame 0x3 by writing its page table. That page is write-protected, so the write traps.
3. The VMM checks that guest frame 0x3 belongs to this guest (say, host frame 0xC), performs the guest's write, and sets the shadow entry to 0x5 → 0xC.
4. The VMM flushes the stale translation from the TLB and resumes the guest. GVA 0x5123 now reaches HPA 0xC123.

If step 3 skipped the ownership check, a guest could point a mapping at another guest's memory: the check is the resource-control property in action.

## D.3 Check isolation assumptions on a benign setup

Two guests use separate virtual disks, but an administrator maps the same host folder into both. May a shared file be visible in both? Yes: the share is an explicit channel outside the VMM's isolation. Remove the optional share or narrow its access if isolation is required, and verify the revised configuration with harmless data.

## Security uses and limits

**Uses.** *Isolation:* workloads of different sensitivity share a host; the VMM's interface (the instruction set) is simpler than a full OS interface, which made VMMs attractive as security kernels (historical examples: KVM/370 and the VAX VMM security kernel). *Sandboxing and recovery:* run untrusted code in a disposable guest; snapshot and roll back. *Introspection:* the VMM can inspect a guest's memory and disk from outside, so a compromised guest kernel cannot switch the monitor off, though the VMM must bridge a *semantic gap* from raw bytes to processes and files. *Honeypots and testing.*

**Limits.** The VMM and its management plane are a single point of failure: a flaw that lets code escape one guest exposes all of them. Shared caches, buses and predictors create covert and side channels between guests (chapter 18); equivalence explicitly excludes timing. Malware may detect a VM and behave differently. Cloned snapshots duplicate secrets and random-number state. Containers share one kernel and isolate less than full VMs.

## Common mistakes and exam traps

- **"Privileged" ≠ "sensitive".** Privileged describes trapping behaviour; sensitive describes what the instruction affects or reveals. The theorem needs sensitive ⊆ privileged.
- **Thinking the theorem's condition is necessary.** It is sufficient; x86 was virtualized anyway by translation and paravirtualization.
- **Forgetting behaviour-sensitive instructions.** An instruction that merely *reads* the mode can break equivalence.
- **Equating guest root with host control.** Guest administrator rights stop at the VMM boundary, unless a passthrough or shared channel was configured.
- **Assuming VMs remove covert channels.** They reduce storage channels but not timing channels.

## Cheat sheet

```text
VMM properties: equivalence, resource control, efficiency
privileged: traps in user mode, not in supervisor mode
sensitive: control-sensitive (changes config) or behaviour-sensitive (depends on it)
Thm 1: sensitive ⊆ privileged ⇒ trap-and-emulate VMM exists
Thm 3: user-sensitive ⊆ privileged ⇒ hybrid VMM exists
x86 fixes: binary translation | paravirtualization (hypercalls) | VT-x/AMD-V (root/non-root, VM exits)
memory: GVA → GPA (guest) → HPA (VMM); shadow tables (traps) vs nested paging (EPT/NPT)
nested walk ≤ (n+1)(m+1) − 1 references; passthrough DMA needs an IOMMU
```

## Practice problems

**1.** Define privileged and sensitive instructions and state Popek and Goldberg's first theorem.

**Solution.** A privileged instruction traps in user mode and not in supervisor mode. A sensitive instruction either changes the resource configuration (control-sensitive) or behaves differently depending on mode or memory location (behaviour-sensitive). Theorem: for a conventional third-generation machine, a VMM can be built if every sensitive instruction is privileged.

**2.** Why does a user-mode `POPF` that silently ignores the interrupt flag prevent trap-and-emulate?

**Solution.** The guest kernel runs in user mode and uses POPF to disable interrupts. The instruction is control-sensitive but does not trap, so the VMM never learns of the request and cannot update the guest's virtual interrupt flag. The guest then behaves differently from real hardware (it can be interrupted when it believes it cannot), violating equivalence.

**3.** With 4 KB pages, the shadow table maps guest virtual page 0x7 to host frame 0x1A. Which host physical address does GVA 0x7ABC reach?

**Solution.** Page 0x7, offset 0xABC; the host frame is 0x1A, so HPA = 0x1A·0x1000 + 0xABC = 0x1AABC.

**4.** How many memory references can a nested page walk need with a 2-level guest table and a 3-level host table?

**Solution.** (n + 1)(m + 1) − 1 = 3·4 − 1 = 11. Each of the 2 guest-table entries and the final guest-physical address must be translated through 3 host levels (3·3 = 9 references), plus the 2 guest-table reads themselves: 9 + 2 = 11.

**5.** Why does device passthrough need an IOMMU?

**Solution.** The guest programs the real device, and the device performs DMA using physical addresses. Without an IOMMU the guest could direct DMA into the VMM's or another guest's memory, bypassing the CPU's page tables entirely. The IOMMU translates and restricts device addresses to the guest's own frames, restoring resource control.

**6.** (Exam check) Two guests on separate virtual disks share a mapped host folder. Is a file there visible to both, and what should change if isolation is required?

**Solution.** Yes: the share is an explicit channel outside VM isolation. Remove it or restrict it to one guest, then confirm with harmless test files that neither guest can see the other's data.
