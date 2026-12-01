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
pub struct TofuPresetSheet {
    sheet: Sheet,
}
impl TofuPresetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::String,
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
        let exh = resolver.read_excel_sheet_header("TofuPreset")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "TofuPreset", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TofuPresetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<TofuPresetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TofuPresetSheet {
    type Row = TofuPresetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[3].into_string().cloned()?,
            Category: row.columns[1].into_i32().copied()?,
            Objects: [
                row.columns[4].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
                row.columns[6].into_i32().copied()?,
                row.columns[7].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
                row.columns[11].into_i32().copied()?,
            ],
            Unknown10: row.columns[12].into_i32().copied()?,
            Unknown11: row.columns[13].into_i32().copied()?,
            Unknown12: row.columns[2].into_u16().copied()?,
            Unknown13: row.columns[0].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TofuPresetSheet {
    type Item = (u32, Vec<(u16, TofuPresetRow)>);
    type IntoIter = StructuredSheetIterator<'a, TofuPresetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TofuPresetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for TofuPresetSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TofuPresetRow {
    pub Name: SeString,
    pub Category: i32,
    pub Objects: [i32; 8],
    pub Unknown10: i32,
    pub Unknown11: i32,
    pub Unknown12: u16,
    pub Unknown13: bool,
}
