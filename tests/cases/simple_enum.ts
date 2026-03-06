import { z } from "zod";

export const Foo = z.union([z.literal("A"), z.literal("B"), z.literal("C")]);

export type Foo = z.infer<typeof Foo>;
