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
pub struct WKSDevGradeSheet {
    sheet: Sheet,
}
impl WKSDevGradeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 27usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
        let exh = resolver.read_excel_sheet_header("WKSDevGrade")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WKSDevGrade", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSDevGradeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WKSDevGradeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSDevGradeSheet {
    type Row = WKSDevGradeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            StageFull: row.columns[0].into_string().cloned()?,
            Stage: row.columns[1].into_string().cloned()?,
            IndexText2: row.columns[2].into_string().cloned()?,
            IndexText: row.columns[3].into_string().cloned()?,
            IndexNpc: row.columns[4].into_string().cloned()?,
            Thumbnail: row.columns[10].into_u32().copied()?,
            Unknown4: row.columns[12].into_u32().copied()?,
            Unknown12: row.columns[13].into_u32().copied()?,
            Unknown13: row.columns[11].into_i32().copied()?,
            FestivalId: row.columns[7].into_u16().copied()?,
            Unknown14: row.columns[9].into_u16().copied()?,
            LodestoneRank: row.columns[5].into_u8().copied()?,
            FestivalPhase: row.columns[8].into_u8().copied()?,
            Unknown8: row.columns[14].into_u8().copied()?,
            Unknown9: row.columns[15].into_u8().copied()?,
            Unknown10: row.columns[16].into_u8().copied()?,
            Unknown11: row.columns[17].into_u8().copied()?,
            Unknown15: row.columns[18].into_u8().copied()?,
            Unknown16: row.columns[19].into_u8().copied()?,
            Unknown17: row.columns[20].into_u8().copied()?,
            Unknown18: row.columns[21].into_u8().copied()?,
            Unknown19: row.columns[22].into_u8().copied()?,
            Unknown20: row.columns[23].into_u8().copied()?,
            Unknown21: row.columns[24].into_u8().copied()?,
            Unknown22: row.columns[25].into_u8().copied()?,
            Unknown23: row.columns[26].into_u8().copied()?,
            Unknown24: row.columns[6].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSDevGradeSheet {
    type Item = (u32, Vec<(u16, WKSDevGradeRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSDevGradeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSDevGradeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for WKSDevGradeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Stage.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSDevGradeRow {
    pub StageFull: SeString,
    pub Stage: SeString,
    pub IndexText2: SeString,
    pub IndexText: SeString,
    pub IndexNpc: SeString,
    ///"The image displayed when entering the Cosmic Exploration zone on a server that is currently at this stage."
    pub Thumbnail: u32,
    pub Unknown4: u32,
    pub Unknown12: u32,
    pub Unknown13: i32,
    pub FestivalId: u16,
    pub Unknown14: u16,
    ///"The rank for a world that is currently at this stage, as displayed on the Lodestone site, minus one."
    pub LodestoneRank: u8,
    pub FestivalPhase: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown15: u8,
    pub Unknown16: u8,
    pub Unknown17: u8,
    pub Unknown18: u8,
    pub Unknown19: u8,
    pub Unknown20: u8,
    pub Unknown21: u8,
    pub Unknown22: u8,
    pub Unknown23: u8,
    pub Unknown24: bool,
}
