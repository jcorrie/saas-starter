export type ValidationErrorCode = 'range' | 'unique' | string;

export interface ValidationErrorDetail {
  code: ValidationErrorCode;
  message: string | null; // Allow `null` for the message field
  params: Record<string, any>; // Parameters for additional context (e.g., min, max, value)
}

export type ValidationErrors = Record<string, ValidationErrorDetail[]>;

export interface ValidationResult<T extends Record<string, any>> {
  ok: boolean; // Indicates whether the validation passed
  errors?: ValidationErrors; // Optional errors field
}

export interface BasicValidationResult {
  ok: boolean;
  error: string;
}


export type ValidatorFn<T extends Record<string, any>> = () => Promise<ValidationResult<T>>;

export type SubmissionResult<T = unknown> =
  | { ok: true; data: T }
  | { ok: false; error: string };

export type SubmissionFunction<T> = (value: T) => Promise<SubmissionResult>;