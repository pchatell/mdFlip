import { mount } from "svelte";
import { TauriDocumentGateway } from "./gateways";
import App from "./views/App.svelte";
import "./views/theme.css";
import "./views/preview.css";

const target = document.getElementById("app");
if (!target) {
  throw new Error("#app element missing from index.html");
}

export default mount(App, { target, props: { gateway: new TauriDocumentGateway() } });
