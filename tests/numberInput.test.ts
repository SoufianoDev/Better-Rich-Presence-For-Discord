import { expect, test } from "bun:test";
import {
  clampNumberInputValue,
  getNumberInputDisplayLength,
  resolveNumberInputDraft,
  stepNumberInputValue,
} from "../src/utils/numberInput";

test("clamps numeric values to the configured bounds", () => {
  expect(clampNumberInputValue(0, 1, 60)).toBe(1);
  expect(clampNumberInputValue(61, 1, 60)).toBe(60);
  expect(clampNumberInputValue(15.9, 1, 60)).toBe(15);
});

test("preserves valid numeric drafts within the configured bounds", () => {
  expect(resolveNumberInputDraft("27", 10, 1, 60)).toBe(27);
  expect(resolveNumberInputDraft("15.9", 10, 1, 60)).toBe(15);
});

test("clamps directly entered values when the draft is committed", () => {
  expect(resolveNumberInputDraft("-5", 10, 1, 60)).toBe(1);
  expect(resolveNumberInputDraft("120", 10, 1, 60)).toBe(60);
});

test("uses the current value for empty or invalid drafts", () => {
  expect(resolveNumberInputDraft("", 23, 1, 60)).toBe(23);
  expect(resolveNumberInputDraft("  ", 23, 1, 60)).toBe(23);
  expect(resolveNumberInputDraft("-", 23, 1, 60)).toBe(23);
});

test("steps up and down without crossing either bound", () => {
  expect(stepNumberInputValue("60", 10, 1, 1, 60)).toBe(60);
  expect(stepNumberInputValue("1", 10, -1, 1, 60)).toBe(1);
  expect(stepNumberInputValue("23", 10, 1, 1, 60)).toBe(24);
  expect(stepNumberInputValue("23", 10, -1, 1, 60)).toBe(22);
});

test("sizes the numeric display for the widest value allowed by its bounds", () => {
  expect(getNumberInputDisplayLength(15, 60)).toBe(2);
  expect(getNumberInputDisplayLength(1, 10)).toBe(2);
  expect(getNumberInputDisplayLength(0, 9999)).toBe(4);
  expect(getNumberInputDisplayLength(-99, 99)).toBe(3);
});
