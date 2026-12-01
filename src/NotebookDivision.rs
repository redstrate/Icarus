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
pub struct NotebookDivisionSheet {
    sheet: Sheet,
}
impl NotebookDivisionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 18usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
        let exh = resolver.read_excel_sheet_header("NotebookDivision")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "NotebookDivision", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<NotebookDivisionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<NotebookDivisionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for NotebookDivisionSheet {
    type Row = NotebookDivisionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            QuestUnlock: row.columns[4].into_u32().copied()?,
            NotebookDivisionCategory: row.columns[1].into_u8().copied()?,
            CraftOpeningLevel: row.columns[2].into_u8().copied()?,
            GatheringOpeningLevel: row.columns[3].into_u8().copied()?,
            MinimumQuestSequence: row.columns[5].into_u8().copied()?,
            Unknown0: row.columns[6].into_u8().copied()?,
            SecretRecipeBookGroups: [
                row.columns[8].into_u8().copied()?,
                row.columns[9].into_u8().copied()?,
            ],
            AllowedCraftTypes: [
                row.columns[10].into_bool().copied()?,
                row.columns[11].into_bool().copied()?,
                row.columns[12].into_bool().copied()?,
                row.columns[13].into_bool().copied()?,
                row.columns[14].into_bool().copied()?,
                row.columns[15].into_bool().copied()?,
                row.columns[16].into_bool().copied()?,
                row.columns[17].into_bool().copied()?,
            ],
            RequiresSecretRecipeBookGroupUnlock: row.columns[7].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a NotebookDivisionSheet {
    type Item = (u32, Vec<(u16, NotebookDivisionRow)>);
    type IntoIter = StructuredSheetIterator<'a, NotebookDivisionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, NotebookDivisionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for NotebookDivisionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct NotebookDivisionRow {
    pub Name: SeString,
    pub QuestUnlock: u32,
    pub NotebookDivisionCategory: u8,
    pub CraftOpeningLevel: u8,
    pub GatheringOpeningLevel: u8,
    pub MinimumQuestSequence: u8,
    pub Unknown0: u8,
    pub SecretRecipeBookGroups: [u8; 2],
    ///"Index is CraftType"
    pub AllowedCraftTypes: [bool; 8],
    pub RequiresSecretRecipeBookGroupUnlock: bool,
}
