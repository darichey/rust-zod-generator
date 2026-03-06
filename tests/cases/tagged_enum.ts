import { z } from "zod";

export const Message = z.discriminatedUnion("type", [
  z.object({ type: z.literal("Text"), content: z.string() }),
  z.object({ type: z.literal("Image"), url: z.string(), width: z.number() }),
]);

export type Message = z.infer<typeof Message>;
