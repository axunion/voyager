import { describe, expect, it } from "vitest";
import {
  isWindowsDrivePath,
  parentPath,
  splitPathSegments,
} from "./pathSegments";

describe("splitPathSegments", () => {
  it("splits a normal absolute path into root + each component", () => {
    expect(splitPathSegments("/Users/foo/bar")).toEqual([
      { name: "/", path: "/" },
      { name: "Users", path: "/Users" },
      { name: "foo", path: "/Users/foo" },
      { name: "bar", path: "/Users/foo/bar" },
    ]);
  });

  it("returns a single segment for the root", () => {
    expect(splitPathSegments("/")).toEqual([{ name: "/", path: "/" }]);
  });

  it("tolerates a trailing slash", () => {
    expect(splitPathSegments("/Users/")).toEqual(splitPathSegments("/Users"));
  });

  it("returns an empty array for an empty path", () => {
    expect(splitPathSegments("")).toEqual([]);
  });

  it("splits a single-level path into two segments", () => {
    expect(splitPathSegments("/Users")).toEqual([
      { name: "/", path: "/" },
      { name: "Users", path: "/Users" },
    ]);
  });

  it("splits a Windows drive path into drive root + each component", () => {
    expect(splitPathSegments("C:\\Users\\foo")).toEqual([
      { name: "C:\\", path: "C:\\" },
      { name: "Users", path: "C:\\Users" },
      { name: "foo", path: "C:\\Users\\foo" },
    ]);
  });

  it("returns a single segment for a drive root", () => {
    expect(splitPathSegments("C:\\")).toEqual([{ name: "C:\\", path: "C:\\" }]);
    expect(splitPathSegments("C:")).toEqual([{ name: "C:\\", path: "C:\\" }]);
  });

  it("tolerates a trailing backslash", () => {
    expect(splitPathSegments("C:\\Users\\")).toEqual(
      splitPathSegments("C:\\Users"),
    );
  });

  it("normalizes forward and mixed separators to backslashes", () => {
    expect(splitPathSegments("C:/Users/foo")).toEqual(
      splitPathSegments("C:\\Users\\foo"),
    );
    expect(splitPathSegments("C:/Users\\foo")).toEqual(
      splitPathSegments("C:\\Users\\foo"),
    );
  });

  it("accepts a lower-case drive letter", () => {
    expect(splitPathSegments("c:\\data")).toEqual([
      { name: "c:\\", path: "c:\\" },
      { name: "data", path: "c:\\data" },
    ]);
  });

  it("keeps POSIX splitting for paths with a colon later on", () => {
    expect(splitPathSegments("/a/b:c")).toEqual([
      { name: "/", path: "/" },
      { name: "a", path: "/a" },
      { name: "b:c", path: "/a/b:c" },
    ]);
  });
});

describe("isWindowsDrivePath", () => {
  it("accepts drive roots and drive paths", () => {
    expect(isWindowsDrivePath("C:\\")).toBe(true);
    expect(isWindowsDrivePath("c:/x")).toBe(true);
    expect(isWindowsDrivePath("C:")).toBe(true);
  });

  it("rejects POSIX paths, empty, multi-letter drives, and UNC", () => {
    expect(isWindowsDrivePath("/")).toBe(false);
    expect(isWindowsDrivePath("")).toBe(false);
    expect(isWindowsDrivePath("CD:\\")).toBe(false);
    expect(isWindowsDrivePath("\\\\server\\share")).toBe(false);
  });
});

describe("parentPath", () => {
  it("returns the parent of a multi-level path", () => {
    expect(parentPath("/a/b/c")).toBe("/a/b");
  });

  it("returns root for a single-level path", () => {
    expect(parentPath("/a")).toBe("/");
  });

  it("returns null for the root", () => {
    expect(parentPath("/")).toBeNull();
  });

  it("tolerates a trailing slash", () => {
    expect(parentPath("/a/b/")).toBe(parentPath("/a/b"));
  });

  it("walks a Windows drive path down to null at the drive root", () => {
    expect(parentPath("C:\\Users\\foo")).toBe("C:\\Users");
    expect(parentPath("C:\\Users")).toBe("C:\\");
    expect(parentPath("C:\\")).toBeNull();
    expect(parentPath("C:")).toBeNull();
  });
});
