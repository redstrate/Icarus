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
pub struct GatheringNotebookListSheet {
    sheet: Sheet,
}
impl GatheringNotebookListSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 101usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GatheringNotebookList")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GatheringNotebookList", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GatheringNotebookListRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<GatheringNotebookListRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GatheringNotebookListSheet {
    type Row = GatheringNotebookListRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            GatheringItem: [
                row.columns[1].into_i32().copied()?,
                row.columns[2].into_i32().copied()?,
                row.columns[3].into_i32().copied()?,
                row.columns[4].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
                row.columns[6].into_i32().copied()?,
                row.columns[7].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
                row.columns[11].into_i32().copied()?,
                row.columns[12].into_i32().copied()?,
                row.columns[13].into_i32().copied()?,
                row.columns[14].into_i32().copied()?,
                row.columns[15].into_i32().copied()?,
                row.columns[16].into_i32().copied()?,
                row.columns[17].into_i32().copied()?,
                row.columns[18].into_i32().copied()?,
                row.columns[19].into_i32().copied()?,
                row.columns[20].into_i32().copied()?,
                row.columns[21].into_i32().copied()?,
                row.columns[22].into_i32().copied()?,
                row.columns[23].into_i32().copied()?,
                row.columns[24].into_i32().copied()?,
                row.columns[25].into_i32().copied()?,
                row.columns[26].into_i32().copied()?,
                row.columns[27].into_i32().copied()?,
                row.columns[28].into_i32().copied()?,
                row.columns[29].into_i32().copied()?,
                row.columns[30].into_i32().copied()?,
                row.columns[31].into_i32().copied()?,
                row.columns[32].into_i32().copied()?,
                row.columns[33].into_i32().copied()?,
                row.columns[34].into_i32().copied()?,
                row.columns[35].into_i32().copied()?,
                row.columns[36].into_i32().copied()?,
                row.columns[37].into_i32().copied()?,
                row.columns[38].into_i32().copied()?,
                row.columns[39].into_i32().copied()?,
                row.columns[40].into_i32().copied()?,
                row.columns[41].into_i32().copied()?,
                row.columns[42].into_i32().copied()?,
                row.columns[43].into_i32().copied()?,
                row.columns[44].into_i32().copied()?,
                row.columns[45].into_i32().copied()?,
                row.columns[46].into_i32().copied()?,
                row.columns[47].into_i32().copied()?,
                row.columns[48].into_i32().copied()?,
                row.columns[49].into_i32().copied()?,
                row.columns[50].into_i32().copied()?,
                row.columns[51].into_i32().copied()?,
                row.columns[52].into_i32().copied()?,
                row.columns[53].into_i32().copied()?,
                row.columns[54].into_i32().copied()?,
                row.columns[55].into_i32().copied()?,
                row.columns[56].into_i32().copied()?,
                row.columns[57].into_i32().copied()?,
                row.columns[58].into_i32().copied()?,
                row.columns[59].into_i32().copied()?,
                row.columns[60].into_i32().copied()?,
                row.columns[61].into_i32().copied()?,
                row.columns[62].into_i32().copied()?,
                row.columns[63].into_i32().copied()?,
                row.columns[64].into_i32().copied()?,
                row.columns[65].into_i32().copied()?,
                row.columns[66].into_i32().copied()?,
                row.columns[67].into_i32().copied()?,
                row.columns[68].into_i32().copied()?,
                row.columns[69].into_i32().copied()?,
                row.columns[70].into_i32().copied()?,
                row.columns[71].into_i32().copied()?,
                row.columns[72].into_i32().copied()?,
                row.columns[73].into_i32().copied()?,
                row.columns[74].into_i32().copied()?,
                row.columns[75].into_i32().copied()?,
                row.columns[76].into_i32().copied()?,
                row.columns[77].into_i32().copied()?,
                row.columns[78].into_i32().copied()?,
                row.columns[79].into_i32().copied()?,
                row.columns[80].into_i32().copied()?,
                row.columns[81].into_i32().copied()?,
                row.columns[82].into_i32().copied()?,
                row.columns[83].into_i32().copied()?,
                row.columns[84].into_i32().copied()?,
                row.columns[85].into_i32().copied()?,
                row.columns[86].into_i32().copied()?,
                row.columns[87].into_i32().copied()?,
                row.columns[88].into_i32().copied()?,
                row.columns[89].into_i32().copied()?,
                row.columns[90].into_i32().copied()?,
                row.columns[91].into_i32().copied()?,
                row.columns[92].into_i32().copied()?,
                row.columns[93].into_i32().copied()?,
                row.columns[94].into_i32().copied()?,
                row.columns[95].into_i32().copied()?,
                row.columns[96].into_i32().copied()?,
                row.columns[97].into_i32().copied()?,
                row.columns[98].into_i32().copied()?,
                row.columns[99].into_i32().copied()?,
                row.columns[100].into_i32().copied()?,
            ],
            Unknown0: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GatheringNotebookListSheet {
    type Item = (u32, Vec<(u16, GatheringNotebookListRow)>);
    type IntoIter = StructuredSheetIterator<'a, GatheringNotebookListSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GatheringNotebookListSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GatheringNotebookListRow {
    pub GatheringItem: [i32; 100],
    pub Unknown0: u8,
}
