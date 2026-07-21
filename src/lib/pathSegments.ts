export interface PathSegment {
  name: string; // display label; "/" or "C:\" for the root segment
  path: string; // absolute path this segment navigates to
}

// Absolute Windows drive path: "C:\...", "C:/...", or bare "C:".
// UNC paths (\\server\share) are out of scope (spec Non-goal).
const WINDOWS_DRIVE_PATH = /^[A-Za-z]:([\\/]|$)/;

export function isWindowsDrivePath(path: string): boolean {
  return WINDOWS_DRIVE_PATH.test(path);
}

// POSIX: "/Users/foo/bar" → [{name:"/",path:"/"},{name:"Users",path:"/Users"},
//                            {name:"foo",path:"/Users/foo"},{name:"bar",path:"/Users/foo/bar"}]
//        "/"              → [{name:"/",path:"/"}]
// Windows drive paths: "C:\Users\foo" → [{name:"C:\",path:"C:\"},
//                       {name:"Users",path:"C:\Users"},{name:"foo",path:"C:\Users\foo"}]
//   forward/mixed separators tolerated, rebuilt with "\".
// trailing separator tolerated: "/Users/" === "/Users", "C:\Users\" === "C:\Users"
// "" (not yet loaded) → []
export function splitPathSegments(path: string): PathSegment[] {
  if (path === "") return [];

  if (isWindowsDrivePath(path)) {
    const root = `${path.slice(0, 2)}\\`;
    const segments: PathSegment[] = [{ name: root, path: root }];
    let acc = path.slice(0, 2);
    for (const name of path.slice(2).split(/[\\/]/).filter(Boolean)) {
      acc += `\\${name}`;
      segments.push({ name, path: acc });
    }
    return segments;
  }

  const segments: PathSegment[] = [{ name: "/", path: "/" }];
  let acc = "";
  for (const name of path.split("/").filter(Boolean)) {
    acc += `/${name}`;
    segments.push({ name, path: acc });
  }
  return segments;
}

// "/a/b/c" → "/a/b", "/a" → "/", "/" → null (already at root).
// "C:\Users\foo" → "C:\Users", "C:\Users" → "C:\", "C:\" → null.
// Trailing separator tolerated: "/a/b/" behaves like "/a/b".
export function parentPath(path: string): string | null {
  const segments = splitPathSegments(path);
  return segments.length <= 1 ? null : segments[segments.length - 2].path;
}
