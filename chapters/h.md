# H · Programming Rules

This appendix collects secure-programming rules in one place, phrased as a checklist. The implementation rules are grouped by the nine program-security problem categories used in chapter 31 (31.5.1–31.5.8 and the operand/operation class), so that each rule is tied to the kind of flaw it prevents. Each group ends with a short bad/good pair. The rules and examples are original; the "bad" snippets show defective patterns to recognise in review, not attacks.

**Learning outcomes.** After this appendix you can:

- name the nine categories of program-security flaws and give an example of each;
- state at least two implementation rules per category and explain what they prevent;
- spot the flawed pattern in a short code fragment and rewrite it;
- list the management rules that keep a program secure after its first release.

## H.1 Apply a short implementation checklist to real boundaries

Apply the rules at each trust boundary: where input arrives, where privilege changes, where a file, process or network peer is named, and where shared state is touched. Test them with synthetic data that exercises both the allowed and the denied path.

### 1. Initial protection domain (start with minimum authority)

- Run with the least privilege the task needs; acquire extra privilege only for the step that needs it and give it up permanently afterwards.
- Distrust everything inherited from the caller: environment variables (PATH, locale and library-search settings), the file-creation mask, open file descriptors, the working directory, signal dispositions and resource limits. Reset them to known values at start-up.
- Ship secure defaults: a fresh installation should deny access until configured.

```c
/* Bad: a privileged helper keeps elevated rights for its whole run */
int main(void) { open_protected_log(); handle_untrusted_requests(); }

/* Good: use the privilege once, drop it permanently, verify the drop */
int main(void) {
    int fd = open_protected_log();
    if (setgid(getgid()) != 0 || setuid(getuid()) != 0) abort();
    if (setuid(0) != -1) abort();           /* regaining root must fail */
    handle_untrusted_requests(fd);
}
```

### 2. Isolation of implementation detail (narrow interfaces)

- Expose operations, not representations; callers must not depend on internal layout, file formats or the order of checks.
- Do not rely on secrecy of the code or design for security (open design): no hard-coded passwords or keys in source or binaries.
- Make error messages useful but uninformative to an attacker: report "login failed", not which of user name or password was wrong; log the detail internally.

```python
# Bad: reveals which accounts exist
if user not in db: return "no such user"
if not check(pw, db[user]): return "wrong password"

# Good: one answer for every failure; detail goes to the protected log
if user not in db or not check(pw, db[user]):
    log.info("failed login for %r", user)
    return "login failed"
```

### 3. Improper change (guard data between check and use)

- An object you checked may change before you use it (time-of-check-to-time-of-use, TOCTOU). Check the object you actually use: bind to it once (open a file descriptor) and make every later check and operation through that binding.
- Copy untrusted data into memory the other party cannot modify, then validate the copy.
- Re-validate state after any call that may block or yield to another process.

```c
/* Bad: the name may refer to a different file by the time open() runs */
if (access(path, R_OK) == 0) fd = open(path, O_RDONLY);

/* Good: open once, refuse symbolic links, then check the opened object */
int fd = open(path, O_RDONLY | O_NOFOLLOW);
struct stat st;
if (fd < 0 || fstat(fd, &st) != 0 || !S_ISREG(st.st_mode) || st.st_uid != expected_uid)
    reject();
```

### 4. Improper naming (bind names to the intended object)

- Use absolute, fully qualified names for programs and files; never depend on a search path for anything security-relevant.
- Canonicalise a name (resolve "..", links and encodings) *before* checking it, and check the canonical form.
- Avoid passing untrusted strings to a command interpreter; call the program directly with an argument vector.

```python
# Bad: "../" in name escapes the upload directory; shell parses the string
path = UPLOAD_DIR + "/" + name
os.system("convert " + path + " out.png")

# Good: canonicalise, confine, and avoid the shell
path = os.path.realpath(os.path.join(UPLOAD_DIR, name))
if os.path.commonpath([path, UPLOAD_DIR]) != UPLOAD_DIR:
    raise ValueError("outside upload area")
subprocess.run(["/usr/bin/convert", path, "out.png"], check=True)
```

(UPLOAD_DIR itself must already be a canonical absolute path.)

### 5. Improper deallocation or deletion (remove reachability)

- Erase secrets (keys, passwords) from memory as soon as they are no longer needed, with a clearing call the compiler will not optimise away.
- After freeing memory, make the pointer unusable; never free twice or use after free.
- Close descriptors that a child process must not inherit; delete temporary files and revoke credentials when finished.

```c
/* Bad: the password stays in freed memory; the pointer dangles */
free(pw);

/* Good: clear, free, and drop the reference */
explicit_bzero(pw, pw_len);      /* or memset_s / SecureZeroMemory */
free(pw);
pw = NULL;
```

### 6. Improper validation (check values and meaning before acting)

- Validate every input from outside the trust boundary for type, length, range and format; prefer allowlists (what is permitted) to denylists.
- Check array bounds and buffer sizes on every copy; guard arithmetic against integer overflow before using the result as a size or index.
- Check the return value of every call that can fail.
- Never let data become code: use a fixed format string, parameterised database queries, and encoding appropriate to the output context (HTML, shell, SQL).

```c
/* Bad: no length check; user text used as a format string */
strcpy(buf, input);
printf(input);

/* Good: bounded copy with truncation check; fixed format */
if (snprintf(buf, sizeof buf, "%s", input) >= (int)sizeof buf) reject();
printf("%s", input);
```

```python
# Bad: data is spliced into the query language
cur.execute("SELECT * FROM grades WHERE sid = '" + sid + "'")
# Good: the driver keeps data and query separate
cur.execute("SELECT * FROM grades WHERE sid = ?", (sid,))
```

