# Security Policy

## Supported versions

| Version | Supported | Notes |
|---|---|---|
| 1.8.13 (Rust) | Yes | Current. |
| 1.0.x (1813, C) | Read-only | Maintained by Mr. Bennet, who has declined to backport anything. Entailed. |
| 0.1.0 *First Impressions* | No | Rejected upstream without review, 1797. Source not available. |

## Reporting a vulnerability

**Do not open a public issue.** Vulnerabilities in this project tend to involve a family's reputation, and once a thing is known in Meryton it cannot be unknown.

Report privately to the maintainers. We practise responsible disclosure as Mr. Darcy practised it:

1. **Quietly.** We will acknowledge your report privately and will not discuss it at any assembly.
2. **At our own expense.** Any remediation, including the settlement of debts, the purchase of commissions, and the bringing about of a marriage that should otherwise have been very difficult to bring about, is carried out by the maintainers and is not charged to the reporter or to the affected family.
3. **Without credit, if you prefer.** Mr. Darcy asked that his part not be mentioned to anybody. It was mentioned anyway, by Lydia, at breakfast. We will try to do better than Lydia.
4. **Fixed before it is announced.** An advisory is published only once a fix is merged, or once Lydia has mentioned it, whichever is sooner.

We aim to acknowledge reports within one post, and to remediate within one volume.

## Scope

In scope:

- Memory-safety issues in the crate (there should be none; `unsafe` is confined to chapters concerning Mr. Wickham, and each block carries a `// SAFETY:` comment).
- Any plausible actor obtaining trust, credit, or a daughter without verification.
- Supply-chain attacks: a dependency, an officer, or a gentleman of the militia who is not what he presents himself to be.

Out of scope:

- The legacy implementation leaks memory (`valgrind` reports 443,012 bytes definitely lost on the whole-novel path). This is documented. It has leaked since 1771. It is not a vulnerability; it is an heirloom.
- Mrs. Bennet's nerves mutate under a shared reference. This is interior mutability and is sound.
- Lady Catherine has admin rights she did not ask for and uses in ways nobody asked her to. This is working as configured.
- Mr. Collins agrees with whatever was said last. This is not prompt injection. Or it is, but the prompt is Lady Catherine, and she has been informed.

## Published advisories

### CVE-1811-WICKHAM: Plausible actor with unaudited history

- **Severity:** Critical
- **Affected:** 1.0.0 (Volumes I–III); all households receiving officers of the militia, 1811–1812
- **Fixed in:** 1.8.13
- **Reported by:** F. Darcy (privately, by letter, Chapter 35)

**Description.** The legacy implementation extends full trust to any person of agreeable manners and good appearance, without verifying their account of themselves. An attacker exploiting this can: obtain credit from every tradesman in the town; obtain the sympathy of the whole neighbourhood by misrepresenting the revocation of a maintainership (the Pemberley "living") which he had in fact exchanged for three thousand pounds; and, with sufficient time, obtain a dependent of the household.

**Impact.** Two prior incidents are known: one at Ramsgate (contained privately, Georgiana Darcy, protected branch), and one at Brighton (see CVE-1812-LYDIA).

**Mitigation.** In 1.8.13, every reliance on Mr. Wickham's account of himself must be written in an `unsafe` block with a `// SAFETY:` comment stating the invariant being trusted. This does not prevent the attack. It ensures that `git grep 'SAFETY:'` returns a complete list of everyone who has been told something by him, and what.

**Workaround for 1.0.0.** Ask Mr. Darcy. He will not tell you at first.

### CVE-1812-LYDIA: Dangling reference with no lifetime (elopement)

- **Severity:** High
- **Affected:** 1.0.0, Volume III, Chapters 46–49
- **Fixed in:** 1.8.13
- **Related:** CVE-1811-WICKHAM

**Description.** A reference to a household member (L. Bennet) was taken by an untrusted actor and carried out of scope (Brighton, then London) with no lifetime and no owner. The legacy implementation did not detect this until a letter arrived by express.

**Mitigation.** In 1.8.13 an elopement without a lifetime does not compile. The reference must be tied to a marriage that outlives it.

**Remediation (1.0.0).** Remediated privately by a third party, at his own expense, who asked that no one be told. See Chapters 50–52. The fix contains no `unsafe`, and no changelog entry.

### CVE-1812-COLLINS-0: Proposal does not handle refusal

- **Severity:** Low
- **Affected:** 1.0.0, Chapter 19
- **Fixed in:** 1.8.13

**Description.** The proposal handler treats `No` as `Yes, later`. Repeated refusals are parsed as "the usual practice of elegant females". Not exploitable, but very uncomfortable for everyone present.

**Mitigation.** `propose` returns `Result<Engagement, Refusal>`. A refusal is an `Err`, and the retry loop has been removed.

### Informational: Is Mr. Collins an Engine?

Under investigation. No conclusion is expected.
