# Vortex+ Android APK

The standard Gradle package is `vp.net.voltplus`, with the launcher label `Vortex+`.
Java classes retain their original namespace; this is not the installed application ID.
The existing dev workflow still builds its separate `dev.horizon.android.dev` package.

The Vortex+ APK workflow builds ARM64 on pushes to the dedicated Arena branch
and to `android` after this workflow is merged. It uploads a ZIP artifact containing the APK, checksum and build metadata. Artifacts
expire after 14 days and require GitHub sign-in. On a repository that holds the release
key it signs with it: Actions secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`
and `ANDROID_KEY_ALIAS`. Set `ANDROID_KEY_PASSWORD` too if the key password differs from the
keystore password. A repository without that secret still builds, signing with Android's
debug key, and warns about it. Keep private keys and passwords out of the repository,
artifacts and chat.

Version 1.2.0 keeps one release: later builds of the same version re-upload their APKs
over it (`gh release upload --clobber`), so the download links always serve the newest
build; only the first build of a version creates the tag. A new version bumps
`versionName` in `packaging/android/build.gradle` and the `v…` tags in
`.github/workflows/vortex-plus.yml` together.

Android permits an in-place update only when the installed app has the same
application ID and signing certificate and the new APK has a higher version code.
Changing the ID from `com.goydevv.horizon` or `dev.horizon.android.dev` creates a
separate installation; it cannot update or automatically migrate the old app's
data, even with the same key. Back up data before removing the old app.

The dedicated workflow uses `2026112100 + GITHUB_RUN_NUMBER` as its version code.
Do not reset the workflow run counter, and ensure any future release of this
application ID uses a higher code than the installed APK. For a local public build,
pass `--release-version-code` explicitly and provide the same release keystore via
the `HORIZON_ANDROID_KEYSTORE*` and `HORIZON_ANDROID_KEY_*` environment variables;
otherwise the build defaults to version code 30 and a development signing key and
will not update the workflow's APK.