### 7. Improper indivisibility (make coupled steps atomic)

- When a decision and its action must happen together, use a single atomic operation or hold a lock across both.
- Create files with exclusive creation, so that the call fails if the name already exists; create temporary files with a library routine that picks and opens a unique name in one step.
- Keep signal handlers minimal; do not let them interrupt a multi-step update of shared state.

```c
/* Bad: another process can create 'name' between the test and the open */
if (stat(name, &st) != 0) fd = open(name, O_WRONLY | O_CREAT, 0600);

/* Good: fails if the name exists; never follows an existing link */
fd = open(name, O_WRONLY | O_CREAT | O_EXCL, 0600);
/* temporary files: */
char tmpl[] = "/var/tmp/appXXXXXX";
int tfd = mkstemp(tmpl);
```

### 8. Improper sequencing (verify the order of operations)

- Authenticate, then authorise, then act; never perform the action and check afterwards.
- Drop privileges in the right order: supplementary groups and group ID before user ID (once the user ID is dropped, the process may no longer change its groups).
- Initialise variables and state before use; perform protocol steps in the specified order and reject messages that arrive out of order.

```c
/* Bad: after setuid() the process can no longer drop its group */
setuid(uid); setgid(gid);

/* Good: groups, then gid, then uid; check each step */
if (setgroups(0, NULL) != 0 || setgid(gid) != 0 || setuid(uid) != 0) abort();
```

### 9. Improper choice of operand or operation (use the right tool)

- Use a cryptographically secure random generator for keys, tokens and nonces, never a statistical one.
- Compare secrets (MACs, tokens) in constant time so that timing does not reveal how many bytes matched.
- Mind types: signed/unsigned mixing, truncation on conversion, and string functions that may not terminate the result.
- Use vetted, high-level cryptographic APIs instead of composing primitives yourself.

```python
# Bad: predictable token; early-exit comparison leaks timing
token = str(random.random())
ok = (supplied_mac == expected_mac)

# Good
token = secrets.token_urlsafe(32)
ok = hmac.compare_digest(supplied_mac, expected_mac)
```

## H.2 Manage evidence, responsibility and changes together

Implementation rules decay unless the process around the code preserves them. Management rules:

- **Requirements and design:** write the security requirements and threat assumptions down; trace each to the code and tests that satisfy it (chapters 19–20).
- **Ownership:** every component, dependency and configuration item has a named owner responsible for its security.
- **Review:** have someone other than the author review security-relevant changes against this checklist (separation of duty).
- **Testing:** test normal, boundary and failure cases, including that forbidden actions are denied; rerun the tests after every change to requirements, code or dependencies.
- **Configuration and change control:** keep source, build scripts and configuration under version control; build from controlled sources; record why each release was approved and how to roll it back.
- **Dependencies:** track third-party components and their versions, watch their advisories, and patch promptly.
- **Logging and response:** log security-relevant events without logging secrets, and define who responds to reported flaws.
- **Documentation:** record assumptions about the environment (privileges, file locations, trusted peers) so that deployers can check them.

## Check the rule on a simple release

A new dependency changes the service’s configuration defaults. The developer runs positive and denial tests with synthetic identities; the release owner records results and the rollback plan. A passing unit test alone does not verify the default access policy in the assembled service.

## Cheat sheet

| Category | Core rule | Typical flaw |
|---|---|---|
| Initial protection domain | least privilege; reset inherited state | helper keeps root |
| Isolation of implementation detail | narrow interfaces; no secrets in code | verbose errors, hard-coded keys |
| Improper change | bind once, check what you use | access()/open() race |
| Naming | absolute, canonical names; no shell | path traversal, PATH hijack |
| Deallocation/deletion | erase and unlink | secrets in freed memory |
| Validation | allowlist, bounds, return codes | overflow, injection |
| Indivisibility | atomic create, locks | temp-file race |
| Sequencing | authenticate → authorise → act | wrong privilege-drop order |
| Operand/operation | right function, CSPRNG, constant-time | rand() tokens, == on MACs |

## Practice problems

**1.** Classify: a program checks that a user owns a file name, then later opens the name to write.

**Solution.** Improper change (TOCTOU), with an element of improper indivisibility: the binding between name and file can change between check and use. Fix by opening first and checking ownership with fstat on the descriptor.

**2.** Why must a privilege-dropping program call setgid before setuid?

**Solution.** Changing group IDs is a privileged operation. Once the effective user ID is no longer privileged, a later setgid to drop the group fails, leaving the process with the privileged group. Dropping groups first, then the user ID, and checking each return value avoids this.

**3.** A login page says "unknown user" for bad names and "bad password" for good names with wrong passwords. Which category, and what is the fix?

**Solution.** Improper isolation of implementation detail: the internal check order leaks which accounts exist. Return the same message for every failure and record the specific reason only in a protected log.

**4.** Rewrite this fragment securely and name the category: `snprintf(cmd, sizeof cmd, "lpr %s", filename); system(cmd);`

**Solution.** Improper naming and validation: the file name is interpreted by a shell, and lpr is found by search path. Validate the name against an allowlist of characters, then run the program directly with an argument vector and an absolute path (for example via execv("/usr/bin/lpr", argv) or subprocess.run(["/usr/bin/lpr", filename])).

**5.** Which management rule would have caught the release problem in the "Check the rule" section before deployment, and why?

**Solution.** Testing after change, combined with configuration control: the dependency changed defaults, so denial tests must run against the assembled service with its real configuration, not only unit tests, and the release record must show those results.
