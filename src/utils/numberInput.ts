export function clampNumberInputValue(
  value: number,
  min: number,
  max: number,
): number {
  if (!Number.isFinite(value)) return min;
  return Math.min(max, Math.max(min, Math.trunc(value)));
}

export function resolveNumberInputDraft(
  draftValue: string,
  fallbackValue: number,
  min: number,
  max: number,
): number {
  const normalizedDraft = draftValue.trim();
  if (normalizedDraft.length === 0) {
    return clampNumberInputValue(fallbackValue, min, max);
  }

  const parsedValue = Number(normalizedDraft);
  return Number.isFinite(parsedValue)
    ? clampNumberInputValue(parsedValue, min, max)
    : clampNumberInputValue(fallbackValue, min, max);
}

export function stepNumberInputValue(
  draftValue: string,
  fallbackValue: number,
  direction: -1 | 1,
  min: number,
  max: number,
): number {
  const currentValue = resolveNumberInputDraft(
    draftValue,
    fallbackValue,
    min,
    max,
  );
  return clampNumberInputValue(currentValue + direction, min, max);
}
