import { z } from "zod";

export const Metadata = z.object({
  author: z.string(),
  timestamp: z.number(),
});

export type Metadata = z.infer<typeof Metadata>;

export const Event = z.discriminatedUnion("type", [
  z.object({ type: z.literal("Created"), id: z.string(), meta: Metadata }),
  z.object({ type: z.literal("Deleted"), id: z.string() }),
]);

export type Event = z.infer<typeof Event>;
