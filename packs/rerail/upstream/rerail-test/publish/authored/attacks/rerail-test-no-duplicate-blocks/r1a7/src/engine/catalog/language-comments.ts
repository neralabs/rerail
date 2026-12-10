export type LanguageId =
  | "typescript" | "tsx" | "javascript" | "jsx" | "java" | "kotlin" | "go" | "rust" | "c" | "cpp" | "csharp" | "swift"
  | "python" | "ruby" | "shell" | "yaml" | "sql";

/** The marker a line comment starts with in `language`, for suppression comments Rerail writes. */
export function lineCommentMarker(language: LanguageId): string {
  switch (language) {
    case "typescript":
    case "tsx":
    case "javascript":
    case "jsx":
    case "java":
    case "kotlin":
    case "go":
    case "rust":
    case "c":
    case "cpp":
    case "csharp":
    case "swift":
      return "//";
    case "python":
    case "ruby":
    case "shell":
    case "yaml":
      return "#";
    case "sql":
      return "--";
  }
}

/** Whether `language` has block comments, so a multi-line note can be written as one comment. */
export function hasBlockComments(language: LanguageId): boolean {
  switch (language) {
    case "typescript":
    case "tsx":
    case "javascript":
    case "jsx":
    case "java":
    case "kotlin":
    case "go":
    case "rust":
    case "c":
    case "cpp":
    case "csharp":
    case "swift":
    case "sql":
      return true;
    case "python":
    case "ruby":
    case "shell":
    case "yaml":
      return false;
  }
}
