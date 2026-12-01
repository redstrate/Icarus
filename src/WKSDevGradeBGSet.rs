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
pub struct WKSDevGradeBGSetSheet {
    sheet: Sheet,
}
impl WKSDevGradeBGSetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 41usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WKSDevGradeBGSet")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WKSDevGradeBGSet", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSDevGradeBGSetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WKSDevGradeBGSetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSDevGradeBGSetSheet {
    type Row = WKSDevGradeBGSetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_u16().copied()?,
            Unknown1: row.columns[1].into_bool().copied()?,
            Unknown2: row.columns[2].into_bool().copied()?,
            Unknown3: row.columns[3].into_bool().copied()?,
            Unknown4: row.columns[4].into_bool().copied()?,
            Unknown5: row.columns[5].into_bool().copied()?,
            Unknown6: row.columns[6].into_bool().copied()?,
            Unknown7: row.columns[7].into_bool().copied()?,
            Unknown8: row.columns[8].into_bool().copied()?,
            Unknown9: row.columns[9].into_bool().copied()?,
            Unknown10: row.columns[10].into_bool().copied()?,
            Unknown11: row.columns[11].into_bool().copied()?,
            Unknown12: row.columns[12].into_bool().copied()?,
            Unknown13: row.columns[13].into_bool().copied()?,
            Unknown14: row.columns[14].into_bool().copied()?,
            Unknown15: row.columns[15].into_bool().copied()?,
            Unknown16: row.columns[16].into_bool().copied()?,
            Unknown17: row.columns[17].into_bool().copied()?,
            Unknown18: row.columns[18].into_bool().copied()?,
            Unknown19: row.columns[19].into_bool().copied()?,
            Unknown20: row.columns[20].into_bool().copied()?,
            Unknown21: row.columns[21].into_bool().copied()?,
            Unknown22: row.columns[22].into_bool().copied()?,
            Unknown23: row.columns[23].into_bool().copied()?,
            Unknown24: row.columns[24].into_bool().copied()?,
            Unknown25: row.columns[25].into_bool().copied()?,
            Unknown26: row.columns[26].into_bool().copied()?,
            Unknown27: row.columns[27].into_bool().copied()?,
            Unknown28: row.columns[28].into_bool().copied()?,
            Unknown29: row.columns[29].into_bool().copied()?,
            Unknown30: row.columns[30].into_bool().copied()?,
            Unknown31: row.columns[31].into_bool().copied()?,
            Unknown32: row.columns[32].into_bool().copied()?,
            Unknown33: row.columns[33].into_bool().copied()?,
            Unknown34: row.columns[34].into_bool().copied()?,
            Unknown35: row.columns[35].into_bool().copied()?,
            Unknown36: row.columns[36].into_bool().copied()?,
            Unknown37: row.columns[37].into_bool().copied()?,
            Unknown38: row.columns[38].into_bool().copied()?,
            Unknown39: row.columns[39].into_bool().copied()?,
            Unknown40: row.columns[40].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSDevGradeBGSetSheet {
    type Item = (u32, Vec<(u16, WKSDevGradeBGSetRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSDevGradeBGSetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSDevGradeBGSetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSDevGradeBGSetRow {
    pub Unknown0: u16,
    pub Unknown1: bool,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub Unknown6: bool,
    pub Unknown7: bool,
    pub Unknown8: bool,
    pub Unknown9: bool,
    pub Unknown10: bool,
    pub Unknown11: bool,
    pub Unknown12: bool,
    pub Unknown13: bool,
    pub Unknown14: bool,
    pub Unknown15: bool,
    pub Unknown16: bool,
    pub Unknown17: bool,
    pub Unknown18: bool,
    pub Unknown19: bool,
    pub Unknown20: bool,
    pub Unknown21: bool,
    pub Unknown22: bool,
    pub Unknown23: bool,
    pub Unknown24: bool,
    pub Unknown25: bool,
    pub Unknown26: bool,
    pub Unknown27: bool,
    pub Unknown28: bool,
    pub Unknown29: bool,
    pub Unknown30: bool,
    pub Unknown31: bool,
    pub Unknown32: bool,
    pub Unknown33: bool,
    pub Unknown34: bool,
    pub Unknown35: bool,
    pub Unknown36: bool,
    pub Unknown37: bool,
    pub Unknown38: bool,
    pub Unknown39: bool,
    pub Unknown40: bool,
}
