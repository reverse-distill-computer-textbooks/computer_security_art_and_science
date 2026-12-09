# F · The Encryption Standards

## F.1 Read a legacy block cipher historically

DES illustrates historical block-cipher design and standardization, but its parameters are not an appropriate baseline for new protection. Use the appendix to understand the structure, not to select a deployment option. Identify legacy dependencies separately from maintained, approved cryptographic uses.

### F.1.1 Recognize the purpose of successive rounds

The DES Feistel structure repeatedly combines transformed information from one half with the other. This shows how a full transform can be invertible even when an inner mapping need not be. Reason about this as design history, not as guidance to implement a new cipher.

### F.1.2 Distinguish the master secret from its round material

A schedule derives distinct round inputs from one key, rather than asking the user for independent secrets per round. In implementation review, confirm derived material is subject to the same protection and retention limits as the original key. Avoid logging intermediate values.

## F.2 Separate an AES primitive from a complete service

AES defines a keyed transformation of fixed-size blocks. A service also needs a suitable construction, key lifecycle, and safe handling of metadata and failures. Prefer a vetted authenticated encryption API for messages when appropriate instead of assembling low-level operations yourself.

### F.2.1 Read the standard in its original design context

The selection of AES illustrates criteria such as public analysis and implementation practicality. Historical comparison is useful, but the cipher’s name alone does not certify a particular library or surrounding protocol. Record exact implementation and mode when documenting system assurance.

### F.2.2 Understand that a state changes by distinct transformations

AES rounds combine nonlinear substitution, rearrangement, mixing and key addition; the final round differs from intermediate rounds. Each operation has a specified role in the standard. Study their composition using public standard examples, while keeping custom implementations out of production decisions.

### F.2.3 Test behavior at the documented API boundary

A library can be checked with public known-answer fixtures and with supported error conditions on benign data. Distinguish single-block encryption from message protection. A successful block result is not evidence that metadata or ciphertext integrity is checked by the chosen higher-level API.

### F.2.4 Protect internal material derived from the key

AES round values come from the master key through a defined expansion. Treat the expanded state as sensitive and allocate its handling to the vetted implementation. Designers of higher-level services should focus on key identifiers, supported lifetimes, and approved storage rather than handling expanded round keys.

### F.2.5 Compare inverse implementations by their specified behavior

An equivalent inverse formulation may reorder compatible transformations using transformed round material. The point is preserving functional equivalence, not recommending low-level implementation changes for applications. Use the standard’s test vectors to distinguish incompatible byte ordering from a genuine change in the mathematical transform.

## F.3 Practice evaluating a narrow claim

An integration passes a public AES block test. Can the team claim rejection of altered messages? No. That behavior depends on the complete authenticated construction and error handling; use documented benign test fixtures at the message API to confirm the property independently.

