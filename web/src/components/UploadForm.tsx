import type { FormEvent } from 'react'

type UploadFormProps = {
  uploadText: string
  notice: string
  onUploadTextChange: (value: string) => void
  onSubmit: (e: FormEvent) => void
}

export function UploadForm({ uploadText, notice, onUploadTextChange, onSubmit }: UploadFormProps) {
  return (
    <form className="panel content-panel upload-panel" onSubmit={onSubmit}>
      <p className="lede">
        Paste a call object or an array of calls as JSON. Invalid records are held with a reason;
        the rest of the file is still processed.
      </p>
      {notice && <p className="lede">{notice}</p>}
      <textarea
        rows={16}
        value={uploadText}
        onChange={(e) => onUploadTextChange(e.target.value)}
        placeholder='{"call_id":"...", "turns":[...]}'
      />
      <button type="submit" className="btn btn-primary">
        Upload call
      </button>
    </form>
  )
}
