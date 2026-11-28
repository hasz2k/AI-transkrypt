type Props = {
  disabled: boolean;
  onExportTxt: () => void;
  onExportSrt: () => void;
  onExportVtt: () => void;
  onExportPdf: () => void;
  exportTxtLabel: string;
  exportSrtLabel: string;
  exportVttLabel: string;
  exportPdfLabel: string;
};

export function ExportButtons({
  disabled,
  onExportTxt,
  onExportSrt,
  onExportVtt,
  onExportPdf,
  exportTxtLabel,
  exportSrtLabel,
  exportVttLabel,
  exportPdfLabel,
}: Props) {
  return (
    <div className="actions">
    <button className="btn" disabled={disabled} onClick={onExportTxt}>
    {exportTxtLabel}
    </button>
    <button className="btn" disabled={disabled} onClick={onExportSrt}>
    {exportSrtLabel}
    </button>
    <button className="btn" disabled={disabled} onClick={onExportVtt}>
    {exportVttLabel}
    </button>
    <button className="btn btn--primary" disabled={disabled} onClick={onExportPdf}>
    {exportPdfLabel}
    </button>
    </div>
  );
}
