# Detected Categories And Limitations

Privacy Guardrail detects a beta set of structured and free-text personal or sensitive data categories before paste.

Supported beta sites:

- `chatgpt.com`
- `chat.openai.com`
- `claude.ai`
- `gemini.google.com`

## Categories

| Group | Categories |
| --- | --- |
| Identity | `PERSON`, `USERNAME`, `STUDENT_ID` |
| Contact | `EMAIL`, `PHONE`, `ADDRESS` |
| Financial | `CREDIT_CARD`, `IBAN`, `BANK_ACCOUNT`, `SSN` |
| Network | `IP_ADDRESS` |
| Location | `LOCATION` |
| Password | `PASSWORD` |
| Organization | `ORGANIZATION` |
| Health | `HEALTH` |
| Low-signal | `URL`, `DATE`, `MISC` |

Low-signal categories can be noisy and may be disabled by default or tuned in settings.

## What Pattern Detection Handles Best

Pattern recognizers are strongest when the text has a stable format, such as email addresses, credit card numbers, IBANs, IP addresses, and some phone numbers.

Student ID numbers (`STUDENT_ID`, German *Matrikelnummer*) are six or seven digits with no format of their own, so a number only counts when the text says what it is:

- a cue word right before it, such as `Matrikelnummer: 1012345`, `Matr.-Nr. 1012345` or `Student ID 1012345`;
- a list after such a cue, such as `Matrikelnummern 1012345, 1023456 und 812345`;
- a table column whose header is such a cue, in tab-, semicolon-, comma- or pipe-separated text (spreadsheet copies, CSV exports, Markdown tables), or a one-column list under the cue.

A student ID without any cue, such as a bare number in a signature, is not detected.

## What Local AI Helps With

Local AI can help identify context-sensitive spans such as person names, organizations, addresses, locations, usernames, passwords, and miscellaneous sensitive phrases. It can still miss spans or flag harmless text.

Health data (`HEALTH`), such as a diagnosis in a sick note or a request for exam accommodations, is detected by Local AI only. It has its own group, which is on by default, because health data is a special category of personal data under Art. 9 GDPR. Other special categories the model reports, such as political opinions or religious beliefs, still fall under `MISC` in the Low-signal group, which is off by default.

## Known Limits

- Detection can miss sensitive content.
- Detection can flag text that is not sensitive in context.
- Ambiguous words, short names, code, tables, and unusual formatting can reduce quality.
- Local AI can be unavailable, slow, or degraded depending on browser and device resources.
- Restoration depends on local placeholder or vault records and may not handle every response rewrite.
- Unsupported sites are outside the first public beta scope.

Privacy Guardrail supports local review before sending. It does not guarantee perfect detection, prevention, or regulatory compliance.
