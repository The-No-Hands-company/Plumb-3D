# Security Policy

## Supported Versions

Only the latest release and the current LTS series receive active security patches.

| Version | Supported |
| :--- | :--- |
| 1.27.x (LTS) | Yes |
| < 1.27.0 | No |

## Reporting a Vulnerability

Plumb 3D is developed with a strict zero-unsafe (`#![forbid(unsafe_code)]`) rule across all crates, eliminating memory-safety bugs such as buffer overflows, use-after-free, or data races by design.

If you discover a potential denial-of-service vulnerability, integer overflow causing panics during mesh processing, or an issue in file parsing (e.g. OBJ/STL/STEP/IGES/PLY format handlers):

1. **Do not open a public issue.**
2. Report the vulnerability privately via GitHub Security Advisories or by emailing the maintainers directly at `security@the-no-hands-company.org`.
3. Please include reproduction steps, sample mesh files or scripts, and details about your operating system and environment.

We will acknowledge receipt within 48 hours and work with you on a patch and responsible disclosure timeline.
