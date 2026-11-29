export type Level = 'Info' | 'Warn' | 'Error'
export type LogEntry = { timestamp: string; level: Level; message: string }
export type BadLine = { line_number: number; reason: string }
export type ErrorCount = { message: string; count: number }

export type Summary = {
  total: number
  errors: number
  warnings: number
  info: number
  entries: LogEntry[]
  bad_lines: BadLine[]
  top_errors: ErrorCount[]
}
