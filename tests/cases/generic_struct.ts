import { z } from "zod";

export const Container = <T extends z.ZodTypeAny>(t: T) =>
  z.object({
    value: t,
  });

export const Pair = <A extends z.ZodTypeAny, B extends z.ZodTypeAny>(a: A, b: B) =>
  z.object({
    first: a,
    second: b,
  });
