import './analyze.css'
import type { Summary, Level } from './types.ts'
import { useState } from 'react'

type LevelFilter = Level | 'All'

function Analyze() {
  const [loading, setLoading] = useState(false)
  const [data, setData] = useState<Summary>()
  const [error, setError] = useState<string | null>(null)
  const [top, setTop] = useState('3')
  const [file, setFile] = useState<File>()
  const [level, setLevel] = useState<LevelFilter>('All')
  const [search, setSearch] = useState('')

  const levels: LevelFilter[] = ['All', 'Info', 'Warn', 'Error', 'Debug']

  async function analyzeFile(file: File, top: string) {
    const text = await file.text()
    setLoading(true)
    setError(null)
    try {
      const response = await fetch(
        `${import.meta.env.VITE_API_URL}/api/analyze?top=${top}`,
        {
          method: 'POST',
          body: text,
        },
      )
      if (!response.ok) {
        if (response.status === 413) {
          setError('File is too large (max 10MB)')
          return
        }
        setError(`Server error (${response.status})`)
        return
      }
      setData(await response.json())
    } catch {
      setError('Could not reach the server')
    } finally {
      setLoading(false)
    }
  }

  const visibleEntries = (data?.entries ?? []).filter((entry) => {
    if (entry.level !== level && level !== 'All') return
    return (
      (entry.message.toLowerCase().includes(search.toLowerCase()) ||
        search === '') &&
      (entry.level === level || level === 'All')
    )
  })

  return (
    <main className="analyzer">
      <header className="analyzer-header">
        <h1>Log Analyzer</h1>
        <label className="upload">
          <input
            type="file"
            accept=".log,.txt"
            onChange={(e) => {
              const picked = e.target.files?.[0]
              if (!picked) return
              setFile(picked)
              analyzeFile(picked, top)
            }}
          />
          <span>Choose a log file</span>
        </label>
      </header>

      {loading ? <p className="status">Analyzing…</p> : null}
      {error && <p className="status status-error">{error}</p>}
      {data ? (
        <>
          <section className="stats">
            <Stat label="Lines" value={data.total} />
            <Stat label="Errors" value={data.errors} tone="error" />
            <Stat label="Warnings" value={data.warnings} tone="warn" />
            <Stat label="Info" value={data.info} tone="info" />
            <Stat label="debug" value={data.debug} tone="info" />
            <Stat label="Skipped" value={data.bad_lines.length} />
          </section>

          <div className="columns">
            <section className="card">
              <div className="card-header">
                <h2>Most common errors</h2>
                <label className="top-select">
                  Top
                  <select
                    defaultValue={top}
                    onChange={(e) => {
                      setTop(e.target.value)
                      if (file) analyzeFile(file, e.target.value)
                    }}
                  >
                    <option value={3}>3</option>
                    <option value={5}>5</option>
                    <option value={10}>10</option>
                  </select>
                </label>
              </div>
              <ul className="bars">
                {data.top_errors.map((error) => (
                  <li className="bar-row" key={error.message}>
                    <div className="bar-track">
                      <div
                        className="bar"
                        style={{
                          width: `${(error.count / data.top_errors[0].count) * 100}%`,
                        }}
                      />
                    </div>
                    <span className="bar-count">{error.count}</span>
                    <span className="bar-label">{error.message}</span>
                  </li>
                ))}
              </ul>
            </section>

            <section className="card">
              <div className="card-header">
                <h2>Skipped lines</h2>
              </div>

              <ul className="bad-lines">
                {data.bad_lines.map((bad_line) => (
                  <li key={bad_line.line_number}>
                    <span className="line-number">
                      Line {bad_line.line_number}
                    </span>
                    <span>{bad_line.reason}</span>
                  </li>
                ))}
              </ul>
            </section>
          </div>

          <section className="card">
            <div className="card-header">
              <h2>Entries</h2>
              <div className="filters">
                {levels.map((option) => (
                  <button
                    type="button"
                    key={option}
                    className={`filter ${level === option ? 'active' : ''}`}
                    onClick={() => setLevel(option)}
                  >
                    {option}
                  </button>
                ))}
                <input
                  className="search"
                  type="search"
                  value={search}
                  placeholder="Search messages"
                  onChange={(e) => setSearch(e.target.value)}
                />
              </div>
            </div>

            <div className="table-wrap">
              <table className="entries">
                <thead>
                  <tr>
                    <th>Line</th>
                    <th>Time</th>
                    <th>Level</th>
                    <th>Message</th>
                  </tr>
                </thead>
                <tbody>
                  {visibleEntries.map((entry) => (
                    <tr key={entry.line_number}>
                      <td className="time">{entry.line_number}</td>
                      <td className="time">{entry.timestamp}</td>
                      <td>
                        <LevelBadge level={entry.level} />
                      </td>
                      <td>{entry.message}</td>
                    </tr>
                  ))}
                  {visibleEntries.length === 0 && (
                    <tr>
                      <td colSpan={3}>No entries match</td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
          </section>
        </>
      ) : (
        <p>Upload file to start</p>
      )}
    </main>
  )
}

type Tone = 'error' | 'warn' | 'info'

function Stat({
  label,
  value,
  tone,
}: {
  label: string
  value: number
  tone?: Tone
}) {
  return (
    <div className={`stat ${tone ?? ''}`}>
      <span className="stat-value">{value}</span>
      <span className="stat-label">{label}</span>
    </div>
  )
}

// The Rust server sends levels as "Info" | "Warn" | "Error"
function LevelBadge({ level }: { level: string }) {
  return <span className={`badge ${level.toLowerCase()}`}>{level}</span>
}

export default Analyze
