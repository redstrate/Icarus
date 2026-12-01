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
pub struct GeneralActionSheet {
    sheet: Sheet,
}
impl GeneralActionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GeneralAction")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GeneralAction", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GeneralActionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GeneralActionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GeneralActionSheet {
    type Row = GeneralActionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Description: row.columns[1].into_string().cloned()?,
            Icon: row.columns[7].into_i32().copied()?,
            Action: row.columns[3].into_u16().copied()?,
            UnlockLink: row.columns[4].into_u16().copied()?,
            Unknown0: row.columns[2].into_u8().copied()?,
            Recast: row.columns[5].into_u8().copied()?,
            UIPriority: row.columns[6].into_u8().copied()?,
            Unknown2: row.columns[8].into_bool().copied()?,
            Unknown1: row.columns[9].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GeneralActionSheet {
    type Item = (u32, Vec<(u16, GeneralActionRow)>);
    type IntoIter = StructuredSheetIterator<'a, GeneralActionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GeneralActionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GeneralActionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GeneralActionRow {
    pub Name: SeString,
    pub Description: SeString,
    pub Icon: i32,
    pub Action: u16,
    pub UnlockLink: u16,
    pub Unknown0: u8,
    pub Recast: u8,
    pub UIPriority: u8,
    pub Unknown2: bool,
    pub Unknown1: bool,
}
