---
name: source-assessment
description: Assess whether an official or third-party legal information source is suitable for Open Legal Knowledge. Use when evaluating APIs, bulk downloads, websites, datasets, court materials, administrative guidance, collection methods, licensing, provenance, or redistribution.
---

# Legal Source Assessment

1. Identify the publisher, responsible authority, jurisdiction, document types,
   and whether the source is primary, official, or derived.
2. Prefer current primary documentation. Record every material URL and the
   assessment date.
3. Evaluate:
   - Stable identifiers and canonical URLs
   - API, bulk-download, feed, or other access methods
   - Original formats and available metadata
   - Version, amendment, and point-in-time support
   - Update detection and source timestamps
   - Authentication, rate limits, and operational constraints
   - Terms of use, licensing, attribution, redistribution, and retention
   - Completeness, known omissions, and authority
4. Do not equate public accessibility, technical feasibility, or robots.txt
   permission with a legal right to collect or redistribute.
5. Specify which original bytes and provenance fields OLK must preserve.
6. Separate sourced facts from inferences and recommendations.
7. Assign one recommendation:
   - Adopt
   - Adopt with conditions
   - Research required
   - Do not adopt
8. List unresolved legal, policy, data-quality, and engineering risks. Do not
   implement collection while a required permission remains unresolved.
