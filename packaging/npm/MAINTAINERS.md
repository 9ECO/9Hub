# Publishing to npm

`npx 9hub` and `npm install -g 9hub` come from six packages: `9hub` (a small launcher) and one
binary package per platform (`9hub-darwin-arm64`, `9hub-darwin-x64`, `9hub-linux-arm64`,
`9hub-linux-x64`, `9hub-win32-x64`). `build.mjs` makes them from a GitHub release.

## Once: first version, by hand

npm lets a workflow publish without a token (trusted publishing) only for packages that already
exist, so publish the first version from your computer, after its GitHub release is public:

```bash
npm install -g npm@latest          # `npm trust` needs a recent npm
npm login
node packaging/npm/build.mjs v0.4.0
packaging/npm/publish.sh npm-out   # confirm in the browser when npm asks
```

Then let `.github/workflows/npm.yml` publish later versions:

```bash
for p in 9hub 9hub-darwin-arm64 9hub-darwin-x64 9hub-linux-arm64 9hub-linux-x64 9hub-win32-x64; do
  npm trust github "$p" --file npm.yml --repo 9ECO/9hub --allow-publish --yes
done
```

The organization is spelled `9ECO` there because npm compares the repository name exactly.
A new trust setup must be used within 2 days or it expires, so run this shortly before the next
release. Finally add the repository variable `NPM_PUBLISH` = `true`
(Settings → Secrets and variables → Actions → Variables).

## Every release

Nothing to do: publishing the GitHub release starts the workflow. To run it again:
Actions → npm → Run workflow. Versions already on npm are skipped. Pre-releases (`v1.0.0-rc.1`) go
to the `next` tag, so `npm install -g 9hub` never picks them.
