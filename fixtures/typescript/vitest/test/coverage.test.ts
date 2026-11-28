import { expect, it } from "vitest";
import { covered } from "../src/covered";

it("executes the covered callable", () => {
  expect(covered()).toBe(1);
});