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
pub struct PetSheet {
    sheet: Sheet,
}
impl PetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 20usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Pet")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Pet", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PetSheet {
    type Row = PetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Abilities: [
                row.columns[1].into_u16().copied()?,
                row.columns[2].into_u16().copied()?,
                row.columns[3].into_u16().copied()?,
                row.columns[4].into_u16().copied()?,
            ],
            AutoAction: row.columns[5].into_u16().copied()?,
            SmallScalePercentage: row.columns[9].into_u8().copied()?,
            MediumScalePercentage: row.columns[10].into_u8().copied()?,
            LargeScalePercentage: row.columns[11].into_u8().copied()?,
            AllowedPetMirage: [
                row.columns[13].into_u8().copied()?,
                row.columns[14].into_u8().copied()?,
                row.columns[15].into_u8().copied()?,
                row.columns[16].into_u8().copied()?,
                row.columns[17].into_u8().copied()?,
                row.columns[18].into_u8().copied()?,
            ],
            Unknown18: row.columns[19].into_u8().copied()?,
            Unknown14: row.columns[12].into_i8().copied()?,
            AutoDespawn: row.columns[6].into_bool().copied()?,
            NonCombatSummon: row.columns[7].into_bool().copied()?,
            ShowPetActionBar: row.columns[8].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PetSheet {
    type Item = (u32, Vec<(u16, PetRow)>);
    type IntoIter = StructuredSheetIterator<'a, PetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for PetSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PetRow {
    pub Name: SeString,
    pub Abilities: [u16; 4],
    pub AutoAction: u16,
    pub SmallScalePercentage: u8,
    pub MediumScalePercentage: u8,
    pub LargeScalePercentage: u8,
    pub AllowedPetMirage: [u8; 6],
    pub Unknown18: u8,
    pub Unknown14: i8,
    pub AutoDespawn: bool,
    pub NonCombatSummon: bool,
    pub ShowPetActionBar: bool,
}
