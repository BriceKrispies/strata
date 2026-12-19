module strata.projections.typed.

type $ColumnKind :: Int() | Text() | Json().
derive $ColumnKind :: [eq].
note $ColumnKind :: doc("rust crates/projections/src/typed.rs:11 typed::ColumnKind -- How a column holds its values.").
type $Column :: Column(field: adt(strata.types.FieldId, []), kind: adt(strata.projections.typed.ColumnKind, []), target: option(adt(strata.types.ObjectTypeId, [])), time: bool).
derive $Column :: [eq].
note $Column :: doc("rust crates/projections/src/typed.rs:22 typed::Column -- One declared field of the type and its column.").
type $Shape :: Shape(object: adt(strata.types.ObjectTypeId, []), columns: array(adt(strata.projections.typed.Column, []))).
derive $Shape :: [eq].
note $Shape :: doc("rust crates/projections/src/typed.rs:33 typed::Shape -- The columns of a type's typed table, in field order after the fixed columns `id`, `version`, `created_at`, `updated_at` and `created_by`.").
type $Cell :: Null() | Int(i64) | Text(str).
derive $Cell :: [eq, cmp].
note $Cell :: doc("rust crates/projections/src/typed.rs:43 typed::Cell -- A typed value of one cell.").

def $Cell.as_int :: arrow(adt(strata.projections.typed.Cell, []), [], option(i64)).
$Cell.as_int(Null()) := hole(option(i64), "crates/projections/src/typed.rs:74 Null").
$Cell.as_int(Int(F1)) := hole(option(i64), "crates/projections/src/typed.rs:73 Int").
$Cell.as_int(Text(F1)) := hole(option(i64), "crates/projections/src/typed.rs:74 Text").
note $Cell.as_int :: doc("rust crates/projections/src/typed.rs:71-76 typed::Cell::as_int").

def $FIXED :: arrow(unit, [], array(str)).
$FIXED(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("id"))]), lit(str("version"))]), lit(str("created_at"))]), lit(str("updated_at"))]), lit(str("created_by"))]).
note $FIXED :: doc("rust crates/projections/src/typed.rs:39-39 typed::FIXED [rules: const-as-unit-arrow] -- The fixed columns that come before the fields.").

def $Shape.column :: arrow(adt(strata.projections.typed.Shape, []), [], arrow(str, [], option(adt(strata.projections.typed.Column, [])))).
$Shape.column(Self, Name) := hole(option(adt(strata.projections.typed.Column, [])), "crates/projections/src/typed.rs:142").
note $Shape.column :: doc("rust crates/projections/src/typed.rs:142-158 typed::Shape::column -- The column named by a report or an index: a field id, or one of the fixed names.").

def $Shape.column_name :: arrow(adt(strata.projections.typed.Shape, []), [], arrow(int, [], str)).
$Shape.column_name(Self, Position) := hole(str, "crates/projections/src/typed.rs:133").
note $Shape.column_name :: doc("rust crates/projections/src/typed.rs:133-139 typed::Shape::column_name [rules: usize-as-int] -- The SQL column name of a position: `id`, ... for the fixed ones, `c<n>` for fields.").

def $Shape.hash :: arrow(adt(strata.projections.typed.Shape, []), [], str).
$Shape.hash(Self) := hole(str, "crates/projections/src/typed.rs:112").
note $Shape.hash :: doc("rust crates/projections/src/typed.rs:112-115 typed::Shape::hash -- The canonical hash of the shape: a schema change that changes it makes every build of the type stale (SCL-054).").

def $Shape.of :: arrow(adt(strata.types.ObjectTypeDef, []), [], adt(strata.projections.typed.Shape, [])).
$Shape.of(Def) := hole(adt(strata.projections.typed.Shape, []), "crates/projections/src/typed.rs:83").
note $Shape.of :: doc("rust crates/projections/src/typed.rs:83-108 typed::Shape::of").

def $Shape.position :: arrow(adt(strata.projections.typed.Shape, []), [], arrow(str, [], option(int))).
$Shape.position(Self, Field) := hole(option(int), "crates/projections/src/typed.rs:118").
note $Shape.position :: doc("rust crates/projections/src/typed.rs:118-130 typed::Shape::position [rules: usize-as-int] -- The column position of a field, after the fixed columns.").

def $Shape.row :: arrow(adt(strata.projections.typed.Shape, []), [], arrow(adt(strata.types.Record, []), [], array(adt(strata.projections.typed.Cell, [])))).
$Shape.row(Self, Record) := hole(array(adt(strata.projections.typed.Cell, [])), "crates/projections/src/typed.rs:165").
note $Shape.row :: doc("rust crates/projections/src/typed.rs:165-182 typed::Shape::row [rules: alias-expanded, loop-as-recursion] [loops: L175 for carries row: array(adt(strata.projections.typed.Cell, [])); exits exhausted] -- The typed mapping of one record (SCL-031): a pure function of the record and the shape.").

def $Shape.width :: arrow(adt(strata.projections.typed.Shape, []), [], int).
$Shape.width(Self) := hole(int, "crates/projections/src/typed.rs:160").
note $Shape.width :: doc("rust crates/projections/src/typed.rs:160-162 typed::Shape::width [rules: usize-as-int]").

def $cell_of :: arrow(adt(strata.projections.typed.ColumnKind, []), [], arrow(adt(strata.types.Value, []), [], adt(strata.projections.typed.Cell, []))).
$cell_of(Kind, V) := hole(adt(strata.projections.typed.Cell, []), "crates/projections/src/typed.rs:187").
note $cell_of :: doc("rust crates/projections/src/typed.rs:187-196 typed::cell_of -- A value in a column of `kind`. A value of another kind than the column's (one a schema change kept) is held as its canonical JSON, so the mapping stays total.").

