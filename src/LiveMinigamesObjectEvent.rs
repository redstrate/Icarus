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
pub struct LiveMinigamesObjectEventSheet {
    sheet: Sheet,
}
impl LiveMinigamesObjectEventSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 53usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("LiveMinigamesObjectEvent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "LiveMinigamesObjectEvent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<LiveMinigamesObjectEventRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<LiveMinigamesObjectEventRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for LiveMinigamesObjectEventSheet {
    type Row = LiveMinigamesObjectEventRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: [
                row.columns[19].into_f32().copied()?,
                row.columns[24].into_f32().copied()?,
                row.columns[29].into_f32().copied()?,
                row.columns[34].into_f32().copied()?,
                row.columns[39].into_f32().copied()?,
                row.columns[44].into_f32().copied()?,
                row.columns[49].into_f32().copied()?,
            ],
            Unknown7: row.columns[0].into_u32().copied()?,
            Unknown8: row.columns[2].into_u32().copied()?,
            Unknown9: row.columns[3].into_u32().copied()?,
            Unknown10: row.columns[8].into_u32().copied()?,
            Unknown11: row.columns[13].into_u32().copied()?,
            Unknown12: row.columns[5].into_u32().copied()?,
            Unknown13: row.columns[10].into_u32().copied()?,
            Unknown14: row.columns[15].into_u32().copied()?,
            Unknown15: row.columns[7].into_u32().copied()?,
            Unknown16: row.columns[12].into_u32().copied()?,
            Unknown17: row.columns[17].into_u32().copied()?,
            Unknown18: [
                row.columns[18].into_u32().copied()?,
                row.columns[23].into_u32().copied()?,
                row.columns[28].into_u32().copied()?,
                row.columns[33].into_u32().copied()?,
                row.columns[38].into_u32().copied()?,
                row.columns[43].into_u32().copied()?,
                row.columns[48].into_u32().copied()?,
            ],
            Unknown25: [
                row.columns[20].into_u32().copied()?,
                row.columns[25].into_u32().copied()?,
                row.columns[30].into_u32().copied()?,
                row.columns[35].into_u32().copied()?,
                row.columns[40].into_u32().copied()?,
                row.columns[45].into_u32().copied()?,
                row.columns[50].into_u32().copied()?,
            ],
            Unknown32: [
                row.columns[21].into_u32().copied()?,
                row.columns[26].into_u32().copied()?,
                row.columns[31].into_u32().copied()?,
                row.columns[36].into_u32().copied()?,
                row.columns[41].into_u32().copied()?,
                row.columns[46].into_u32().copied()?,
                row.columns[51].into_u32().copied()?,
            ],
            Unknown39: row.columns[1].into_i32().copied()?,
            Unknown40: row.columns[4].into_i32().copied()?,
            Unknown41: row.columns[9].into_i32().copied()?,
            Unknown42: row.columns[14].into_i32().copied()?,
            Unknown43: row.columns[6].into_i32().copied()?,
            Unknown44: row.columns[11].into_i32().copied()?,
            Unknown45: [
                row.columns[16].into_i32().copied()?,
                row.columns[22].into_i32().copied()?,
                row.columns[27].into_i32().copied()?,
                row.columns[32].into_i32().copied()?,
                row.columns[37].into_i32().copied()?,
                row.columns[42].into_i32().copied()?,
                row.columns[47].into_i32().copied()?,
            ],
            Unknown52: row.columns[52].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a LiveMinigamesObjectEventSheet {
    type Item = (u32, Vec<(u16, LiveMinigamesObjectEventRow)>);
    type IntoIter = StructuredSheetIterator<'a, LiveMinigamesObjectEventSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, LiveMinigamesObjectEventSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LiveMinigamesObjectEventRow {
    pub Unknown0: [f32; 7],
    pub Unknown7: u32,
    pub Unknown8: u32,
    pub Unknown9: u32,
    pub Unknown10: u32,
    pub Unknown11: u32,
    pub Unknown12: u32,
    pub Unknown13: u32,
    pub Unknown14: u32,
    pub Unknown15: u32,
    pub Unknown16: u32,
    pub Unknown17: u32,
    pub Unknown18: [u32; 7],
    ///"Meaning of the value depends on Unknown18"
    pub Unknown25: [u32; 7],
    pub Unknown32: [u32; 7],
    pub Unknown39: i32,
    pub Unknown40: i32,
    pub Unknown41: i32,
    pub Unknown42: i32,
    pub Unknown43: i32,
    pub Unknown44: i32,
    pub Unknown45: [i32; 7],
    pub Unknown52: i32,
}
