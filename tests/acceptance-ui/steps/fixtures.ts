import { createBdd } from "playwright-bdd";

// Shared step builders. Step files import { Given, When, Then } from here.
export const { Given, When, Then } = createBdd();
