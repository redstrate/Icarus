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
pub struct EmoteSheet {
    sheet: Sheet,
}
impl EmoteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 25usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Emote")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Emote", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EmoteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EmoteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EmoteSheet {
    type Row = EmoteRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Icon: row.columns[20].into_u32().copied()?,
            UnlockLink: row.columns[23].into_u32().copied()?,
            TextCommand: row.columns[19].into_i32().copied()?,
            ActionTimeline: [
                row.columns[1].into_u16().copied()?,
                row.columns[2].into_u16().copied()?,
                row.columns[3].into_u16().copied()?,
                row.columns[4].into_u16().copied()?,
                row.columns[5].into_u16().copied()?,
                row.columns[6].into_u16().copied()?,
                row.columns[7].into_u16().copied()?,
            ],
            Order: row.columns[18].into_u16().copied()?,
            LogMessageTargeted: row.columns[21].into_u16().copied()?,
            LogMessageUntargeted: row.columns[22].into_u16().copied()?,
            Patch: row.columns[24].into_u16().copied()?,
            EmoteCategory: row.columns[11].into_u8().copied()?,
            EmoteMode: row.columns[12].into_u8().copied()?,
            UsableWhenMounted: row.columns[8].into_bool().copied()?,
            UsableWhenSwimming: row.columns[9].into_bool().copied()?,
            UsableWhenDiving: row.columns[10].into_bool().copied()?,
            DontSetEmoteMode: row.columns[13].into_bool().copied()?,
            Unknown5: row.columns[14].into_bool().copied()?,
            UsableWhenFishing: row.columns[15].into_bool().copied()?,
            DrawsWeapon: row.columns[16].into_bool().copied()?,
            SheathesWeapon: row.columns[17].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a EmoteSheet {
    type Item = (u32, Vec<(u16, EmoteRow)>);
    type IntoIter = StructuredSheetIterator<'a, EmoteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EmoteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for EmoteSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EmoteRow {
    pub Name: SeString,
    pub Icon: u32,
    pub UnlockLink: u32,
    pub TextCommand: i32,
    ///"0 = Standing\n /// 1 = Start animation\n /// 2 = Ground sit\n /// 3 = Chair sit\n /// 4 = Mounted / Swimming / Diving\n /// 5 = Dozing\n /// 6 = Unused\n /// "
    pub ActionTimeline: [u16; 7],
    pub Order: u16,
    pub LogMessageTargeted: u16,
    pub LogMessageUntargeted: u16,
    pub Patch: u16,
    ///"3 (Expressions) = Usable everywhere (other columns are overridden)\n /// "
    pub EmoteCategory: u8,
    pub EmoteMode: u8,
    pub UsableWhenMounted: bool,
    pub UsableWhenSwimming: bool,
    pub UsableWhenDiving: bool,
    pub DontSetEmoteMode: bool,
    ///"Maybe controls whether or not the emote can be synced in GPose?!"
    pub Unknown5: bool,
    pub UsableWhenFishing: bool,
    pub DrawsWeapon: bool,
    pub SheathesWeapon: bool,
}
