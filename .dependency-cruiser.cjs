/**
 * Clean architecture rules of the UI (see docs/architecture.md):
 * views -> gateways -> core, never the other way round.
 * @type {import('dependency-cruiser').IConfiguration}
 */
module.exports = {
  forbidden: [
    {
      name: "core-is-pure",
      comment: "ui/src/core must not depend on gateways or views",
      severity: "error",
      from: { path: "^ui/src/core" },
      to: { path: "^ui/src/(gateways|views)" },
    },
    {
      name: "gateways-ignore-views",
      comment: "ui/src/gateways must not depend on views",
      severity: "error",
      from: { path: "^ui/src/gateways" },
      to: { path: "^ui/src/views" },
    },
    {
      name: "core-has-no-tauri",
      comment: "Only gateways talk to Tauri",
      severity: "error",
      from: { path: "^ui/src/(core|views)" },
      to: { path: "@tauri-apps" },
    },
    {
      name: "no-circular",
      severity: "error",
      from: {},
      to: { circular: true },
    },
  ],
  options: {
    doNotFollow: { path: "node_modules" },
    tsPreCompilationDeps: true,
    tsConfig: { fileName: "ui/tsconfig.json" },
  },
};
