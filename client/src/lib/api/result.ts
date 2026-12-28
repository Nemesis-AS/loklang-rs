export type LoadResult<T> = ({ success: true } & T) | { success: false; message: string };
