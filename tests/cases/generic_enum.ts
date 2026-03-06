import { z } from "zod";

export const MyResult = <T extends z.ZodTypeAny, E extends z.ZodTypeAny>(t: T, e: E) =>
  z.discriminatedUnion("type", [
    z.object({ type: z.literal("Ok"), value: t }),
    z.object({ type: z.literal("Err"), error: e }),
  ]);
