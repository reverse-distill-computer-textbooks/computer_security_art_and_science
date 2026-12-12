# G · Example Academic Security Policy

The book's appendix gives a real university's acceptable-use and electronic-communications policies as an example of a natural-language policy. These notes do not reproduce that text; they explain the structure and the security reasoning behind each part, using chapters 4 (policies), 14 (design principles) and 30 (user security). Study material only, not legal or institutional guidance.

**Learning outcomes.** After this appendix you can:

- describe the four documents in a typical academic policy set and the security goal each part serves;
- identify the design principles behind exceptional-access rules;
- distinguish what a policy requires, what a mechanism enforces and what users are merely told.

**The policy set at a glance.**

| Document | Audience | Main job |
|---|---|---|
| Acceptable-use policy (G.1) | every user of campus computing | conditions of access and prohibited conduct |
| Electronic-communications policy (G.2) | whole institution | privacy, security, retention and exceptional access for e-mail and similar records |
| User advisories (G.3) | ordinary users | plain-language explanation of what G.2 means in practice |
| Allowable-use rules (G.4) | administrators and users | who may use communication services, and for what |

## G.1 Read acceptable use as an institutional agreement

An acceptable-use policy (AUP) is the contract between the institution and each account holder: access is granted *on condition* of following the rules. In chapter 4's terms it states which actions lead to non-secure states, written for people rather than for a reference monitor.

### G.1.1 Identify the policy’s audience and reasons

The introduction fixes scope (which systems, networks and people are covered) and gives the reasons for limits: shared resources, legal obligations and the institution's teaching and research mission. *Security reasoning:* a rule without stated scope cannot be applied consistently, and stated reasons let users and reviewers judge cases the rules did not foresee.

### G.1.2 Balance access privileges with obligations

Access is a privilege tied to responsibilities: protect your credentials, use only resources you are authorised for, and respect other users' work and capacity. *Security reasoning:* one person per account gives **accountability**; logs mean something only if an account maps to one responsible individual, so sharing passwords undermines auditing (chapter 25). Authorisation to use a service is not authorisation for every dataset on it (least privilege).

### G.1.3 Distinguish privacy from privacy guarantees

The policy promises to respect users' privacy but states that operators may encounter or examine data while running and protecting the systems. *Security reasoning:* the policy must not promise **confidentiality** that mechanisms and procedures cannot deliver; an honest statement sets expectations so users choose suitable channels for sensitive material.

### G.1.4 Identify a fair route for enforcement

The policy names who investigates suspected violations, which sanctions apply (loss of access, institutional discipline, referral under law) and how the user is treated. *Security reasoning:* enforcement through designated officials and due process prevents vigilante "counter-attacks" between users and keeps evidence trustworthy. Procedure is as much part of the policy as the prohibition.

### G.1.5 Describe unacceptable actions concretely

Typical categories: using others' accounts, forging identity, interfering with systems or other users, accessing data without authority, harassment, and commercial or illegal use. *Security reasoning:* forgery threatens integrity and accountability, interference threatens **availability**, unauthorised access threatens confidentiality. Concrete examples reduce ambiguity; an exception process stops people improvising.

### G.1.6 Keep authoritative references discoverable

The AUP ends by naming where to get interpretations, report problems and find the governing documents. Policies change, so this avoids decisions based on stale copies.

## G.2 Understand the communications policy as a fuller framework

The electronic-communications policy (ECP) is a longer, system-wide document covering use, privacy, security, retention and access without consent together. Its parts interact: keeping backups for a stated period does not authorise reading them.

### G.2.1 Establish service scope before interpreting obligations

The introduction states the purpose and which communications are covered (typically those using institutional resources, or institutional records wherever stored). Scope is the first question in any policy analysis.

### G.2.2 Separate everyday rules and exceptional authorities

General provisions set the default expectations and flag where later sections create exceptions. *Security reasoning:* writing the default as "no access" and listing narrow exceptions is the **fail-safe defaults** principle applied to people.

### G.2.3 Evaluate proposed use in context

Institutional resources are for institutional purposes; limited incidental personal use is allowed if it does not interfere with work or others and is not otherwise prohibited (commercial use, implying institutional endorsement, misrepresenting identity). *Security reasoning:* a bright line banning all personal use would be ignored (psychological acceptability); a conditional allowance keeps the rule enforceable and protects availability.

### G.2.4 Limit access to communications data

The core privacy rule: the institution does not examine or disclose a person's communications without consent except in narrowly defined circumstances (for example, when required by law, when there is substantiated reason to believe a serious violation has occurred, or in urgent operational emergencies), each needing authorisation by a designated official and limited to the least access necessary. *Security reasoning:* this is **separation of privilege** (a technician's ability to read mail is not permission; a second party must authorise), **least privilege** (minimal perusal), and **complete mediation** (every exceptional access goes through the same approval path).

### G.2.5 Make protective obligations actionable

The institution makes reasonable efforts to secure systems; users protect credentials and report problems; operators who see content incidentally must not use or disclose it. *Security reasoning:* split responsibility, and rules constrain operators' unavoidable access where mechanisms cannot.

