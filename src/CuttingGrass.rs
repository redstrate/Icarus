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
pub struct CuttingGrassSheet {
    sheet: Sheet,
}
impl CuttingGrassSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CuttingGrass")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CuttingGrass", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CuttingGrassRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CuttingGrassRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CuttingGrassSheet {
    type Row = CuttingGrassRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_string().cloned()?,
            PopRange: row.columns[1].into_u32().copied()?,
            Duration: row.columns[3].into_u32().copied()?,
            Unknown3: row.columns[4].into_u32().copied()?,
            Unknown4: row.columns[5].into_u32().copied()?,
            ScreenImageStart: row.columns[6].into_u32().copied()?,
            ScreenImageEnd: row.columns[7].into_u32().copied()?,
            Action: [
                row.columns[8].into_u32().copied()?,
                row.columns[9].into_u32().copied()?,
                row.columns[10].into_u32().copied()?,
            ],
            Unknown10: row.columns[2].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CuttingGrassSheet {
    type Item = (u32, Vec<(u16, CuttingGrassRow)>);
    type IntoIter = StructuredSheetIterator<'a, CuttingGrassSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CuttingGrassSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CuttingGrassRow {
    pub Unknown0: SeString,
    ///"Center of the playing area."
    pub PopRange: u32,
    ///"How much time the player has at the start of the game, in seconds."
    pub Duration: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub ScreenImageStart: u32,
    pub ScreenImageEnd: u32,
    pub Action: [u32; 3],
    pub Unknown10: i32,
}
