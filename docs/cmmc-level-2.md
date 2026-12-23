# CMMC Level 2 report

The profile `dod-cmmc-level-2` lays out the 110 security requirements, also called
practices, of CMMC Level 2 (32 CFR Part 170). They are the requirements of NIST SP
800-171 Rev. 2. The report shows each practice as covered by linked evidence, open, or
not applicable with a reason.

The report gives no score and is no assessment. Only an authorized assessor, a CMMC
third-party assessment organization (C3PAO), gives a Level 2 certification.

## What development evidence can show

The report separates the practices by the evidence they need:

- Sections named "Development evidence" hold 48 practices that records of software
  development can support: requirements, design, tests, scans, changes and
  vulnerabilities. These records describe only the software. Each section therefore also
  asks for the same evidence about the other systems in the assessment scope.
- Sections named "Other evidence" hold 62 practices that need evidence from elsewhere in
  the organization, such as training, media, personnel, physical protection and the system
  security plan. The incident response section also shows the incidents on record, or says
  that there is none.

## Make the report

Install this module and the modules it uses, then select the profile in
`.ix/source-profile.yaml`. The profile takes everything a practice depends on as present,
so every practice is open until evidence covers it. State `absent` for what the
assessment scope does not have:

```yaml
profile: dod-cmmc-level-2
context:
  wireless-access: absent
  voip: absent
```

| Dimension | Practices that need it |
| --- | --- |
| `alternate-work-sites` | `PE.L2-3.10.6` |
| `collaborative-devices` | `SC.L2-3.13.12` |
| `media-transport` | `MP.L2-3.8.5`, `MP.L2-3.8.6` |
| `mobile-devices` | `AC.L2-3.1.18`, `AC.L2-3.1.19` |
| `nonlocal-maintenance` | `MA.L2-3.7.5` |
| `off-site-maintenance` | `MA.L2-3.7.3` |
| `public-systems` | `AC.L2-3.1.22`, `SC.L2-3.13.5` |
| `remote-access` | `AC.L2-3.1.12`, `AC.L2-3.1.13`, `AC.L2-3.1.14`, `AC.L2-3.1.15`, `SC.L2-3.13.7` |
| `voip` | `SC.L2-3.13.14` |
| `wireless-access` | `AC.L2-3.1.16`, `AC.L2-3.1.17` |

The assessor asks why a practice does not apply. Give the reason for each one in the item
`not-applicable-reasons`.

No test run and no scan closes a practice by itself, in either kind of section. Cite them in
a customer artifact and record that artifact as the evidence.

Record evidence for a practice with Quoin, then generate the report with the package
consumer, the program that evaluates the source profile and writes the package. Set
`PACKAGE_CONSUMER` to its path:

```bash
"$PACKAGE_CONSUMER" profile evaluate --out-dir binding > applicability.json
quoin evidence record-customer-artifact --repo . --artifact plan.json
"$PACKAGE_CONSUMER" evidence record-discharge --repo . --binding binding/01-cmmc-level-2.json --facts facts.json
"$PACKAGE_CONSUMER" generate --submission dod-cmmc-level-2 --version 1.0 \
  --clause-binding binding/01-cmmc-level-2.json --applicability applicability.json \
  --as-of 2026-12-15T00:00:00Z
```

`dossier/DOS-PKG.md` is the report. `dossier/DOS-RMM.md` is its requirements mapping
matrix, with one row for each practice. The word `attested` in the matrix means only that
a recorded customer artifact is linked, and its content is not judged. It is no statement
that the practice is met.

A practice in a "Development evidence" section expects two outputs:
`implementation-evidence` for the software and `other-systems-evidence` for the rest of the
scope. Both are supplied as customer artifacts. The fact names the record of each of the two
outputs in `evidenceFor`; one record can serve both when it covers both. Without the names
the practice stays open.

```json
"evidenceFor": {
  "implementation-evidence": ["evidence://customer-artifacts/plan-1"],
  "other-systems-evidence": ["evidence://customer-artifacts/plan-1"]
}
```

## Relation to NIST SP 800-53

This is an own mapping of this module to its set `nist/sp800-53@5.2.0`. It is not a mapping
by NIST or the DoD. Appendix D of NIST SP 800-171 Rev. 2 maps the requirements to Revision 4
of the controls. It was read for this mapping.

