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
pub struct RecastNavimeshSheet {
    sheet: Sheet,
}
impl RecastNavimeshSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 35usize] = [
        ColumnDataType::String,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::PackedBool0,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::PackedBool1,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::PackedBool2,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::PackedBool3,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("RecastNavimesh")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "RecastNavimesh", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RecastNavimeshRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RecastNavimeshRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RecastNavimeshSheet {
    type Row = RecastNavimeshRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            TileSize: row.columns[1].into_f32().copied()?,
            CellSize: row.columns[2].into_f32().copied()?,
            CellHeight: row.columns[3].into_f32().copied()?,
            AgentHeight: row.columns[4].into_f32().copied()?,
            AgentRadius: row.columns[5].into_f32().copied()?,
            AgentMaxClimb: row.columns[6].into_f32().copied()?,
            AgentMaxSlope: row.columns[7].into_f32().copied()?,
            RegionMinSize: row.columns[9].into_f32().copied()?,
            RegionMergedSize: row.columns[10].into_f32().copied()?,
            MaxEdgeLength: row.columns[12].into_f32().copied()?,
            MaxEdgeError: row.columns[13].into_f32().copied()?,
            VertsPerPoly: row.columns[14].into_f32().copied()?,
            DetailMeshSampleDistance: row.columns[15].into_f32().copied()?,
            DetailMeshMaxSampleError: row.columns[16].into_f32().copied()?,
            Unknown1: row.columns[17].into_f32().copied()?,
            Unknown2: row.columns[18].into_f32().copied()?,
            Unknown3: row.columns[19].into_f32().copied()?,
            Unknown4: row.columns[20].into_f32().copied()?,
            Unknown5: row.columns[21].into_f32().copied()?,
            Unknown6: row.columns[22].into_f32().copied()?,
            Unknown7: row.columns[23].into_f32().copied()?,
            Unknown8: row.columns[24].into_f32().copied()?,
            Unknown9: row.columns[25].into_f32().copied()?,
            Unknown10: row.columns[26].into_f32().copied()?,
            Unknown11: row.columns[27].into_f32().copied()?,
            Unknown12: row.columns[28].into_f32().copied()?,
            Unknown13: row.columns[29].into_f32().copied()?,
            Unknown14: row.columns[31].into_f32().copied()?,
            Unknown15: row.columns[32].into_f32().copied()?,
            Unknown16: row.columns[33].into_f32().copied()?,
            Unknown17: row.columns[8].into_bool().copied()?,
            Unknown18: row.columns[11].into_bool().copied()?,
            Unknown19: row.columns[30].into_bool().copied()?,
            Unknown20: row.columns[34].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RecastNavimeshSheet {
    type Item = (u32, Vec<(u16, RecastNavimeshRow)>);
    type IntoIter = StructuredSheetIterator<'a, RecastNavimeshSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RecastNavimeshSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for RecastNavimeshSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RecastNavimeshRow {
    ///"Corresponds to Name from TerritoryType."
    pub Name: SeString,
    pub TileSize: f32,
    pub CellSize: f32,
    pub CellHeight: f32,
    pub AgentHeight: f32,
    pub AgentRadius: f32,
    pub AgentMaxClimb: f32,
    pub AgentMaxSlope: f32,
    pub RegionMinSize: f32,
    pub RegionMergedSize: f32,
    pub MaxEdgeLength: f32,
    pub MaxEdgeError: f32,
    pub VertsPerPoly: f32,
    pub DetailMeshSampleDistance: f32,
    pub DetailMeshMaxSampleError: f32,
    pub Unknown1: f32,
    pub Unknown2: f32,
    pub Unknown3: f32,
    pub Unknown4: f32,
    pub Unknown5: f32,
    pub Unknown6: f32,
    pub Unknown7: f32,
    pub Unknown8: f32,
    pub Unknown9: f32,
    pub Unknown10: f32,
    pub Unknown11: f32,
    pub Unknown12: f32,
    pub Unknown13: f32,
    pub Unknown14: f32,
    pub Unknown15: f32,
    pub Unknown16: f32,
    pub Unknown17: bool,
    pub Unknown18: bool,
    pub Unknown19: bool,
    pub Unknown20: bool,
}
