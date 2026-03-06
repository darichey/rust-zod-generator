import { z } from "zod";

export const User = z.object({
  name: z.string(),
  email: z.string().optional(),
  age: z.number().optional(),
});

export type User = z.infer<typeof User>;