### G.2.6 Decide retention and disposition together

Communications may persist in backups and logs after a user deletes them; retention follows records schedules and legal holds. *Security reasoning:* deletion from a mailbox is not secure erasure (chapter 29's remanence issues), so users must be told; retention exists for availability and legal duty, and must not become a licence to reuse content.

### G.2.7 Use the policy’s own vocabulary

A definitions appendix gives precise meanings to terms such as holder, record, consent, use and disclosure. Precise terms bring a natural-language policy closer to a specification; ambiguity breeds loopholes.

### G.2.8 Use related authorities to resolve scope

A references appendix lists laws and other institutional policies (records, privacy, conduct) that also apply. A policy is one layer in a hierarchy, so it must say which authority governs conflicts.

### G.2.9 Treat access without consent as exceptional

A procedures appendix spells out how access without consent is requested, who approves, how it is documented, and when the affected person is notified (afterwards, if not beforehand). *Security reasoning:* documentation and notification provide **auditing** and deterrence against abuse by insiders, who are the parties best placed to misuse the access.

## G.3 Translate policy into everyday usable advice

User advisories restate the ECP in plain language for the people who actually make day-to-day choices. *Security reasoning:* a policy users cannot understand is not followed; advisories serve psychological acceptability without replacing the authoritative text.

### G.3.1 Tell readers who the notice is for

States the audience and points to the full policy.

### G.3.2 Assign responsibilities people can perform

Users protect passwords, check recipients and report incidents: duties they can actually perform and verify.

### G.3.3 Set realistic expectations before a sensitive choice

The institution respects privacy but cannot promise absolute privacy; users who know this pick other channels for sensitive matters.

### G.3.4 Explain how privacy is supported

Describes the protections (consent rule, authorised exceptions, least perusal, technical controls). Each protects something different: transport encryption does not stop a recipient forwarding a message.

### G.3.5 Name what a service cannot promise

Messages may persist in backups, be disclosed under legal process or public-records law, be seen incidentally by operators, or be forwarded. Stating limits at the point of decision protects more than burying them.

### G.3.6 Give practical choices for sensitive use

E-mail can be forged and read in transit unless protected: use strong authentication, verify unexpected requests, and use encryption or approved channels for sensitive data.

## G.4 Turn allowable use into a decision table

The allowable-use rules make the ECP operational for one campus by answering, for any proposed use: *who* is asking, *for what purpose*, under *which restrictions*, and *who can approve an exception*.

### G.4.1 Describe what the use rules accomplish

Purpose (support the mission, keep shared services available) guides novel cases but grants no permission by itself.

### G.4.2 Define terms that determine eligibility

Defines user classes (faculty, staff, students, sponsored affiliates) and institutional activity. *Security reasoning:* eligibility must not depend on whether credentials still work; when someone's status ends, an administrative process must revoke access (chapter 16's revocation problem).

### G.4.3 Tie policy statements to an actual decision

Each rule names a responsible role and a checkable condition, separating default permission from approved exceptions.

### G.4.4 Check whether a person belongs to an eligible class

Lists who may use the services; non-members need a sponsor, a purpose and an expiry date. This is least privilege applied over time.

### G.4.5 Consider purpose, impact and scope together

Allowed uses are institutional business plus limited incidental personal use. If an activity changes purpose or scale, re-evaluate rather than assume the old approval carries over.

### G.4.6 Make boundaries and exceptions explicit

Separates what is forbidden outright from what is allowed after review.

### G.4.7 Keep a trace to current governing material

Links to related policies keep local rules consistent with the system-wide policy.

## Decide a classroom example

A new teaching assistant needs example messages for an exercise. Provide fictional messages with the same format rather than real student correspondence. Purpose, role and data scope all matter: being assigned to teach does not authorise access to existing communications, which under G.2.4 would need consent or an authorised exception.

## Common mistakes and exam traps

- **Capability is not authority.** An administrator who *can* read mail is not thereby *permitted* to.
- **Privacy is not a guarantee.** Policies promise procedures and limits, not absolute secrecy.
- **Deletion is not erasure.** Backups and retention schedules keep copies.
- **Advisories do not override the policy.** They explain it.

## Practice problems

**1.** Which security goal does a ban on sharing account passwords mainly serve, and why?

**Solution.** Accountability (and through it integrity and confidentiality): audit records name accounts, so they identify a responsible person only if each account has exactly one user. Shared passwords make logs unattributable and bypass per-person authorisation.

**2.** Map the "access without consent" rules onto two design principles.

**Solution.** Separation of privilege: technical ability is not enough; a designated official must authorise. Least privilege: access is limited to what the justified purpose needs. (Complete mediation and auditing also apply: every request goes through the same documented path and is recorded.)

**3.** A former student's account still works a month after graduation. What does the policy reasoning say?

**Solution.** Eligibility, not working credentials, determines authorisation. The person is no longer in an eligible class without sponsorship, so the account should have been revoked; the gap is a process failure in G.4's eligibility rules.
