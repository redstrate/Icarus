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
pub struct ReplaceActionSheet {
    sheet: Sheet,
}
impl ReplaceActionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int8,
        ColumnDataType::Int16,
        ColumnDataType::Int32,
        ColumnDataType::Int8,
        ColumnDataType::Int16,
        ColumnDataType::Int32,
        ColumnDataType::Int8,
        ColumnDataType::Int16,
        ColumnDataType::Int32,
        ColumnDataType::Int8,
        ColumnDataType::Int16,
        ColumnDataType::Int32,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ReplaceAction")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ReplaceAction", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ReplaceActionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ReplaceActionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ReplaceActionSheet {
    type Row = ReplaceActionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Action: row.columns[0].into_i32().copied()?,
            ReplaceActions: [
                row.columns[3].into_i32().copied()?,
                row.columns[6].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
                row.columns[12].into_i32().copied()?,
            ],
            Param1: row.columns[2].into_i16().copied()?,
            Param2: row.columns[5].into_i16().copied()?,
            Param3: row.columns[8].into_i16().copied()?,
            Param4: row.columns[11].into_i16().copied()?,
            Type1: row.columns[1].into_i8().copied()?,
            Type2: row.columns[4].into_i8().copied()?,
            Type3: row.columns[7].into_i8().copied()?,
            Type4: row.columns[10].into_i8().copied()?,
            ReplaceSettable: row.columns[13].into_i8().copied()?,
            Unknown_70: row.columns[14].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ReplaceActionSheet {
    type Item = (u32, Vec<(u16, ReplaceActionRow)>);
    type IntoIter = StructuredSheetIterator<'a, ReplaceActionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ReplaceActionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceActionRow {
    pub Action: i32,
    pub ReplaceActions: [i32; 4],
    pub Param1: i16,
    pub Param2: i16,
    pub Param3: i16,
    pub Param4: i16,
    pub Type1: i8,
    pub Type2: i8,
    pub Type3: i8,
    pub Type4: i8,
    pub ReplaceSettable: i8,
    pub Unknown_70: bool,
}
