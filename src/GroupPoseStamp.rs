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
pub struct GroupPoseStampSheet {
    sheet: Sheet,
}
impl GroupPoseStampSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GroupPoseStamp")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GroupPoseStamp", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GroupPoseStampRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GroupPoseStampRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GroupPoseStampSheet {
    type Row = GroupPoseStampRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[10].into_string().cloned()?,
            UnlockCriteria: row.columns[5].into_u32().copied()?,
            StampIcon: row.columns[0].into_i32().copied()?,
            Unknown1: row.columns[1].into_i32().copied()?,
            Category: row.columns[2].into_i32().copied()?,
            Festival: row.columns[6].into_i32().copied()?,
            SortKey: row.columns[3].into_u16().copied()?,
            UnlockType: row.columns[4].into_u8().copied()?,
            Unknown5: row.columns[7].into_bool().copied()?,
            Unknown6: row.columns[8].into_bool().copied()?,
            Unknown7: row.columns[9].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GroupPoseStampSheet {
    type Item = (u32, Vec<(u16, GroupPoseStampRow)>);
    type IntoIter = StructuredSheetIterator<'a, GroupPoseStampSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GroupPoseStampSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GroupPoseStampSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GroupPoseStampRow {
    pub Name: SeString,
    pub UnlockCriteria: u32,
    pub StampIcon: i32,
    pub Unknown1: i32,
    pub Category: i32,
    pub Festival: i32,
    pub SortKey: u16,
    ///"1 = Quest\n /// 2 = UnlockLink\n /// 3 = InstanceContent unlocked\n /// 4 = InstanceContent completed\n /// 5 = Emote unlocked\n /// 6 = Companion unlocked\n /// 7 = Mount unlocked\n /// 8 = Ornament unlocked\n /// 9 = FramersKit unlocked\n /// 10 = Always available\n /// "
    pub UnlockType: u8,
    pub Unknown5: bool,
    pub Unknown6: bool,
    pub Unknown7: bool,
}
