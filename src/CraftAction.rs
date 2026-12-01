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
pub struct CraftActionSheet {
    sheet: Sheet,
}
impl CraftActionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 100000u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 20usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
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
        let exh = resolver.read_excel_sheet_header("CraftAction")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CraftAction", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CraftActionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CraftActionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CraftActionSheet {
    type Row = CraftActionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Description: row.columns[1].into_string().cloned()?,
            QuestRequirement: row.columns[8].into_u32().copied()?,
            CRP: row.columns[12].into_i32().copied()?,
            BSM: row.columns[13].into_i32().copied()?,
            ARM: row.columns[14].into_i32().copied()?,
            GSM: row.columns[15].into_i32().copied()?,
            LTW: row.columns[16].into_i32().copied()?,
            WVR: row.columns[17].into_i32().copied()?,
            ALC: row.columns[18].into_i32().copied()?,
            CUL: row.columns[19].into_i32().copied()?,
            AnimationStart: row.columns[2].into_u16().copied()?,
            AnimationEnd: row.columns[3].into_u16().copied()?,
            Icon: row.columns[4].into_u16().copied()?,
            RequiredStatus: row.columns[10].into_u16().copied()?,
            ClassJobCategory: row.columns[6].into_u8().copied()?,
            ClassJobLevel: row.columns[7].into_u8().copied()?,
            Cost: row.columns[11].into_u8().copied()?,
            ClassJob: row.columns[5].into_i8().copied()?,
            Specialist: row.columns[9].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CraftActionSheet {
    type Item = (u32, Vec<(u16, CraftActionRow)>);
    type IntoIter = StructuredSheetIterator<'a, CraftActionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CraftActionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CraftActionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CraftActionRow {
    pub Name: SeString,
    pub Description: SeString,
    pub QuestRequirement: u32,
    pub CRP: i32,
    pub BSM: i32,
    pub ARM: i32,
    pub GSM: i32,
    pub LTW: i32,
    pub WVR: i32,
    pub ALC: i32,
    pub CUL: i32,
    pub AnimationStart: u16,
    pub AnimationEnd: u16,
    pub Icon: u16,
    pub RequiredStatus: u16,
    pub ClassJobCategory: u8,
    pub ClassJobLevel: u8,
    pub Cost: u8,
    pub ClassJob: i8,
    pub Specialist: bool,
}
