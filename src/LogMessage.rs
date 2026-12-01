//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone, Default)]
pub struct LogMessageSheet {
    sheet: Sheet,
}
impl LogMessageSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 6usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("LogMessage")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "LogMessage", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<LogMessageRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<LogMessageRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for LogMessageSheet {
    type Row = LogMessageRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Text: row.columns[5].into_string().cloned()?,
            LogKind: row.columns[0].into_u16().copied()?,
            DisplayFlags: row.columns[1].into_u16().copied()?,
            Unknown1: row.columns[2].into_u8().copied()?,
            Duration: row.columns[3].into_u8().copied()?,
            Unknown2: row.columns[4].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a LogMessageSheet {
    type Item = (u32, Vec<(u16, LogMessageRow)>);
    type IntoIter = StructuredSheetIterator<'a, LogMessageSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, LogMessageSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for LogMessageSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Text.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LogMessageRow {
    pub Text: SeString,
    pub LogKind: u16,
    ///"1 << 0 (0x1) = Print in Chat\n /// 1 << 2 (0x4) = WideText (layer 5, top)\n /// 1 << 3 (0x8) = ErrorText (not forced)\n /// 1 << 4 (0x10) = Text (no icons, no sounds)\n /// 1 << 5 (0x20) = WideText (layer 5, bottom, short)\n /// 1 << 6 (0x40) = WideText (layer 5, bottom, long)\n /// 1 << 7 (0x80) = PoisonText (layer 10)\n /// 1 << 8 (0x100) = ErrorText (forced)\n /// 1 << 9 (0x200) = WideText (layer 10, bottom, short)\n /// 1 << 10 (0x0400) = WideText (layer 10, bottom, long)\n /// 1 << 11 (0x0800) = GimmickHint (Info)\n /// 1 << 12 (0x1000) = GimmickHint (Warning)\n /// "
    pub DisplayFlags: u16,
    ///"Enables a SceneFlags check to remove certain DisplayFlags (0xF883)."
    pub Unknown1: u8,
    ///"Used for GimmickHint messages."
    pub Duration: u8,
    ///"Uses the local players ScreenLogManager to print the message in chat, but only if the local player is the source. Unsure why."
    pub Unknown2: bool,
}
