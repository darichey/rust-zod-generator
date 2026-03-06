import { z } from "zod";

export const Post = z.object({
  title: z.string(),
  tags: z.array(z.string()),
  scores: z.array(z.number()),
});

export type Post = z.infer<typeof Post>;
