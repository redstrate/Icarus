//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone)]
pub struct EmjVoiceNpcSheet {
    sheet: Sheet,
}
impl EmjVoiceNpcSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("EmjVoiceNpc")?;
        let sheet = resolver.read_excel_sheet(&exh, "EmjVoiceNpc", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EmjVoiceNpcRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EmjVoiceNpcRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EmjVoiceNpcSheet {
    type Row = EmjVoiceNpcRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            VoLines: [
                row
                    .columns[2]
                    .into_u32()
                    .copied()
                    .expect("Expected column 2 to be a uint32!"),
                row
                    .columns[3]
                    .into_u32()
                    .copied()
                    .expect("Expected column 3 to be a uint32!"),
                row
                    .columns[4]
                    .into_u32()
                    .copied()
                    .expect("Expected column 4 to be a uint32!"),
                row
                    .columns[5]
                    .into_u32()
                    .copied()
                    .expect("Expected column 5 to be a uint32!"),
                row
                    .columns[6]
                    .into_u32()
                    .copied()
                    .expect("Expected column 6 to be a uint32!"),
                row
                    .columns[7]
                    .into_u32()
                    .copied()
                    .expect("Expected column 7 to be a uint32!"),
                row
                    .columns[8]
                    .into_u32()
                    .copied()
                    .expect("Expected column 8 to be a uint32!"),
                row
                    .columns[9]
                    .into_u32()
                    .copied()
                    .expect("Expected column 9 to be a uint32!"),
                row
                    .columns[10]
                    .into_u32()
                    .copied()
                    .expect("Expected column 10 to be a uint32!"),
                row
                    .columns[11]
                    .into_u32()
                    .copied()
                    .expect("Expected column 11 to be a uint32!"),
                row
                    .columns[12]
                    .into_u32()
                    .copied()
                    .expect("Expected column 12 to be a uint32!"),
                row
                    .columns[13]
                    .into_u32()
                    .copied()
                    .expect("Expected column 13 to be a uint32!"),
                row
                    .columns[14]
                    .into_u32()
                    .copied()
                    .expect("Expected column 14 to be a uint32!"),
                row
                    .columns[15]
                    .into_u32()
                    .copied()
                    .expect("Expected column 15 to be a uint32!"),
                row
                    .columns[16]
                    .into_u32()
                    .copied()
                    .expect("Expected column 16 to be a uint32!"),
                row
                    .columns[17]
                    .into_u32()
                    .copied()
                    .expect("Expected column 17 to be a uint32!"),
                row
                    .columns[18]
                    .into_u32()
                    .copied()
                    .expect("Expected column 18 to be a uint32!"),
                row
                    .columns[19]
                    .into_u32()
                    .copied()
                    .expect("Expected column 19 to be a uint32!"),
                row
                    .columns[20]
                    .into_u32()
                    .copied()
                    .expect("Expected column 20 to be a uint32!"),
                row
                    .columns[21]
                    .into_u32()
                    .copied()
                    .expect("Expected column 21 to be a uint32!"),
                row
                    .columns[22]
                    .into_u32()
                    .copied()
                    .expect("Expected column 22 to be a uint32!"),
                row
                    .columns[23]
                    .into_u32()
                    .copied()
                    .expect("Expected column 23 to be a uint32!"),
                row
                    .columns[24]
                    .into_u32()
                    .copied()
                    .expect("Expected column 24 to be a uint32!"),
                row
                    .columns[25]
                    .into_u32()
                    .copied()
                    .expect("Expected column 25 to be a uint32!"),
                row
                    .columns[26]
                    .into_u32()
                    .copied()
                    .expect("Expected column 26 to be a uint32!"),
            ],
            Name: row
                .columns[27]
                .into_string()
                .cloned()
                .expect("Expected column 27 to be a string!"),
            NameJapanese: row
                .columns[28]
                .into_string()
                .cloned()
                .expect("Expected column 28 to be a string!"),
            UnlockLink: row
                .columns[0]
                .into_u16()
                .copied()
                .expect("Expected column 0 to be a uint16!"),
            EmjCostume: row
                .columns[1]
                .into_u16()
                .copied()
                .expect("Expected column 1 to be a uint16!"),
            Unknown0: row
                .columns[29]
                .into_u16()
                .copied()
                .expect("Expected column 29 to be a uint16!"),
        })
    }
}
impl<'a> IntoIterator for &'a EmjVoiceNpcSheet {
    type Item = (u32, Vec<(u16, EmjVoiceNpcRow)>);
    type IntoIter = StructuredSheetIterator<'a, EmjVoiceNpcSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EmjVoiceNpcSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EmjVoiceNpcRow {
    ///""
    pub VoLines: [u32; 25],
    ///""
    pub Name: SeString,
    ///""
    pub NameJapanese: SeString,
    ///""
    pub UnlockLink: u16,
    ///""
    pub EmjCostume: u16,
    ///""
    pub Unknown0: u16,
}
