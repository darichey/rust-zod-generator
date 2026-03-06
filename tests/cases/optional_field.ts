import { z } from "zod";

export const Config = z.object({
  host: z.string(),
  port: z.number().optional(),
});

export type Config = z.infer<typeof Config>;
