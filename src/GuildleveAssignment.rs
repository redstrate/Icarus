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
pub struct GuildleveAssignmentSheet {
    sheet: Sheet,
}
impl GuildleveAssignmentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 393216u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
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
        let exh = resolver.read_excel_sheet_header("GuildleveAssignment")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GuildleveAssignment", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GuildleveAssignmentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GuildleveAssignmentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GuildleveAssignmentSheet {
    type Row = GuildleveAssignmentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Type: row.columns[0].into_string().cloned()?,
            AssignmentTalk: row.columns[2].into_u32().copied()?,
            Quest: [
                row.columns[3].into_u32().copied()?,
                row.columns[4].into_u32().copied()?,
            ],
            Unknown0: row.columns[1].into_u8().copied()?,
            RequiredGrandCompanyRank: row.columns[10].into_u8().copied()?,
            Unknown2: row.columns[5].into_bool().copied()?,
            Unknown3: row.columns[6].into_bool().copied()?,
            Unknown4: row.columns[7].into_bool().copied()?,
            Unknown5: row.columns[8].into_bool().copied()?,
            Unknown6: row.columns[9].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GuildleveAssignmentSheet {
    type Item = (u32, Vec<(u16, GuildleveAssignmentRow)>);
    type IntoIter = StructuredSheetIterator<'a, GuildleveAssignmentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GuildleveAssignmentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GuildleveAssignmentRow {
    pub Type: SeString,
    pub AssignmentTalk: u32,
    pub Quest: [u32; 2],
    pub Unknown0: u8,
    pub RequiredGrandCompanyRank: u8,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub Unknown6: bool,
}
