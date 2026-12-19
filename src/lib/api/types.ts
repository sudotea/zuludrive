import type { components } from './generated/schema';

type Schemas = components['schemas'];

type Present<T> = T extends readonly (infer Item)[]
	? Present<Item>[]
	: T extends object
		? { [Key in keyof T]-?: Present<T[Key]> }
		: T;

export type SchemaName = keyof Schemas;

export type ApiResponse<Name extends SchemaName> = Present<Schemas[Name]>;

export type ApiRequest<Name extends SchemaName> = Schemas[Name];
