# Repository verification

## Current verification policy

Follow the [local-first testing policy](testing.md#verification-policy) and
[release verification policy](releases.md#release-verification-policy). Local results are primary;
remote checks must add distinct coverage. Run independent work in parallel, reuse verified
artifacts, and repeat only checks affected by changes or failures. Keep results concise and
honest about the source and environment actually tested.

The records below are historical evidence. Their repeated CI runs, receipt graphs and sealing
procedures do not impose additional requirements on future changes.

The complete record is preserved in the [verification history](history/verification.md).

## Latest release verification

The canonical release record is [v1.3.78 release](releases.md#v1378--2026-12-06).
The [factory record](history/cpu-native-task-factory-2026-12-06.md) documents deferred native
assembly, shared budgeting, one-child ownership and cancellation-safe cleanup. All 152 optional
Python tests, repository gates and independent source review pass. New tests assemble the real
wrapper chain around fake engines without reset/step or model work. Real factory/scheduler
integration remains a separate precheck; prior native results retain their accepted identities.
Fresh image/Compose/security checks pass with eleven unchanged assets; unchanged Rust/Linux,
dependency, frontend/browser and Kubernetes evidence is explicitly reused. Live Hard70 is unchanged.

## Historical fragment compatibility

Six frequently referenced historical fragments remain available through archive aliases:

- <a id="v0349-gameplay-atlas-acceptance--2026-10-25"></a>[v0.3.49 gameplay atlas acceptance](history/verification.md#v0349-gameplay-atlas-acceptance--2026-10-25)
- <a id="v0348-artist-handoff-acceptance--2026-10-24"></a>[v0.3.48 artist handoff acceptance](history/verification.md#v0348-artist-handoff-acceptance--2026-10-24)
- <a id="v0341-post-merge-startup-investigation--2026-10-23"></a>[v0.3.41 post-merge startup investigation](history/verification.md#v0341-post-merge-startup-investigation--2026-10-23)
- <a id="v0345-punch-native-accepted-checkpoint--2026-10-24--27-cases"></a>[v0.3.45 Punch native-accepted checkpoint](history/verification.md#v0345-punch-native-accepted-checkpoint--2026-10-24--27-cases)
- <a id="current-v0347-oil-barrel-acceptance--2026-10-24"></a>[v0.3.47 Oil Barrel acceptance](history/verification.md#current-v0347-oil-barrel-acceptance--2026-10-24)
- <a id="current-v0345-published-delivery--2026-10-24"></a>[v0.3.45 published delivery](history/verification.md#current-v0345-published-delivery--2026-10-24)

Other historical headings remain in the archive under their generated GitHub Markdown fragments;
unknown external links to old fragments are not individually aliased here.
