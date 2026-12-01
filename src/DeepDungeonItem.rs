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
pub struct DeepDungeonItemSheet {
    sheet: Sheet,
}
impl DeepDungeonItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DeepDungeonItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DeepDungeonItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DeepDungeonItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DeepDungeonItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DeepDungeonItemSheet {
    type Row = DeepDungeonItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[1].into_string().cloned()?,
            Plural: row.columns[3].into_string().cloned()?,
            Name: row.columns[9].into_string().cloned()?,
            Tooltip: row.columns[10].into_string().cloned()?,
            Adjective: row.columns[2].into_i8().copied()?,
            PossessivePronoun: row.columns[4].into_i8().copied()?,
            StartsWithVowel: row.columns[5].into_i8().copied()?,
            Countability: row.columns[6].into_i8().copied()?,
            Pronoun: row.columns[7].into_i8().copied()?,
            Article: row.columns[8].into_i8().copied()?,
            Icon: row.columns[0].into_u32().copied()?,
            Action: row.columns[11].into_u32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DeepDungeonItemSheet {
    type Item = (u32, Vec<(u16, DeepDungeonItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, DeepDungeonItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DeepDungeonItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DeepDungeonItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DeepDungeonItemRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Name: SeString,
    pub Tooltip: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub Icon: u32,
    pub Action: u32,
}
