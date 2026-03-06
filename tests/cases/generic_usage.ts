import { z } from "zod";

export const Wrapper = <T extends z.ZodTypeAny>(t: T) =>
  z.object({
    inner: t,
  });

export const User = z.object({
  name: z.string(),
  data: Wrapper(z.string()),
});

export type User = z.infer<typeof User>;