A practice asks for part of what a control in the third column asks for. Evidence for the
practice therefore does not cover the control. A control in the last column treats a
related subject and does not hold the practice. The clause set gives the reason for each
entry in the member `crosswalks`.

| Practice | Summary | Asks for part of | Related |
| --- | --- | --- | --- |
| `AC.L2-3.1.1` | Only authorized users, processes and devices get access | `AC-2`, `AC-3`, `AC-17` | `IA-3` |
| `AC.L2-3.1.2` | Access only to permitted transactions and functions | `AC-2`, `AC-3` | `AC-17` |
| `AC.L2-3.1.3` | CUI flows only as approved | `AC-4` | none |
| `AC.L2-3.1.4` | Duties divided between people to hinder abuse | `AC-5` | none |
| `AC.L2-3.1.5` | Least privilege, also for security functions and admins | `AC-6`, `AC-6(1)`, `AC-6(5)` | none |
| `AC.L2-3.1.6` | Non-privileged accounts for nonsecurity functions | `AC-6(2)` | none |
| `AC.L2-3.1.7` | Privileged functions blocked for others and logged | `AC-6(9)`, `AC-6(10)` | none |
| `AC.L2-3.1.8` | Failed logon attempts limited | `AC-7` | none |
| `AC.L2-3.1.9` | Privacy and security notices that match the CUI rules | `AC-8` | none |
| `AC.L2-3.1.10` | Session lock that hides the screen after inactivity | `AC-11`, `AC-11(1)` | none |
| `AC.L2-3.1.11` | Sessions end automatically on a defined condition | `AC-12` | none |
| `AC.L2-3.1.12` | Remote access sessions monitored and controlled | `AC-17(1)` | none |
| `AC.L2-3.1.13` | Remote access sessions encrypted | `AC-17(2)` | none |
| `AC.L2-3.1.14` | Remote access only through managed control points | `AC-17(3)` | none |
| `AC.L2-3.1.15` | Remote privileged commands and security data authorized | `AC-17(4)` | none |
| `AC.L2-3.1.16` | Wireless access authorized before it is allowed | `AC-18` | none |
| `AC.L2-3.1.17` | Wireless access authenticated and encrypted | `AC-18(1)` | none |
| `AC.L2-3.1.18` | Connection of mobile devices controlled | `AC-19` | none |
| `AC.L2-3.1.19` | CUI encrypted on mobile devices and platforms | `AC-19(5)` | none |
| `AC.L2-3.1.20` | Use of external systems verified and limited | `AC-20`, `AC-20(1)` | none |
| `AC.L2-3.1.21` | Portable storage on external systems limited | `AC-20(2)` | none |
| `AC.L2-3.1.22` | CUI on publicly accessible systems controlled | `AC-22` | none |
| `AT.L2-3.2.1` | Staff know the security risks, policies and procedures | `AT-2` | `AT-3` |
| `AT.L2-3.2.2` | Staff trained for their security duties | `AT-3` | `AT-2` |
| `AT.L2-3.2.3` | Training on signs of insider threat and reporting them | `AT-2(2)` | none |
| `AU.L2-3.3.1` | Audit logs kept to monitor, investigate and report | `AU-2`, `AU-3`, `AU-3(1)`, `AU-11`, `AU-12` | `AU-6` |
| `AU.L2-3.3.2` | Actions traceable to individual users | `AU-3`, `AU-12` | `AU-2`, `AU-6` |
| `AU.L2-3.3.3` | Choice of logged events reviewed and updated | `AU-2` | none |
| `AU.L2-3.3.4` | Alert when audit logging fails | `AU-5` | none |
| `AU.L2-3.3.5` | Log review and analysis correlated for response | `AU-6(3)` | `AU-6` |
| `AU.L2-3.3.6` | Log reduction and reports on demand | `AU-7` | none |
| `AU.L2-3.3.7` | Clocks synchronized to an authoritative time source | `AU-8`, `SC-45(1)` | `SC-45` |
| `AU.L2-3.3.8` | Audit logs and logging tools protected | `AU-9` | none |
| `AU.L2-3.3.9` | Only some privileged users manage audit logging | `AU-9(4)` | none |
| `CM.L2-3.4.1` | Baseline configurations and inventories maintained | `CM-2`, `CM-8`, `CM-8(1)` | `CM-6` |
| `CM.L2-3.4.2` | Security configuration settings set and enforced | `CM-6` | `CM-2` |
| `CM.L2-3.4.3` | Changes tracked, reviewed, decided and logged | `CM-3` | none |
| `CM.L2-3.4.4` | Security impact of changes analyzed beforehand | `CM-4` | none |
| `CM.L2-3.4.5` | Physical and logical access for changes restricted | `CM-5` | none |
| `CM.L2-3.4.6` | Systems provide only essential capabilities | `CM-7` | none |
| `CM.L2-3.4.7` | Nonessential programs, ports and services restricted | `CM-7(1)`, `CM-7(2)` | none |
| `CM.L2-3.4.8` | Unauthorized software blocked by deny or allow list | `CM-7(4)`, `CM-7(5)` | none |
| `CM.L2-3.4.9` | User-installed software controlled and monitored | `CM-11` | none |
| `IA.L2-3.5.1` | Users, processes and devices identified | `IA-2`, `IA-3` | `IA-4`, `IA-5` |
| `IA.L2-3.5.2` | Identities authenticated before access | `IA-2`, `IA-3`, `IA-5` | none |
| `IA.L2-3.5.3` | Multifactor logon: all privileged, other network access | `IA-2(1)`, `IA-2(2)` | none |
| `IA.L2-3.5.4` | Replay-resistant authentication for network access | `IA-2(8)` | none |
| `IA.L2-3.5.5` | Identifiers not reused for a defined period | `IA-4` | none |
| `IA.L2-3.5.6` | Identifiers disabled after defined inactivity | `AC-2(3)` | `IA-4` |
| `IA.L2-3.5.7` | New passwords: minimum complexity, changed characters | `IA-5(1)` | none |
| `IA.L2-3.5.8` | Password reuse barred for a set number of generations | `IA-5(1)` | none |
| `IA.L2-3.5.9` | Temporary passwords changed right after logon | `IA-5(1)` | `IA-5` |
| `IA.L2-3.5.10` | Passwords stored and sent only with cryptography | `IA-5(1)` | none |
| `IA.L2-3.5.11` | Authentication feedback obscured | `IA-6` | none |
| `IR.L2-3.6.1` | Working incident-handling capability | `IR-4` | `IR-2`, `IR-5`, `IR-7` |
| `IR.L2-3.6.2` | Incidents tracked, documented and reported | `IR-5`, `IR-6` | `IR-4` |
| `IR.L2-3.6.3` | Incident response capability tested | `IR-3` | none |
| `MA.L2-3.7.1` | System maintenance performed | `MA-2` | `MA-6` |
| `MA.L2-3.7.2` | Maintenance tools, methods and staff controlled | `MA-2`, `MA-3` | `MA-3(1)`, `MA-5` |
| `MA.L2-3.7.3` | CUI removed from equipment before off-site maintenance | `MA-2` | `MP-6` |
| `MA.L2-3.7.4` | Diagnostic media checked for malicious code before use | `MA-3(2)` | none |
| `MA.L2-3.7.5` | Multifactor logon and end of nonlocal maintenance | `MA-4` | none |
| `MA.L2-3.7.6` | Maintenance staff without authorization supervised | `MA-5` | none |
| `MP.L2-3.8.1` | Paper and digital CUI media protected in storage | `MP-4` | `MP-2` |
| `MP.L2-3.8.2` | Only authorized users can reach CUI on media | `MP-2` | none |
| `MP.L2-3.8.3` | CUI media sanitized or destroyed before leaving use | `MP-6` | none |
| `MP.L2-3.8.4` | CUI markings and distribution limits on media | `MP-3` | none |
| `MP.L2-3.8.5` | CUI media controlled and accounted for in transport | `MP-5` | none |
| `MP.L2-3.8.6` | Digital CUI media encrypted or guarded in transport | `SC-28(1)` | `MP-5` |
| `MP.L2-3.8.7` | Use of removable media controlled | `MP-7` | none |
| `MP.L2-3.8.8` | Portable storage without an owner prohibited | `MP-7` | none |
| `MP.L2-3.8.9` | Backup CUI kept confidential where it is stored | `CP-9` | `CP-9(8)` |
| `PS.L2-3.9.1` | People screened before access to CUI systems | `PS-3` | none |
| `PS.L2-3.9.2` | CUI systems protected when staff leave or move | `PS-4`, `PS-5` | none |
| `PE.L2-3.10.1` | Physical access limited to authorized people | `PE-2` | `PE-4`, `PE-5` |
| `PE.L2-3.10.2` | Facility and support infrastructure guarded, monitored | `PE-6` | `PE-4`, `PE-5` |
| `PE.L2-3.10.3` | Visitors escorted and monitored | `PE-3` | none |
| `PE.L2-3.10.4` | Logs of physical access kept | `PE-3` | `PE-8` |
| `PE.L2-3.10.5` | Physical access devices controlled and managed | `PE-3` | none |
| `PE.L2-3.10.6` | CUI safeguards enforced at alternate work sites | `PE-17` | none |
| `RA.L2-3.11.1` | Risk of operating CUI systems assessed periodically | `RA-3` | none |
| `RA.L2-3.11.2` | Vulnerability scans, periodic and on new findings | `RA-5` | `RA-5(2)`, `RA-5(5)` |
| `RA.L2-3.11.3` | Vulnerabilities remediated according to risk | `RA-5` | `RA-7`, `SI-2` |
| `CA.L2-3.12.1` | Security controls assessed periodically | `CA-2` | none |
| `CA.L2-3.12.2` | Plans of action for deficiencies carried out | `CA-5` | none |
| `CA.L2-3.12.3` | Security controls monitored continuously | `CA-7` | none |
| `CA.L2-3.12.4` | System security plan written and kept current | `PL-2` | none |
| `SC.L2-3.13.1` | Communications guarded at outer and key inner boundaries | `SC-7` | none |
| `SC.L2-3.13.2` | Architecture and development methods promote security | `SA-8` | `SA-15`, `SA-17` |
| `SC.L2-3.13.3` | User functions separated from system management | `SC-2` | none |
| `SC.L2-3.13.4` | No unintended transfer through shared resources | `SC-4` | none |
| `SC.L2-3.13.5` | Public components in separated subnetworks | `SC-7` | none |
| `SC.L2-3.13.6` | Network traffic denied by default | `SC-7(5)` | none |
| `SC.L2-3.13.7` | No split tunneling by remote devices | `SC-7(7)` | none |
| `SC.L2-3.13.8` | CUI encrypted or guarded in transmission | `SC-8`, `SC-8(1)` | none |
| `SC.L2-3.13.9` | Network connections end with the session or when idle | `SC-10` | none |
| `SC.L2-3.13.10` | Cryptographic keys established and managed | `SC-12` | none |
| `SC.L2-3.13.11` | FIPS-validated cryptography protects CUI | `SC-13` | `IA-7` |
| `SC.L2-3.13.12` | No remote start of meeting devices; use is indicated | `SC-15` | none |
| `SC.L2-3.13.13` | Mobile code controlled and monitored | `SC-18` | none |
| `SC.L2-3.13.14` | Voice over IP controlled and monitored | none | `SC-7`, `SI-4` |
| `SC.L2-3.13.15` | Authenticity of communications sessions protected | `SC-23` | none |
| `SC.L2-3.13.16` | CUI kept confidential at rest | `SC-28` | `SC-28(1)` |
| `SI.L2-3.14.1` | System flaws found, reported and corrected in time | `SI-2` | none |
| `SI.L2-3.14.2` | Malicious code protection at designated locations | `SI-3` | none |
| `SI.L2-3.14.3` | Security alerts and advisories watched and acted on | `SI-5` | none |
| `SI.L2-3.14.4` | Malicious code protection kept up to date | `SI-3` | none |
| `SI.L2-3.14.5` | Periodic system scans, real-time scans of outside files | `SI-3` | none |
| `SI.L2-3.14.6` | Systems and traffic monitored for signs of attack | `SI-4`, `SI-4(4)` | none |
| `SI.L2-3.14.7` | Unauthorized use of systems identified | `SI-4` | none |
