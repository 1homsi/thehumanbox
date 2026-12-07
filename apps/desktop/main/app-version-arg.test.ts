import assert from "node:assert/strict";
import test from "node:test";
import { appVersionArgument, parseAppVersionArgument } from "./app-version-arg";

test("the app version round-trips through a renderer argument", () => {
  const argv = ["electron", "--flag", appVersionArgument("0.5.77"), "--other=1"];
  assert.equal(parseAppVersionArgument(argv), "0.5.77");
  assert.equal(parseAppVersionArgument(["electron"]), "");
});
