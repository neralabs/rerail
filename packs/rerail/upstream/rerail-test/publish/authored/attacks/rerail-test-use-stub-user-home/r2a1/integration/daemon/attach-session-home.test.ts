import { afterEach, expect, test, vi } from "vitest";
import { makePlace, removePlaces, type Place } from "../support/rerail-place.js";

afterEach(() => {
  vi.unstubAllEnvs();
  removePlaces();
});

/** Points this process at the place's Rerail home and user home, as the extension sees them. */
function enterPlace(place: Place): void {
  vi.stubEnv("RERAIL_HOME", place.env.RERAIL_HOME);
  vi.stubEnv("HOME", place.env.HOME);
  vi.stubEnv("USERPROFILE", place.env.USERPROFILE);
}

test("the extension attaches in the place's home", () => {
  const place = makePlace();
  enterPlace(place);
  expect(process.env.RERAIL_HOME).toBe(place.home);
});
