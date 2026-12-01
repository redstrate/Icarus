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
pub struct CompanionTransientSheet {
    sheet: Sheet,
}
impl CompanionTransientSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CompanionTransient")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CompanionTransient", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CompanionTransientRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CompanionTransientRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CompanionTransientSheet {
    type Row = CompanionTransientRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Description: row.columns[0].into_string().cloned()?,
            DescriptionEnhanced: row.columns[1].into_string().cloned()?,
            Tooltip: row.columns[2].into_string().cloned()?,
            SpecialActionName: row.columns[3].into_string().cloned()?,
            SpecialActionDescription: row.columns[4].into_string().cloned()?,
            Attack: row.columns[5].into_u8().copied()?,
            Defense: row.columns[6].into_u8().copied()?,
            Speed: row.columns[7].into_u8().copied()?,
            MinionSkillType: row.columns[13].into_u8().copied()?,
            HasAreaAttack: row.columns[8].into_bool().copied()?,
            StrengthGate: row.columns[9].into_bool().copied()?,
            StrengthEye: row.columns[10].into_bool().copied()?,
            StrengthShield: row.columns[11].into_bool().copied()?,
            StrengthArcana: row.columns[12].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CompanionTransientSheet {
    type Item = (u32, Vec<(u16, CompanionTransientRow)>);
    type IntoIter = StructuredSheetIterator<'a, CompanionTransientSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CompanionTransientSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CompanionTransientSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Description.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CompanionTransientRow {
    pub Description: SeString,
    pub DescriptionEnhanced: SeString,
    pub Tooltip: SeString,
    pub SpecialActionName: SeString,
    pub SpecialActionDescription: SeString,
    pub Attack: u8,
    pub Defense: u8,
    pub Speed: u8,
    pub MinionSkillType: u8,
    pub HasAreaAttack: bool,
    pub StrengthGate: bool,
    pub StrengthEye: bool,
    pub StrengthShield: bool,
    pub StrengthArcana: bool,
}
