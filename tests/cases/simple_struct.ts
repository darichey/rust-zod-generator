import { z } from "zod";

export const User = z.object({
  name: z.string(),
  age: z.number(),
});

export type User = z.infer<typeof User>;
