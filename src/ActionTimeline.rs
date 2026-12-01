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
pub struct ActionTimelineSheet {
    sheet: Sheet,
}
impl ActionTimelineSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 22usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool6,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ActionTimeline")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ActionTimeline", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ActionTimelineRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ActionTimelineRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ActionTimelineSheet {
    type Row = ActionTimelineRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Key: row.columns[6].into_string().cloned()?,
            WeaponTimeline: row.columns[8].into_u16().copied()?,
            KillUpper: row.columns[12].into_u16().copied()?,
            Unknown_70: row.columns[0].into_u8().copied()?,
            Type: row.columns[1].into_u8().copied()?,
            Priority: row.columns[3].into_u8().copied()?,
            Stance: row.columns[4].into_u8().copied()?,
            Slot: row.columns[5].into_u8().copied()?,
            LookAtMode: row.columns[7].into_u8().copied()?,
            ActionTimelineIDMode: row.columns[9].into_u8().copied()?,
            LoadType: row.columns[10].into_u8().copied()?,
            StartAttach: row.columns[11].into_u8().copied()?,
            ResidentPap: row.columns[15].into_u8().copied()?,
            Unknown6: row.columns[19].into_u8().copied()?,
            Unknown1: row.columns[20].into_u8().copied()?,
            Pause: row.columns[2].into_bool().copied()?,
            Resident: row.columns[13].into_bool().copied()?,
            IsMotionCanceledByMoving: row.columns[14].into_bool().copied()?,
            Unknown2: row.columns[16].into_bool().copied()?,
            Unknown3: row.columns[17].into_bool().copied()?,
            IsLoop: row.columns[18].into_bool().copied()?,
            Unknown4: row.columns[21].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ActionTimelineSheet {
    type Item = (u32, Vec<(u16, ActionTimelineRow)>);
    type IntoIter = StructuredSheetIterator<'a, ActionTimelineSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ActionTimelineSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ActionTimelineSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Key.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ActionTimelineRow {
    pub Key: SeString,
    pub WeaponTimeline: u16,
    pub KillUpper: u16,
    pub Unknown_70: u8,
    pub Type: u8,
    pub Priority: u8,
    pub Stance: u8,
    pub Slot: u8,
    pub LookAtMode: u8,
    pub ActionTimelineIDMode: u8,
    pub LoadType: u8,
    pub StartAttach: u8,
    pub ResidentPap: u8,
    pub Unknown6: u8,
    pub Unknown1: u8,
    pub Pause: bool,
    pub Resident: bool,
    pub IsMotionCanceledByMoving: bool,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub IsLoop: bool,
    pub Unknown4: bool,
}
