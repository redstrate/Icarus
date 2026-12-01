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
pub struct WKSMissionToDoSheet {
    sheet: Sheet,
}
impl WKSMissionToDoSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 22usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WKSMissionToDo")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WKSMissionToDo", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSMissionToDoRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WKSMissionToDoRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSMissionToDoSheet {
    type Row = WKSMissionToDoRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            TemporaryAction: row.columns[0].into_u32().copied()?,
            BronzeScore: row.columns[3].into_u32().copied()?,
            Unknown1: row.columns[13].into_u32().copied()?,
            RequiredItem: [
                row.columns[4].into_u16().copied()?,
                row.columns[6].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
            ],
            RequiredItemQuantity: [
                row.columns[5].into_u16().copied()?,
                row.columns[7].into_u16().copied()?,
                row.columns[9].into_u16().copied()?,
            ],
            RequiredFishVariety: row.columns[11].into_u16().copied()?,
            Unknown10: row.columns[15].into_u16().copied()?,
            Unknown11: row.columns[16].into_u16().copied()?,
            Unknown12: row.columns[17].into_u16().copied()?,
            MapMarker: row.columns[18].into_u16().copied()?,
            Unknown18: row.columns[19].into_u16().copied()?,
            Unknown19: row.columns[20].into_u16().copied()?,
            WKSMissionText: row.columns[21].into_u16().copied()?,
            TemporaryActionCount: row.columns[1].into_u8().copied()?,
            Unknown15: row.columns[2].into_u8().copied()?,
            Unknown16: row.columns[10].into_u8().copied()?,
            RequiredFishQuantity: row.columns[12].into_u8().copied()?,
            MissionType: row.columns[14].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSMissionToDoSheet {
    type Item = (u32, Vec<(u16, WKSMissionToDoRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSMissionToDoSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSMissionToDoSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSMissionToDoRow {
    pub TemporaryAction: u32,
    pub BronzeScore: u32,
    pub Unknown1: u32,
    pub RequiredItem: [u16; 3],
    pub RequiredItemQuantity: [u16; 3],
    pub RequiredFishVariety: u16,
    pub Unknown10: u16,
    pub Unknown11: u16,
    pub Unknown12: u16,
    pub MapMarker: u16,
    pub Unknown18: u16,
    pub Unknown19: u16,
    pub WKSMissionText: u16,
    pub TemporaryActionCount: u8,
    pub Unknown15: u8,
    pub Unknown16: u8,
    pub RequiredFishQuantity: u8,
    pub MissionType: u8,
}
