import { z } from "zod";

export const User = z.object({
  name: z.string(),
  age: z.number(),
  active: z.boolean(),
});

export type User = z.infer<typeof User>;
