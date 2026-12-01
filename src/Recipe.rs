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
pub struct RecipeSheet {
    sheet: Sheet,
}
impl RecipeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 47usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Recipe")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Recipe", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RecipeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RecipeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RecipeSheet {
    type Row = RecipeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            RequiredQuality: row.columns[29].into_u32().copied()?,
            Quest: row.columns[35].into_u32().copied()?,
            Number: row.columns[0].into_i32().copied()?,
            CraftType: row.columns[1].into_i32().copied()?,
            ItemResult: row.columns[4].into_i32().copied()?,
            Ingredient: [
                row.columns[6].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
                row.columns[12].into_i32().copied()?,
                row.columns[14].into_i32().copied()?,
                row.columns[16].into_i32().copied()?,
                row.columns[18].into_i32().copied()?,
                row.columns[20].into_i32().copied()?,
            ],
            StatusRequired: row.columns[40].into_i32().copied()?,
            ItemRequired: row.columns[41].into_i32().copied()?,
            RecipeLevelTable: row.columns[2].into_u16().copied()?,
            MaxAdjustableJobLevel: row.columns[3].into_u16().copied()?,
            RecipeNotebookList: row.columns[22].into_u16().copied()?,
            DisplayPriority: row.columns[23].into_u16().copied()?,
            DifficultyFactor: row.columns[26].into_u16().copied()?,
            QualityFactor: row.columns[27].into_u16().copied()?,
            DurabilityFactor: row.columns[28].into_u16().copied()?,
            RequiredCraftsmanship: row.columns[30].into_u16().copied()?,
            RequiredControl: row.columns[31].into_u16().copied()?,
            QuickSynthCraftsmanship: row.columns[32].into_u16().copied()?,
            QuickSynthControl: row.columns[33].into_u16().copied()?,
            SecretRecipeBook: row.columns[34].into_u16().copied()?,
            CollectableMetadata: row.columns[45].into_u16().copied()?,
            PatchNumber: row.columns[46].into_u16().copied()?,
            AmountResult: row.columns[5].into_u8().copied()?,
            AmountIngredient: [
                row.columns[7].into_u8().copied()?,
                row.columns[9].into_u8().copied()?,
                row.columns[11].into_u8().copied()?,
                row.columns[13].into_u8().copied()?,
                row.columns[15].into_u8().copied()?,
                row.columns[17].into_u8().copied()?,
                row.columns[19].into_u8().copied()?,
                row.columns[21].into_u8().copied()?,
            ],
            MaterialQualityFactor: row.columns[25].into_u8().copied()?,
            CollectableMetadataKey: row.columns[44].into_u8().copied()?,
            IsSecondary: row.columns[24].into_bool().copied()?,
            CanQuickSynth: row.columns[36].into_bool().copied()?,
            CanHq: row.columns[37].into_bool().copied()?,
            ExpRewarded: row.columns[38].into_bool().copied()?,
            Unknown1: row.columns[39].into_bool().copied()?,
            IsSpecializationRequired: row.columns[42].into_bool().copied()?,
            IsExpert: row.columns[43].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RecipeSheet {
    type Item = (u32, Vec<(u16, RecipeRow)>);
    type IntoIter = StructuredSheetIterator<'a, RecipeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RecipeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for RecipeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ItemResult.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeRow {
    pub RequiredQuality: u32,
    pub Quest: u32,
    pub Number: i32,
    pub CraftType: i32,
    pub ItemResult: i32,
    pub Ingredient: [i32; 8],
    pub StatusRequired: i32,
    pub ItemRequired: i32,
    pub RecipeLevelTable: u16,
    pub MaxAdjustableJobLevel: u16,
    pub RecipeNotebookList: u16,
    pub DisplayPriority: u16,
    pub DifficultyFactor: u16,
    pub QualityFactor: u16,
    pub DurabilityFactor: u16,
    pub RequiredCraftsmanship: u16,
    pub RequiredControl: u16,
    pub QuickSynthCraftsmanship: u16,
    pub QuickSynthControl: u16,
    pub SecretRecipeBook: u16,
    pub CollectableMetadata: u16,
    pub PatchNumber: u16,
    pub AmountResult: u8,
    pub AmountIngredient: [u8; 8],
    pub MaterialQualityFactor: u8,
    pub CollectableMetadataKey: u8,
    pub IsSecondary: bool,
    pub CanQuickSynth: bool,
    pub CanHq: bool,
    pub ExpRewarded: bool,
    pub Unknown1: bool,
    pub IsSpecializationRequired: bool,
    pub IsExpert: bool,
}
