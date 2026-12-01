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
pub struct StainSheet {
    sheet: Sheet,
}
impl StainSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Stain")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Stain", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<StainRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<StainRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for StainSheet {
    type Row = StainRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            InlineName: row.columns[5].into_string().cloned()?,
            Name: row.columns[6].into_string().cloned()?,
            Color: row.columns[0].into_u32().copied()?,
            Item: [
                row.columns[3].into_u32().copied()?,
                row.columns[4].into_u32().copied()?,
            ],
            Shade: row.columns[1].into_u8().copied()?,
            SubOrder: row.columns[2].into_u8().copied()?,
            IsMetallic: row.columns[7].into_bool().copied()?,
            IsHousingApplicable: row.columns[8].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a StainSheet {
    type Item = (u32, Vec<(u16, StainRow)>);
    type IntoIter = StructuredSheetIterator<'a, StainSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, StainSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for StainSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct StainRow {
    pub InlineName: SeString,
    pub Name: SeString,
    pub Color: u32,
    pub Item: [u32; 2],
    pub Shade: u8,
    pub SubOrder: u8,
    pub IsMetallic: bool,
    pub IsHousingApplicable: bool,
}
