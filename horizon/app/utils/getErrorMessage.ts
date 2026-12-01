export function getErrorMessage(error: unknown) {
  if (error instanceof Error && "data" in error && typeof error.data === "string") {
    return error.data;
  }

  return "Something went wrong. Please try again.";
}
