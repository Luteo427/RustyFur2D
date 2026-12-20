# Записи 610001–611000

[По модулям](README.md) · [Предыдущий том](symbols-0610.md) · [Следующий том](symbols-0612.md)

<a id="sym-610001"></a>

## FSQLitePreparedStatement::GetColumnIndexByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 226 · prototype

```
UE_API int32 FSQLitePreparedStatement::GetColumnIndexByName(const TCHAR * InColumnName) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603302)

Комментарий исходника

```
Get the index of a column from its name.
@note It's better to look-up a column index once rather than look it up for each access request.
@return The column index, or INDEX_NONE if it couldn't be found.
```

<a id="sym-610002"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 231 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int8 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603306)

Комментарий исходника

```
Get the integer value of a column from its name or index.
```

<a id="sym-610003"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 232 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int8 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603307)

<a id="sym-610004"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 233 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603308)

<a id="sym-610005"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 234 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603309)

<a id="sym-610006"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 235 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int16 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603310)

<a id="sym-610007"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 236 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int16 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603311)

<a id="sym-610008"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 237 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint16 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603312)

<a id="sym-610009"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 238 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint16 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603313)

<a id="sym-610010"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 239 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603314)

<a id="sym-610011"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 240 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603315)

<a id="sym-610012"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 241 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603316)

<a id="sym-610013"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 242 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603317)

<a id="sym-610014"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 243 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603318)

<a id="sym-610015"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 244 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603319)

<a id="sym-610016"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 245 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603320)

<a id="sym-610017"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 246 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603321)

<a id="sym-610018"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 247 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FDateTime & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603322)

<a id="sym-610019"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 248 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FDateTime & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603323)

<a id="sym-610020"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 250 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,EnumType & InValue) const
```

AST · строки 250–253

```
252 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), InValue)
```

<a id="sym-610021"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 255 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,EnumType & InValue) const
```

AST · строки 255–258

```
257 Возвращает GetColumnValueByIndex(InColumnIndex, (__underlying_type(EnumType)&)InValue)
```

<a id="sym-610022"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 263 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,float & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603326)

Комментарий исходника

```
Get the float value of a column from its name or index.
```

<a id="sym-610023"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 264 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,float & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603327)

<a id="sym-610024"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 265 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,double & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603328)

<a id="sym-610025"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 266 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,double & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603329)

<a id="sym-610026"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 271 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603330)

Комментарий исходника

```
Get the string value of a column from its name or index.
```

<a id="sym-610027"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 272 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603331)

<a id="sym-610028"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 273 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FName & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603332)

<a id="sym-610029"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 274 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FName & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603333)

<a id="sym-610030"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 275 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FText & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603334)

<a id="sym-610031"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 276 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FText & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603335)

<a id="sym-610032"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 281 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,TArray<uint8> & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603336)

Комментарий исходника

```
Get the blob value of a column from its name or index.
```

<a id="sym-610033"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 282 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,TArray<uint8> & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603337)

<a id="sym-610034"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 283 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FGuid & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603338)

<a id="sym-610035"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 284 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FGuid & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603339)

<a id="sym-610036"></a>

## FSQLitePreparedStatement::GetColumnTypeByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 290 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnTypeByName(const TCHAR * InColumnName,ESQLiteColumnType & OutColumnType) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603340)

Комментарий исходника

```
Get the type of a column from its name or index.
@note Column types in SQLite are somewhat arbitrary are not enforced, nor need to be consistent between the same column in different rows.
```

<a id="sym-610037"></a>

## FSQLitePreparedStatement::GetColumnTypeByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 291 · prototype

```
UE_API bool FSQLitePreparedStatement::GetColumnTypeByIndex(const int32 InColumnIndex,ESQLiteColumnType & OutColumnType) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603341)

<a id="sym-610038"></a>

## FSQLitePreparedStatement::GetColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 296 · prototype

```
UE_API const TArray<FString> & FSQLitePreparedStatement::GetColumnNames() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603342)

Комментарий исходника

```
Get the column names affected by this statement.
```

<a id="sym-610039"></a>

## FSQLitePreparedStatement::CacheColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 300 · prototype

```
UE_API void FSQLitePreparedStatement::CacheColumnNames() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603343)

Комментарий исходника

```
Attempt to cache the column names, if required and possible
```

<a id="sym-610040"></a>

## FSQLitePreparedStatement::IsValidColumnIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 303 · prototype

```
UE_API bool FSQLitePreparedStatement::IsValidColumnIndex(const int32 InColumnIndex) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603344)

Комментарий исходника

```
Check whether the given column index is within the range of available columns
```

<a id="sym-610041"></a>

## FSQLitePreparedStatement::SetBindingValueByName_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 309 · prototype

```
bool FSQLitePreparedStatement::SetBindingValueByName_Integer(const TCHAR * InBindingName,const T InValue)
```

[Разбор связанной реализации](symbols-0604.md#sym-603256)

Комментарий исходника

```
Set the given integer binding from its name or index.
```

<a id="sym-610042"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 311 · prototype

```
bool FSQLitePreparedStatement::SetBindingValueByIndex_Integer(const int32 InBindingIndex,const T InValue)
```

[Разбор связанной реализации](symbols-0604.md#sym-603257)

<a id="sym-610043"></a>

## FSQLitePreparedStatement::SetBindingValueByName_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 317 · prototype

```
bool FSQLitePreparedStatement::SetBindingValueByName_Real(const TCHAR * InBindingName,const T InValue)
```

[Разбор связанной реализации](symbols-0604.md#sym-603276)

Комментарий исходника

```
Set the given float binding from its name or index.
```

<a id="sym-610044"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 319 · prototype

```
bool FSQLitePreparedStatement::SetBindingValueByIndex_Real(const int32 InBindingIndex,const T InValue)
```

[Разбор связанной реализации](symbols-0604.md#sym-603277)

<a id="sym-610045"></a>

## FSQLitePreparedStatement::GetColumnValueByName_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 325 · prototype

```
bool FSQLitePreparedStatement::GetColumnValueByName_Integer(const TCHAR * InColumnName,T & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603304)

Комментарий исходника

```
Get the integer value of a column from its name or index.
```

<a id="sym-610046"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 327 · prototype

```
bool FSQLitePreparedStatement::GetColumnValueByIndex_Integer(const int32 InColumnIndex,T & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603305)

<a id="sym-610047"></a>

## FSQLitePreparedStatement::GetColumnValueByName_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 333 · prototype

```
bool FSQLitePreparedStatement::GetColumnValueByName_Real(const TCHAR * InColumnName,T & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603324)

Комментарий исходника

```
Get the float value of a column from its name or index.
```

<a id="sym-610048"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 335 · prototype

```
bool FSQLitePreparedStatement::GetColumnValueByIndex_Real(const int32 InColumnIndex,T & OutValue) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603325)

<a id="sym-610049"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::TPreparedStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 400 · prototype

```
SQLitePreparedStatementImpl::TPreparedStatement::TPreparedStatement()
```

Явное объявление · строки 400–400

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-610050"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::TPreparedStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 401 · function

```
SQLitePreparedStatementImpl::TPreparedStatement::TPreparedStatement(FSQLiteDatabase & InDatabase,const ESQLitePreparedStatementFlags InFlags)
```

AST · строки 401–404

```
402 Инициализирует — : FSQLitePreparedStatement(InDatabase, StatementProvider::GetStatement(), InFlags)
403 Пустое тело функции.
```

<a id="sym-610051"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::Create

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 409 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::Create(FSQLiteDatabase & InDatabase,const ESQLitePreparedStatementFlags InFlags=ESQLitePreparedStatementFlags::None)
```

AST · строки 409–412

```
411 Возвращает FSQLitePreparedStatement::Create(InDatabase, StatementProvider::GetStatement(), InFlags)
```

<a id="sym-610052"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::Execute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 419 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::Execute()
```

Возвращает результат FSQLitePreparedStatement::Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает FSQLitePreparedStatement::Execute()
```

<a id="sym-610053"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::BindAndExecute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 429 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::BindAndExecute(const Bindings &...BindingArgs)
```

AST · строки 429–438

```
431 Объявляет — bool bResult = false;
432 Если (SetBindingValues(BindingArgs...))
434   Записывает в bResult значение Execute()
435   Вызывает ClearBindings()
437 Возвращает bResult
```

<a id="sym-610054"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::Execute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 445 · function

```
int64 SQLitePreparedStatementImpl::TPreparedStatement::Execute(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (const TPreparedStatement &)> InCallback)
```

AST · строки 445–452

```
447 Возвращает FSQLitePreparedStatement::Execute([this, &InCallback](const FSQLitePreparedStatement& InStatement) { check(this == &InStatement); return InCallback(*this); })
```

<a id="sym-610055"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::Execute::__anonab2eecbf0102

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 448 · function

```
SQLitePreparedStatementImpl::TPreparedStatement::Execute::__anonab2eecbf0102(const FSQLitePreparedStatement& InStatement)
```

Лямбда AST · строки 448–451

```
447 Захват лямбды — [this, &InCallback]
449 Вызывает check(this == &InStatement)
450 Возвращает InCallback(*this)
```

<a id="sym-610056"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::BindAndExecute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 459 · function

```
int64 SQLitePreparedStatementImpl::TPreparedStatement::BindAndExecute(const Bindings &...BindingArgs,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (const TPreparedStatement &)> InCallback)
```

AST · строки 459–468

```
461 Объявляет — int64 Result = INDEX_NONE;
462 Если (SetBindingValues(BindingArgs...))
464   Записывает в Result значение Execute(InCallback)
465   Вызывает ClearBindings()
467 Возвращает Result
```

<a id="sym-610057"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::ExecuteSingle

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 475 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::ExecuteSingle(Columns &...ColumnArgs)
```

AST · строки 475–481

```
477 Возвращает Execute([&](const TPreparedStatement& InStatement) { return InStatement.GetColumnValues(ColumnArgs...) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Error; }) == 1
```

<a id="sym-610058"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::ExecuteSingle::__anonab2eecbf0202

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 478 · function

```
SQLitePreparedStatementImpl::TPreparedStatement::ExecuteSingle::__anonab2eecbf0202(const TPreparedStatement& InStatement)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [&]
479 Возвращает InStatement.GetColumnValues(ColumnArgs...) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-610059"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::BindAndExecuteSingle

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 488 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::BindAndExecuteSingle(const Bindings &...BindingArgs,Columns &...ColumnArgs)
```

AST · строки 488–497

```
490 Объявляет — bool bResult = false;
491 Если (SetBindingValues(BindingArgs...))
493   Записывает в bResult значение ExecuteSingle(ColumnArgs...)
494   Вызывает ClearBindings()
496 Возвращает bResult
```

<a id="sym-610060"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::SetBindingValues

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 502 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::SetBindingValues(const Bindings &...BindingArgs)
```

AST · строки 502–505

```
504 Возвращает SetBindingValuesImpl(TMakeIntegerSequence<int32, sizeof...(Bindings)>(), BindingArgs...)
```

<a id="sym-610061"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::GetColumnValues

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 510 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::GetColumnValues(Columns &...ColumnArgs) const
```

AST · строки 510–513

```
512 Возвращает GetColumnValuesImpl(TMakeIntegerSequence<int32, sizeof...(Columns)>(), ColumnArgs...)
```

<a id="sym-610062"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::SetBindingValuesImpl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 520 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::SetBindingValuesImpl(TIntegerSequence<int32,BindingIndices...> IntSeq,const Bindings &...BindingArgs)
```

AST · строки 520–526

```
522 Объявляет — bool bResult = true;
523 Объявляет — bool DummyUnpackArray[] = { bResult &= SetBindingValueByIndex(BindingIndices + 1, BindingArgs)..., false };
524 Операция — (void)DummyUnpackArray
525 Возвращает bResult
```

<a id="sym-610063"></a>

## SQLitePreparedStatementImpl::TPreparedStatement::GetColumnValuesImpl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Public/SQLitePreparedStatement.h, строка 532 · function

```
bool SQLitePreparedStatementImpl::TPreparedStatement::GetColumnValuesImpl(TIntegerSequence<int32,ColumnIndices...> IntSeq,Columns &...ColumnArgs) const
```

AST · строки 532–538

```
534 Объявляет — bool bResult = true;
535 Объявляет — bool DummyUnpackArray[] = { bResult &= GetColumnValueByIndex(ColumnIndices, ColumnArgs)..., false };
536 Операция — (void)DummyUnpackArray
537 Возвращает bResult
```

<a id="sym-610064"></a>

## sqlite3_libversion

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 186 · prototype

```
SQLITE_API const char * sqlite3_libversion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610065"></a>

## sqlite3_sourceid

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 187 · prototype

```
SQLITE_API const char * sqlite3_sourceid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610066"></a>

## sqlite3_libversion_number

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 188 · prototype

```
SQLITE_API int sqlite3_libversion_number(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610067"></a>

## sqlite3_compileoption_used

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 213 · prototype

```
SQLITE_API int sqlite3_compileoption_used(const char * zOptName)
```

[Одноимённые определения макроса](macros.md#macro-2350)

<a id="sym-610068"></a>

## sqlite3_compileoption_get

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 214 · prototype

```
SQLITE_API const char * sqlite3_compileoption_get(int N)
```

[Одноимённые определения макроса](macros.md#macro-2349)

<a id="sym-610069"></a>

## sqlite3_threadsafe

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 256 · prototype

```
SQLITE_API int sqlite3_threadsafe(void)
```

Комментарий исходника

```
* CAPI3REF: Test To See If The Library Is Threadsafe
*
* ^The sqlite3_threadsafe() function returns zero if and only if
* SQLite was compiled with mutexing code omitted due to the
* [SQLITE_THREADSAFE] compile-time option being set to 0.
*
* SQLite can be compiled with or without mutexes.  When
* the [SQLITE_THREADSAFE] C preprocessor macro is 1 or 2, mutexes
* are enabled and SQLite is threadsafe.  When the
* [SQLITE_THREADSAFE] macro is 0,
* the mutexes are omitted.  Without the mutexes, it is not safe
* to use SQLite concurrently from more than one thread.
*
* Enabling mutexes incurs a measurable performance penalty.
* So if speed is of utmost importance, it makes sense to disable
* the mutexes.  But for maximum safety, mutexes should be enabled.
* ^The default behavior is for mutexes to be enabled.
*
* This interface can be used by an application to make sure that the
* version of SQLite that it is linking against was compiled with
* the desired setting of the [SQLITE_THREADSAFE] macro.
*
* This interface only reports on the compile-time mutex setting
* of the [SQLITE_THREADSAFE] flag.  If SQLite is compiled with
* SQLITE_THREADSAFE=1 or =2 then mutexes are enabled by default but
* can be fully or partially disabled using a call to [sqlite3_config()]
* with the verbs [SQLITE_CONFIG_SINGLETHREAD], [SQLITE_CONFIG_MULTITHREAD],
* or [SQLITE_CONFIG_SERIALIZED].  ^(The return value of the
* sqlite3_threadsafe() function shows only the compile-time setting of
* thread safety, not any run-time changes to that setting made by
* sqlite3_config(). In other words, the return value from sqlite3_threadsafe()
* is unchanged by calls to sqlite3_config().)^
*
* See the [threading mode] documentation for additional information.
```

<a id="sym-610070"></a>

## sqlite3_close

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 353 · prototype

```
SQLITE_API int sqlite3_close(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Closing A Database Connection
* DESTRUCTOR: sqlite3
*
* ^The sqlite3_close() and sqlite3_close_v2() routines are destructors
* for the [sqlite3] object.
* ^Calls to sqlite3_close() and sqlite3_close_v2() return [SQLITE_OK] if
* the [sqlite3] object is successfully destroyed and all associated
* resources are deallocated.
*
* Ideally, applications should [sqlite3_finalize | finalize] all
* [prepared statements], [sqlite3_blob_close | close] all [BLOB handles], and
* [sqlite3_backup_finish | finish] all [sqlite3_backup] objects associated
* with the [sqlite3] object prior to attempting to close the object.
* ^If the database connection is associated with unfinalized prepared
* statements, BLOB handlers, and/or unfinished sqlite3_backup objects then
* sqlite3_close() will leave the database connection open and return
* [SQLITE_BUSY]. ^If sqlite3_close_v2() is called with unfinalized prepared
* statements, unclosed BLOB handlers, and/or unfinished sqlite3_backups,
* it returns [SQLITE_OK] regardless, but instead of deallocating the database
* connection immediately, it marks the database connection as an unusable
* "zombie" and makes arrangements to automatically deallocate the database
* connection after all prepared statements are finalized, all BLOB handles
* are closed, and all backups have finished. The sqlite3_close_v2() interface
* is intended for use with host languages that are garbage collected, and
* where the order in which destructors are called is arbitrary.
*
* ^If an [sqlite3] object is destroyed while a transaction is open,
* the transaction is automatically rolled back.
*
* The C parameter to [sqlite3_close(C)] and [sqlite3_close_v2(C)]
* must be either a NULL
* pointer or an [sqlite3] object pointer obtained
* from [sqlite3_open()], [sqlite3_open16()], or
* [sqlite3_open_v2()], and not previously closed.
* ^Calling sqlite3_close() or sqlite3_close_v2() with a NULL pointer
* argument is a harmless no-op.
```

<a id="sym-610071"></a>

## sqlite3_close_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 354 · prototype

```
SQLITE_API int sqlite3_close_v2(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610072"></a>

## sqlite3_exec

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 427 · prototype

```
SQLITE_API int sqlite3_exec(sqlite3 *,const char * sql,int (* callback)(void *,int,char **,char **),void *,char ** errmsg)
```

Комментарий исходника

```
* CAPI3REF: One-Step Query Execution Interface
* METHOD: sqlite3
*
* The sqlite3_exec() interface is a convenience wrapper around
* [sqlite3_prepare_v2()], [sqlite3_step()], and [sqlite3_finalize()],
* that allows an application to run multiple statements of SQL
* without having to use a lot of C code.
*
* ^The sqlite3_exec() interface runs zero or more UTF-8 encoded,
* semicolon-separate SQL statements passed into its 2nd argument,
* in the context of the [database connection] passed in as its 1st
* argument.  ^If the callback function of the 3rd argument to
* sqlite3_exec() is not NULL, then it is invoked for each result row
* coming out of the evaluated SQL statements.  ^The 4th argument to
* sqlite3_exec() is relayed through to the 1st argument of each
* callback invocation.  ^If the callback pointer to sqlite3_exec()
* is NULL, then no callback is ever invoked and result rows are
* ignored.
*
* ^If an error occurs while evaluating the SQL statements passed into
* sqlite3_exec(), then execution of the current statement stops and
* subsequent statements are skipped.  ^If the 5th parameter to sqlite3_exec()
* is not NULL then any error message is written into memory obtained
* from [sqlite3_malloc()] and passed back through the 5th parameter.
* To avoid memory leaks, the application should invoke [sqlite3_free()]
* on error message strings returned through the 5th parameter of
* sqlite3_exec() after the error message string is no longer needed.
* ^If the 5th parameter to sqlite3_exec() is not NULL and no errors
* occur, then sqlite3_exec() sets the pointer in its 5th parameter to
* NULL before returning.
*
* ^If an sqlite3_exec() callback returns non-zero, the sqlite3_exec()
* routine returns SQLITE_ABORT without invoking the callback again and
* without running any subsequent SQL statements.
*
* ^The 2nd argument to the sqlite3_exec() callback function is the
* number of columns in the result.  ^The 3rd argument to the sqlite3_exec()
* callback is an array of pointers to strings obtained as if from
* [sqlite3_column_text()], one for each column.  ^If an element of a
* result row is NULL then the corresponding string pointer for the
* sqlite3_exec() callback is a NULL pointer.  ^The 4th argument to the
* sqlite3_exec() callback is an array of pointers to strings where each
* entry represents the name of corresponding result column as obtained
* from [sqlite3_column_name()].
*
* ^If the 2nd parameter to sqlite3_exec() is a NULL pointer, a pointer
* to an empty string, or a pointer that contains only whitespace and/or
* SQL comments, then no SQL statements are evaluated and the database
* is not changed.
*
* Restrictions:
*
* <ul>
* <li> The application must ensure that the 1st parameter to sqlite3_exec()
*      is a valid and open [database connection].
* <li> The application must not close the [database connection] specified by
*      the 1st parameter to sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not modify the SQL statement text passed into
*      the 2nd parameter of sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not dereference the arrays or string pointers
*       passed as the 3rd and 4th callback parameters after it returns.
* </ul>
```

<a id="sym-610073"></a>

## sqlite3_initialize

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 1652 · prototype

```
SQLITE_API int sqlite3_initialize(void)
```

Комментарий исходника

```
* CAPI3REF: Initialize The SQLite Library
*
* ^The sqlite3_initialize() routine initializes the
* SQLite library.  ^The sqlite3_shutdown() routine
* deallocates any resources that were allocated by sqlite3_initialize().
* These routines are designed to aid in process initialization and
* shutdown on embedded systems.  Workstation applications using
* SQLite normally do not need to invoke either of these routines.
*
* A call to sqlite3_initialize() is an "effective" call if it is
* the first time sqlite3_initialize() is invoked during the lifetime of
* the process, or if it is the first time sqlite3_initialize() is invoked
* following a call to sqlite3_shutdown().  ^(Only an effective call
* of sqlite3_initialize() does any initialization.  All other calls
* are harmless no-ops.)^
*
* A call to sqlite3_shutdown() is an "effective" call if it is the first
* call to sqlite3_shutdown() since the last sqlite3_initialize().  ^(Only
* an effective call to sqlite3_shutdown() does any deinitialization.
* All other valid calls to sqlite3_shutdown() are harmless no-ops.)^
*
* The sqlite3_initialize() interface is threadsafe, but sqlite3_shutdown()
* is not.  The sqlite3_shutdown() interface must only be called from a
* single thread.  All open [database connections] must be closed and all
* other SQLite resources must be deallocated prior to invoking
* sqlite3_shutdown().
*
* Among other things, ^sqlite3_initialize() will invoke
* sqlite3_os_init().  Similarly, ^sqlite3_shutdown()
* will invoke sqlite3_os_end().
*
* ^The sqlite3_initialize() routine returns [SQLITE_OK] on success.
* ^If for some reason, sqlite3_initialize() is unable to initialize
* the library (perhaps it is unable to allocate a needed resource such
* as a mutex) it returns an [error code] other than [SQLITE_OK].
*
* ^The sqlite3_initialize() routine is called internally by many other
* SQLite interfaces so that an application usually does not need to
* invoke sqlite3_initialize() directly.  For example, [sqlite3_open()]
* calls sqlite3_initialize() so the SQLite library will be automatically
* initialized when [sqlite3_open()] is called if it has not be initialized
* already.  ^However, if SQLite is compiled with the [SQLITE_OMIT_AUTOINIT]
* compile-time option, then the automatic calls to sqlite3_initialize()
* are omitted and the application must call sqlite3_initialize() directly
* prior to using any other SQLite interface.  For maximum portability,
* it is recommended that applications always invoke sqlite3_initialize()
* directly prior to using any other SQLite interface.  Future releases
* of SQLite may require this.  In other words, the behavior exhibited
* when SQLite is compiled with [SQLITE_OMIT_AUTOINIT] might become the
* default behavior in some future release of SQLite.
*
* The sqlite3_os_init() routine does operating-system specific
* initialization of the SQLite library.  The sqlite3_os_end()
* routine undoes the effect of sqlite3_os_init().  Typical tasks
* performed by these routines include allocation or deallocation
* of static resources, initialization of global variables,
* setting up a default [sqlite3_vfs] module, or setting up
* a default configuration using [sqlite3_config()].
*
* The application should never invoke either sqlite3_os_init()
* or sqlite3_os_end() directly.  The application should only invoke
* sqlite3_initialize() and sqlite3_shutdown().  The sqlite3_os_init()
* interface is called automatically by sqlite3_initialize() and
* sqlite3_os_end() is called by sqlite3_shutdown().  Appropriate
* implementations for sqlite3_os_init() and sqlite3_os_end()
* are built into SQLite when it is compiled for Unix, Windows, or OS/2.
* When [custom builds | built for other platforms]
* (using the [SQLITE_OS_OTHER=1] compile-time
* option) the application must supply a suitable implementation for
* sqlite3_os_init() and sqlite3_os_end().  An application-supplied
* implementation of sqlite3_os_init() or sqlite3_os_end()
* must return [SQLITE_OK] on success and some other [error code] upon
* failure.
```

<a id="sym-610074"></a>

## sqlite3_shutdown

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 1653 · prototype

```
SQLITE_API int sqlite3_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610075"></a>

## sqlite3_os_init

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 1654 · prototype

```
SQLITE_API int sqlite3_os_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610076"></a>

## sqlite3_os_end

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 1655 · prototype

```
SQLITE_API int sqlite3_os_end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610077"></a>

## sqlite3_config

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 1691 · prototype

```
SQLITE_API int sqlite3_config(int,...)
```

Комментарий исходника

```
* CAPI3REF: Configuring The SQLite Library
*
* The sqlite3_config() interface is used to make global configuration
* changes to SQLite in order to tune SQLite to the specific needs of
* the application.  The default configuration is recommended for most
* applications and so this routine is usually not necessary.  It is
* provided to support rare applications with unusual needs.
*
* <b>The sqlite3_config() interface is not threadsafe. The application
* must ensure that no other SQLite interfaces are invoked by other
* threads while sqlite3_config() is running.</b>
*
* The first argument to sqlite3_config() is an integer
* [configuration option] that determines
* what property of SQLite is to be configured.  Subsequent arguments
* vary depending on the [configuration option]
* in the first argument.
*
* For most configuration options, the sqlite3_config() interface
* may only be invoked prior to library initialization using
* [sqlite3_initialize()] or after shutdown by [sqlite3_shutdown()].
* The exceptional configuration options that may be invoked at any time
* are called "anytime configuration options".
* ^If sqlite3_config() is called after [sqlite3_initialize()] and before
* [sqlite3_shutdown()] with a first argument that is not an anytime
* configuration option, then the sqlite3_config() call will return SQLITE_MISUSE.
* Note, however, that ^sqlite3_config() can be called as part of the
* implementation of an application-defined [sqlite3_os_init()].
*
* ^When a configuration option is set, sqlite3_config() returns [SQLITE_OK].
* ^If the option is unknown or SQLite is unable to set the option
* then this routine returns a non-zero [error code].
```

<a id="sym-610078"></a>

## sqlite3_db_config

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 1710 · prototype

```
SQLITE_API int sqlite3_db_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Configure database connections
* METHOD: sqlite3
*
* The sqlite3_db_config() interface is used to make configuration
* changes to a [database connection].  The interface is similar to
* [sqlite3_config()] except that the changes apply to a single
* [database connection] (specified in the first argument).
*
* The second argument to sqlite3_db_config(D,V,...)  is the
* [SQLITE_DBCONFIG_LOOKASIDE | configuration verb] - an integer code
* that indicates what aspect of the [database connection] is being configured.
* Subsequent arguments vary depending on the configuration verb.
*
* ^Calls to sqlite3_db_config() return SQLITE_OK if and only if
* the call is considered successful.
```

<a id="sym-610079"></a>

## sqlite3_extended_result_codes

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2552 · prototype

```
SQLITE_API int sqlite3_extended_result_codes(sqlite3 *,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extended Result Codes
* METHOD: sqlite3
*
* ^The sqlite3_extended_result_codes() routine enables or disables the
* [extended result codes] feature of SQLite. ^The extended result
* codes are disabled by default for historical compatibility.
```

<a id="sym-610080"></a>

## sqlite3_last_insert_rowid

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2614 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_last_insert_rowid(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Last Insert Rowid
* METHOD: sqlite3
*
* ^Each entry in most SQLite tables (except for [WITHOUT ROWID] tables)
* has a unique 64-bit signed
* integer key called the [ROWID | "rowid"]. ^The rowid is always available
* as an undeclared column named ROWID, OID, or _ROWID_ as long as those
* names are not also used by explicitly declared columns. ^If
* the table has a column of type [INTEGER PRIMARY KEY] then that column
* is another alias for the rowid.
*
* ^The sqlite3_last_insert_rowid(D) interface usually returns the [rowid] of
* the most recent successful [INSERT] into a rowid table or [virtual table]
* on database connection D. ^Inserts into [WITHOUT ROWID] tables are not
* recorded. ^If no successful [INSERT]s into rowid tables have ever occurred
* on the database connection D, then sqlite3_last_insert_rowid(D) returns
* zero.
*
* As well as being set automatically as rows are inserted into database
* tables, the value returned by this function may be set explicitly by
* [sqlite3_set_last_insert_rowid()]
*
* Some virtual table implementations may INSERT rows into rowid tables as
* part of committing a transaction (e.g. to flush data accumulated in memory
* to disk). In this case subsequent calls to this function return the rowid
* associated with these internal INSERT operations, which leads to
* unintuitive results. Virtual table implementations that do write to rowid
* tables in this way can avoid this problem by restoring the original
* rowid value using [sqlite3_set_last_insert_rowid()] before returning
* control to the user.
*
* ^(If an [INSERT] occurs within a trigger then this routine will
* return the [rowid] of the inserted row as long as the trigger is
* running. Once the trigger program ends, the value returned
* by this routine reverts to what it was before the trigger was fired.)^
*
* ^An [INSERT] that fails due to a constraint violation is not a
* successful [INSERT] and does not change the value returned by this
* routine.  ^Thus INSERT OR FAIL, INSERT OR IGNORE, INSERT OR ROLLBACK,
* and INSERT OR ABORT make no changes to the return value of this
* routine when their insertion fails.  ^(When INSERT OR REPLACE
* encounters a constraint violation, it does not fail.  The
* INSERT continues to completion after deleting rows that caused
* the constraint problem so INSERT OR REPLACE will always change
* the return value of this interface.)^
*
* ^For the purposes of this routine, an [INSERT] is considered to
* be successful even if it is subsequently rolled back.
*
* This function is accessible to SQL statements via the
* [last_insert_rowid() SQL function].
*
* If a separate thread performs a new [INSERT] on the same
* database connection while the [sqlite3_last_insert_rowid()]
* function is running and thus changes the last insert [rowid],
* then the value returned by [sqlite3_last_insert_rowid()] is
* unpredictable and might not equal either the old or the new
* last insert [rowid].
```

<a id="sym-610081"></a>

## sqlite3_set_last_insert_rowid

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2624 · prototype

```
SQLITE_API void sqlite3_set_last_insert_rowid(sqlite3 *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Set the Last Insert Rowid value.
* METHOD: sqlite3
*
* The sqlite3_set_last_insert_rowid(D, R) method allows the application to
* set the value returned by calling sqlite3_last_insert_rowid(D) to R
* without inserting a row into the database.
```

<a id="sym-610082"></a>

## sqlite3_changes

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2685 · prototype

```
SQLITE_API int sqlite3_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Count The Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the number of rows modified, inserted or
* deleted by the most recently completed INSERT, UPDATE or DELETE
* statement on the database connection specified by the only parameter.
* The two functions are identical except for the type of the return value
* and that if the number of rows modified by the most recent INSERT, UPDATE
* or DELETE is greater than the maximum value supported by type "int", then
* the return value of sqlite3_changes() is undefined. ^Executing any other
* type of SQL statement does not modify the value returned by these functions.
*
* ^Only changes made directly by the INSERT, UPDATE or DELETE statement are
* considered - auxiliary changes caused by [CREATE TRIGGER | triggers],
* [foreign key actions] or [REPLACE] constraint resolution are not counted.
*
* Changes to a view that are intercepted by
* [INSTEAD OF trigger | INSTEAD OF triggers] are not counted. ^The value
* returned by sqlite3_changes() immediately after an INSERT, UPDATE or
* DELETE statement run on a view is always zero. Only changes made to real
* tables are counted.
*
* Things are more complicated if the sqlite3_changes() function is
* executed while a trigger program is running. This may happen if the
* program uses the [changes() SQL function], or if some other callback
* function invokes sqlite3_changes() directly. Essentially:
*
* <ul>
*   <li> ^(Before entering a trigger program the value returned by
*        sqlite3_changes() function is saved. After the trigger program
*        has finished, the original value is restored.)^
*
*   <li> ^(Within a trigger program each INSERT, UPDATE and DELETE
*        statement sets the value returned by sqlite3_changes()
*        upon completion as normal. Of course, this value will not include
*        any changes performed by sub-triggers, as the sqlite3_changes()
*        value will be saved and restored after each sub-trigger has run.)^
* </ul>
*
* ^This means that if the changes() SQL function (or similar) is used
* by the first INSERT, UPDATE or DELETE statement within a trigger, it
* returns the value as set when the calling statement began executing.
* ^If it is used by the second or subsequent such statement within a trigger
* program, the value returned reflects the number of rows modified by the
* previous INSERT, UPDATE or DELETE statement within the same trigger.
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_changes()] is running then the value returned
* is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_total_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* </ul>
```

<a id="sym-610083"></a>

## sqlite3_changes64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2686 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_changes64(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610084"></a>

## sqlite3_total_changes

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2727 · prototype

```
SQLITE_API int sqlite3_total_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Total Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the total number of rows inserted, modified or
* deleted by all [INSERT], [UPDATE] or [DELETE] statements completed
* since the database connection was opened, including those executed as
* part of trigger programs. The two functions are identical except for the
* type of the return value and that if the number of rows modified by the
* connection exceeds the maximum value supported by type "int", then
* the return value of sqlite3_total_changes() is undefined. ^Executing
* any other type of SQL statement does not affect the value returned by
* sqlite3_total_changes().
*
* ^Changes made as part of [foreign key actions] are included in the
* count, but those made as part of REPLACE constraint resolution are
* not. ^Changes to a view that are intercepted by INSTEAD OF triggers
* are not counted.
*
* The [sqlite3_total_changes(D)] interface only reports the number
* of rows that changed due to SQL statement run against database
* connection D.  Any changes by other database connections are ignored.
* To detect changes against a database file from other database
* connections use the [PRAGMA data_version] command or the
* [SQLITE_FCNTL_DATA_VERSION] [file control].
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_total_changes()] is running then the value
* returned is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* <li> the [SQLITE_FCNTL_DATA_VERSION] [file control]
* </ul>
```

<a id="sym-610085"></a>

## sqlite3_total_changes64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2728 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_total_changes64(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610086"></a>

## sqlite3_interrupt

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2769 · prototype

```
SQLITE_API void sqlite3_interrupt(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Interrupt A Long-Running Query
* METHOD: sqlite3
*
* ^This function causes any pending database operation to abort and
* return at its earliest opportunity. This routine is typically
* called in response to a user action such as pressing "Cancel"
* or Ctrl-C where the user wants a long query operation to halt
* immediately.
*
* ^It is safe to call this routine from a thread different from the
* thread that is currently running the database operation.  But it
* is not safe to call this routine with a [database connection] that
* is closed or might close before sqlite3_interrupt() returns.
*
* ^If an SQL operation is very nearly finished at the time when
* sqlite3_interrupt() is called, then it might not have an opportunity
* to be interrupted and might continue to completion.
*
* ^An SQL operation that is interrupted will return [SQLITE_INTERRUPT].
* ^If the interrupted SQL operation is an INSERT, UPDATE, or DELETE
* that is inside an explicit transaction, then the entire transaction
* will be rolled back automatically.
*
* ^The sqlite3_interrupt(D) call is in effect until all currently running
* SQL statements on [database connection] D complete.  ^Any new SQL statements
* that are started after the sqlite3_interrupt() call and before the
* running statement count reaches zero are interrupted as if they had been
* running prior to the sqlite3_interrupt() call.  ^New SQL statements
* that are started after the running statement count reaches zero are
* not effected by the sqlite3_interrupt().
* ^A call to sqlite3_interrupt(D) that occurs when there are no running
* SQL statements is a no-op and has no effect on SQL statements
* that are started after the sqlite3_interrupt() call returns.
*
* ^The [sqlite3_is_interrupted(D)] interface can be used to determine whether
* or not an interrupt is currently in effect for [database connection] D.
* It returns 1 if an interrupt is currently in effect, or 0 otherwise.
```

<a id="sym-610087"></a>

## sqlite3_is_interrupted

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2770 · prototype

```
SQLITE_API int sqlite3_is_interrupted(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610088"></a>

## sqlite3_complete

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2805 · prototype

```
SQLITE_API int sqlite3_complete(const char * sql)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Is Complete
*
* These routines are useful during command-line input to determine if the
* currently entered text seems to form a complete SQL statement or
* if additional input is needed before sending the text into
* SQLite for parsing.  ^These routines return 1 if the input string
* appears to be a complete SQL statement.  ^A statement is judged to be
* complete if it ends with a semicolon token and is not a prefix of a
* well-formed CREATE TRIGGER statement.  ^Semicolons that are embedded within
* string literals or quoted identifier names or comments are not
* independent tokens (they are part of the token in which they are
* embedded) and thus do not count as a statement terminator.  ^Whitespace
* and comments that follow the final semicolon are ignored.
*
* ^These routines return 0 if the statement is incomplete.  ^If a
* memory allocation fails, then SQLITE_NOMEM is returned.
*
* ^These routines do not parse the SQL statements thus
* will not detect syntactically incorrect SQL.
*
* ^(If SQLite has not been initialized using [sqlite3_initialize()] prior
* to invoking sqlite3_complete16() then sqlite3_initialize() is invoked
* automatically by sqlite3_complete16().  If that initialization fails,
* then the return value from sqlite3_complete16() will be non-zero
* regardless of whether or not the input SQL is complete.)^
*
* The input to [sqlite3_complete()] must be a zero-terminated
* UTF-8 string.
*
* The input to [sqlite3_complete16()] must be a zero-terminated
* UTF-16 string in native byte order.
```

<a id="sym-610089"></a>

## sqlite3_complete16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2806 · prototype

```
SQLITE_API int sqlite3_complete16(const void * sql)
```

Реализация для этой записи пока не установлена.

<a id="sym-610090"></a>

## sqlite3_busy_handler

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2867 · prototype

```
SQLITE_API int sqlite3_busy_handler(sqlite3 *,int (*)(void *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Register A Callback To Handle SQLITE_BUSY Errors
* KEYWORDS: {busy-handler callback} {busy handler}
* METHOD: sqlite3
*
* ^The sqlite3_busy_handler(D,X,P) routine sets a callback function X
* that might be invoked with argument P whenever
* an attempt is made to access a database table associated with
* [database connection] D when another thread
* or process has the table locked.
* The sqlite3_busy_handler() interface is used to implement
* [sqlite3_busy_timeout()] and [PRAGMA busy_timeout].
*
* ^If the busy callback is NULL, then [SQLITE_BUSY]
* is returned immediately upon encountering the lock.  ^If the busy callback
* is not NULL, then the callback might be invoked with two arguments.
*
* ^The first argument to the busy handler is a copy of the void* pointer which
* is the third argument to sqlite3_busy_handler().  ^The second argument to
* the busy handler callback is the number of times that the busy handler has
* been invoked previously for the same locking event.  ^If the
* busy callback returns 0, then no additional attempts are made to
* access the database and [SQLITE_BUSY] is returned
* to the application.
* ^If the callback returns non-zero, then another attempt
* is made to access the database and the cycle repeats.
*
* The presence of a busy handler does not guarantee that it will be invoked
* when there is lock contention. ^If SQLite determines that invoking the busy
* handler could result in a deadlock, it will go ahead and return [SQLITE_BUSY]
* to the application instead of invoking the
* busy handler.
* Consider a scenario where one process is holding a read lock that
* it is trying to promote to a reserved lock and
* a second process is holding a reserved lock that it is trying
* to promote to an exclusive lock.  The first process cannot proceed
* because it is blocked by the second and the second process cannot
* proceed because it is blocked by the first.  If both processes
* invoke the busy handlers, neither will make any progress.  Therefore,
* SQLite returns [SQLITE_BUSY] for the first process, hoping that this
* will induce the first process to release its read lock and allow
* the second process to proceed.
*
* ^The default busy callback is NULL.
*
* ^(There can only be a single busy handler defined for each
* [database connection].  Setting a new busy handler clears any
* previously set handler.)^  ^Note that calling [sqlite3_busy_timeout()]
* or evaluating [PRAGMA busy_timeout=N] will change the
* busy handler and thus clear any previously set busy handler.
*
* The busy callback should not take any actions which modify the
* database connection that invoked the busy handler.  In other words,
* the busy handler is not reentrant.  Any such actions
* result in undefined behavior.
*
* A busy handler must not close the database connection
* or [prepared statement] that invoked the busy handler.
```

<a id="sym-610091"></a>

## sqlite3_busy_timeout

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2890 · prototype

```
SQLITE_API int sqlite3_busy_timeout(sqlite3 *,int ms)
```

Комментарий исходника

```
* CAPI3REF: Set A Busy Timeout
* METHOD: sqlite3
*
* ^This routine sets a [sqlite3_busy_handler | busy handler] that sleeps
* for a specified amount of time when a table is locked.  ^The handler
* will sleep multiple times until at least "ms" milliseconds of sleeping
* have accumulated.  ^After at least "ms" milliseconds of sleeping,
* the handler returns 0 which causes [sqlite3_step()] to return
* [SQLITE_BUSY].
*
* ^Calling this routine with an argument less than or equal to zero
* turns off all busy handlers.
*
* ^(There can only be a single busy handler for a particular
* [database connection] at any given moment.  If another busy handler
* was defined  (using [sqlite3_busy_handler()]) prior to calling
* this routine, that other busy handler is cleared.)^
*
* See also:  [PRAGMA busy_timeout]
```

<a id="sym-610092"></a>

## sqlite3_get_table

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2965 · prototype

```
SQLITE_API int sqlite3_get_table(sqlite3 * db,const char * zSql,char *** pazResult,int * pnRow,int * pnColumn,char ** pzErrmsg)
```

Комментарий исходника

```
* CAPI3REF: Convenience Routines For Running Queries
* METHOD: sqlite3
*
* This is a legacy interface that is preserved for backwards compatibility.
* Use of this interface is not recommended.
*
* Definition: A <b>result table</b> is memory data structure created by the
* [sqlite3_get_table()] interface.  A result table records the
* complete query results from one or more queries.
*
* The table conceptually has a number of rows and columns.  But
* these numbers are not part of the result table itself.  These
* numbers are obtained separately.  Let N be the number of rows
* and M be the number of columns.
*
* A result table is an array of pointers to zero-terminated UTF-8 strings.
* There are (N+1)*M elements in the array.  The first M pointers point
* to zero-terminated strings that  contain the names of the columns.
* The remaining entries all point to query results.  NULL values result
* in NULL pointers.  All other values are in their UTF-8 zero-terminated
* string representation as returned by [sqlite3_column_text()].
*
* A result table might consist of one or more memory allocations.
* It is not safe to pass a result table directly to [sqlite3_free()].
* A result table should be deallocated using [sqlite3_free_table()].
*
* ^(As an example of the result table format, suppose a query result
* is as follows:
*
* <blockquote><pre>
*        Name        | Age
*        -----------------------
*        Alice       | 43
*        Bob         | 28
*        Cindy       | 21
* </pre></blockquote>
*
* There are two columns (M==2) and three rows (N==3).  Thus the
* result table has 8 entries.  Suppose the result table is stored
* in an array named azResult.  Then azResult holds this content:
*
* <blockquote><pre>
*        azResult&#91;0] = "Name";
*        azResult&#91;1] = "Age";
*        azResult&#91;2] = "Alice";
*        azResult&#91;3] = "43";
*        azResult&#91;4] = "Bob";
*        azResult&#91;5] = "28";
*        azResult&#91;6] = "Cindy";
*        azResult&#91;7] = "21";
* </pre></blockquote>)^
*
* ^The sqlite3_get_table() function evaluates one or more
* semicolon-separated SQL statements in the zero-terminated UTF-8
* string of its 2nd parameter and returns a result table to the
* pointer given in its 3rd parameter.
*
* After the application has finished with the result from sqlite3_get_table(),
* it must pass the result table pointer to sqlite3_free_table() in order to
* release the memory that was malloced.  Because of the way the
* [sqlite3_malloc()] happens within sqlite3_get_table(), the calling
* function must not try to call [sqlite3_free()] directly.  Only
* [sqlite3_free_table()] is able to release the memory properly and safely.
*
* The sqlite3_get_table() interface is implemented as a wrapper around
* [sqlite3_exec()].  The sqlite3_get_table() routine does not have access
* to any internal data structures of SQLite.  It uses only the public
* interface defined here.  As a consequence, errors that occur in the
* wrapper layer outside of the internal [sqlite3_exec()] call are not
* reflected in subsequent calls to [sqlite3_errcode()] or
* [sqlite3_errmsg()].
```

<a id="sym-610093"></a>

## sqlite3_free_table

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 2973 · prototype

```
SQLITE_API void sqlite3_free_table(char ** result)
```

Реализация для этой записи пока не установлена.

<a id="sym-610094"></a>

## sqlite3_mprintf

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3015 · prototype

```
SQLITE_API char * sqlite3_mprintf(const char *,...)
```

Комментарий исходника

```
* CAPI3REF: Formatted String Printing Functions
*
* These routines are work-alikes of the "printf()" family of functions
* from the standard C library.
* These routines understand most of the common formatting options from
* the standard library printf()
* plus some additional non-standard formats ([%q], [%Q], [%w], and [%z]).
* See the [built-in printf()] documentation for details.
*
* ^The sqlite3_mprintf() and sqlite3_vmprintf() routines write their
* results into memory obtained from [sqlite3_malloc64()].
* The strings returned by these two routines should be
* released by [sqlite3_free()].  ^Both routines return a
* NULL pointer if [sqlite3_malloc64()] is unable to allocate enough
* memory to hold the resulting string.
*
* ^(The sqlite3_snprintf() routine is similar to "snprintf()" from
* the standard C library.  The result is written into the
* buffer supplied as the second parameter whose size is given by
* the first parameter. Note that the order of the
* first two parameters is reversed from snprintf().)^  This is an
* historical accident that cannot be fixed without breaking
* backwards compatibility.  ^(Note also that sqlite3_snprintf()
* returns a pointer to its buffer instead of the number of
* characters actually written into the buffer.)^  We admit that
* the number of characters written would be a more useful return
* value but we cannot change the implementation of sqlite3_snprintf()
* now without breaking compatibility.
*
* ^As long as the buffer size is greater than zero, sqlite3_snprintf()
* guarantees that the buffer is always zero-terminated.  ^The first
* parameter "n" is the total size of the buffer, including space for
* the zero terminator.  So the longest string that can be completely
* written will be n-1 characters.
*
* ^The sqlite3_vsnprintf() routine is a varargs version of sqlite3_snprintf().
*
* See also:  [built-in printf()], [printf() SQL function]
```

<a id="sym-610095"></a>

## sqlite3_vmprintf

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3016 · prototype

```
SQLITE_API char * sqlite3_vmprintf(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-610096"></a>

## sqlite3_snprintf

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3017 · prototype

```
SQLITE_API char * sqlite3_snprintf(int,char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-610097"></a>

## sqlite3_vsnprintf

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3018 · prototype

```
SQLITE_API char * sqlite3_vsnprintf(int,char *,const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-610098"></a>

## sqlite3_malloc

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3095 · prototype

```
SQLITE_API void * sqlite3_malloc(int)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocation Subsystem
*
* The SQLite core uses these three routines for all of its own
* internal memory allocation needs. "Core" in the previous sentence
* does not include operating-system specific [VFS] implementation.  The
* Windows VFS uses native malloc() and free() for some operations.
*
* ^The sqlite3_malloc() routine returns a pointer to a block
* of memory at least N bytes in length, where N is the parameter.
* ^If sqlite3_malloc() is unable to obtain sufficient free
* memory, it returns a NULL pointer.  ^If the parameter N to
* sqlite3_malloc() is zero or negative then sqlite3_malloc() returns
* a NULL pointer.
*
* ^The sqlite3_malloc64(N) routine works just like
* sqlite3_malloc(N) except that N is an unsigned 64-bit integer instead
* of a signed 32-bit integer.
*
* ^Calling sqlite3_free() with a pointer previously returned
* by sqlite3_malloc() or sqlite3_realloc() releases that memory so
* that it might be reused.  ^The sqlite3_free() routine is
* a no-op if is called with a NULL pointer.  Passing a NULL pointer
* to sqlite3_free() is harmless.  After being freed, memory
* should neither be read nor written.  Even reading previously freed
* memory might result in a segmentation fault or other severe error.
* Memory corruption, a segmentation fault, or other severe error
* might result if sqlite3_free() is called with a non-NULL pointer that
* was not obtained from sqlite3_malloc() or sqlite3_realloc().
*
* ^The sqlite3_realloc(X,N) interface attempts to resize a
* prior memory allocation X to be at least N bytes.
* ^If the X parameter to sqlite3_realloc(X,N)
* is a NULL pointer then its behavior is identical to calling
* sqlite3_malloc(N).
* ^If the N parameter to sqlite3_realloc(X,N) is zero or
* negative then the behavior is exactly the same as calling
* sqlite3_free(X).
* ^sqlite3_realloc(X,N) returns a pointer to a memory allocation
* of at least N bytes in size or NULL if insufficient memory is available.
* ^If M is the size of the prior allocation, then min(N,M) bytes
* of the prior allocation are copied into the beginning of buffer returned
* by sqlite3_realloc(X,N) and the prior allocation is freed.
* ^If sqlite3_realloc(X,N) returns NULL and N is positive, then the
* prior allocation is not freed.
*
* ^The sqlite3_realloc64(X,N) interfaces works the same as
* sqlite3_realloc(X,N) except that N is a 64-bit unsigned integer instead
* of a 32-bit signed integer.
*
* ^If X is a memory allocation previously obtained from sqlite3_malloc(),
* sqlite3_malloc64(), sqlite3_realloc(), or sqlite3_realloc64(), then
* sqlite3_msize(X) returns the size of that memory allocation in bytes.
* ^The value returned by sqlite3_msize(X) might be larger than the number
* of bytes requested when X was allocated.  ^If X is a NULL pointer then
* sqlite3_msize(X) returns zero.  If X points to something that is not
* the beginning of memory allocation, or if it points to a formerly
* valid memory allocation that has now been freed, then the behavior
* of sqlite3_msize(X) is undefined and possibly harmful.
*
* ^The memory returned by sqlite3_malloc(), sqlite3_realloc(),
* sqlite3_malloc64(), and sqlite3_realloc64()
* is always aligned to at least an 8 byte boundary, or to a
* 4 byte boundary if the [SQLITE_4_BYTE_ALIGNED_MALLOC] compile-time
* option is used.
*
* The pointer arguments to [sqlite3_free()] and [sqlite3_realloc()]
* must be either NULL or else pointers obtained from a prior
* invocation of [sqlite3_malloc()] or [sqlite3_realloc()] that have
* not yet been released.
*
* The application must not read or write any part of
* a block of memory after it has been released using
* [sqlite3_free()] or [sqlite3_realloc()].
```

<a id="sym-610099"></a>

## sqlite3_malloc64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3096 · prototype

```
SQLITE_API void * sqlite3_malloc64(sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610100"></a>

## sqlite3_realloc

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3097 · prototype

```
SQLITE_API void * sqlite3_realloc(void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610101"></a>

## sqlite3_realloc64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3098 · prototype

```
SQLITE_API void * sqlite3_realloc64(void *,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610102"></a>

## sqlite3_free

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3099 · prototype

```
SQLITE_API void sqlite3_free(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610103"></a>

## sqlite3_msize

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3100 · prototype

```
SQLITE_API sqlite3_uint64 sqlite3_msize(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610104"></a>

## sqlite3_memory_used

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3125 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_used(void)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocator Statistics
*
* SQLite provides these two interfaces for reporting on the status
* of the [sqlite3_malloc()], [sqlite3_free()], and [sqlite3_realloc()]
* routines, which form the built-in memory allocation subsystem.
*
* ^The [sqlite3_memory_used()] routine returns the number of bytes
* of memory currently outstanding (malloced but not freed).
* ^The [sqlite3_memory_highwater()] routine returns the maximum
* value of [sqlite3_memory_used()] since the high-water mark
* was last reset.  ^The values returned by [sqlite3_memory_used()] and
* [sqlite3_memory_highwater()] include any overhead
* added by SQLite in its implementation of [sqlite3_malloc()],
* but not overhead added by the any underlying system library
* routines that [sqlite3_malloc()] may call.
*
* ^The memory high-water mark is reset to the current value of
* [sqlite3_memory_used()] if and only if the parameter to
* [sqlite3_memory_highwater()] is true.  ^The value returned
* by [sqlite3_memory_highwater(1)] is the high-water mark
* prior to the reset.
```

<a id="sym-610105"></a>

## sqlite3_memory_highwater

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3126 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_highwater(int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-610106"></a>

## sqlite3_randomness

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3149 · prototype

```
SQLITE_API void sqlite3_randomness(int N,void * P)
```

Комментарий исходника

```
* CAPI3REF: Pseudo-Random Number Generator
*
* SQLite contains a high-quality pseudo-random number generator (PRNG) used to
* select random [ROWID | ROWIDs] when inserting new records into a table that
* already uses the largest possible [ROWID].  The PRNG is also used for
* the built-in random() and randomblob() SQL functions.  This interface allows
* applications to access the same PRNG for other purposes.
*
* ^A call to this routine stores N bytes of randomness into buffer P.
* ^The P parameter can be a NULL pointer.
*
* ^If this routine has not been previously called or if the previous
* call had N less than one or a NULL pointer for P, then the PRNG is
* seeded using randomness obtained from the xRandomness method of
* the default [sqlite3_vfs] object.
* ^If the previous call to this routine had an N of 1 or more and a
* non-NULL P then the pseudo-randomness is generated
* internally and without recourse to the [sqlite3_vfs] xRandomness
* method.
```

<a id="sym-610107"></a>

## sqlite3_set_authorizer

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3240 · prototype

```
SQLITE_API int sqlite3_set_authorizer(sqlite3 *,int (* xAuth)(void *,int,const char *,const char *,const char *,const char *),void * pUserData)
```

Комментарий исходника

```
* CAPI3REF: Compile-Time Authorization Callbacks
* METHOD: sqlite3
* KEYWORDS: {authorizer callback}
*
* ^This routine registers an authorizer callback with a particular
* [database connection], supplied in the first argument.
* ^The authorizer callback is invoked as SQL statements are being compiled
* by [sqlite3_prepare()] or its variants [sqlite3_prepare_v2()],
* [sqlite3_prepare_v3()], [sqlite3_prepare16()], [sqlite3_prepare16_v2()],
* and [sqlite3_prepare16_v3()].  ^At various
* points during the compilation process, as logic is being created
* to perform various actions, the authorizer callback is invoked to
* see if those actions are allowed.  ^The authorizer callback should
* return [SQLITE_OK] to allow the action, [SQLITE_IGNORE] to disallow the
* specific action but allow the SQL statement to continue to be
* compiled, or [SQLITE_DENY] to cause the entire SQL statement to be
* rejected with an error.  ^If the authorizer callback returns
* any value other than [SQLITE_IGNORE], [SQLITE_OK], or [SQLITE_DENY]
* then the [sqlite3_prepare_v2()] or equivalent call that triggered
* the authorizer will fail with an error message.
*
* When the callback returns [SQLITE_OK], that means the operation
* requested is ok.  ^When the callback returns [SQLITE_DENY], the
* [sqlite3_prepare_v2()] or equivalent call that triggered the
* authorizer will fail with an error message explaining that
* access is denied.
*
* ^The first parameter to the authorizer callback is a copy of the third
* parameter to the sqlite3_set_authorizer() interface. ^The second parameter
* to the callback is an integer [SQLITE_COPY | action code] that specifies
* the particular action to be authorized. ^The third through sixth parameters
* to the callback are either NULL pointers or zero-terminated strings
* that contain additional details about the action to be authorized.
* Applications must always be prepared to encounter a NULL pointer in any
* of the third through the sixth parameters of the authorization callback.
*
* ^If the action code is [SQLITE_READ]
* and the callback returns [SQLITE_IGNORE] then the
* [prepared statement] statement is constructed to substitute
* a NULL value in place of the table column that would have
* been read if [SQLITE_OK] had been returned.  The [SQLITE_IGNORE]
* return can be used to deny an untrusted user access to individual
* columns of a table.
* ^When a table is referenced by a [SELECT] but no column values are
* extracted from that table (for example in a query like
* "SELECT count(*) FROM tab") then the [SQLITE_READ] authorizer callback
* is invoked once for that table with a column name that is an empty string.
* ^If the action code is [SQLITE_DELETE] and the callback returns
* [SQLITE_IGNORE] then the [DELETE] operation proceeds but the
* [truncate optimization] is disabled and all rows are deleted individually.
*
* An authorizer is used when [sqlite3_prepare | preparing]
* SQL statements from an untrusted source, to ensure that the SQL statements
* do not try to access data they are not allowed to see, or that they do not
* try to execute malicious statements that damage the database.  For
* example, an application may allow a user to enter arbitrary
* SQL queries for evaluation by a database.  But the application does
* not want the user to be able to make arbitrary changes to the
* database.  An authorizer could then be put in place while the
* user-entered SQL is being [sqlite3_prepare | prepared] that
* disallows everything except [SELECT] statements.
*
* Applications that need to process SQL from untrusted sources
* might also consider lowering resource limits using [sqlite3_limit()]
* and limiting database size using the [max_page_count] [PRAGMA]
* in addition to using an authorizer.
*
* ^(Only a single authorizer can be in place on a database connection
* at a time.  Each call to sqlite3_set_authorizer overrides the
* previous call.)^  ^Disable the authorizer by installing a NULL callback.
* The authorizer is disabled by default.
*
* The authorizer callback must not do anything that will modify
* the database connection that invoked the authorizer callback.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^When [sqlite3_prepare_v2()] is used to prepare a statement, the
* statement might be re-prepared during [sqlite3_step()] due to a
* schema change.  Hence, the application should ensure that the
* correct authorizer callback remains in place during the [sqlite3_step()].
*
* ^Note that the authorizer callback is invoked only during
* [sqlite3_prepare()] or its variants.  Authorization is not
* performed during statement evaluation in [sqlite3_step()], unless
* as stated in the previous paragraph, sqlite3_step() invokes
* sqlite3_prepare_v2() to reprepare a statement after a schema change.
```

<a id="sym-610108"></a>

## sqlite3_trace

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3348 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_trace(sqlite3 *,void (* xTrace)(void *,const char *),void *)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Tracing And Profiling Functions
* DEPRECATED
*
* These routines are deprecated. Use the [sqlite3_trace_v2()] interface
* instead of the routines described here.
*
* These routines register callback functions that can be used for
* tracing and profiling the execution of SQL statements.
*
* ^The callback function registered by sqlite3_trace() is invoked at
* various times when an SQL statement is being run by [sqlite3_step()].
* ^The sqlite3_trace() callback is invoked with a UTF-8 rendering of the
* SQL statement text as the statement first begins executing.
* ^(Additional sqlite3_trace() callbacks might occur
* as each triggered subprogram is entered.  The callbacks for triggers
* contain a UTF-8 SQL comment that identifies the trigger.)^
*
* The [SQLITE_TRACE_SIZE_LIMIT] compile-time option can be used to limit
* the length of [bound parameter] expansion in the output of sqlite3_trace().
*
* ^The callback function registered by sqlite3_profile() is invoked
* as each SQL statement finishes.  ^The profile callback contains
* the original statement text and an estimate of wall-clock time
* of how long that statement took to run.  ^The profile callback
* time is in units of nanoseconds, however the current implementation
* is only capable of millisecond resolution so the six least significant
* digits in the time are meaningless.  Future versions of SQLite
* might provide greater resolution on the profiler callback.  Invoking
* either [sqlite3_trace()] or [sqlite3_trace_v2()] will cancel the
* profile callback.
```

<a id="sym-610109"></a>

## sqlite3_profile

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3350 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_profile(sqlite3 *,void (* xProfile)(void *,const char *,sqlite3_uint64),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610110"></a>

## sqlite3_trace_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3441 · prototype

```
SQLITE_API int sqlite3_trace_v2(sqlite3 *,unsigned uMask,int (* xCallback)(unsigned,void *,void *,void *),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: SQL Trace Hook
* METHOD: sqlite3
*
* ^The sqlite3_trace_v2(D,M,X,P) interface registers a trace callback
* function X against [database connection] D, using property mask M
* and context pointer P.  ^If the X callback is
* NULL or if the M mask is zero, then tracing is disabled.  The
* M argument should be the bitwise OR-ed combination of
* zero or more [SQLITE_TRACE] constants.
*
* ^Each call to either sqlite3_trace(D,X,P) or sqlite3_trace_v2(D,M,X,P)
* overrides (cancels) all prior calls to sqlite3_trace(D,X,P) or
* sqlite3_trace_v2(D,M,X,P) for the [database connection] D.  Each
* database connection may have at most one trace callback.
*
* ^The X callback is invoked whenever any of the events identified by
* mask M occur.  ^The integer return value from the callback is currently
* ignored, though this may change in future releases.  Callback
* implementations should return zero to ensure future compatibility.
*
* ^A trace callback is invoked with four arguments: callback(T,C,P,X).
* ^The T argument is one of the [SQLITE_TRACE]
* constants to indicate why the callback was invoked.
* ^The C argument is a copy of the context pointer.
* The P and X arguments are pointers whose meanings depend on T.
*
* The sqlite3_trace_v2() interface is intended to replace the legacy
* interfaces [sqlite3_trace()] and [sqlite3_profile()], both of which
* are deprecated.
```

<a id="sym-610111"></a>

## sqlite3_progress_handler

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3487 · prototype

```
SQLITE_API void sqlite3_progress_handler(sqlite3 *,int,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Query Progress Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_progress_handler(D,N,X,P) interface causes the callback
* function X to be invoked periodically during long running calls to
* [sqlite3_step()] and [sqlite3_prepare()] and similar for
* database connection D.  An example use for this
* interface is to keep a GUI updated during a large query.
*
* ^The parameter P is passed through as the only parameter to the
* callback function X.  ^The parameter N is the approximate number of
* [virtual machine instructions] that are evaluated between successive
* invocations of the callback X.  ^If N is less than one then the progress
* handler is disabled.
*
* ^Only a single progress handler may be defined at one time per
* [database connection]; setting a new progress handler cancels the
* old one.  ^Setting parameter X to NULL disables the progress handler.
* ^The progress handler is also disabled by setting N to a value less
* than 1.
*
* ^If the progress callback returns non-zero, the operation is
* interrupted.  This feature can be used to implement a
* "Cancel" button on a GUI progress dialog box.
*
* The progress handler callback must not do anything that will modify
* the database connection that invoked the progress handler.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* The progress handler callback would originally only be invoked from the
* bytecode engine.  It still might be invoked during [sqlite3_prepare()]
* and similar because those routines might force a reparse of the schema
* which involves running the bytecode engine.  However, beginning with
* SQLite version 3.41.0, the progress handler callback might also be
* invoked directly from [sqlite3_prepare()] while analyzing and generating
* code for complex queries.
```

<a id="sym-610112"></a>

## sqlite3_open

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3767 · prototype

```
SQLITE_API int sqlite3_open(const char * filename,sqlite3 ** ppDb)
```

Комментарий исходника

```
**
** [[OPEN_NOFOLLOW]] ^(<dt>[SQLITE_OPEN_NOFOLLOW]</dt>
** <dd>The database filename is not allowed to contain a symbolic link</dd>
** </dl>)^
**
** If the 3rd parameter to sqlite3_open_v2() is not one of the
** required combinations shown above optionally combined with other
** [SQLITE_OPEN_READONLY | SQLITE_OPEN_* bits]
** then the behavior is undefined.  Historic versions of SQLite
** have silently ignored surplus bits in the flags parameter to
** sqlite3_open_v2(), however that behavior might not be carried through
** into future versions of SQLite and so applications should not rely
** upon it.  Note in particular that the SQLITE_OPEN_EXCLUSIVE flag is a no-op
** for sqlite3_open_v2().  The SQLITE_OPEN_EXCLUSIVE does *not* cause
** the open to fail if the database already exists.  The SQLITE_OPEN_EXCLUSIVE
** flag is intended for use by the [sqlite3_vfs|VFS interface] only, and not
** by sqlite3_open_v2().
**
** ^The fourth parameter to sqlite3_open_v2() is the name of the
** [sqlite3_vfs] object that defines the operating system interface that
** the new database connection should use.  ^If the fourth parameter is
** a NULL pointer then the default [sqlite3_vfs] object is used.
**
** ^If the filename is ":memory:", then a private, temporary in-memory database
** is created for the connection.  ^This in-memory database will vanish when
** the database connection is closed.  Future versions of SQLite might
** make use of additional special filenames that begin with the ":" character.
** It is recommended that when a database filename actually does begin with
** a ":" character you should prefix the filename with a pathname such as
** "./" to avoid ambiguity.
**
** ^If the filename is an empty string, then a private, temporary
** on-disk database will be created.  ^This private database will be
** automatically deleted as soon as the database connection is closed.
**
** [[URI filenames in sqlite3_open()]] <h3>URI Filenames</h3>
**
** ^If [URI filename] interpretation is enabled, and the filename argument
** begins with "file:", then the filename is interpreted as a URI. ^URI
** filename interpretation is enabled if the [SQLITE_OPEN_URI] flag is
** set in the third argument to sqlite3_open_v2(), or if it has
** been enabled globally using the [SQLITE_CONFIG_URI] option with the
** [sqlite3_config()] method or by the [SQLITE_USE_URI] compile-time option.
** URI filename interpretation is turned off
** by default, but future releases of SQLite might enable URI filename
** interpretation by default.  See "[URI filenames]" for additional
** information.
**
** URI filenames are parsed according to RFC 3986. ^If the URI contains an
** authority, then it must be either an empty string or the string
** "localhost". ^If the authority is not an empty string or "localhost", an
** error is returned to the caller. ^The fragment component of a URI, if
** present, is ignored.
**
** ^SQLite uses the path component of the URI as the name of the disk file
** which contains the database. ^If the path begins with a '/' character,
** then it is interpreted as an absolute path. ^If the path does not begin
** with a '/' (meaning that the authority section is omitted from the URI)
** then the path is interpreted as a relative path.
** ^(On windows, the first component of an absolute path
** is a drive specification (e.g. "C:").)^
**
** [[core URI query parameters]]
** The query component of a URI may contain parameters that are interpreted
** either by SQLite itself, or by a [VFS | custom VFS implementation].
** SQLite and its built-in [VFSes] interpret the
** following query parameters:
**
** <ul>
**   <li> <b>vfs</b>: ^The "vfs" parameter may be used to specify the name of
**     a VFS object that provides the operating system interface that should
**     be used to access the database file on disk. ^If this option is set to
**     an empty string the default VFS object is used. ^Specifying an unknown
**     VFS is an error. ^If sqlite3_open_v2() is used and the vfs option is
**     present, then the VFS specified by the option takes precedence over
**     the value passed as the fourth parameter to sqlite3_open_v2().
**
**   <li> <b>mode</b>: ^(The mode parameter may be set to either "ro", "rw",
**     "rwc", or "memory". Attempting to set it to any other value is
**     an error)^.
**     ^If "ro" is specified, then the database is opened for read-only
**     access, just as if the [SQLITE_OPEN_READONLY] flag had been set in the
**     third argument to sqlite3_open_v2(). ^If the mode option is set to
**     "rw", then the database is opened for read-write (but not create)
**     access, as if SQLITE_OPEN_READWRITE (but not SQLITE_OPEN_CREATE) had
**     been set. ^Value "rwc" is equivalent to setting both
**     SQLITE_OPEN_READWRITE and SQLITE_OPEN_CREATE.  ^If the mode option is
**     set to "memory" then a pure [in-memory database] that never reads
**     or writes from disk is used. ^It is an error to specify a value for
**     the mode parameter that is less restrictive than that specified by
**     the flags passed in the third parameter to sqlite3_open_v2().
**
**   <li> <b>cache</b>: ^The cache parameter may be set to either "shared" or
**     "private". ^Setting it to "shared" is equivalent to setting the
**     SQLITE_OPEN_SHAREDCACHE bit in the flags argument passed to
**     sqlite3_open_v2(). ^Setting the cache parameter to "private" is
**     equivalent to setting the SQLITE_OPEN_PRIVATECACHE bit.
**     ^If sqlite3_open_v2() is used and the "cache" parameter is present in
**     a URI filename, its value overrides any behavior requested by setting
**     SQLITE_OPEN_PRIVATECACHE or SQLITE_OPEN_SHAREDCACHE flag.
**
**  <li> <b>psow</b>: ^The psow parameter indicates whether or not the
**     [powersafe overwrite] property does or does not apply to the
**     storage media on which the database file resides.
**
**  <li> <b>nolock</b>: ^The nolock parameter is a boolean query parameter
**     which if set disables file locking in rollback journal modes.  This
**     is useful for accessing a database on a filesystem that does not
**     support locking.  Caution:  Database corruption might result if two
**     or more processes write to the same database and any one of those
**     processes uses nolock=1.
**
**  <li> <b>immutable</b>: ^The immutable parameter is a boolean query
**     parameter that indicates that the database file is stored on
**     read-only media.  ^When immutable is set, SQLite assumes that the
**     database file cannot be changed, even by a process with higher
**     privilege, and so the database is opened read-only and all locking
**     and change detection is disabled.  Caution: Setting the immutable
**     property on a database file that does in fact change can result
**     in incorrect query results and/or [SQLITE_CORRUPT] errors.
**     See also: [SQLITE_IOCAP_IMMUTABLE].
**
** </ul>
**
** ^Specifying an unknown parameter in the query component of a URI is not an
** error.  Future versions of SQLite might understand additional query
** parameters.  See "[query parameters with special meaning to SQLite]" for
** additional information.
**
** [[URI filename examples]] <h3>URI filename examples</h3>
**
** <table border="1" align=center cellpadding=5>
** <tr><th> URI filenames <th> Results
** <tr><td> file:data.db <td>
**          Open the file "data.db" in the current directory.
** <tr><td> file:/home/fred/data.db<br>
**          file:///home/fred/data.db <br>
**          file://localhost/home/fred/data.db <br> <td>
**          Open the database file "/home/fred/data.db".
** <tr><td> file://darkstar/home/fred/data.db <td>
**          An error. "darkstar" is not a recognized authority.
** <tr><td style="white-space:nowrap">
**          file:///C:/Documents%20and%20Settings/fred/Desktop/data.db
**     <td> Windows only: Open the file "data.db" on fred's desktop on drive
**          C:. Note that the %20 escaping in this example is not strictly
**          necessary - space characters can be used literally
**          in URI filenames.
** <tr><td> file:data.db?mode=ro&cache=private <td>
**          Open file "data.db" in the current directory for read-only access.
**          Regardless of whether or not shared-cache mode is enabled by
**          default, use a private cache.
** <tr><td> file:/home/fred/data.db?vfs=unix-dotfile <td>
**          Open file "/home/fred/data.db". Use the special VFS "unix-dotfile"
**          that uses dot-files in place of posix advisory locking.
** <tr><td> file:data.db?mode=readonly <td>
**          An error. "readonly" is not a valid option for the "mode" parameter.
**          Use "ro" instead:  "file:data.db?mode=ro".
** </table>
**
** ^URI hexadecimal escape sequences (%HH) are supported within the path and
** query components of a URI. A hexadecimal escape sequence consists of a
** percent sign - "%" - followed by exactly two hexadecimal digits
** specifying an octet value. ^Before the path or query components of a
** URI filename are interpreted, they are encoded using UTF-8 and all
** hexadecimal escape sequences replaced by a single byte containing the
** corresponding octet. If this process generates an invalid UTF-8 encoding,
** the results are undefined.
**
** <b>Note to Windows users:</b>  The encoding used for the filename argument
** of sqlite3_open() and sqlite3_open_v2() must be UTF-8, not whatever
** codepage is currently defined.  Filenames containing international
** characters must be converted to UTF-8 prior to passing them into
** sqlite3_open() or sqlite3_open_v2().
**
** <b>Note to Windows Runtime users:</b>  The temporary directory must be set
** prior to calling sqlite3_open() or sqlite3_open_v2().  Otherwise, various
** features that require the use of temporary files may fail.
**
** See also: [sqlite3_temp_directory]
*/
```

<a id="sym-610113"></a>

## sqlite3_open16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3771 · prototype

```
SQLITE_API int sqlite3_open16(const void * filename,sqlite3 ** ppDb)
```

Реализация для этой записи пока не установлена.

<a id="sym-610114"></a>

## sqlite3_open_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3775 · prototype

```
SQLITE_API int sqlite3_open_v2(const char * filename,sqlite3 ** ppDb,int flags,const char * zVfs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610115"></a>

## sqlite3_uri_parameter

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3848 · prototype

```
SQLITE_API const char * sqlite3_uri_parameter(sqlite3_filename z,const char * zParam)
```

Комментарий исходника

```
* CAPI3REF: Obtain Values For URI Parameters
*
* These are utility routines, useful to [VFS|custom VFS implementations],
* that check if a database file was a URI that contained a specific query
* parameter, and if so obtains the value of that query parameter.
*
* The first parameter to these interfaces (hereafter referred to
* as F) must be one of:
* <ul>
* <li> A database filename pointer created by the SQLite core and
* passed into the xOpen() method of a VFS implementation, or
* <li> A filename obtained from [sqlite3_db_filename()], or
* <li> A new filename constructed using [sqlite3_create_filename()].
* </ul>
* If the F parameter is not one of the above, then the behavior is
* undefined and probably undesirable.  Older versions of SQLite were
* more tolerant of invalid F parameters than newer versions.
*
* If F is a suitable filename (as described in the previous paragraph)
* and if P is the name of the query parameter, then
* sqlite3_uri_parameter(F,P) returns the value of the P
* parameter if it exists or a NULL pointer if P does not appear as a
* query parameter on F.  If P is a query parameter of F and it
* has no explicit value, then sqlite3_uri_parameter(F,P) returns
* a pointer to an empty string.
*
* The sqlite3_uri_boolean(F,P,B) routine assumes that P is a boolean
* parameter and returns true (1) or false (0) according to the value
* of P.  The sqlite3_uri_boolean(F,P,B) routine returns true (1) if the
* value of query parameter P is one of "yes", "true", or "on" in any
* case or if the value begins with a non-zero number.  The
* sqlite3_uri_boolean(F,P,B) routines returns false (0) if the value of
* query parameter P is one of "no", "false", or "off" in any case or
* if the value begins with a numeric zero.  If P is not a query
* parameter on F or if the value of P does not match any of the
* above, then sqlite3_uri_boolean(F,P,B) returns (B!=0).
*
* The sqlite3_uri_int64(F,P,D) routine converts the value of P into a
* 64-bit signed integer and returns that integer, or D if P does not
* exist.  If the value of P is something other than an integer, then
* zero is returned.
*
* The sqlite3_uri_key(F,N) returns a pointer to the name (not
* the value) of the N-th query parameter for filename F, or a NULL
* pointer if N is less than zero or greater than the number of query
* parameters minus 1.  The N value is zero-based so N should be 0 to obtain
* the name of the first query parameter, 1 for the second parameter, and
* so forth.
*
* If F is a NULL pointer, then sqlite3_uri_parameter(F,P) returns NULL and
* sqlite3_uri_boolean(F,P,B) returns B.  If F is not a NULL pointer and
* is not a database file pathname pointer that the SQLite core passed
* into the xOpen VFS method, then the behavior of this routine is undefined
* and probably undesirable.
*
* Beginning with SQLite [version 3.31.0] ([dateof:3.31.0]) the input F
* parameter can also be the name of a rollback journal file or WAL file
* in addition to the main database file.  Prior to version 3.31.0, these
* routines would only work if F was the name of the main database file.
* When the F parameter is the name of the rollback journal or WAL file,
* it has access to all the same query parameters as were found on the
* main database file.
*
* See the [URI filename] documentation for additional information.
```

<a id="sym-610116"></a>

## sqlite3_uri_boolean

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3849 · prototype

```
SQLITE_API int sqlite3_uri_boolean(sqlite3_filename z,const char * zParam,int bDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-610117"></a>

## sqlite3_uri_int64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3850 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_uri_int64(sqlite3_filename,const char *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610118"></a>

## sqlite3_uri_key

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3851 · prototype

```
SQLITE_API const char * sqlite3_uri_key(sqlite3_filename z,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-610119"></a>

## sqlite3_filename_database

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3880 · prototype

```
SQLITE_API const char * sqlite3_filename_database(sqlite3_filename)
```

Комментарий исходника

```
* CAPI3REF:  Translate filenames
*
* These routines are available to [VFS|custom VFS implementations] for
* translating filenames between the main database file, the journal file,
* and the WAL file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, then sqlite3_filename_database(F)
* returns the name of the corresponding database file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, or if F is a database filename
* obtained from [sqlite3_db_filename()], then sqlite3_filename_journal(F)
* returns the name of the corresponding rollback journal file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* that was passed by the SQLite core into the VFS, or if F is a database
* filename obtained from [sqlite3_db_filename()], then
* sqlite3_filename_wal(F) returns the name of the corresponding
* WAL file.
*
* In all of the above, if F is not the name of a database, journal or WAL
* filename passed into the VFS from the SQLite core and F is not the
* return value from [sqlite3_db_filename()], then the result is
* undefined and is likely a memory access violation.
```

<a id="sym-610120"></a>

## sqlite3_filename_journal

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3881 · prototype

```
SQLITE_API const char * sqlite3_filename_journal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-610121"></a>

## sqlite3_filename_wal

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3882 · prototype

```
SQLITE_API const char * sqlite3_filename_wal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-610122"></a>

## sqlite3_database_file_object

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3901 · prototype

```
SQLITE_API sqlite3_file * sqlite3_database_file_object(const char *)
```

Комментарий исходника

```
* CAPI3REF:  Database File Corresponding To A Journal
*
* ^If X is the name of a rollback or WAL-mode journal file that is
* passed into the xOpen method of [sqlite3_vfs], then
* sqlite3_database_file_object(X) returns a pointer to the [sqlite3_file]
* object that represents the main database file.
*
* This routine is intended for use in custom [VFS] implementations
* only.  It is not a general-purpose interface.
* The argument sqlite3_file_object(X) must be a filename pointer that
* has been passed into [sqlite3_vfs].xOpen method where the
* flags parameter to xOpen contains one of the bits
* [SQLITE_OPEN_MAIN_JOURNAL] or [SQLITE_OPEN_WAL].  Any other use
* of this routine results in undefined and probably undesirable
* behavior.
```

<a id="sym-610123"></a>

## sqlite3_create_filename

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3948 · prototype

```
SQLITE_API sqlite3_filename sqlite3_create_filename(const char * zDatabase,const char * zJournal,const char * zWal,int nParam,const char ** azParam)
```

Комментарий исходника

```
* CAPI3REF: Create and Destroy VFS Filenames
*
* These interfaces are provided for use by [VFS shim] implementations and
* are not useful outside of that context.
*
* The sqlite3_create_filename(D,J,W,N,P) allocates memory to hold a version of
* database filename D with corresponding journal file J and WAL file W and
* with N URI parameters key/values pairs in the array P.  The result from
* sqlite3_create_filename(D,J,W,N,P) is a pointer to a database filename that
* is safe to pass to routines like:
* <ul>
* <li> [sqlite3_uri_parameter()],
* <li> [sqlite3_uri_boolean()],
* <li> [sqlite3_uri_int64()],
* <li> [sqlite3_uri_key()],
* <li> [sqlite3_filename_database()],
* <li> [sqlite3_filename_journal()], or
* <li> [sqlite3_filename_wal()].
* </ul>
* If a memory allocation error occurs, sqlite3_create_filename() might
* return a NULL pointer.  The memory obtained from sqlite3_create_filename(X)
* must be released by a corresponding call to sqlite3_free_filename(Y).
*
* The P parameter in sqlite3_create_filename(D,J,W,N,P) should be an array
* of 2*N pointers to strings.  Each pair of pointers in this array corresponds
* to a key and value for a query parameter.  The P parameter may be a NULL
* pointer if N is zero.  None of the 2*N pointers in the P array may be
* NULL pointers and key pointers should not be empty strings.
* None of the D, J, or W parameters to sqlite3_create_filename(D,J,W,N,P) may
* be NULL pointers, though they can be empty strings.
*
* The sqlite3_free_filename(Y) routine releases a memory allocation
* previously obtained from sqlite3_create_filename().  Invoking
* sqlite3_free_filename(Y) where Y is a NULL pointer is a harmless no-op.
*
* If the Y parameter to sqlite3_free_filename(Y) is anything other
* than a NULL pointer or a pointer previously acquired from
* sqlite3_create_filename(), then bad things such as heap
* corruption or segfaults may occur. The value Y should not be
* used again after sqlite3_free_filename(Y) has been called.  This means
* that if the [sqlite3_vfs.xOpen()] method of a VFS has been called using Y,
* then the corresponding [sqlite3_module.xClose() method should also be
* invoked prior to calling sqlite3_free_filename(Y).
```

<a id="sym-610124"></a>

## sqlite3_free_filename

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 3955 · prototype

```
SQLITE_API void sqlite3_free_filename(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-610125"></a>

## sqlite3_errcode

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4020 · prototype

```
SQLITE_API int sqlite3_errcode(sqlite3 * db)
```

Комментарий исходника

```
* CAPI3REF: Error Codes And Messages
* METHOD: sqlite3
*
* ^If the most recent sqlite3_* API call associated with
* [database connection] D failed, then the sqlite3_errcode(D) interface
* returns the numeric [result code] or [extended result code] for that
* API call.
* ^The sqlite3_extended_errcode()
* interface is the same except that it always returns the
* [extended result code] even when extended result codes are
* disabled.
*
* The values returned by sqlite3_errcode() and/or
* sqlite3_extended_errcode() might change with each API call.
* Except, there are some interfaces that are guaranteed to never
* change the value of the error code.  The error-code preserving
* interfaces include the following:
*
* <ul>
* <li> sqlite3_errcode()
* <li> sqlite3_extended_errcode()
* <li> sqlite3_errmsg()
* <li> sqlite3_errmsg16()
* <li> sqlite3_error_offset()
* </ul>
*
* ^The sqlite3_errmsg() and sqlite3_errmsg16() return English-language
* text that describes the error, as either UTF-8 or UTF-16 respectively,
* or NULL if no error message is available.
* (See how SQLite handles [invalid UTF] for exceptions to this rule.)
* ^(Memory to hold the error message string is managed internally.
* The application does not need to worry about freeing the result.
* However, the error string might be overwritten or deallocated by
* subsequent calls to other SQLite interface functions.)^
*
* ^The sqlite3_errstr(E) interface returns the English-language text
* that describes the [result code] E, as UTF-8, or NULL if E is not an
* result code for which a text error message is available.
* ^(Memory to hold the error message string is managed internally
* and must not be freed by the application)^.
*
* ^If the most recent error references a specific token in the input
* SQL, the sqlite3_error_offset() interface returns the byte offset
* of the start of that token.  ^The byte offset returned by
* sqlite3_error_offset() assumes that the input SQL is UTF8.
* ^If the most recent error does not reference a specific token in the input
* SQL, then the sqlite3_error_offset() function returns -1.
*
* When the serialized [threading mode] is in use, it might be the
* case that a second error occurs on a separate thread in between
* the time of the first error and the call to these interfaces.
* When that happens, the second error will be reported since these
* interfaces always report the most recent result.  To avoid
* this, each thread can obtain exclusive use of the [database connection] D
* by invoking [sqlite3_mutex_enter]([sqlite3_db_mutex](D)) before beginning
* to use D and invoking [sqlite3_mutex_leave]([sqlite3_db_mutex](D)) after
* all calls to the interfaces listed here are completed.
*
* If an interface fails with SQLITE_MISUSE, that means the interface
* was invoked incorrectly by the application.  In that case, the
* error code and message may or may not be set.
```

<a id="sym-610126"></a>

## sqlite3_extended_errcode

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4021 · prototype

```
SQLITE_API int sqlite3_extended_errcode(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-610127"></a>

## sqlite3_errmsg

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4022 · prototype

```
SQLITE_API const char * sqlite3_errmsg(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610128"></a>

## sqlite3_errmsg16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4023 · prototype

```
SQLITE_API const void * sqlite3_errmsg16(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610129"></a>

## sqlite3_errstr

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4024 · prototype

```
SQLITE_API const char * sqlite3_errstr(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610130"></a>

## sqlite3_error_offset

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4025 · prototype

```
SQLITE_API int sqlite3_error_offset(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-610131"></a>

## sqlite3_limit

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4093 · prototype

```
SQLITE_API int sqlite3_limit(sqlite3 *,int id,int newVal)
```

Комментарий исходника

```
* CAPI3REF: Run-time Limits
* METHOD: sqlite3
*
* ^(This interface allows the size of various constructs to be limited
* on a connection by connection basis.  The first parameter is the
* [database connection] whose limit is to be set or queried.  The
* second parameter is one of the [limit categories] that define a
* class of constructs to be size limited.  The third parameter is the
* new limit for that construct.)^
*
* ^If the new limit is a negative number, the limit is unchanged.
* ^(For each limit category SQLITE_LIMIT_<i>NAME</i> there is a
* [limits | hard upper bound]
* set at compile-time by a C preprocessor macro called
* [limits | SQLITE_MAX_<i>NAME</i>].
* (The "_LIMIT_" in the name is changed to "_MAX_".))^
* ^Attempts to increase a limit above its hard upper bound are
* silently truncated to the hard upper bound.
*
* ^Regardless of whether or not the limit was changed, the
* [sqlite3_limit()] interface returns the prior value of the limit.
* ^Hence, to find the current value of a limit without changing it,
* simply invoke this interface with the third parameter set to -1.
*
* Run-time limits are intended for use in applications that manage
* both their own internal database and also databases that are controlled
* by untrusted external sources.  An example application might be a
* web browser that has its own databases for storing history and
* separate databases controlled by JavaScript applications downloaded
* off the Internet.  The internal databases can be given the
* large, default limits.  Databases managed by external sources can
* be given much smaller limits designed to prevent a denial of service
* attack.  Developers might also want to use the [sqlite3_set_authorizer()]
* interface to further control untrusted SQL.  The size of the database
* created by an untrusted script can be contained using the
* [max_page_count] [PRAGMA].
*
* New run-time limit categories may be added in future releases.
```

<a id="sym-610132"></a>

## sqlite3_prepare

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4307 · prototype

```
SQLITE_API int sqlite3_prepare(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Комментарий исходника

```
* CAPI3REF: Compiling An SQL Statement
* KEYWORDS: {SQL statement compiler}
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_stmt
*
* To execute an SQL statement, it must first be compiled into a byte-code
* program using one of these routines.  Or, in other words, these routines
* are constructors for the [prepared statement] object.
*
* The preferred routine to use is [sqlite3_prepare_v2()].  The
* [sqlite3_prepare()] interface is legacy and should be avoided.
* [sqlite3_prepare_v3()] has an extra "prepFlags" option that is used
* for special purposes.
*
* The use of the UTF-8 interfaces is preferred, as SQLite currently
* does all parsing using UTF-8.  The UTF-16 interfaces are provided
* as a convenience.  The UTF-16 interfaces work by converting the
* input text into UTF-8, then invoking the corresponding UTF-8 interface.
*
* The first argument, "db", is a [database connection] obtained from a
* prior successful call to [sqlite3_open()], [sqlite3_open_v2()] or
* [sqlite3_open16()].  The database connection must not have been closed.
*
* The second argument, "zSql", is the statement to be compiled, encoded
* as either UTF-8 or UTF-16.  The sqlite3_prepare(), sqlite3_prepare_v2(),
* and sqlite3_prepare_v3()
* interfaces use UTF-8, and sqlite3_prepare16(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() use UTF-16.
*
* ^If the nByte argument is negative, then zSql is read up to the
* first zero terminator. ^If nByte is positive, then it is the maximum
* number of bytes read from zSql.  When nByte is positive, zSql is read
* up to the first zero terminator or until the nByte bytes have been read,
* whichever comes first.  ^If nByte is zero, then no prepared
* statement is generated.
* If the caller knows that the supplied string is nul-terminated, then
* there is a small performance advantage to passing an nByte parameter that
* is the number of bytes in the input string <i>including</i>
* the nul-terminator.
* Note that nByte measure the length of the input in bytes, not
* characters, even for the UTF-16 interfaces.
*
* ^If pzTail is not NULL then *pzTail is made to point to the first byte
* past the end of the first SQL statement in zSql.  These routines only
* compile the first statement in zSql, so *pzTail is left pointing to
* what remains uncompiled.
*
* ^*ppStmt is left pointing to a compiled [prepared statement] that can be
* executed using [sqlite3_step()].  ^If there is an error, *ppStmt is set
* to NULL.  ^If the input text contains no SQL (if the input is an empty
* string or a comment) then *ppStmt is set to NULL.
* The calling procedure is responsible for deleting the compiled
* SQL statement using [sqlite3_finalize()] after it has finished with it.
* ppStmt may not be NULL.
*
* ^On success, the sqlite3_prepare() family of routines return [SQLITE_OK];
* otherwise an [error code] is returned.
*
* The sqlite3_prepare_v2(), sqlite3_prepare_v3(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() interfaces are recommended for all new programs.
* The older interfaces (sqlite3_prepare() and sqlite3_prepare16())
* are retained for backwards compatibility, but their use is discouraged.
* ^In the "vX" interfaces, the prepared statement
* that is returned (the [sqlite3_stmt] object) contains a copy of the
* original SQL text. This causes the [sqlite3_step()] interface to
* behave differently in three ways:
*
* <ol>
* <li>
* ^If the database schema changes, instead of returning [SQLITE_SCHEMA] as it
* always used to do, [sqlite3_step()] will automatically recompile the SQL
* statement and try to run it again. As many as [SQLITE_MAX_SCHEMA_RETRY]
* retries will occur before sqlite3_step() gives up and returns an error.
* </li>
*
* <li>
* ^When an error occurs, [sqlite3_step()] will return one of the detailed
* [error codes] or [extended error codes].  ^The legacy behavior was that
* [sqlite3_step()] would only return a generic [SQLITE_ERROR] result code
* and the application would have to make a second call to [sqlite3_reset()]
* in order to find the underlying cause of the problem. With the "v2" prepare
* interfaces, the underlying reason for the error is returned immediately.
* </li>
*
* <li>
* ^If the specific value bound to a [parameter | host parameter] in the
* WHERE clause might influence the choice of query plan for a statement,
* then the statement will be automatically recompiled, as if there had been
* a schema change, on the first [sqlite3_step()] call following any change
* to the [sqlite3_bind_text | bindings] of that [parameter].
* ^The specific value of a WHERE-clause [parameter] might influence the
* choice of query plan if the parameter is the left-hand side of a [LIKE]
* or [GLOB] operator or if the parameter is compared to an indexed column
* and the [SQLITE_ENABLE_STAT4] compile-time option is enabled.
* </li>
* </ol>
*
* <p>^sqlite3_prepare_v3() differs from sqlite3_prepare_v2() only in having
* the extra prepFlags parameter, which is a bit array consisting of zero or
* more of the [SQLITE_PREPARE_PERSISTENT|SQLITE_PREPARE_*] flags.  ^The
* sqlite3_prepare_v2() interface works exactly the same as
* sqlite3_prepare_v3() with a zero prepFlags parameter.
```

<a id="sym-610133"></a>

## sqlite3_prepare_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4314 · prototype

```
SQLITE_API int sqlite3_prepare_v2(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-610134"></a>

## sqlite3_prepare_v3

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4321 · prototype

```
SQLITE_API int sqlite3_prepare_v3(sqlite3 * db,const char * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-610135"></a>

## sqlite3_prepare16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4329 · prototype

```
SQLITE_API int sqlite3_prepare16(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-610136"></a>

## sqlite3_prepare16_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4336 · prototype

```
SQLITE_API int sqlite3_prepare16_v2(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-610137"></a>

## sqlite3_prepare16_v3

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4343 · prototype

```
SQLITE_API int sqlite3_prepare16_v3(sqlite3 * db,const void * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-610138"></a>

## sqlite3_sql

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4393 · prototype

```
SQLITE_API const char * sqlite3_sql(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Retrieving Statement SQL
* METHOD: sqlite3_stmt
*
* ^The sqlite3_sql(P) interface returns a pointer to a copy of the UTF-8
* SQL text used to create [prepared statement] P if P was
* created by [sqlite3_prepare_v2()], [sqlite3_prepare_v3()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
* ^The sqlite3_expanded_sql(P) interface returns a pointer to a UTF-8
* string containing the SQL text of prepared statement P with
* [bound parameters] expanded.
* ^The sqlite3_normalized_sql(P) interface returns a pointer to a UTF-8
* string containing the normalized SQL text of prepared statement P.  The
* semantics used to normalize a SQL statement are unspecified and subject
* to change.  At a minimum, literal values will be replaced with suitable
* placeholders.
*
* ^(For example, if a prepared statement is created using the SQL
* text "SELECT $abc,:xyz" and if parameter $abc is bound to integer 2345
* and parameter :xyz is unbound, then sqlite3_sql() will return
* the original string, "SELECT $abc,:xyz" but sqlite3_expanded_sql()
* will return "SELECT 2345,NULL".)^
*
* ^The sqlite3_expanded_sql() interface returns NULL if insufficient memory
* is available to hold the result, or if the result would exceed the
* the maximum string length determined by the [SQLITE_LIMIT_LENGTH].
*
* ^The [SQLITE_TRACE_SIZE_LIMIT] compile-time option limits the size of
* bound parameter expansions.  ^The [SQLITE_OMIT_TRACE] compile-time
* option causes sqlite3_expanded_sql() to always return NULL.
*
* ^The strings returned by sqlite3_sql(P) and sqlite3_normalized_sql(P)
* are managed by SQLite and are automatically freed when the prepared
* statement is finalized.
* ^The string returned by sqlite3_expanded_sql(P), on the other hand,
* is obtained from [sqlite3_malloc()] and must be freed by the application
* by passing it to [sqlite3_free()].
*
* ^The sqlite3_normalized_sql() interface is only available if
* the [SQLITE_ENABLE_NORMALIZE] compile-time option is defined.
```

<a id="sym-610139"></a>

## sqlite3_expanded_sql

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4394 · prototype

```
SQLITE_API char * sqlite3_expanded_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-610140"></a>

## sqlite3_normalized_sql

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4396 · prototype

```
SQLITE_API const char * sqlite3_normalized_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-610141"></a>

## sqlite3_stmt_readonly

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4446 · prototype

```
SQLITE_API int sqlite3_stmt_readonly(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Writes The Database
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_readonly(X) interface returns true (non-zero) if
* and only if the [prepared statement] X makes no direct changes to
* the content of the database file.
*
* Note that [application-defined SQL functions] or
* [virtual tables] might change the database indirectly as a side effect.
* ^(For example, if an application defines a function "eval()" that
* calls [sqlite3_exec()], then the following SQL statement would
* change the database file through side-effects:
*
* <blockquote><pre>
*    SELECT eval('DELETE FROM t1') FROM t2;
* </pre></blockquote>
*
* But because the [SELECT] statement does not change the database file
* directly, sqlite3_stmt_readonly() would still return true.)^
*
* ^Transaction control statements such as [BEGIN], [COMMIT], [ROLLBACK],
* [SAVEPOINT], and [RELEASE] cause sqlite3_stmt_readonly() to return true,
* since the statements themselves do not actually modify the database but
* rather they control the timing of when other statements modify the
* database.  ^The [ATTACH] and [DETACH] statements also cause
* sqlite3_stmt_readonly() to return true since, while those statements
* change the configuration of a database connection, they do not make
* changes to the content of the database files on disk.
* ^The sqlite3_stmt_readonly() interface returns true for [BEGIN] since
* [BEGIN] merely sets internal flags, but the [BEGIN|BEGIN IMMEDIATE] and
* [BEGIN|BEGIN EXCLUSIVE] commands do touch the database and so
* sqlite3_stmt_readonly() returns false for those commands.
*
* ^This routine returns false if there is any possibility that the
* statement might change the database file.  ^A false return does
* not guarantee that the statement will change the database file.
* ^For example, an UPDATE statement might have a WHERE clause that
* makes it a no-op, but the sqlite3_stmt_readonly() result would still
* be false.  ^Similarly, a CREATE TABLE IF NOT EXISTS statement is a
* read-only no-op if the table already exists, but
* sqlite3_stmt_readonly() still returns false for such a statement.
*
* ^If prepared statement X is an [EXPLAIN] or [EXPLAIN QUERY PLAN]
* statement, then sqlite3_stmt_readonly(X) returns the same value as
* if the EXPLAIN or EXPLAIN QUERY PLAN prefix were omitted.
```

<a id="sym-610142"></a>

## sqlite3_stmt_isexplain

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4458 · prototype

```
SQLITE_API int sqlite3_stmt_isexplain(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Query The EXPLAIN Setting For A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_isexplain(S) interface returns 1 if the
* prepared statement S is an EXPLAIN statement, or 2 if the
* statement S is an EXPLAIN QUERY PLAN.
* ^The sqlite3_stmt_isexplain(S) interface returns 0 if S is
* an ordinary statement or a NULL pointer.
```

<a id="sym-610143"></a>

## sqlite3_stmt_explain

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4493 · prototype

```
SQLITE_API int sqlite3_stmt_explain(sqlite3_stmt * pStmt,int eMode)
```

Комментарий исходника

```
* CAPI3REF: Change The EXPLAIN Setting For A Prepared Statement
* METHOD: sqlite3_stmt
*
* The sqlite3_stmt_explain(S,E) interface changes the EXPLAIN
* setting for [prepared statement] S.  If E is zero, then S becomes
* a normal prepared statement.  If E is 1, then S behaves as if
* its SQL text began with "[EXPLAIN]".  If E is 2, then S behaves as if
* its SQL text began with "[EXPLAIN QUERY PLAN]".
*
* Calling sqlite3_stmt_explain(S,E) might cause S to be reprepared.
* SQLite tries to avoid a reprepare, but a reprepare might be necessary
* on the first transition into EXPLAIN or EXPLAIN QUERY PLAN mode.
*
* Because of the potential need to reprepare, a call to
* sqlite3_stmt_explain(S,E) will fail with SQLITE_ERROR if S cannot be
* reprepared because it was created using [sqlite3_prepare()] instead of
* the newer [sqlite3_prepare_v2()] or [sqlite3_prepare_v3()] interfaces and
* hence has no saved SQL text with which to reprepare.
*
* Changing the explain setting for a prepared statement does not change
* the original SQL text for the statement.  Hence, if the SQL text originally
* began with EXPLAIN or EXPLAIN QUERY PLAN, but sqlite3_stmt_explain(S,0)
* is called to convert the statement into an ordinary statement, the EXPLAIN
* or EXPLAIN QUERY PLAN keywords will still appear in the sqlite3_sql(S)
* output, even though the statement now acts like a normal SQL statement.
*
* This routine returns SQLITE_OK if the explain mode is successfully
* changed, or an error code if the explain mode could not be changed.
* The explain mode cannot be changed while a statement is active.
* Hence, it is good practice to call [sqlite3_reset(S)]
* immediately prior to calling sqlite3_stmt_explain(S,E).
```

<a id="sym-610144"></a>

## sqlite3_stmt_busy

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4514 · prototype

```
SQLITE_API int sqlite3_stmt_busy(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Determine If A Prepared Statement Has Been Reset
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_busy(S) interface returns true (non-zero) if the
* [prepared statement] S has been stepped at least once using
* [sqlite3_step(S)] but has neither run to completion (returned
* [SQLITE_DONE] from [sqlite3_step(S)]) nor
* been reset using [sqlite3_reset(S)].  ^The sqlite3_stmt_busy(S)
* interface returns false if S is a NULL pointer.  If S is not a
* NULL pointer and is not a pointer to a valid [prepared statement]
* object, then the behavior is undefined and probably undesirable.
*
* This interface can be used in combination [sqlite3_next_stmt()]
* to locate all prepared statements associated with a database
* connection that are in need of being reset.  This can be used,
* for example, in diagnostic routines to search for prepared
* statements that are holding a transaction open.
```

<a id="sym-610145"></a>

## sqlite3_bind_blob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4714 · prototype

```
SQLITE_API int sqlite3_bind_blob(sqlite3_stmt *,int,const void *,int n,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Binding Values To Prepared Statements
* KEYWORDS: {host parameter} {host parameters} {host parameter name}
* KEYWORDS: {SQL parameter} {SQL parameters} {parameter binding}
* METHOD: sqlite3_stmt
*
* ^(In the SQL statement text input to [sqlite3_prepare_v2()] and its variants,
* literals may be replaced by a [parameter] that matches one of following
* templates:
*
* <ul>
* <li>  ?
* <li>  ?NNN
* <li>  :VVV
* <li>  @VVV
* <li>  $VVV
* </ul>
*
* In the templates above, NNN represents an integer literal,
* and VVV represents an alphanumeric identifier.)^  ^The values of these
* parameters (also called "host parameter names" or "SQL parameters")
* can be set using the sqlite3_bind_*() routines defined here.
*
* ^The first argument to the sqlite3_bind_*() routines is always
* a pointer to the [sqlite3_stmt] object returned from
* [sqlite3_prepare_v2()] or its variants.
*
* ^The second argument is the index of the SQL parameter to be set.
* ^The leftmost SQL parameter has an index of 1.  ^When the same named
* SQL parameter is used more than once, second and subsequent
* occurrences have the same index as the first occurrence.
* ^The index for named parameters can be looked up using the
* [sqlite3_bind_parameter_index()] API if desired.  ^The index
* for "?NNN" parameters is the value of NNN.
* ^The NNN value must be between 1 and the [sqlite3_limit()]
* parameter [SQLITE_LIMIT_VARIABLE_NUMBER] (default value: 32766).
*
* ^The third argument is the value to bind to the parameter.
* ^If the third parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* or sqlite3_bind_blob() is a NULL pointer then the fourth parameter
* is ignored and the end result is the same as sqlite3_bind_null().
* ^If the third parameter to sqlite3_bind_text() is not NULL, then
* it should be a pointer to well-formed UTF8 text.
* ^If the third parameter to sqlite3_bind_text16() is not NULL, then
* it should be a pointer to well-formed UTF16 text.
* ^If the third parameter to sqlite3_bind_text64() is not NULL, then
* it should be a pointer to a well-formed unicode string that is
* either UTF8 if the sixth parameter is SQLITE_UTF8, or UTF16
* otherwise.
*
* [[byte-order determination rules]] ^The byte-order of
* UTF16 input text is determined by the byte-order mark (BOM, U+FEFF)
* found in first character, which is removed, or in the absence of a BOM
* the byte order is the native byte order of the host
* machine for sqlite3_bind_text16() or the byte order specified in
* the 6th parameter for sqlite3_bind_text64().)^
* ^If UTF16 input text contains invalid unicode
* characters, then SQLite might change those invalid characters
* into the unicode replacement character: U+FFFD.
*
* ^(In those routines that have a fourth argument, its value is the
* number of bytes in the parameter.  To be clear: the value is the
* number of <u>bytes</u> in the value, not the number of characters.)^
* ^If the fourth parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* is negative, then the length of the string is
* the number of bytes up to the first zero terminator.
* If the fourth parameter to sqlite3_bind_blob() is negative, then
* the behavior is undefined.
* If a non-negative fourth parameter is provided to sqlite3_bind_text()
* or sqlite3_bind_text16() or sqlite3_bind_text64() then
* that parameter must be the byte offset
* where the NUL terminator would occur assuming the string were NUL
* terminated.  If any NUL characters occurs at byte offsets less than
* the value of the fourth parameter then the resulting string value will
* contain embedded NULs.  The result of expressions involving strings
* with embedded NULs is undefined.
*
* ^The fifth argument to the BLOB and string binding interfaces controls
* or indicates the lifetime of the object referenced by the third parameter.
* These three options exist:
* ^ (1) A destructor to dispose of the BLOB or string after SQLite has finished
* with it may be passed. ^It is called to dispose of the BLOB or string even
* if the call to the bind API fails, except the destructor is not called if
* the third parameter is a NULL pointer or the fourth parameter is negative.
* ^ (2) The special constant, [SQLITE_STATIC], may be passed to indicate that
* the application remains responsible for disposing of the object. ^In this
* case, the object and the provided pointer to it must remain valid until
* either the prepared statement is finalized or the same SQL parameter is
* bound to something else, whichever occurs sooner.
* ^ (3) The constant, [SQLITE_TRANSIENT], may be passed to indicate that the
* object is to be copied prior to the return from sqlite3_bind_*(). ^The
* object and pointer to it must remain valid until then. ^SQLite will then
* manage the lifetime of its private copy.
*
* ^The sixth argument to sqlite3_bind_text64() must be one of
* [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE]
* to specify the encoding of the text in the third parameter.  If
* the sixth argument to sqlite3_bind_text64() is not one of the
* allowed values shown above, or if the text encoding is different
* from the encoding specified by the sixth parameter, then the behavior
* is undefined.
*
* ^The sqlite3_bind_zeroblob() routine binds a BLOB of length N that
* is filled with zeroes.  ^A zeroblob uses a fixed amount of memory
* (just an integer to hold its size) while it is being processed.
* Zeroblobs are intended to serve as placeholders for BLOBs whose
* content is later written using
* [sqlite3_blob_open | incremental BLOB I/O] routines.
* ^A negative value for the zeroblob results in a zero-length BLOB.
*
* ^The sqlite3_bind_pointer(S,I,P,T,D) routine causes the I-th parameter in
* [prepared statement] S to have an SQL value of NULL, but to also be
* associated with the pointer P of type T.  ^D is either a NULL pointer or
* a pointer to a destructor function for P. ^SQLite will invoke the
* destructor D with a single argument of P when it is finished using
* P.  The T parameter should be a static string, preferably a string
* literal. The sqlite3_bind_pointer() routine is part of the
* [pointer passing interface] added for SQLite 3.20.0.
*
* ^If any of the sqlite3_bind_*() routines are called with a NULL pointer
* for the [prepared statement] or with a prepared statement for which
* [sqlite3_step()] has been called more recently than [sqlite3_reset()],
* then the call will return [SQLITE_MISUSE].  If any sqlite3_bind_()
* routine is passed a [prepared statement] that has been finalized, the
* result is undefined and probably harmful.
*
* ^Bindings are not cleared by the [sqlite3_reset()] routine.
* ^Unbound parameters are interpreted as NULL.
*
* ^The sqlite3_bind_* routines return [SQLITE_OK] on success or an
* [error code] if anything goes wrong.
* ^[SQLITE_TOOBIG] might be returned if the size of a string or BLOB
* exceeds limits imposed by [sqlite3_limit]([SQLITE_LIMIT_LENGTH]) or
* [SQLITE_MAX_LENGTH].
* ^[SQLITE_RANGE] is returned if the parameter
* index is out of range.  ^[SQLITE_NOMEM] is returned if malloc() fails.
*
* See also: [sqlite3_bind_parameter_count()],
* [sqlite3_bind_parameter_name()], and [sqlite3_bind_parameter_index()].
```

<a id="sym-610146"></a>

## sqlite3_bind_blob64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4715 · prototype

```
SQLITE_API int sqlite3_bind_blob64(sqlite3_stmt *,int,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610147"></a>

## sqlite3_bind_double

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4717 · prototype

```
SQLITE_API int sqlite3_bind_double(sqlite3_stmt *,int,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-610148"></a>

## sqlite3_bind_int

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4718 · prototype

```
SQLITE_API int sqlite3_bind_int(sqlite3_stmt *,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610149"></a>

## sqlite3_bind_int64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4719 · prototype

```
SQLITE_API int sqlite3_bind_int64(sqlite3_stmt *,int,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610150"></a>

## sqlite3_bind_null

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4720 · prototype

```
SQLITE_API int sqlite3_bind_null(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610151"></a>

## sqlite3_bind_text

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4721 · prototype

```
SQLITE_API int sqlite3_bind_text(sqlite3_stmt *,int,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610152"></a>

## sqlite3_bind_text16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4722 · prototype

```
SQLITE_API int sqlite3_bind_text16(sqlite3_stmt *,int,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610153"></a>

## sqlite3_bind_text64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4723 · prototype

```
SQLITE_API int sqlite3_bind_text64(sqlite3_stmt *,int,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-610154"></a>

## sqlite3_bind_value

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4725 · prototype

```
SQLITE_API int sqlite3_bind_value(sqlite3_stmt *,int,const sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610155"></a>

## sqlite3_bind_pointer

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4726 · prototype

```
SQLITE_API int sqlite3_bind_pointer(sqlite3_stmt *,int,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610156"></a>

## sqlite3_bind_zeroblob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4727 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob(sqlite3_stmt *,int,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-610157"></a>

## sqlite3_bind_zeroblob64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4728 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob64(sqlite3_stmt *,int,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610158"></a>

## sqlite3_bind_parameter_count

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4749 · prototype

```
SQLITE_API int sqlite3_bind_parameter_count(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Number Of SQL Parameters
* METHOD: sqlite3_stmt
*
* ^This routine can be used to find the number of [SQL parameters]
* in a [prepared statement].  SQL parameters are tokens of the
* form "?", "?NNN", ":AAA", "$AAA", or "@AAA" that serve as
* placeholders for values that are [sqlite3_bind_blob | bound]
* to the parameters at a later time.
*
* ^(This routine actually returns the index of the largest (rightmost)
* parameter. For all forms except ?NNN, this will correspond to the
* number of unique parameters.  If parameters of the ?NNN form are used,
* there may be gaps in the list.)^
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_name()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-610159"></a>

## sqlite3_bind_parameter_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4777 · prototype

```
SQLITE_API const char * sqlite3_bind_parameter_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Name Of A Host Parameter
* METHOD: sqlite3_stmt
*
* ^The sqlite3_bind_parameter_name(P,N) interface returns
* the name of the N-th [SQL parameter] in the [prepared statement] P.
* ^(SQL parameters of the form "?NNN" or ":AAA" or "@AAA" or "$AAA"
* have a name which is the string "?NNN" or ":AAA" or "@AAA" or "$AAA"
* respectively.
* In other words, the initial ":" or "$" or "@" or "?"
* is included as part of the name.)^
* ^Parameters of the form "?" without a following integer have no name
* and are referred to as "nameless" or "anonymous parameters".
*
* ^The first host parameter has an index of 1, not 0.
*
* ^If the value N is out of range or if the N-th parameter is
* nameless, then NULL is returned.  ^The returned string is
* always in UTF-8 encoding even if the named parameter was
* originally specified as UTF-16 in [sqlite3_prepare16()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-610160"></a>

## sqlite3_bind_parameter_index

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4795 · prototype

```
SQLITE_API int sqlite3_bind_parameter_index(sqlite3_stmt *,const char * zName)
```

Комментарий исходника

```
* CAPI3REF: Index Of A Parameter With A Given Name
* METHOD: sqlite3_stmt
*
* ^Return the index of an SQL parameter given its name.  ^The
* index value returned is suitable for use as the second
* parameter to [sqlite3_bind_blob|sqlite3_bind()].  ^A zero
* is returned if no matching parameter is found.  ^The parameter
* name must be given in UTF-8 even if the original statement
* was prepared from UTF-16 text using [sqlite3_prepare16_v2()] or
* [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_name()].
```

<a id="sym-610161"></a>

## sqlite3_clear_bindings

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4805 · prototype

```
SQLITE_API int sqlite3_clear_bindings(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Reset All Bindings On A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^Contrary to the intuition of many, [sqlite3_reset()] does not reset
* the [sqlite3_bind_blob | bindings] on a [prepared statement].
* ^Use this routine to reset all host parameters to NULL.
```

<a id="sym-610162"></a>

## sqlite3_column_count

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4821 · prototype

```
SQLITE_API int sqlite3_column_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number Of Columns In A Result Set
* METHOD: sqlite3_stmt
*
* ^Return the number of columns in the result set returned by the
* [prepared statement]. ^If this routine returns 0, that means the
* [prepared statement] returns no data (for example an [UPDATE]).
* ^However, just because this routine returns a positive number does not
* mean that one or more rows of data will be returned.  ^A SELECT statement
* will always have a positive sqlite3_column_count() but depending on the
* WHERE clause constraints and the table content, it might return no rows.
*
* See also: [sqlite3_data_count()]
```

<a id="sym-610163"></a>

## sqlite3_column_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4850 · prototype

```
SQLITE_API const char * sqlite3_column_name(sqlite3_stmt *,int N)
```

Комментарий исходника

```
* CAPI3REF: Column Names In A Result Set
* METHOD: sqlite3_stmt
*
* ^These routines return the name assigned to a particular column
* in the result set of a [SELECT] statement.  ^The sqlite3_column_name()
* interface returns a pointer to a zero-terminated UTF-8 string
* and sqlite3_column_name16() returns a pointer to a zero-terminated
* UTF-16 string.  ^The first parameter is the [prepared statement]
* that implements the [SELECT] statement. ^The second parameter is the
* column number.  ^The leftmost column is number 0.
*
* ^The returned string pointer is valid until either the [prepared statement]
* is destroyed by [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the next call to
* sqlite3_column_name() or sqlite3_column_name16() on the same column.
*
* ^If sqlite3_malloc() fails during the processing of either routine
* (for example during a conversion from UTF-8 to UTF-16) then a
* NULL pointer is returned.
*
* ^The name of a result column is the value of the "AS" clause for
* that column, if there is an AS clause.  If there is no AS clause
* then the name of the column is unspecified and may change from
* one release of SQLite to the next.
```

<a id="sym-610164"></a>

## sqlite3_column_name16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4851 · prototype

```
SQLITE_API const void * sqlite3_column_name16(sqlite3_stmt *,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-610165"></a>

## sqlite3_column_database_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4895 · prototype

```
SQLITE_API const char * sqlite3_column_database_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Source Of Data In A Query Result
* METHOD: sqlite3_stmt
*
* ^These routines provide a means to determine the database, table, and
* table column that is the origin of a particular result column in
* [SELECT] statement.
* ^The name of the database or table or column can be returned as
* either a UTF-8 or UTF-16 string.  ^The _database_ routines return
* the database name, the _table_ routines return the table name, and
* the origin_ routines return the column name.
* ^The returned string is valid until the [prepared statement] is destroyed
* using [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the same information is requested
* again in a different encoding.
*
* ^The names returned are the original un-aliased names of the
* database, table, and column.
*
* ^The first argument to these interfaces is a [prepared statement].
* ^These functions return information about the Nth result column returned by
* the statement, where N is the second function argument.
* ^The left-most column is column 0 for these routines.
*
* ^If the Nth column returned by the statement is an expression or
* subquery and is not a column value, then all of these functions return
* NULL.  ^These routines might also return NULL if a memory allocation error
* occurs.  ^Otherwise, they return the name of the attached database, table,
* or column that query result column was extracted from.
*
* ^As with all other SQLite APIs, those whose names end with "16" return
* UTF-16 encoded strings and the other functions return UTF-8.
*
* ^These APIs are only available if the library was compiled with the
* [SQLITE_ENABLE_COLUMN_METADATA] C-preprocessor symbol.
*
* If two or more threads call one or more
* [sqlite3_column_database_name | column metadata interfaces]
* for the same [prepared statement] and result column
* at the same time then the results are undefined.
```

<a id="sym-610166"></a>

## sqlite3_column_database_name16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4896 · prototype

```
SQLITE_API const void * sqlite3_column_database_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610167"></a>

## sqlite3_column_table_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4897 · prototype

```
SQLITE_API const char * sqlite3_column_table_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610168"></a>

## sqlite3_column_table_name16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4898 · prototype

```
SQLITE_API const void * sqlite3_column_table_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610169"></a>

## sqlite3_column_origin_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4899 · prototype

```
SQLITE_API const char * sqlite3_column_origin_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610170"></a>

## sqlite3_column_origin_name16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4900 · prototype

```
SQLITE_API const void * sqlite3_column_origin_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610171"></a>

## sqlite3_column_decltype

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4932 · prototype

```
SQLITE_API const char * sqlite3_column_decltype(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Declared Datatype Of A Query Result
* METHOD: sqlite3_stmt
*
* ^(The first parameter is a [prepared statement].
* If this statement is a [SELECT] statement and the Nth column of the
* returned result set of that [SELECT] is a table column (not an
* expression or subquery) then the declared type of the table
* column is returned.)^  ^If the Nth column of the result set is an
* expression or subquery, then a NULL pointer is returned.
* ^The returned string is always UTF-8 encoded.
*
* ^(For example, given the database schema:
*
* CREATE TABLE t1(c1 VARIANT);
*
* and the following statement to be compiled:
*
* SELECT c1 + 1, c1 FROM t1;
*
* this routine would return the string "VARIANT" for the second result
* column (i==1), and a NULL pointer for the first result column (i==0).)^
*
* ^SQLite uses dynamic run-time typing.  ^So just because a column
* is declared to contain a particular type does not mean that the
* data stored in that column is of the declared type.  SQLite is
* strongly typed, but the typing is dynamic not static.  ^Type
* is associated with individual values, not with the containers
* used to hold those values.
```

<a id="sym-610172"></a>

## sqlite3_column_decltype16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 4933 · prototype

```
SQLITE_API const void * sqlite3_column_decltype16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610173"></a>

## sqlite3_step

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5017 · prototype

```
SQLITE_API int sqlite3_step(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Evaluate An SQL Statement
* METHOD: sqlite3_stmt
*
* After a [prepared statement] has been prepared using any of
* [sqlite3_prepare_v2()], [sqlite3_prepare_v3()], [sqlite3_prepare16_v2()],
* or [sqlite3_prepare16_v3()] or one of the legacy
* interfaces [sqlite3_prepare()] or [sqlite3_prepare16()], this function
* must be called one or more times to evaluate the statement.
*
* The details of the behavior of the sqlite3_step() interface depend
* on whether the statement was prepared using the newer "vX" interfaces
* [sqlite3_prepare_v3()], [sqlite3_prepare_v2()], [sqlite3_prepare16_v3()],
* [sqlite3_prepare16_v2()] or the older legacy
* interfaces [sqlite3_prepare()] and [sqlite3_prepare16()].  The use of the
* new "vX" interface is recommended for new applications but the legacy
* interface will continue to be supported.
*
* ^In the legacy interface, the return value will be either [SQLITE_BUSY],
* [SQLITE_DONE], [SQLITE_ROW], [SQLITE_ERROR], or [SQLITE_MISUSE].
* ^With the "v2" interface, any of the other [result codes] or
* [extended result codes] might be returned as well.
*
* ^[SQLITE_BUSY] means that the database engine was unable to acquire the
* database locks it needs to do its job.  ^If the statement is a [COMMIT]
* or occurs outside of an explicit transaction, then you can retry the
* statement.  If the statement is not a [COMMIT] and occurs within an
* explicit transaction then you should rollback the transaction before
* continuing.
*
* ^[SQLITE_DONE] means that the statement has finished executing
* successfully.  sqlite3_step() should not be called again on this virtual
* machine without first calling [sqlite3_reset()] to reset the virtual
* machine back to its initial state.
*
* ^If the SQL statement being executed returns any data, then [SQLITE_ROW]
* is returned each time a new row of data is ready for processing by the
* caller. The values may be accessed using the [column access functions].
* sqlite3_step() is called again to retrieve the next row of data.
*
* ^[SQLITE_ERROR] means that a run-time error (such as a constraint
* violation) has occurred.  sqlite3_step() should not be called again on
* the VM. More information may be found by calling [sqlite3_errmsg()].
* ^With the legacy interface, a more specific error code (for example,
* [SQLITE_INTERRUPT], [SQLITE_SCHEMA], [SQLITE_CORRUPT], and so forth)
* can be obtained by calling [sqlite3_reset()] on the
* [prepared statement].  ^In the "v2" interface,
* the more specific error code is returned directly by sqlite3_step().
*
* [SQLITE_MISUSE] means that the this routine was called inappropriately.
* Perhaps it was called on a [prepared statement] that has
* already been [sqlite3_finalize | finalized] or on one that had
* previously returned [SQLITE_ERROR] or [SQLITE_DONE].  Or it could
* be the case that the same database connection is being used by two or
* more threads at the same moment in time.
*
* For all versions of SQLite up to and including 3.6.23.1, a call to
* [sqlite3_reset()] was required after sqlite3_step() returned anything
* other than [SQLITE_ROW] before any subsequent invocation of
* sqlite3_step().  Failure to reset the prepared statement using
* [sqlite3_reset()] would result in an [SQLITE_MISUSE] return from
* sqlite3_step().  But after [version 3.6.23.1] ([dateof:3.6.23.1],
* sqlite3_step() began
* calling [sqlite3_reset()] automatically in this circumstance rather
* than returning [SQLITE_MISUSE].  This is not considered a compatibility
* break because any application that ever receives an SQLITE_MISUSE error
* is broken by definition.  The [SQLITE_OMIT_AUTORESET] compile-time option
* can be used to restore the legacy behavior.
*
* <b>Goofy Interface Alert:</b> In the legacy interface, the sqlite3_step()
* API always returns a generic error code, [SQLITE_ERROR], following any
* error other than [SQLITE_BUSY] and [SQLITE_MISUSE].  You must call
* [sqlite3_reset()] or [sqlite3_finalize()] in order to find one of the
* specific [error codes] that better describes the error.
* We admit that this is a goofy design.  The problem has been fixed
* with the "v2" interface.  If you prepare all of your SQL statements
* using [sqlite3_prepare_v3()] or [sqlite3_prepare_v2()]
* or [sqlite3_prepare16_v2()] or [sqlite3_prepare16_v3()] instead
* of the legacy [sqlite3_prepare()] and [sqlite3_prepare16()] interfaces,
* then the more specific [error codes] are returned directly
* by sqlite3_step().  The use of the "vX" interfaces is recommended.
```

<a id="sym-610174"></a>

## sqlite3_data_count

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5038 · prototype

```
SQLITE_API int sqlite3_data_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number of columns in a result set
* METHOD: sqlite3_stmt
*
* ^The sqlite3_data_count(P) interface returns the number of columns in the
* current row of the result set of [prepared statement] P.
* ^If prepared statement P does not have results ready to return
* (via calls to the [sqlite3_column_int | sqlite3_column()] family of
* interfaces) then sqlite3_data_count(P) returns 0.
* ^The sqlite3_data_count(P) routine also returns 0 if P is a NULL pointer.
* ^The sqlite3_data_count(P) routine returns 0 if the previous call to
* [sqlite3_step](P) returned [SQLITE_DONE].  ^The sqlite3_data_count(P)
* will return non-zero if previous call to [sqlite3_step](P) returned
* [SQLITE_ROW], except in the case of the [PRAGMA incremental_vacuum]
* where it always returns zero since each step of that multi-step
* pragma returns 0 columns of data.
*
* See also: [sqlite3_column_count()]
```

<a id="sym-610175"></a>

## sqlite3_column_blob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5285 · prototype

```
SQLITE_API const void * sqlite3_column_blob(sqlite3_stmt *,int iCol)
```

Комментарий исходника

```
** ^The number of columns in the result can be determined using
** [sqlite3_column_count()].
**
** If the SQL statement does not currently point to a valid row, or if the
** column index is out of range, the result is undefined.
** These routines may only be called when the most recent call to
** [sqlite3_step()] has returned [SQLITE_ROW] and neither
** [sqlite3_reset()] nor [sqlite3_finalize()] have been called subsequently.
** If any of these routines are called after [sqlite3_reset()] or
** [sqlite3_finalize()] or after [sqlite3_step()] has returned
** something other than [SQLITE_ROW], the results are undefined.
** If [sqlite3_step()] or [sqlite3_reset()] or [sqlite3_finalize()]
** are called from a different thread while any of these routines
** are pending, then the results are undefined.
**
** The first six interfaces (_blob, _double, _int, _int64, _text, and _text16)
** each return the value of a result column in a specific data format.  If
** the result column is not initially in the requested format (for example,
** if the query returns an integer but the sqlite3_column_text() interface
** is used to extract the value) then an automatic type conversion is performed.
**
** ^The sqlite3_column_type() routine returns the
** [SQLITE_INTEGER | datatype code] for the initial data type
** of the result column.  ^The returned value is one of [SQLITE_INTEGER],
** [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].
** The return value of sqlite3_column_type() can be used to decide which
** of the first six interface should be used to extract the column value.
** The value returned by sqlite3_column_type() is only meaningful if no
** automatic type conversions have occurred for the value in question.
** After a type conversion, the result of calling sqlite3_column_type()
** is undefined, though harmless.  Future
** versions of SQLite may change the behavior of sqlite3_column_type()
** following a type conversion.
**
** If the result is a BLOB or a TEXT string, then the sqlite3_column_bytes()
** or sqlite3_column_bytes16() interfaces can be used to determine the size
** of that BLOB or string.
**
** ^If the result is a BLOB or UTF-8 string then the sqlite3_column_bytes()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-16 string, then sqlite3_column_bytes() converts
** the string to UTF-8 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes() uses
** [sqlite3_snprintf()] to convert that value to a UTF-8 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes() returns zero.
**
** ^If the result is a BLOB or UTF-16 string then the sqlite3_column_bytes16()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-8 string, then sqlite3_column_bytes16() converts
** the string to UTF-16 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes16() uses
** [sqlite3_snprintf()] to convert that value to a UTF-16 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes16() returns zero.
**
** ^The values returned by [sqlite3_column_bytes()] and
** [sqlite3_column_bytes16()] do not include the zero terminators at the end
** of the string.  ^For clarity: the values returned by
** [sqlite3_column_bytes()] and [sqlite3_column_bytes16()] are the number of
** bytes in the string, not the number of characters.
**
** ^Strings returned by sqlite3_column_text() and sqlite3_column_text16(),
** even empty strings, are always zero-terminated.  ^The return
** value from sqlite3_column_blob() for a zero-length BLOB is a NULL pointer.
**
** ^Strings returned by sqlite3_column_text16() always have the endianness
** which is native to the platform, regardless of the text encoding set
** for the database.
**
** <b>Warning:</b> ^The object returned by [sqlite3_column_value()] is an
** [unprotected sqlite3_value] object.  In a multithreaded environment,
** an unprotected sqlite3_value object may only be used safely with
** [sqlite3_bind_value()] and [sqlite3_result_value()].
** If the [unprotected sqlite3_value] object returned by
** [sqlite3_column_value()] is used in any other way, including calls
** to routines like [sqlite3_value_int()], [sqlite3_value_text()],
** or [sqlite3_value_bytes()], the behavior is not threadsafe.
** Hence, the sqlite3_column_value() interface
** is normally only useful within the implementation of
** [application-defined SQL functions] or [virtual tables], not within
** top-level application code.
**
** These routines may attempt to convert the datatype of the result.
** ^For example, if the internal representation is FLOAT and a text result
** is requested, [sqlite3_snprintf()] is used internally to perform the
** conversion automatically.  ^(The following table details the conversions
** that are applied:
**
** <blockquote>
** <table border="1">
** <tr><th> Internal<br>Type <th> Requested<br>Type <th>  Conversion
**
** <tr><td>  NULL    <td> INTEGER   <td> Result is 0
** <tr><td>  NULL    <td>  FLOAT    <td> Result is 0.0
** <tr><td>  NULL    <td>   TEXT    <td> Result is a NULL pointer
** <tr><td>  NULL    <td>   BLOB    <td> Result is a NULL pointer
** <tr><td> INTEGER  <td>  FLOAT    <td> Convert from integer to float
** <tr><td> INTEGER  <td>   TEXT    <td> ASCII rendering of the integer
** <tr><td> INTEGER  <td>   BLOB    <td> Same as INTEGER->TEXT
** <tr><td>  FLOAT   <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  FLOAT   <td>   TEXT    <td> ASCII rendering of the float
** <tr><td>  FLOAT   <td>   BLOB    <td> [CAST] to BLOB
** <tr><td>  TEXT    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  TEXT    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  TEXT    <td>   BLOB    <td> No change
** <tr><td>  BLOB    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  BLOB    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  BLOB    <td>   TEXT    <td> [CAST] to TEXT, ensure zero terminator
** </table>
** </blockquote>)^
**
** Note that when type conversions occur, pointers returned by prior
** calls to sqlite3_column_blob(), sqlite3_column_text(), and/or
** sqlite3_column_text16() may be invalidated.
** Type conversions and pointer invalidations might occur
** in the following cases:
**
** <ul>
** <li> The initial content is a BLOB and sqlite3_column_text() or
**      sqlite3_column_text16() is called.  A zero-terminator might
**      need to be added to the string.</li>
** <li> The initial content is UTF-8 text and sqlite3_column_bytes16() or
**      sqlite3_column_text16() is called.  The content must be converted
**      to UTF-16.</li>
** <li> The initial content is UTF-16 text and sqlite3_column_bytes() or
**      sqlite3_column_text() is called.  The content must be converted
**      to UTF-8.</li>
** </ul>
**
** ^Conversions between UTF-16be and UTF-16le are always done in place and do
** not invalidate a prior pointer, though of course the content of the buffer
** that the prior pointer references will have been modified.  Other kinds
** of conversion are done in place when it is possible, but sometimes they
** are not possible and in those cases prior pointers are invalidated.
**
** The safest policy is to invoke these routines
** in one of the following ways:
**
** <ul>
**  <li>sqlite3_column_text() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_blob() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_text16() followed by sqlite3_column_bytes16()</li>
** </ul>
**
** In other words, you should call sqlite3_column_text(),
** sqlite3_column_blob(), or sqlite3_column_text16() first to force the result
** into the desired format, then invoke sqlite3_column_bytes() or
** sqlite3_column_bytes16() to find the size of the result.  Do not mix calls
** to sqlite3_column_text() or sqlite3_column_blob() with calls to
** sqlite3_column_bytes16(), and do not mix calls to sqlite3_column_text16()
** with calls to sqlite3_column_bytes().
**
** ^The pointers returned are valid until a type conversion occurs as
** described above, or until [sqlite3_step()] or [sqlite3_reset()] or
** [sqlite3_finalize()] is called.  ^The memory space used to hold strings
** and BLOBs is freed automatically.  Do not pass the pointers returned
** from [sqlite3_column_blob()], [sqlite3_column_text()], etc. into
** [sqlite3_free()].
**
** As long as the input parameters are correct, these routines will only
** fail if an out-of-memory error occurs during a format conversion.
** Only the following subset of interfaces are subject to out-of-memory
** errors:
**
** <ul>
** <li> sqlite3_column_blob()
** <li> sqlite3_column_text()
** <li> sqlite3_column_text16()
** <li> sqlite3_column_bytes()
** <li> sqlite3_column_bytes16()
** </ul>
**
** If an out-of-memory error occurs, then the return value from these
** routines is the same as if the column had contained an SQL NULL value.
** Valid SQL NULL returns can be distinguished from out-of-memory errors
** by invoking the [sqlite3_errcode()] immediately after the suspect
** return value is obtained and before any
** other SQLite interface is called on the same [database connection].
*/
```

<a id="sym-610176"></a>

## sqlite3_column_double

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5286 · prototype

```
SQLITE_API double sqlite3_column_double(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610177"></a>

## sqlite3_column_int

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5287 · prototype

```
SQLITE_API int sqlite3_column_int(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610178"></a>

## sqlite3_column_int64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5288 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_column_int64(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610179"></a>

## sqlite3_column_text

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5289 · prototype

```
SQLITE_API const unsigned char * sqlite3_column_text(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610180"></a>

## sqlite3_column_text16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5290 · prototype

```
SQLITE_API const void * sqlite3_column_text16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610181"></a>

## sqlite3_column_value

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5291 · prototype

```
SQLITE_API sqlite3_value * sqlite3_column_value(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610182"></a>

## sqlite3_column_bytes

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5292 · prototype

```
SQLITE_API int sqlite3_column_bytes(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610183"></a>

## sqlite3_column_bytes16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5293 · prototype

```
SQLITE_API int sqlite3_column_bytes16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610184"></a>

## sqlite3_column_type

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5294 · prototype

```
SQLITE_API int sqlite3_column_type(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-610185"></a>

## sqlite3_finalize

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5322 · prototype

```
SQLITE_API int sqlite3_finalize(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Destroy A Prepared Statement Object
* DESTRUCTOR: sqlite3_stmt
*
* ^The sqlite3_finalize() function is called to delete a [prepared statement].
* ^If the most recent evaluation of the statement encountered no errors
* or if the statement is never been evaluated, then sqlite3_finalize() returns
* SQLITE_OK.  ^If the most recent evaluation of statement S failed, then
* sqlite3_finalize(S) returns the appropriate [error code] or
* [extended error code].
*
* ^The sqlite3_finalize(S) routine can be called at any point during
* the life cycle of [prepared statement] S:
* before statement S is ever evaluated, after
* one or more calls to [sqlite3_reset()], or after any call
* to [sqlite3_step()] regardless of whether or not the statement has
* completed execution.
*
* ^Invoking sqlite3_finalize() on a NULL pointer is a harmless no-op.
*
* The application must finalize every [prepared statement] in order to avoid
* resource leaks.  It is a grievous error for the application to try to use
* a prepared statement after it has been finalized.  Any use of a prepared
* statement after it has been finalized can result in undefined and
* undesirable behavior such as segfaults and heap corruption.
```

<a id="sym-610186"></a>

## sqlite3_reset

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5361 · prototype

```
SQLITE_API int sqlite3_reset(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Reset A Prepared Statement Object
* METHOD: sqlite3_stmt
*
* The sqlite3_reset() function is called to reset a [prepared statement]
* object back to its initial state, ready to be re-executed.
* ^Any SQL statement variables that had values bound to them using
* the [sqlite3_bind_blob | sqlite3_bind_*() API] retain their values.
* Use [sqlite3_clear_bindings()] to reset the bindings.
*
* ^The [sqlite3_reset(S)] interface resets the [prepared statement] S
* back to the beginning of its program.
*
* ^The return code from [sqlite3_reset(S)] indicates whether or not
* the previous evaluation of prepared statement S completed successfully.
* ^If [sqlite3_step(S)] has never before been called on S or if
* [sqlite3_step(S)] has not been called since the previous call
* to [sqlite3_reset(S)], then [sqlite3_reset(S)] will return
* [SQLITE_OK].
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S indicated an error, then
* [sqlite3_reset(S)] returns an appropriate [error code].
* ^The [sqlite3_reset(S)] interface might also return an [error code]
* if there were no prior errors but the process of resetting
* the prepared statement caused a new error. ^For example, if an
* [INSERT] statement with a [RETURNING] clause is only stepped one time,
* that one call to [sqlite3_step(S)] might return SQLITE_ROW but
* the overall statement might still fail and the [sqlite3_reset(S)] call
* might return SQLITE_BUSY if locking constraints prevent the
* database change from committing.  Therefore, it is important that
* applications check the return code from [sqlite3_reset(S)] even if
* no prior call to [sqlite3_step(S)] indicated a problem.
*
* ^The [sqlite3_reset(S)] interface does not change the values
* of any [sqlite3_bind_blob|bindings] on the [prepared statement] S.
```

<a id="sym-610187"></a>

## sqlite3_create_function

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5487 · prototype

```
SQLITE_API int sqlite3_create_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Комментарий исходника

```
* CAPI3REF: Create Or Redefine SQL Functions
* KEYWORDS: {function creation routines}
* METHOD: sqlite3
*
* ^These functions (collectively known as "function creation routines")
* are used to add SQL functions or aggregates or to redefine the behavior
* of existing SQL functions or aggregates. The only differences between
* the three "sqlite3_create_function*" routines are the text encoding
* expected for the second parameter (the name of the function being
* created) and the presence or absence of a destructor callback for
* the application data pointer. Function sqlite3_create_window_function()
* is similar, but allows the user to supply the extra callback functions
* needed by [aggregate window functions].
*
* ^The first parameter is the [database connection] to which the SQL
* function is to be added.  ^If an application uses more than one database
* connection then application-defined SQL functions must be added
* to each database connection separately.
*
* ^The second parameter is the name of the SQL function to be created or
* redefined.  ^The length of the name is limited to 255 bytes in a UTF-8
* representation, exclusive of the zero-terminator.  ^Note that the name
* length limit is in UTF-8 bytes, not characters nor UTF-16 bytes.
* ^Any attempt to create a function with a longer name
* will result in [SQLITE_MISUSE] being returned.
*
* ^The third parameter (nArg)
* is the number of arguments that the SQL function or
* aggregate takes. ^If this parameter is -1, then the SQL function or
* aggregate may take any number of arguments between 0 and the limit
* set by [sqlite3_limit]([SQLITE_LIMIT_FUNCTION_ARG]).  If the third
* parameter is less than -1 or greater than 127 then the behavior is
* undefined.
*
* ^The fourth parameter, eTextRep, specifies what
* [SQLITE_UTF8 | text encoding] this SQL function prefers for
* its parameters.  The application should set this parameter to
* [SQLITE_UTF16LE] if the function implementation invokes
* [sqlite3_value_text16le()] on an input, or [SQLITE_UTF16BE] if the
* implementation invokes [sqlite3_value_text16be()] on an input, or
* [SQLITE_UTF16] if [sqlite3_value_text16()] is used, or [SQLITE_UTF8]
* otherwise.  ^The same SQL function may be registered multiple times using
* different preferred text encodings, with different implementations for
* each encoding.
* ^When multiple implementations of the same function are available, SQLite
* will pick the one that involves the least amount of data conversion.
*
* ^The fourth parameter may optionally be ORed with [SQLITE_DETERMINISTIC]
* to signal that the function will always return the same result given
* the same inputs within a single SQL statement.  Most SQL functions are
* deterministic.  The built-in [random()] SQL function is an example of a
* function that is not deterministic.  The SQLite query planner is able to
* perform additional optimizations on deterministic functions, so use
* of the [SQLITE_DETERMINISTIC] flag is recommended where possible.
*
* ^The fourth parameter may also optionally include the [SQLITE_DIRECTONLY]
* flag, which if present prevents the function from being invoked from
* within VIEWs, TRIGGERs, CHECK constraints, generated column expressions,
* index expressions, or the WHERE clause of partial indexes.
*
* For best security, the [SQLITE_DIRECTONLY] flag is recommended for
* all application-defined SQL functions that do not need to be
* used inside of triggers, view, CHECK constraints, or other elements of
* the database schema.  This flags is especially recommended for SQL
* functions that have side effects or reveal internal application state.
* Without this flag, an attacker might be able to modify the schema of
* a database file to include invocations of the function with parameters
* chosen by the attacker, which the application will then execute when
* the database file is opened and read.
*
* ^(The fifth parameter is an arbitrary pointer.  The implementation of the
* function can gain access to this pointer using [sqlite3_user_data()].)^
*
* ^The sixth, seventh and eighth parameters passed to the three
* "sqlite3_create_function*" functions, xFunc, xStep and xFinal, are
* pointers to C-language functions that implement the SQL function or
* aggregate. ^A scalar SQL function requires an implementation of the xFunc
* callback only; NULL pointers must be passed as the xStep and xFinal
* parameters. ^An aggregate SQL function requires an implementation of xStep
* and xFinal and NULL pointer must be passed for xFunc. ^To delete an existing
* SQL function or aggregate, pass NULL pointers for all three function
* callbacks.
*
* ^The sixth, seventh, eighth and ninth parameters (xStep, xFinal, xValue
* and xInverse) passed to sqlite3_create_window_function are pointers to
* C-language callbacks that implement the new function. xStep and xFinal
* must both be non-NULL. xValue and xInverse may either both be NULL, in
* which case a regular aggregate function is created, or must both be
* non-NULL, in which case the new function may be used as either an aggregate
* or aggregate window function. More details regarding the implementation
* of aggregate window functions are
* [user-defined window functions|available here].
*
* ^(If the final parameter to sqlite3_create_function_v2() or
* sqlite3_create_window_function() is not NULL, then it is destructor for
* the application data pointer. The destructor is invoked when the function
* is deleted, either by being overloaded or when the database connection
* closes.)^ ^The destructor is also invoked if the call to
* sqlite3_create_function_v2() fails.  ^When the destructor callback is
* invoked, it is passed a single argument which is a copy of the application
* data pointer which was the fifth parameter to sqlite3_create_function_v2().
*
* ^It is permitted to register multiple implementations of the same
* functions with the same name but with either differing numbers of
* arguments or differing preferred text encodings.  ^SQLite will use
* the implementation that most closely matches the way in which the
* SQL function is used.  ^A function implementation with a non-negative
* nArg parameter is a better match than a function implementation with
* a negative nArg.  ^A function where the preferred text encoding
* matches the database encoding is a better
* match than a function where the encoding is different.
* ^A function where the encoding difference is between UTF16le and UTF16be
* is a closer match than a function where the encoding difference is
* between UTF8 and UTF16.
*
* ^Built-in functions may be overloaded by new application-defined functions.
*
* ^An application-defined function is permitted to call other
* SQLite interfaces.  However, such calls must not
* close the database connection nor finalize or reset the prepared
* statement in which the function is running.
```

<a id="sym-610188"></a>

## sqlite3_create_function16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5497 · prototype

```
SQLITE_API int sqlite3_create_function16(sqlite3 * db,const void * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610189"></a>

## sqlite3_create_function_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5507 · prototype

```
SQLITE_API int sqlite3_create_function_v2(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610190"></a>

## sqlite3_create_window_function

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5518 · prototype

```
SQLITE_API int sqlite3_create_window_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xValue)(sqlite3_context *),void (* xInverse)(sqlite3_context *,int,sqlite3_value **),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610191"></a>

## sqlite3_aggregate_count

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5661 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_aggregate_count(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610192"></a>

## sqlite3_expired

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5662 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_expired(sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610193"></a>

## sqlite3_transfer_bindings

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5663 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_transfer_bindings(sqlite3_stmt *,sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610194"></a>

## sqlite3_global_recover

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5664 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_global_recover(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610195"></a>

## sqlite3_thread_cleanup

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5665 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_thread_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-610196"></a>

## sqlite3_memory_alarm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5666 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_memory_alarm(void (*)(void *,sqlite3_int64,int),void *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610197"></a>

## sqlite3_value_blob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5798 · prototype

```
SQLITE_API const void * sqlite3_value_blob(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Obtaining SQL Values
* METHOD: sqlite3_value
*
* <b>Summary:</b>
* <blockquote><table border=0 cellpadding=0 cellspacing=0>
* <tr><td><b>sqlite3_value_blob</b><td>&rarr;<td>BLOB value
* <tr><td><b>sqlite3_value_double</b><td>&rarr;<td>REAL value
* <tr><td><b>sqlite3_value_int</b><td>&rarr;<td>32-bit INTEGER value
* <tr><td><b>sqlite3_value_int64</b><td>&rarr;<td>64-bit INTEGER value
* <tr><td><b>sqlite3_value_pointer</b><td>&rarr;<td>Pointer value
* <tr><td><b>sqlite3_value_text</b><td>&rarr;<td>UTF-8 TEXT value
* <tr><td><b>sqlite3_value_text16</b><td>&rarr;<td>UTF-16 TEXT value in
* the native byteorder
* <tr><td><b>sqlite3_value_text16be</b><td>&rarr;<td>UTF-16be TEXT value
* <tr><td><b>sqlite3_value_text16le</b><td>&rarr;<td>UTF-16le TEXT value
* <tr><td>&nbsp;<td>&nbsp;<td>&nbsp;
* <tr><td><b>sqlite3_value_bytes</b><td>&rarr;<td>Size of a BLOB
* or a UTF-8 TEXT in bytes
* <tr><td><b>sqlite3_value_bytes16&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Size of UTF-16
* TEXT in bytes
* <tr><td><b>sqlite3_value_type</b><td>&rarr;<td>Default
* datatype of the value
* <tr><td><b>sqlite3_value_numeric_type&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Best numeric datatype of the value
* <tr><td><b>sqlite3_value_nochange&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if the column is unchanged in an UPDATE
* against a virtual table.
* <tr><td><b>sqlite3_value_frombind&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if value originated from a [bound parameter]
* </table></blockquote>
*
* <b>Details:</b>
*
* These routines extract type, size, and content information from
* [protected sqlite3_value] objects.  Protected sqlite3_value objects
* are used to pass parameter information into the functions that
* implement [application-defined SQL functions] and [virtual tables].
*
* These routines work only with [protected sqlite3_value] objects.
* Any attempt to use these routines on an [unprotected sqlite3_value]
* is not threadsafe.
*
* ^These routines work just like the corresponding [column access functions]
* except that these routines take a single [protected sqlite3_value] object
* pointer instead of a [sqlite3_stmt*] pointer and an integer column number.
*
* ^The sqlite3_value_text16() interface extracts a UTF-16 string
* in the native byte-order of the host machine.  ^The
* sqlite3_value_text16be() and sqlite3_value_text16le() interfaces
* extract UTF-16 strings as big-endian and little-endian respectively.
*
* ^If [sqlite3_value] object V was initialized
* using [sqlite3_bind_pointer(S,I,P,X,D)] or [sqlite3_result_pointer(C,P,X,D)]
* and if X and Y are strings that compare equal according to strcmp(X,Y),
* then sqlite3_value_pointer(V,Y) will return the pointer P.  ^Otherwise,
* sqlite3_value_pointer(V,Y) returns a NULL. The sqlite3_bind_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* ^(The sqlite3_value_type(V) interface returns the
* [SQLITE_INTEGER | datatype code] for the initial datatype of the
* [sqlite3_value] object V. The returned value is one of [SQLITE_INTEGER],
* [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].)^
* Other interfaces might change the datatype for an sqlite3_value object.
* For example, if the datatype is initially SQLITE_INTEGER and
* sqlite3_value_text(V) is called to extract a text value for that
* integer, then subsequent calls to sqlite3_value_type(V) might return
* SQLITE_TEXT.  Whether or not a persistent internal datatype conversion
* occurs is undefined and may change from one release of SQLite to the next.
*
* ^(The sqlite3_value_numeric_type() interface attempts to apply
* numeric affinity to the value.  This means that an attempt is
* made to convert the value to an integer or floating point.  If
* such a conversion is possible without loss of information (in other
* words, if the value is a string that looks like a number)
* then the conversion is performed.  Otherwise no conversion occurs.
* The [SQLITE_INTEGER | datatype] after conversion is returned.)^
*
* ^Within the [xUpdate] method of a [virtual table], the
* sqlite3_value_nochange(X) interface returns true if and only if
* the column corresponding to X is unchanged by the UPDATE operation
* that the xUpdate method call was invoked to implement and if
* and the prior [xColumn] method call that was invoked to extracted
* the value for that column returned without setting a result (probably
* because it queried [sqlite3_vtab_nochange()] and found that the column
* was unchanging).  ^Within an [xUpdate] method, any value for which
* sqlite3_value_nochange(X) is true will in all other respects appear
* to be a NULL value.  If sqlite3_value_nochange(X) is invoked anywhere other
* than within an [xUpdate] method call for an UPDATE statement, then
* the return value is arbitrary and meaningless.
*
* ^The sqlite3_value_frombind(X) interface returns non-zero if the
* value X originated from one of the [sqlite3_bind_int|sqlite3_bind()]
* interfaces.  ^If X comes from an SQL literal value, or a table column,
* or an expression, then sqlite3_value_frombind(X) returns zero.
*
* Please pay particular attention to the fact that the pointer returned
* from [sqlite3_value_blob()], [sqlite3_value_text()], or
* [sqlite3_value_text16()] can be invalidated by a subsequent call to
* [sqlite3_value_bytes()], [sqlite3_value_bytes16()], [sqlite3_value_text()],
* or [sqlite3_value_text16()].
*
* These routines must be called from the same thread as
* the SQL function that supplied the [sqlite3_value*] parameters.
*
* As long as the input parameter is correct, these routines can only
* fail if an out-of-memory error occurs during a format conversion.
* Only the following subset of interfaces are subject to out-of-memory
* errors:
*
* <ul>
* <li> sqlite3_value_blob()
* <li> sqlite3_value_text()
* <li> sqlite3_value_text16()
* <li> sqlite3_value_text16le()
* <li> sqlite3_value_text16be()
* <li> sqlite3_value_bytes()
* <li> sqlite3_value_bytes16()
* </ul>
*
* If an out-of-memory error occurs, then the return value from these
* routines is the same as if the column had contained an SQL NULL value.
* Valid SQL NULL returns can be distinguished from out-of-memory errors
* by invoking the [sqlite3_errcode()] immediately after the suspect
* return value is obtained and before any
* other SQLite interface is called on the same [database connection].
```

<a id="sym-610198"></a>

## sqlite3_value_double

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5799 · prototype

```
SQLITE_API double sqlite3_value_double(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610199"></a>

## sqlite3_value_int

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5800 · prototype

```
SQLITE_API int sqlite3_value_int(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610200"></a>

## sqlite3_value_int64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5801 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_value_int64(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610201"></a>

## sqlite3_value_pointer

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5802 · prototype

```
SQLITE_API void * sqlite3_value_pointer(sqlite3_value *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610202"></a>

## sqlite3_value_text

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5803 · prototype

```
SQLITE_API const unsigned char * sqlite3_value_text(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610203"></a>

## sqlite3_value_text16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5804 · prototype

```
SQLITE_API const void * sqlite3_value_text16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610204"></a>

## sqlite3_value_text16le

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5805 · prototype

```
SQLITE_API const void * sqlite3_value_text16le(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610205"></a>

## sqlite3_value_text16be

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5806 · prototype

```
SQLITE_API const void * sqlite3_value_text16be(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610206"></a>

## sqlite3_value_bytes

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5807 · prototype

```
SQLITE_API int sqlite3_value_bytes(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610207"></a>

## sqlite3_value_bytes16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5808 · prototype

```
SQLITE_API int sqlite3_value_bytes16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610208"></a>

## sqlite3_value_type

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5809 · prototype

```
SQLITE_API int sqlite3_value_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610209"></a>

## sqlite3_value_numeric_type

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5810 · prototype

```
SQLITE_API int sqlite3_value_numeric_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610210"></a>

## sqlite3_value_nochange

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5811 · prototype

```
SQLITE_API int sqlite3_value_nochange(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610211"></a>

## sqlite3_value_frombind

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5812 · prototype

```
SQLITE_API int sqlite3_value_frombind(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610212"></a>

## sqlite3_value_encoding

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5834 · prototype

```
SQLITE_API int sqlite3_value_encoding(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Report the internal text encoding state of an sqlite3_value object
* METHOD: sqlite3_value
*
* ^(The sqlite3_value_encoding(X) interface returns one of [SQLITE_UTF8],
* [SQLITE_UTF16BE], or [SQLITE_UTF16LE] according to the current text encoding
* of the value X, assuming that X has type TEXT.)^  If sqlite3_value_type(X)
* returns something other than SQLITE_TEXT, then the return value from
* sqlite3_value_encoding(X) is meaningless.  ^Calls to
* [sqlite3_value_text(X)], [sqlite3_value_text16(X)], [sqlite3_value_text16be(X)],
* [sqlite3_value_text16le(X)], [sqlite3_value_bytes(X)], or
* [sqlite3_value_bytes16(X)] might change the encoding of the value X and
* thus change the return from subsequent calls to sqlite3_value_encoding(X).
*
* This routine is intended for used by applications that test and validate
* the SQLite implementation.  This routine is inquiring about the opaque
* internal state of an [sqlite3_value] object.  Ordinary applications should
* not need to know what the internal state of an sqlite3_value object is and
* hence should not need to use this interface.
```

<a id="sym-610213"></a>

## sqlite3_value_subtype

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5852 · prototype

```
SQLITE_API unsigned int sqlite3_value_subtype(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Finding The Subtype Of SQL Values
* METHOD: sqlite3_value
*
* The sqlite3_value_subtype(V) function returns the subtype for
* an [application-defined SQL function] argument V.  The subtype
* information can be used to pass a limited amount of context from
* one SQL function to another.  Use the [sqlite3_result_subtype()]
* routine to set the subtype for the return value of an SQL function.
*
* Every [application-defined SQL function] that invokes this interface
* should include the [SQLITE_SUBTYPE] property in the text
* encoding argument when the function is [sqlite3_create_function|registered].
* If the [SQLITE_SUBTYPE] property is omitted, then sqlite3_value_subtype()
* might return zero instead of the upstream subtype in some corner cases.
```

<a id="sym-610214"></a>

## sqlite3_value_dup

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5869 · prototype

```
SQLITE_API sqlite3_value * sqlite3_value_dup(const sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Copy And Free SQL Values
* METHOD: sqlite3_value
*
* ^The sqlite3_value_dup(V) interface makes a copy of the [sqlite3_value]
* object D and returns a pointer to that copy.  ^The [sqlite3_value] returned
* is a [protected sqlite3_value] object even if the input is not.
* ^The sqlite3_value_dup(V) interface returns NULL if V is NULL or if a
* memory allocation fails. ^If V is a [pointer value], then the result
* of sqlite3_value_dup(V) is a NULL value.
*
* ^The sqlite3_value_free(V) interface frees an [sqlite3_value] object
* previously obtained from [sqlite3_value_dup()].  ^If V is a NULL pointer
* then sqlite3_value_free(V) is a harmless no-op.
```

<a id="sym-610215"></a>

## sqlite3_value_free

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5870 · prototype

```
SQLITE_API void sqlite3_value_free(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610216"></a>

## sqlite3_aggregate_context

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5915 · prototype

```
SQLITE_API void * sqlite3_aggregate_context(sqlite3_context *,int nBytes)
```

Комментарий исходника

```
* CAPI3REF: Obtain Aggregate Function Context
* METHOD: sqlite3_context
*
* Implementations of aggregate SQL functions use this
* routine to allocate memory for storing their state.
*
* ^The first time the sqlite3_aggregate_context(C,N) routine is called
* for a particular aggregate function, SQLite allocates
* N bytes of memory, zeroes out that memory, and returns a pointer
* to the new memory. ^On second and subsequent calls to
* sqlite3_aggregate_context() for the same aggregate function instance,
* the same buffer is returned.  Sqlite3_aggregate_context() is normally
* called once for each invocation of the xStep callback and then one
* last time when the xFinal callback is invoked.  ^(When no rows match
* an aggregate query, the xStep() callback of the aggregate function
* implementation is never called and xFinal() is called exactly once.
* In those cases, sqlite3_aggregate_context() might be called for the
* first time from within xFinal().)^
*
* ^The sqlite3_aggregate_context(C,N) routine returns a NULL pointer
* when first called if N is less than or equal to zero or if a memory
* allocation error occurs.
*
* ^(The amount of space allocated by sqlite3_aggregate_context(C,N) is
* determined by the N parameter on first successful call.  Changing the
* value of N in any subsequent call to sqlite3_aggregate_context() within
* the same aggregate function instance will not resize the memory
* allocation.)^  Within the xFinal callback, it is customary to set
* N=0 in calls to sqlite3_aggregate_context(C,N) so that no
* pointless memory allocations occur.
*
* ^SQLite automatically frees the memory allocated by
* sqlite3_aggregate_context() when the aggregate query concludes.
*
* The first parameter must be a copy of the
* [sqlite3_context | SQL function context] that is the first parameter
* to the xStep or xFinal callback routine that implements the aggregate
* function.
*
* This routine must be called from the same thread in which
* the aggregate SQL function is running.
```

<a id="sym-610217"></a>

## sqlite3_user_data

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5930 · prototype

```
SQLITE_API void * sqlite3_user_data(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: User Data For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_user_data() interface returns a copy of
* the pointer that was the pUserData parameter (the 5th parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
*
* This routine must be called from the same thread in which
* the application-defined function is running.
```

<a id="sym-610218"></a>

## sqlite3_context_db_handle

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 5942 · prototype

```
SQLITE_API sqlite3 * sqlite3_context_db_handle(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Database Connection For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_context_db_handle() interface returns a copy of
* the pointer to the [database connection] (the 1st parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
```

<a id="sym-610219"></a>

## sqlite3_get_auxdata

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6011 · prototype

```
SQLITE_API void * sqlite3_get_auxdata(sqlite3_context *,int N)
```

Комментарий исходника

```
* CAPI3REF: Function Auxiliary Data
* METHOD: sqlite3_context
*
* These functions may be used by (non-aggregate) SQL functions to
* associate auxiliary data with argument values. If the same argument
* value is passed to multiple invocations of the same SQL function during
* query execution, under some circumstances the associated auxiliary data
* might be preserved.  An example of where this might be useful is in a
* regular-expression matching function. The compiled version of the regular
* expression can be stored as auxiliary data associated with the pattern string.
* Then as long as the pattern string remains the same,
* the compiled regular expression can be reused on multiple
* invocations of the same function.
*
* ^The sqlite3_get_auxdata(C,N) interface returns a pointer to the auxiliary data
* associated by the sqlite3_set_auxdata(C,N,P,X) function with the Nth argument
* value to the application-defined function.  ^N is zero for the left-most
* function argument.  ^If there is no auxiliary data
* associated with the function argument, the sqlite3_get_auxdata(C,N) interface
* returns a NULL pointer.
*
* ^The sqlite3_set_auxdata(C,N,P,X) interface saves P as auxiliary data for the
* N-th argument of the application-defined function.  ^Subsequent
* calls to sqlite3_get_auxdata(C,N) return P from the most recent
* sqlite3_set_auxdata(C,N,P,X) call if the auxiliary data is still valid or
* NULL if the auxiliary data has been discarded.
* ^After each call to sqlite3_set_auxdata(C,N,P,X) where X is not NULL,
* SQLite will invoke the destructor function X with parameter P exactly
* once, when the auxiliary data is discarded.
* SQLite is free to discard the auxiliary data at any time, including: <ul>
* <li> ^(when the corresponding function parameter changes)^, or
* <li> ^(when [sqlite3_reset()] or [sqlite3_finalize()] is called for the
*      SQL statement)^, or
* <li> ^(when sqlite3_set_auxdata() is invoked again on the same
*       parameter)^, or
* <li> ^(during the original sqlite3_set_auxdata() call when a memory
*      allocation error occurs.)^
* <li> ^(during the original sqlite3_set_auxdata() call if the function
*      is evaluated during query planning instead of during query execution,
*      as sometimes happens with [SQLITE_ENABLE_STAT4].)^ </ul>
*
* Note the last two bullets in particular.  The destructor X in
* sqlite3_set_auxdata(C,N,P,X) might be called immediately, before the
* sqlite3_set_auxdata() interface even returns.  Hence sqlite3_set_auxdata()
* should be called near the end of the function implementation and the
* function implementation should not make any use of P after
* sqlite3_set_auxdata() has been called.  Furthermore, a call to
* sqlite3_get_auxdata() that occurs immediately after a corresponding call
* to sqlite3_set_auxdata() might still return NULL if an out-of-memory
* condition occurred during the sqlite3_set_auxdata() call or if the
* function is being evaluated during query planning rather than during
* query execution.
*
* ^(In practice, auxiliary data is preserved between function calls for
* function parameters that are compile-time constants, including literal
* values and [parameters] and expressions composed from the same.)^
*
* The value of the N parameter to these interfaces should be non-negative.
* Future enhancements may make use of negative N values to define new
* kinds of function caching behavior.
*
* These routines must be called from the same thread in which
* the SQL function is running.
*
* See also: [sqlite3_get_clientdata()] and [sqlite3_set_clientdata()].
```

<a id="sym-610220"></a>

## sqlite3_set_auxdata

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6012 · prototype

```
SQLITE_API void sqlite3_set_auxdata(sqlite3_context *,int N,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610221"></a>

## sqlite3_get_clientdata

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6067 · prototype

```
SQLITE_API void * sqlite3_get_clientdata(sqlite3 *,const char *)
```

Комментарий исходника

```
* CAPI3REF: Database Connection Client Data
* METHOD: sqlite3
*
* These functions are used to associate one or more named pointers
* with a [database connection].
* A call to sqlite3_set_clientdata(D,N,P,X) causes the pointer P
* to be attached to [database connection] D using name N.  Subsequent
* calls to sqlite3_get_clientdata(D,N) will return a copy of pointer P
* or a NULL pointer if there were no prior calls to
* sqlite3_set_clientdata() with the same values of D and N.
* Names are compared using strcmp() and are thus case sensitive.
*
* If P and X are both non-NULL, then the destructor X is invoked with
* argument P on the first of the following occurrences:
* <ul>
* <li> An out-of-memory error occurs during the call to
*      sqlite3_set_clientdata() which attempts to register pointer P.
* <li> A subsequent call to sqlite3_set_clientdata(D,N,P,X) is made
*      with the same D and N parameters.
* <li> The database connection closes.  SQLite does not make any guarantees
*      about the order in which destructors are called, only that all
*      destructors will be called exactly once at some point during the
*      database connection closing process.
* </ul>
*
* SQLite does not do anything with client data other than invoke
* destructors on the client data at the appropriate time.  The intended
* use for client data is to provide a mechanism for wrapper libraries
* to store additional information about an SQLite database connection.
*
* There is no limit (other than available memory) on the number of different
* client data pointers (with different names) that can be attached to a
* single database connection.  However, the implementation is optimized
* for the case of having only one or two different client data names.
* Applications and wrapper libraries are discouraged from using more than
* one client data name each.
*
* There is no way to enumerate the client data pointers
* associated with a database connection.  The N parameter can be thought
* of as a secret key such that only code that knows the secret key is able
* to access the associated data.
*
* Security Warning:  These interfaces should not be exposed in scripting
* languages or in other circumstances where it might be possible for an
* an attacker to invoke them.  Any agent that can invoke these interfaces
* can probably also take control of the process.
*
* Database connection client data is only available for SQLite
* version 3.44.0 ([dateof:3.44.0]) and later.
*
* See also: [sqlite3_set_auxdata()] and [sqlite3_get_auxdata()].
```

<a id="sym-610222"></a>

## sqlite3_set_clientdata

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6068 · prototype

```
SQLITE_API int sqlite3_set_clientdata(sqlite3 *,const char *,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610223"></a>

## sqlite3_result_blob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6235 · prototype

```
SQLITE_API void sqlite3_result_blob(sqlite3_context *,const void *,int,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Setting The Result Of An SQL Function
* METHOD: sqlite3_context
*
* These routines are used by the xFunc or xFinal callbacks that
* implement SQL functions and aggregates.  See
* [sqlite3_create_function()] and [sqlite3_create_function16()]
* for additional information.
*
* These functions work very much like the [parameter binding] family of
* functions used to bind values to host parameters in prepared statements.
* Refer to the [SQL parameter] documentation for additional information.
*
* ^The sqlite3_result_blob() interface sets the result from
* an application-defined function to be the BLOB whose content is pointed
* to by the second parameter and which is N bytes long where N is the
* third parameter.
*
* ^The sqlite3_result_zeroblob(C,N) and sqlite3_result_zeroblob64(C,N)
* interfaces set the result of the application-defined function to be
* a BLOB containing all zero bytes and N bytes in size.
*
* ^The sqlite3_result_double() interface sets the result from
* an application-defined function to be a floating point value specified
* by its 2nd argument.
*
* ^The sqlite3_result_error() and sqlite3_result_error16() functions
* cause the implemented SQL function to throw an exception.
* ^SQLite uses the string pointed to by the
* 2nd parameter of sqlite3_result_error() or sqlite3_result_error16()
* as the text of an error message.  ^SQLite interprets the error
* message string from sqlite3_result_error() as UTF-8. ^SQLite
* interprets the string from sqlite3_result_error16() as UTF-16 using
* the same [byte-order determination rules] as [sqlite3_bind_text16()].
* ^If the third parameter to sqlite3_result_error()
* or sqlite3_result_error16() is negative then SQLite takes as the error
* message all text up through the first zero character.
* ^If the third parameter to sqlite3_result_error() or
* sqlite3_result_error16() is non-negative then SQLite takes that many
* bytes (not characters) from the 2nd parameter as the error message.
* ^The sqlite3_result_error() and sqlite3_result_error16()
* routines make a private copy of the error message text before
* they return.  Hence, the calling function can deallocate or
* modify the text after they return without harm.
* ^The sqlite3_result_error_code() function changes the error code
* returned by SQLite as a result of an error in a function.  ^By default,
* the error code is SQLITE_ERROR.  ^A subsequent call to sqlite3_result_error()
* or sqlite3_result_error16() resets the error code to SQLITE_ERROR.
*
* ^The sqlite3_result_error_toobig() interface causes SQLite to throw an
* error indicating that a string or BLOB is too long to represent.
*
* ^The sqlite3_result_error_nomem() interface causes SQLite to throw an
* error indicating that a memory allocation failed.
*
* ^The sqlite3_result_int() interface sets the return value
* of the application-defined function to be the 32-bit signed integer
* value given in the 2nd argument.
* ^The sqlite3_result_int64() interface sets the return value
* of the application-defined function to be the 64-bit signed integer
* value given in the 2nd argument.
*
* ^The sqlite3_result_null() interface sets the return value
* of the application-defined function to be NULL.
*
* ^The sqlite3_result_text(), sqlite3_result_text16(),
* sqlite3_result_text16le(), and sqlite3_result_text16be() interfaces
* set the return value of the application-defined function to be
* a text string which is represented as UTF-8, UTF-16 native byte order,
* UTF-16 little endian, or UTF-16 big endian, respectively.
* ^The sqlite3_result_text64() interface sets the return value of an
* application-defined function to be a text string in an encoding
* specified by the fifth (and last) parameter, which must be one
* of [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE].
* ^SQLite takes the text result from the application from
* the 2nd parameter of the sqlite3_result_text* interfaces.
* ^If the 3rd parameter to any of the sqlite3_result_text* interfaces
* other than sqlite3_result_text64() is negative, then SQLite computes
* the string length itself by searching the 2nd parameter for the first
* zero character.
* ^If the 3rd parameter to the sqlite3_result_text* interfaces
* is non-negative, then as many bytes (not characters) of the text
* pointed to by the 2nd parameter are taken as the application-defined
* function result.  If the 3rd parameter is non-negative, then it
* must be the byte offset into the string where the NUL terminator would
* appear if the string where NUL terminated.  If any NUL characters occur
* in the string at a byte offset that is less than the value of the 3rd
* parameter, then the resulting string will contain embedded NULs and the
* result of expressions operating on strings with embedded NULs is undefined.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is a non-NULL pointer, then SQLite calls that
* function as the destructor on the text or BLOB result when it has
* finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces or to
* sqlite3_result_blob is the special constant SQLITE_STATIC, then SQLite
* assumes that the text or BLOB result is in constant space and does not
* copy the content of the parameter nor call a destructor on the content
* when it has finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is the special constant SQLITE_TRANSIENT
* then SQLite makes a copy of the result into space obtained
* from [sqlite3_malloc()] before it returns.
*
* ^For the sqlite3_result_text16(), sqlite3_result_text16le(), and
* sqlite3_result_text16be() routines, and for sqlite3_result_text64()
* when the encoding is not UTF8, if the input UTF16 begins with a
* byte-order mark (BOM, U+FEFF) then the BOM is removed from the
* string and the rest of the string is interpreted according to the
* byte-order specified by the BOM.  ^The byte-order specified by
* the BOM at the beginning of the text overrides the byte-order
* specified by the interface procedure.  ^So, for example, if
* sqlite3_result_text16le() is invoked with text that begins
* with bytes 0xfe, 0xff (a big-endian byte-order mark) then the
* first two bytes of input are skipped and the remaining input
* is interpreted as UTF16BE text.
*
* ^For UTF16 input text to the sqlite3_result_text16(),
* sqlite3_result_text16be(), sqlite3_result_text16le(), and
* sqlite3_result_text64() routines, if the text contains invalid
* UTF16 characters, the invalid characters might be converted
* into the unicode replacement character, U+FFFD.
*
* ^The sqlite3_result_value() interface sets the result of
* the application-defined function to be a copy of the
* [unprotected sqlite3_value] object specified by the 2nd parameter.  ^The
* sqlite3_result_value() interface makes a copy of the [sqlite3_value]
* so that the [sqlite3_value] specified in the parameter may change or
* be deallocated after sqlite3_result_value() returns without harm.
* ^A [protected sqlite3_value] object may always be used where an
* [unprotected sqlite3_value] object is required, so either
* kind of [sqlite3_value] object can be used with this interface.
*
* ^The sqlite3_result_pointer(C,P,T,D) interface sets the result to an
* SQL NULL value, just like [sqlite3_result_null(C)], except that it
* also associates the host-language pointer P or type T with that
* NULL value such that the pointer can be retrieved within an
* [application-defined SQL function] using [sqlite3_value_pointer()].
* ^If the D parameter is not NULL, then it is a pointer to a destructor
* for the P parameter.  ^SQLite invokes D with P as its only argument
* when SQLite is finished with P.  The T parameter should be a static
* string and preferably a string literal. The sqlite3_result_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* If these routines are called from within the different thread
* than the one containing the application-defined function that received
* the [sqlite3_context] pointer, the results are undefined.
```

<a id="sym-610224"></a>

## sqlite3_result_blob64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6236 · prototype

```
SQLITE_API void sqlite3_result_blob64(sqlite3_context *,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610225"></a>

## sqlite3_result_double

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6238 · prototype

```
SQLITE_API void sqlite3_result_double(sqlite3_context *,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-610226"></a>

## sqlite3_result_error

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6239 · prototype

```
SQLITE_API void sqlite3_result_error(sqlite3_context *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610227"></a>

## sqlite3_result_error16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6240 · prototype

```
SQLITE_API void sqlite3_result_error16(sqlite3_context *,const void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610228"></a>

## sqlite3_result_error_toobig

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6241 · prototype

```
SQLITE_API void sqlite3_result_error_toobig(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610229"></a>

## sqlite3_result_error_nomem

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6242 · prototype

```
SQLITE_API void sqlite3_result_error_nomem(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610230"></a>

## sqlite3_result_error_code

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6243 · prototype

```
SQLITE_API void sqlite3_result_error_code(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610231"></a>

## sqlite3_result_int

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6244 · prototype

```
SQLITE_API void sqlite3_result_int(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610232"></a>

## sqlite3_result_int64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6245 · prototype

```
SQLITE_API void sqlite3_result_int64(sqlite3_context *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-610233"></a>

## sqlite3_result_null

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6246 · prototype

```
SQLITE_API void sqlite3_result_null(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610234"></a>

## sqlite3_result_text

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6247 · prototype

```
SQLITE_API void sqlite3_result_text(sqlite3_context *,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610235"></a>

## sqlite3_result_text64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6248 · prototype

```
SQLITE_API void sqlite3_result_text64(sqlite3_context *,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-610236"></a>

## sqlite3_result_text16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6250 · prototype

```
SQLITE_API void sqlite3_result_text16(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610237"></a>

## sqlite3_result_text16le

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6251 · prototype

```
SQLITE_API void sqlite3_result_text16le(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610238"></a>

## sqlite3_result_text16be

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6252 · prototype

```
SQLITE_API void sqlite3_result_text16be(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610239"></a>

## sqlite3_result_value

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6253 · prototype

```
SQLITE_API void sqlite3_result_value(sqlite3_context *,sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610240"></a>

## sqlite3_result_pointer

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6254 · prototype

```
SQLITE_API void sqlite3_result_pointer(sqlite3_context *,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610241"></a>

## sqlite3_result_zeroblob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6255 · prototype

```
SQLITE_API void sqlite3_result_zeroblob(sqlite3_context *,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-610242"></a>

## sqlite3_result_zeroblob64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6256 · prototype

```
SQLITE_API int sqlite3_result_zeroblob64(sqlite3_context *,sqlite3_uint64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-610243"></a>

## sqlite3_result_subtype

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6285 · prototype

```
SQLITE_API void sqlite3_result_subtype(sqlite3_context *,unsigned int)
```

Комментарий исходника

```
* CAPI3REF: Setting The Subtype Of An SQL Function
* METHOD: sqlite3_context
*
* The sqlite3_result_subtype(C,T) function causes the subtype of
* the result from the [application-defined SQL function] with
* [sqlite3_context] C to be the value T.  Only the lower 8 bits
* of the subtype T are preserved in current versions of SQLite;
* higher order bits are discarded.
* The number of subtype bytes preserved by SQLite might increase
* in future releases of SQLite.
*
* Every [application-defined SQL function] that invokes this interface
* should include the [SQLITE_RESULT_SUBTYPE] property in its
* text encoding argument when the SQL function is
* [sqlite3_create_function|registered].  If the [SQLITE_RESULT_SUBTYPE]
* property is omitted from the function that invokes sqlite3_result_subtype(),
* then in some cases the sqlite3_result_subtype() might fail to set
* the result subtype.
*
* If SQLite is compiled with -DSQLITE_STRICT_SUBTYPE=1, then any
* SQL function that invokes the sqlite3_result_subtype() interface
* and that does not have the SQLITE_RESULT_SUBTYPE property will raise
* an error.  Future versions of SQLite might enable -DSQLITE_STRICT_SUBTYPE=1
* by default.
```

<a id="sym-610244"></a>

## sqlite3_create_collation

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6368 · prototype

```
SQLITE_API int sqlite3_create_collation(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Комментарий исходника

```
* CAPI3REF: Define New Collating Sequences
* METHOD: sqlite3
*
* ^These functions add, remove, or modify a [collation] associated
* with the [database connection] specified as the first argument.
*
* ^The name of the collation is a UTF-8 string
* for sqlite3_create_collation() and sqlite3_create_collation_v2()
* and a UTF-16 string in native byte order for sqlite3_create_collation16().
* ^Collation names that compare equal according to [sqlite3_strnicmp()] are
* considered to be the same name.
*
* ^(The third argument (eTextRep) must be one of the constants:
* <ul>
* <li> [SQLITE_UTF8],
* <li> [SQLITE_UTF16LE],
* <li> [SQLITE_UTF16BE],
* <li> [SQLITE_UTF16], or
* <li> [SQLITE_UTF16_ALIGNED].
* </ul>)^
* ^The eTextRep argument determines the encoding of strings passed
* to the collating function callback, xCompare.
* ^The [SQLITE_UTF16] and [SQLITE_UTF16_ALIGNED] values for eTextRep
* force strings to be UTF16 with native byte order.
* ^The [SQLITE_UTF16_ALIGNED] value for eTextRep forces strings to begin
* on an even byte address.
*
* ^The fourth argument, pArg, is an application data pointer that is passed
* through as the first argument to the collating function callback.
*
* ^The fifth argument, xCompare, is a pointer to the collating function.
* ^Multiple collating functions can be registered using the same name but
* with different eTextRep parameters and SQLite will use whichever
* function requires the least amount of data transformation.
* ^If the xCompare argument is NULL then the collating function is
* deleted.  ^When all collating functions having the same name are deleted,
* that collation is no longer usable.
*
* ^The collating function callback is invoked with a copy of the pArg
* application data pointer and with two strings in the encoding specified
* by the eTextRep argument.  The two integer parameters to the collating
* function callback are the length of the two strings, in bytes. The collating
* function must return an integer that is negative, zero, or positive
* if the first string is less than, equal to, or greater than the second,
* respectively.  A collating function must always return the same answer
* given the same inputs.  If two or more collating functions are registered
* to the same collation name (using different eTextRep values) then all
* must give an equivalent answer when invoked with equivalent strings.
* The collating function must obey the following properties for all
* strings A, B, and C:
*
* <ol>
* <li> If A==B then B==A.
* <li> If A==B and B==C then A==C.
* <li> If A&lt;B THEN B&gt;A.
* <li> If A&lt;B and B&lt;C then A&lt;C.
* </ol>
*
* If a collating function fails any of the above constraints and that
* collating function is registered and used, then the behavior of SQLite
* is undefined.
*
* ^The sqlite3_create_collation_v2() works like sqlite3_create_collation()
* with the addition that the xDestroy callback is invoked on pArg when
* the collating function is deleted.
* ^Collating functions are deleted when they are overridden by later
* calls to the collation creation functions or when the
* [database connection] is closed using [sqlite3_close()].
*
* ^The xDestroy callback is <u>not</u> called if the
* sqlite3_create_collation_v2() function fails.  Applications that invoke
* sqlite3_create_collation_v2() with a non-NULL xDestroy argument should
* check the return code and dispose of the application data pointer
* themselves rather than expecting SQLite to deal with it for them.
* This is different from every other SQLite interface.  The inconsistency
* is unfortunate but cannot be changed without breaking backwards
* compatibility.
*
* See also:  [sqlite3_collation_needed()] and [sqlite3_collation_needed16()].
```

<a id="sym-610245"></a>

## sqlite3_create_collation_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6375 · prototype

```
SQLITE_API int sqlite3_create_collation_v2(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610246"></a>

## sqlite3_create_collation16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6383 · prototype

```
SQLITE_API int sqlite3_create_collation16(sqlite3 *,const void * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610247"></a>

## sqlite3_collation_needed

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6418 · prototype

```
SQLITE_API int sqlite3_collation_needed(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const char *))
```

Комментарий исходника

```
* CAPI3REF: Collation Needed Callbacks
* METHOD: sqlite3
*
* ^To avoid having to register all collation sequences before a database
* can be used, a single callback function may be registered with the
* [database connection] to be invoked whenever an undefined collation
* sequence is required.
*
* ^If the function is registered using the sqlite3_collation_needed() API,
* then it is passed the names of undefined collation sequences as strings
* encoded in UTF-8. ^If sqlite3_collation_needed16() is used,
* the names are passed as UTF-16 in machine native byte order.
* ^A call to either function replaces the existing collation-needed callback.
*
* ^(When the callback is invoked, the first argument passed is a copy
* of the second argument to sqlite3_collation_needed() or
* sqlite3_collation_needed16().  The second argument is the database
* connection.  The third argument is one of [SQLITE_UTF8], [SQLITE_UTF16BE],
* or [SQLITE_UTF16LE], indicating the most desirable form of the collation
* sequence function required.  The fourth parameter is the name of the
* required collation sequence.)^
*
* The callback function should register the desired collation using
* [sqlite3_create_collation()], [sqlite3_create_collation16()], or
* [sqlite3_create_collation_v2()].
```

<a id="sym-610248"></a>

## sqlite3_collation_needed16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6423 · prototype

```
SQLITE_API int sqlite3_collation_needed16(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610249"></a>

## sqlite3_activate_cerod

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6434 · prototype

```
SQLITE_API void sqlite3_activate_cerod(const char * zPassPhrase)
```

Комментарий исходника

```
* Specify the activation key for a CEROD database.  Unless
* activated, none of the CEROD routines will work.
```

<a id="sym-610250"></a>

## sqlite3_sleep

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6463 · prototype

```
SQLITE_API int sqlite3_sleep(int)
```

Комментарий исходника

```
* CAPI3REF: Suspend Execution For A Short Time
*
* The sqlite3_sleep() function causes the current thread to suspend execution
* for at least a number of milliseconds specified in its parameter.
*
* If the operating system does not support sleep requests with
* millisecond time resolution, then the time will be rounded up to
* the nearest second. The number of milliseconds of sleep actually
* requested from the operating system is returned.
*
* ^SQLite implements this interface by calling the xSleep()
* method of the default [sqlite3_vfs] object.  If the xSleep() method
* of the default VFS is not implemented correctly, or not implemented at
* all, then the behavior of sqlite3_sleep() may deviate from the description
* in the previous paragraphs.
*
* If a negative argument is passed to sqlite3_sleep() the results vary by
* VFS and operating system.  Some system treat a negative argument as an
* instruction to sleep forever.  Others understand it to mean do not sleep
* at all. ^In SQLite version 3.42.0 and later, a negative
* argument passed into sqlite3_sleep() is changed to zero before it is relayed
* down into the xSleep method of the VFS.
```

<a id="sym-610251"></a>

## sqlite3_win32_set_directory

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6579 · prototype

```
SQLITE_API int sqlite3_win32_set_directory(unsigned long type,void * zValue)
```

Комментарий исходника

```
* CAPI3REF: Win32 Specific Interface
*
* These interfaces are available only on Windows.  The
* [sqlite3_win32_set_directory] interface is used to set the value associated
* with the [sqlite3_temp_directory] or [sqlite3_data_directory] variable, to
* zValue, depending on the value of the type parameter.  The zValue parameter
* should be NULL to cause the previous value to be freed via [sqlite3_free];
* a non-NULL value will be copied into memory obtained from [sqlite3_malloc]
* prior to being used.  The [sqlite3_win32_set_directory] interface returns
* [SQLITE_OK] to indicate success, [SQLITE_ERROR] if the type is unsupported,
* or [SQLITE_NOMEM] if memory could not be allocated.  The value of the
* [sqlite3_data_directory] variable is intended to act as a replacement for
* the current directory on the sub-platforms of Win32 where that concept is
* not present, e.g. WinRT and UWP.  The [sqlite3_win32_set_directory8] and
* [sqlite3_win32_set_directory16] interfaces behave exactly the same as the
* sqlite3_win32_set_directory interface except the string parameter must be
* UTF-8 or UTF-16, respectively.
```

<a id="sym-610252"></a>

## sqlite3_win32_set_directory8

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6583 · prototype

```
SQLITE_API int sqlite3_win32_set_directory8(unsigned long type,const char * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-610253"></a>

## sqlite3_win32_set_directory16

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6584 · prototype

```
SQLITE_API int sqlite3_win32_set_directory16(unsigned long type,const void * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-610254"></a>

## sqlite3_get_autocommit

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6617 · prototype

```
SQLITE_API int sqlite3_get_autocommit(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Test For Auto-Commit Mode
* KEYWORDS: {autocommit mode}
* METHOD: sqlite3
*
* ^The sqlite3_get_autocommit() interface returns non-zero or
* zero if the given database connection is or is not in autocommit mode,
* respectively.  ^Autocommit mode is on by default.
* ^Autocommit mode is disabled by a [BEGIN] statement.
* ^Autocommit mode is re-enabled by a [COMMIT] or [ROLLBACK].
*
* If certain kinds of errors occur on a statement within a multi-statement
* transaction (errors including [SQLITE_FULL], [SQLITE_IOERR],
* [SQLITE_NOMEM], [SQLITE_BUSY], and [SQLITE_INTERRUPT]) then the
* transaction might be rolled back automatically.  The only way to
* find out whether SQLite automatically rolled back the transaction after
* an error is to use this function.
*
* If another thread changes the autocommit status of the database
* connection while this routine is running, then the return value
* is undefined.
```

<a id="sym-610255"></a>

## sqlite3_db_handle

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6630 · prototype

```
SQLITE_API sqlite3 * sqlite3_db_handle(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Find The Database Handle Of A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_db_handle interface returns the [database connection] handle
* to which a [prepared statement] belongs.  ^The [database connection]
* returned by sqlite3_db_handle is the same [database connection]
* that was the first argument
* to the [sqlite3_prepare_v2()] call (or its variants) that was used to
* create the statement in the first place.
```

<a id="sym-610256"></a>

## sqlite3_db_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6652 · prototype

```
SQLITE_API const char * sqlite3_db_name(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Return The Schema Name For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_name(D,N) interface returns a pointer to the schema name
* for the N-th database on database connection D, or a NULL pointer of N is
* out of range.  An N value of 0 means the main database file.  An N of 1 is
* the "temp" schema.  Larger values of N correspond to various ATTACH-ed
* databases.
*
* Space to hold the string that is returned by sqlite3_db_name() is managed
* by SQLite itself.  The string might be deallocated by any operation that
* changes the schema, including [ATTACH] or [DETACH] or calls to
* [sqlite3_serialize()] or [sqlite3_deserialize()], even operations that
* occur on a different thread.  Applications that need to
* remember the string long-term should make their own copy.  Applications that
* are accessing the same database connection simultaneously on multiple
* threads should mutex-protect calls to this API and should make their own
* private copy of the result prior to releasing the mutex.
```

<a id="sym-610257"></a>

## sqlite3_db_filename

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6684 · prototype

```
SQLITE_API sqlite3_filename sqlite3_db_filename(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Return The Filename For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_filename(D,N) interface returns a pointer to the filename
* associated with database N of connection D.
* ^If there is no attached database N on the database
* connection D, or if database N is a temporary or in-memory database, then
* this function will return either a NULL pointer or an empty string.
*
* ^The string value returned by this routine is owned and managed by
* the database connection.  ^The value will be valid until the database N
* is [DETACH]-ed or until the database connection closes.
*
* ^The filename returned by this function is the output of the
* xFullPathname method of the [VFS].  ^In other words, the filename
* will be an absolute pathname, even if the filename used
* to open the database originally was a URI or relative pathname.
*
* If the filename pointer returned by this routine is not NULL, then it
* can be used as the filename input parameter to these routines:
* <ul>
* <li> [sqlite3_uri_parameter()]
* <li> [sqlite3_uri_boolean()]
* <li> [sqlite3_uri_int64()]
* <li> [sqlite3_filename_database()]
* <li> [sqlite3_filename_journal()]
* <li> [sqlite3_filename_wal()]
* </ul>
```

<a id="sym-610258"></a>

## sqlite3_db_readonly

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6694 · prototype

```
SQLITE_API int sqlite3_db_readonly(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Determine if a database is read-only
* METHOD: sqlite3
*
* ^The sqlite3_db_readonly(D,N) interface returns 1 if the database N
* of connection D is read-only, 0 if it is read/write, or -1 if N is not
* the name of a database on connection D.
```

<a id="sym-610259"></a>

## sqlite3_txn_state

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6712 · prototype

```
SQLITE_API int sqlite3_txn_state(sqlite3 *,const char * zSchema)
```

Комментарий исходника

```
* CAPI3REF: Determine the transaction state of a database
* METHOD: sqlite3
*
* ^The sqlite3_txn_state(D,S) interface returns the current
* [transaction state] of schema S in database connection D.  ^If S is NULL,
* then the highest transaction state of any schema on database connection D
* is returned.  Transaction states are (in order of lowest to highest):
* <ol>
* <li value="0"> SQLITE_TXN_NONE
* <li value="1"> SQLITE_TXN_READ
* <li value="2"> SQLITE_TXN_WRITE
* </ol>
* ^If the S argument to sqlite3_txn_state(D,S) is not the name of
* a valid schema, then -1 is returned.
```

<a id="sym-610260"></a>

## sqlite3_next_stmt

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6761 · prototype

```
SQLITE_API sqlite3_stmt * sqlite3_next_stmt(sqlite3 * pDb,sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Find the next prepared statement
* METHOD: sqlite3
*
* ^This interface returns a pointer to the next [prepared statement] after
* pStmt associated with the [database connection] pDb.  ^If pStmt is NULL
* then this interface returns a pointer to the first prepared statement
* associated with the database connection pDb.  ^If no prepared statement
* satisfies the conditions of this routine, it returns NULL.
*
* The [database connection] pointer D in a call to
* [sqlite3_next_stmt(D,S)] must refer to an open database
* connection and in particular must not be a NULL pointer.
```

<a id="sym-610261"></a>

## sqlite3_commit_hook

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6810 · prototype

```
SQLITE_API void * sqlite3_commit_hook(sqlite3 *,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Commit And Rollback Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_commit_hook() interface registers a callback
* function to be invoked whenever a transaction is [COMMIT | committed].
* ^Any callback set by a previous call to sqlite3_commit_hook()
* for the same database connection is overridden.
* ^The sqlite3_rollback_hook() interface registers a callback
* function to be invoked whenever a transaction is [ROLLBACK | rolled back].
* ^Any callback set by a previous call to sqlite3_rollback_hook()
* for the same database connection is overridden.
* ^The pArg argument is passed through to the callback.
* ^If the callback on a commit hook function returns non-zero,
* then the commit is converted into a rollback.
*
* ^The sqlite3_commit_hook(D,C,P) and sqlite3_rollback_hook(D,C,P) functions
* return the P argument from the previous call of the same function
* on the same [database connection] D, or NULL for
* the first call for each function on D.
*
* The commit and rollback hook callbacks are not reentrant.
* The callback implementation must not do anything that will modify
* the database connection that invoked the callback.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the commit
* or rollback hook in the first place.
* Note that running any other SQL statements, including SELECT statements,
* or merely calling [sqlite3_prepare_v2()] and [sqlite3_step()] will modify
* the database connections for the meaning of "modify" in this paragraph.
*
* ^Registering a NULL function disables the callback.
*
* ^When the commit hook callback routine returns zero, the [COMMIT]
* operation is allowed to continue normally.  ^If the commit hook
* returns non-zero, then the [COMMIT] is converted into a [ROLLBACK].
* ^The rollback hook is invoked on a rollback that results from a commit
* hook returning non-zero, just as it would be with any other rollback.
*
* ^For the purposes of this API, a transaction is said to have been
* rolled back if an explicit "ROLLBACK" statement is executed, or
* an error or constraint causes an implicit rollback to occur.
* ^The rollback callback is not invoked if a transaction is
* automatically rolled back because the database connection is closed.
*
* See also the [sqlite3_update_hook()] interface.
```

<a id="sym-610262"></a>

## sqlite3_rollback_hook

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6811 · prototype

```
SQLITE_API void * sqlite3_rollback_hook(sqlite3 *,void (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610263"></a>

## sqlite3_autovacuum_pages

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6871 · prototype

```
SQLITE_API int sqlite3_autovacuum_pages(sqlite3 * db,unsigned int (*)(void *,const char *,unsigned int,unsigned int,unsigned int),void *,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Autovacuum Compaction Amount Callback
* METHOD: sqlite3
*
* ^The sqlite3_autovacuum_pages(D,C,P,X) interface registers a callback
* function C that is invoked prior to each autovacuum of the database
* file.  ^The callback is passed a copy of the generic data pointer (P),
* the schema-name of the attached database that is being autovacuumed,
* the size of the database file in pages, the number of free pages,
* and the number of bytes per page, respectively.  The callback should
* return the number of free pages that should be removed by the
* autovacuum.  ^If the callback returns zero, then no autovacuum happens.
* ^If the value returned is greater than or equal to the number of
* free pages, then a complete autovacuum happens.
*
* <p>^If there are multiple ATTACH-ed database files that are being
* modified as part of a transaction commit, then the autovacuum pages
* callback is invoked separately for each file.
*
* <p><b>The callback is not reentrant.</b> The callback function should
* not attempt to invoke any other SQLite interface.  If it does, bad
* things may happen, including segmentation faults and corrupt database
* files.  The callback function should be a simple function that
* does some arithmetic on its input parameters and returns a result.
*
* ^The X parameter to sqlite3_autovacuum_pages(D,C,P,X) is an optional
* destructor for the P parameter.  ^If X is not NULL, then X(P) is
* invoked whenever the database connection closes or when the callback
* is overwritten by another invocation of sqlite3_autovacuum_pages().
*
* <p>^There is only one autovacuum pages callback per database connection.
* ^Each call to the sqlite3_autovacuum_pages() interface overrides all
* previous invocations for that database connection.  ^If the callback
* argument (C) to sqlite3_autovacuum_pages(D,C,P,X) is a NULL pointer,
* then the autovacuum steps callback is canceled.  The return value
* from sqlite3_autovacuum_pages() is normally SQLITE_OK, but might
* be some other error code if something goes wrong.  The current
* implementation will only return SQLITE_OK or SQLITE_MISUSE, but other
* return codes might be added in future releases.
*
* <p>If no autovacuum pages callback is specified (the usual case) or
* a NULL pointer is provided for the callback,
* then the default behavior is to vacuum all free pages.  So, in other
* words, the default behavior is the same as if the callback function
* were something like this:
*
* <blockquote><pre>
* &nbsp;   unsigned int demonstration_autovac_pages_callback(
* &nbsp;     void *pClientData,
* &nbsp;     const char *zSchema,
* &nbsp;     unsigned int nDbPage,
* &nbsp;     unsigned int nFreePage,
* &nbsp;     unsigned int nBytePerPage
* &nbsp;   ){
* &nbsp;     return nFreePage;
* &nbsp;   }
* </pre></blockquote>
```

<a id="sym-610264"></a>

## sqlite3_update_hook

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6934 · prototype

```
SQLITE_API void * sqlite3_update_hook(sqlite3 *,void (*)(void *,int,char const *,char const *,sqlite3_int64),void *)
```

Комментарий исходника

```
* CAPI3REF: Data Change Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_update_hook() interface registers a callback function
* with the [database connection] identified by the first argument
* to be invoked whenever a row is updated, inserted or deleted in
* a [rowid table].
* ^Any callback set by a previous call to this function
* for the same database connection is overridden.
*
* ^The second argument is a pointer to the function to invoke when a
* row is updated, inserted or deleted in a rowid table.
* ^The first argument to the callback is a copy of the third argument
* to sqlite3_update_hook().
* ^The second callback argument is one of [SQLITE_INSERT], [SQLITE_DELETE],
* or [SQLITE_UPDATE], depending on the operation that caused the callback
* to be invoked.
* ^The third and fourth arguments to the callback contain pointers to the
* database and table name containing the affected row.
* ^The final callback parameter is the [rowid] of the row.
* ^In the case of an update, this is the [rowid] after the update takes place.
*
* ^(The update hook is not invoked when internal system tables are
* modified (i.e. sqlite_sequence).)^
* ^The update hook is not invoked when [WITHOUT ROWID] tables are modified.
*
* ^In the current implementation, the update hook
* is not invoked when conflicting rows are deleted because of an
* [ON CONFLICT | ON CONFLICT REPLACE] clause.  ^Nor is the update hook
* invoked when rows are deleted using the [truncate optimization].
* The exceptions defined in this paragraph might change in a future
* release of SQLite.
*
* Whether the update hook is invoked before or after the
* corresponding change is currently unspecified and may differ
* depending on the type of change. Do not rely on the order of the
* hook call with regards to the final result of the operation which
* triggers the hook.
*
* The update hook implementation must not do anything that will modify
* the database connection that invoked the update hook.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the update hook.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^The sqlite3_update_hook(D,C,P) function
* returns the P argument from the previous call
* on the same [database connection] D, or NULL for
* the first call on D.
*
* See also the [sqlite3_commit_hook()], [sqlite3_rollback_hook()],
* and [sqlite3_preupdate_hook()] interfaces.
```

<a id="sym-610265"></a>

## sqlite3_enable_shared_cache

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 6984 · prototype

```
SQLITE_API int sqlite3_enable_shared_cache(int)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Shared Pager Cache
*
* ^(This routine enables or disables the sharing of the database cache
* and schema data structures between [database connection | connections]
* to the same database. Sharing is enabled if the argument is true
* and disabled if the argument is false.)^
*
* This interface is omitted if SQLite is compiled with
* [-DSQLITE_OMIT_SHARED_CACHE].  The [-DSQLITE_OMIT_SHARED_CACHE]
* compile-time option is recommended because the
* [use of shared cache mode is discouraged].
*
* ^Cache sharing is enabled and disabled for an entire process.
* This is a change as of SQLite [version 3.5.0] ([dateof:3.5.0]).
* In prior versions of SQLite,
* sharing was enabled or disabled for each thread separately.
*
* ^(The cache sharing mode set by this interface effects all subsequent
* calls to [sqlite3_open()], [sqlite3_open_v2()], and [sqlite3_open16()].
* Existing database connections continue to use the sharing mode
* that was in effect at the time they were opened.)^
*
* ^(This routine returns [SQLITE_OK] if shared cache was enabled or disabled
* successfully.  An [error code] is returned otherwise.)^
*
* ^Shared cache is disabled by default. It is recommended that it stay
* that way.  In other words, do not use this routine.  This interface
* continues to be provided for historical compatibility, but its use is
* discouraged.  Any use of shared cache is discouraged.  If shared cache
* must be used, it is recommended that shared cache only be enabled for
* individual database connections using the [sqlite3_open_v2()] interface
* with the [SQLITE_OPEN_SHAREDCACHE] flag.
*
* Note: This method is disabled on MacOS X 10.7 and iOS version 5.0
* and will always return SQLITE_MISUSE. On those systems,
* shared cache mode should be enabled per-database connection via
* [sqlite3_open_v2()] with [SQLITE_OPEN_SHAREDCACHE].
*
* This interface is threadsafe on processors where writing a
* 32-bit integer is atomic.
*
* See Also:  [SQLite Shared-Cache Mode]
```

<a id="sym-610266"></a>

## sqlite3_release_memory

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7000 · prototype

```
SQLITE_API int sqlite3_release_memory(int)
```

Комментарий исходника

```
* CAPI3REF: Attempt To Free Heap Memory
*
* ^The sqlite3_release_memory() interface attempts to free N bytes
* of heap memory by deallocating non-essential memory allocations
* held by the database library.   Memory used to cache database
* pages to improve performance is an example of non-essential memory.
* ^sqlite3_release_memory() returns the number of bytes actually freed,
* which might be more or less than the amount requested.
* ^The sqlite3_release_memory() routine is a no-op returning zero
* if SQLite is not compiled with [SQLITE_ENABLE_MEMORY_MANAGEMENT].
*
* See also: [sqlite3_db_release_memory()]
```

<a id="sym-610267"></a>

## sqlite3_db_release_memory

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7014 · prototype

```
SQLITE_API int sqlite3_db_release_memory(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Free Memory Used By A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_release_memory(D) interface attempts to free as much heap
* memory as possible from database connection D. Unlike the
* [sqlite3_release_memory()] interface, this interface is in effect even
* when the [SQLITE_ENABLE_MEMORY_MANAGEMENT] compile-time option is
* omitted.
*
* See also: [sqlite3_release_memory()]
```

<a id="sym-610268"></a>

## sqlite3_soft_heap_limit64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7080 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_soft_heap_limit64(sqlite3_int64 N)
```

Комментарий исходника

```
* CAPI3REF: Impose A Limit On Heap Size
*
* These interfaces impose limits on the amount of heap memory that will be
* by all database connections within a single process.
*
* ^The sqlite3_soft_heap_limit64() interface sets and/or queries the
* soft limit on the amount of heap memory that may be allocated by SQLite.
* ^SQLite strives to keep heap memory utilization below the soft heap
* limit by reducing the number of pages held in the page cache
* as heap memory usages approaches the limit.
* ^The soft heap limit is "soft" because even though SQLite strives to stay
* below the limit, it will exceed the limit rather than generate
* an [SQLITE_NOMEM] error.  In other words, the soft heap limit
* is advisory only.
*
* ^The sqlite3_hard_heap_limit64(N) interface sets a hard upper bound of
* N bytes on the amount of memory that will be allocated.  ^The
* sqlite3_hard_heap_limit64(N) interface is similar to
* sqlite3_soft_heap_limit64(N) except that memory allocations will fail
* when the hard heap limit is reached.
*
* ^The return value from both sqlite3_soft_heap_limit64() and
* sqlite3_hard_heap_limit64() is the size of
* the heap limit prior to the call, or negative in the case of an
* error.  ^If the argument N is negative
* then no change is made to the heap limit.  Hence, the current
* size of heap limits can be determined by invoking
* sqlite3_soft_heap_limit64(-1) or sqlite3_hard_heap_limit(-1).
*
* ^Setting the heap limits to zero disables the heap limiter mechanism.
*
* ^The soft heap limit may not be greater than the hard heap limit.
* ^If the hard heap limit is enabled and if sqlite3_soft_heap_limit(N)
* is invoked with a value of N that is greater than the hard heap limit,
* the soft heap limit is set to the value of the hard heap limit.
* ^The soft heap limit is automatically enabled whenever the hard heap
* limit is enabled. ^When sqlite3_hard_heap_limit64(N) is invoked and
* the soft heap limit is outside the range of 1..N, then the soft heap
* limit is set to N.  ^Invoking sqlite3_soft_heap_limit64(0) when the
* hard heap limit is enabled makes the soft heap limit equal to the
* hard heap limit.
*
* The memory allocation limits can also be adjusted using
* [PRAGMA soft_heap_limit] and [PRAGMA hard_heap_limit].
*
* ^(The heap limits are not enforced in the current implementation
* if one or more of following conditions are true:
*
* <ul>
* <li> The limit value is set to zero.
* <li> Memory accounting is disabled using a combination of the
*      [sqlite3_config]([SQLITE_CONFIG_MEMSTATUS],...) start-time option and
*      the [SQLITE_DEFAULT_MEMSTATUS] compile-time option.
* <li> An alternative page cache implementation is specified using
*      [sqlite3_config]([SQLITE_CONFIG_PCACHE2],...).
* <li> The page cache allocates from its own memory pool supplied
*      by [sqlite3_config]([SQLITE_CONFIG_PAGECACHE],...) rather than
*      from the heap.
* </ul>)^
*
* The circumstances under which SQLite will enforce the heap limits may
* changes in future releases of SQLite.
```

<a id="sym-610269"></a>

## sqlite3_hard_heap_limit64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7081 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_hard_heap_limit64(sqlite3_int64 N)
```

Реализация для этой записи пока не установлена.

<a id="sym-610270"></a>

## sqlite3_soft_heap_limit

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7092 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_soft_heap_limit(int N)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Soft Heap Limit Interface
* DEPRECATED
*
* This is a deprecated version of the [sqlite3_soft_heap_limit64()]
* interface.  This routine is provided for historical compatibility
* only.  All new applications should use the
* [sqlite3_soft_heap_limit64()] interface rather than this one.
```

<a id="sym-610271"></a>

## sqlite3_table_column_metadata

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7164 · prototype

```
SQLITE_API int sqlite3_table_column_metadata(sqlite3 * db,const char * zDbName,const char * zTableName,const char * zColumnName,char const ** pzDataType,char const ** pzCollSeq,int * pNotNull,int * pPrimaryKey,int * pAutoinc)
```

Комментарий исходника

```
* CAPI3REF: Extract Metadata About A Column Of A Table
* METHOD: sqlite3
*
* ^(The sqlite3_table_column_metadata(X,D,T,C,....) routine returns
* information about column C of table T in database D
* on [database connection] X.)^  ^The sqlite3_table_column_metadata()
* interface returns SQLITE_OK and fills in the non-NULL pointers in
* the final five arguments with appropriate values if the specified
* column exists.  ^The sqlite3_table_column_metadata() interface returns
* SQLITE_ERROR if the specified column does not exist.
* ^If the column-name parameter to sqlite3_table_column_metadata() is a
* NULL pointer, then this routine simply checks for the existence of the
* table and returns SQLITE_OK if the table exists and SQLITE_ERROR if it
* does not.  If the table name parameter T in a call to
* sqlite3_table_column_metadata(X,D,T,C,...) is NULL then the result is
* undefined behavior.
*
* ^The column is identified by the second, third and fourth parameters to
* this function. ^(The second parameter is either the name of the database
* (i.e. "main", "temp", or an attached database) containing the specified
* table or NULL.)^ ^If it is NULL, then all attached databases are searched
* for the table using the same algorithm used by the database engine to
* resolve unqualified table references.
*
* ^The third and fourth parameters to this function are the table and column
* name of the desired column, respectively.
*
* ^Metadata is returned by writing to the memory locations passed as the 5th
* and subsequent parameters to this function. ^Any of these arguments may be
* NULL, in which case the corresponding element of metadata is omitted.
*
* ^(<blockquote>
* <table border="1">
* <tr><th> Parameter <th> Output<br>Type <th>  Description
*
* <tr><td> 5th <td> const char* <td> Data type
* <tr><td> 6th <td> const char* <td> Name of default collation sequence
* <tr><td> 7th <td> int         <td> True if column has a NOT NULL constraint
* <tr><td> 8th <td> int         <td> True if column is part of the PRIMARY KEY
* <tr><td> 9th <td> int         <td> True if column is [AUTOINCREMENT]
* </table>
* </blockquote>)^
*
* ^The memory pointed to by the character pointers returned for the
* declaration type and collation sequence is valid until the next
* call to any SQLite API function.
*
* ^If the specified table is actually a view, an [error code] is returned.
*
* ^If the specified column is "rowid", "oid" or "_rowid_" and the table
* is not a [WITHOUT ROWID] table and an
* [INTEGER PRIMARY KEY] column has been explicitly declared, then the output
* parameters are set for the explicitly declared column. ^(If there is no
* [INTEGER PRIMARY KEY] column, then the outputs
* for the [rowid] are set as follows:
*
* <pre>
*     data type: "INTEGER"
*     collation sequence: "BINARY"
*     not null: 0
*     primary key: 1
*     auto increment: 0
* </pre>)^
*
* ^This function causes all database schemas to be read from disk and
* parsed, if that has not already been done, and returns an error if
* any errors are encountered while loading the schema.
```

<a id="sym-610272"></a>

## sqlite3_load_extension

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7220 · prototype

```
SQLITE_API int sqlite3_load_extension(sqlite3 * db,const char * zFile,const char * zProc,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load An Extension
* METHOD: sqlite3
*
* ^This interface loads an SQLite extension library from the named file.
*
* ^The sqlite3_load_extension() interface attempts to load an
* [SQLite extension] library contained in the file zFile.  If
* the file cannot be loaded directly, attempts are made to load
* with various operating-system specific extensions added.
* So for example, if "samplelib" cannot be loaded, then names like
* "samplelib.so" or "samplelib.dylib" or "samplelib.dll" might
* be tried also.
*
* ^The entry point is zProc.
* ^(zProc may be 0, in which case SQLite will try to come up with an
* entry point name on its own.  It first tries "sqlite3_extension_init".
* If that does not work, it constructs a name "sqlite3_X_init" where the
* X is consists of the lower-case equivalent of all ASCII alphabetic
* characters in the filename from the last "/" to the first following
* "." and omitting any initial "lib".)^
* ^The sqlite3_load_extension() interface returns
* [SQLITE_OK] on success and [SQLITE_ERROR] if something goes wrong.
* ^If an error occurs and pzErrMsg is not 0, then the
* [sqlite3_load_extension()] interface shall attempt to
* fill *pzErrMsg with error message text stored in memory
* obtained from [sqlite3_malloc()]. The calling function
* should free this memory by calling [sqlite3_free()].
*
* ^Extension loading must be enabled using
* [sqlite3_enable_load_extension()] or
* [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],1,NULL)
* prior to calling this API,
* otherwise an error will be returned.
*
* <b>Security warning:</b> It is recommended that the
* [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method be used to enable only this
* interface.  The use of the [sqlite3_enable_load_extension()] interface
* should be avoided.  This will keep the SQL function [load_extension()]
* disabled and prevent SQL injections from giving attackers
* access to extension loading capabilities.
*
* See also the [load_extension() SQL function].
```

<a id="sym-610273"></a>

## sqlite3_enable_load_extension

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7252 · prototype

```
SQLITE_API int sqlite3_enable_load_extension(sqlite3 * db,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extension Loading
* METHOD: sqlite3
*
* ^So as not to open security holes in older applications that are
* unprepared to deal with [extension loading], and as a means of disabling
* [extension loading] while evaluating user-entered SQL, the following API
* is provided to turn the [sqlite3_load_extension()] mechanism on and off.
*
* ^Extension loading is off by default.
* ^Call the sqlite3_enable_load_extension() routine with onoff==1
* to turn extension loading on and call it with onoff==0 to turn
* it back off again.
*
* ^This interface enables or disables both the C-API
* [sqlite3_load_extension()] and the SQL function [load_extension()].
* ^(Use [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],..)
* to enable or disable only the C-API.)^
*
* <b>Security warning:</b> It is recommended that extension loading
* be enabled using the [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method
* rather than this interface, so the [load_extension()] SQL function
* remains disabled. This will prevent SQL injections from giving attackers
* access to extension loading capabilities.
```

<a id="sym-610274"></a>

## sqlite3_auto_extension

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7290 · prototype

```
SQLITE_API int sqlite3_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Automatically Load Statically Linked Extensions
*
* ^This interface causes the xEntryPoint() function to be invoked for
* each new [database connection] that is created.  The idea here is that
* xEntryPoint() is the entry point for a statically linked [SQLite extension]
* that is to be automatically loaded into all new database connections.
*
* ^(Even though the function prototype shows that xEntryPoint() takes
* no arguments and returns void, SQLite invokes xEntryPoint() with three
* arguments and expects an integer result as if the signature of the
* entry point where as follows:
*
* <blockquote><pre>
* &nbsp;  int xEntryPoint(
* &nbsp;    sqlite3 *db,
* &nbsp;    const char **pzErrMsg,
* &nbsp;    const struct sqlite3_api_routines *pThunk
* &nbsp;  );
* </pre></blockquote>)^
*
* If the xEntryPoint routine encounters an error, it should make *pzErrMsg
* point to an appropriate error message (obtained from [sqlite3_mprintf()])
* and return an appropriate [error code].  ^SQLite ensures that *pzErrMsg
* is NULL before calling the xEntryPoint().  ^SQLite will invoke
* [sqlite3_free()] on *pzErrMsg after xEntryPoint() returns.  ^If any
* xEntryPoint() returns an error, the [sqlite3_open()], [sqlite3_open16()],
* or [sqlite3_open_v2()] call that provoked the xEntryPoint() will fail.
*
* ^Calling sqlite3_auto_extension(X) with an entry point X that is already
* on the list of automatic extensions is a harmless no-op. ^No entry point
* will be called more than once for each database connection that is opened.
*
* See also: [sqlite3_reset_auto_extension()]
* and [sqlite3_cancel_auto_extension()]
```

<a id="sym-610275"></a>

## sqlite3_cancel_auto_extension

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7302 · prototype

```
SQLITE_API int sqlite3_cancel_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Cancel Automatic Extension Loading
*
* ^The [sqlite3_cancel_auto_extension(X)] interface unregisters the
* initialization routine X that was registered using a prior call to
* [sqlite3_auto_extension(X)].  ^The [sqlite3_cancel_auto_extension(X)]
* routine returns 1 if initialization routine X was successfully
* unregistered and it returns 0 if X was not on the list of initialization
* routines.
```

<a id="sym-610276"></a>

## sqlite3_reset_auto_extension

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7310 · prototype

```
SQLITE_API void sqlite3_reset_auto_extension(void)
```

Комментарий исходника

```
* CAPI3REF: Reset Automatic Extension Loading
*
* ^This interface disables all automatic extensions previously
* registered using [sqlite3_auto_extension()].
```

<a id="sym-610277"></a>

## sqlite3_create_module

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7613 · prototype

```
SQLITE_API int sqlite3_create_module(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData)
```

Комментарий исходника

```
* CAPI3REF: Register A Virtual Table Implementation
* METHOD: sqlite3
*
* ^These routines are used to register a new [virtual table module] name.
* ^Module names must be registered before
* creating a new [virtual table] using the module and before using a
* preexisting [virtual table] for the module.
*
* ^The module name is registered on the [database connection] specified
* by the first parameter.  ^The name of the module is given by the
* second parameter.  ^The third parameter is a pointer to
* the implementation of the [virtual table module].   ^The fourth
* parameter is an arbitrary client data pointer that is passed through
* into the [xCreate] and [xConnect] methods of the virtual table module
* when a new virtual table is be being created or reinitialized.
*
* ^The sqlite3_create_module_v2() interface has a fifth parameter which
* is a pointer to a destructor for the pClientData.  ^SQLite will
* invoke the destructor function (if it is not NULL) when SQLite
* no longer needs the pClientData pointer.  ^The destructor will also
* be invoked if the call to sqlite3_create_module_v2() fails.
* ^The sqlite3_create_module()
* interface is equivalent to sqlite3_create_module_v2() with a NULL
* destructor.
*
* ^If the third parameter (the pointer to the sqlite3_module object) is
* NULL then no new module is created and any existing modules with the
* same name are dropped.
*
* See also: [sqlite3_drop_modules()]
```

<a id="sym-610278"></a>

## sqlite3_create_module_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7619 · prototype

```
SQLITE_API int sqlite3_create_module_v2(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData,void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-610279"></a>

## sqlite3_drop_modules

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7639 · prototype

```
SQLITE_API int sqlite3_drop_modules(sqlite3 * db,const char ** azKeep)
```

Комментарий исходника

```
* CAPI3REF: Remove Unnecessary Virtual Table Implementations
* METHOD: sqlite3
*
* ^The sqlite3_drop_modules(D,L) interface removes all virtual
* table modules from database connection D except those named on list L.
* The L parameter must be either NULL or a pointer to an array of pointers
* to strings where the array is terminated by a single NULL pointer.
* ^If the L parameter is NULL, then all virtual table modules are removed.
*
* See also: [sqlite3_create_module()]
```

<a id="sym-610280"></a>

## sqlite3_declare_vtab

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7699 · prototype

```
SQLITE_API int sqlite3_declare_vtab(sqlite3 *,const char * zSQL)
```

Комментарий исходника

```
* CAPI3REF: Declare The Schema Of A Virtual Table
*
* ^The [xCreate] and [xConnect] methods of a
* [virtual table module] call this interface
* to declare the format (the names and datatypes of the columns) of
* the virtual tables they implement.
```

<a id="sym-610281"></a>

## sqlite3_overload_function

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7718 · prototype

```
SQLITE_API int sqlite3_overload_function(sqlite3 *,const char * zFuncName,int nArg)
```

Комментарий исходника

```
* CAPI3REF: Overload A Function For A Virtual Table
* METHOD: sqlite3
*
* ^(Virtual tables can provide alternative implementations of functions
* using the [xFindFunction] method of the [virtual table module].
* But global versions of those functions
* must exist in order to be overloaded.)^
*
* ^(This API makes sure a global version of a function with a particular
* name and number of parameters exists.  If no such function exists
* before this API is called, a new function is created.)^  ^The implementation
* of the new function always causes an exception to be thrown.  So
* the new function is not good for anything by itself.  Its only
* purpose is to be a placeholder function that can be overloaded
* by a [virtual table].
```

<a id="sym-610282"></a>

## sqlite3_blob_open

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7817 · prototype

```
SQLITE_API int sqlite3_blob_open(sqlite3 *,const char * zDb,const char * zTable,const char * zColumn,sqlite3_int64 iRow,int flags,sqlite3_blob ** ppBlob)
```

Комментарий исходника

```
* CAPI3REF: Open A BLOB For Incremental I/O
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_blob
*
* ^(This interfaces opens a [BLOB handle | handle] to the BLOB located
* in row iRow, column zColumn, table zTable in database zDb;
* in other words, the same BLOB that would be selected by:
*
* <pre>
*     SELECT zColumn FROM zDb.zTable WHERE [rowid] = iRow;
* </pre>)^
*
* ^(Parameter zDb is not the filename that contains the database, but
* rather the symbolic name of the database. For attached databases, this is
* the name that appears after the AS keyword in the [ATTACH] statement.
* For the main database file, the database name is "main". For TEMP
* tables, the database name is "temp".)^
*
* ^If the flags parameter is non-zero, then the BLOB is opened for read
* and write access. ^If the flags parameter is zero, the BLOB is opened for
* read-only access.
*
* ^(On success, [SQLITE_OK] is returned and the new [BLOB handle] is stored
* in *ppBlob. Otherwise an [error code] is returned and, unless the error
* code is SQLITE_MISUSE, *ppBlob is set to NULL.)^ ^This means that, provided
* the API is not misused, it is always safe to call [sqlite3_blob_close()]
* on *ppBlob after this function it returns.
*
* This function fails with SQLITE_ERROR if any of the following are true:
* <ul>
*   <li> ^(Database zDb does not exist)^,
*   <li> ^(Table zTable does not exist within database zDb)^,
*   <li> ^(Table zTable is a WITHOUT ROWID table)^,
*   <li> ^(Column zColumn does not exist)^,
*   <li> ^(Row iRow is not present in the table)^,
*   <li> ^(The specified column of row iRow contains a value that is not
*         a TEXT or BLOB value)^,
*   <li> ^(Column zColumn is part of an index, PRIMARY KEY or UNIQUE
*         constraint and the blob is being opened for read/write access)^,
*   <li> ^([foreign key constraints | Foreign key constraints] are enabled,
*         column zColumn is part of a [child key] definition and the blob is
*         being opened for read/write access)^.
* </ul>
*
* ^Unless it returns SQLITE_MISUSE, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* A BLOB referenced by sqlite3_blob_open() may be read using the
* [sqlite3_blob_read()] interface and modified by using
* [sqlite3_blob_write()].  The [BLOB handle] can be moved to a
* different row of the same table using the [sqlite3_blob_reopen()]
* interface.  However, the column, table, or database of a [BLOB handle]
* cannot be changed after the [BLOB handle] is opened.
*
* ^(If the row that a BLOB handle points to is modified by an
* [UPDATE], [DELETE], or by [ON CONFLICT] side-effects
* then the BLOB handle is marked as "expired".
* This is true if any column of the row is changed, even a column
* other than the one the BLOB handle is open on.)^
* ^Calls to [sqlite3_blob_read()] and [sqlite3_blob_write()] for
* an expired BLOB handle fail with a return code of [SQLITE_ABORT].
* ^(Changes written into a BLOB prior to the BLOB expiring are not
* rolled back by the expiration of the BLOB.  Such changes will eventually
* commit if the transaction continues to completion.)^
*
* ^Use the [sqlite3_blob_bytes()] interface to determine the size of
* the opened blob.  ^The size of a blob may not be changed by this
* interface.  Use the [UPDATE] SQL command to change the size of a
* blob.
*
* ^The [sqlite3_bind_zeroblob()] and [sqlite3_result_zeroblob()] interfaces
* and the built-in [zeroblob] SQL function may be used to create a
* zero-filled blob to read or write using the incremental-blob interface.
*
* To avoid a resource leak, every open [BLOB handle] should eventually
* be released by a call to [sqlite3_blob_close()].
*
* See also: [sqlite3_blob_close()],
* [sqlite3_blob_reopen()], [sqlite3_blob_read()],
* [sqlite3_blob_bytes()], [sqlite3_blob_write()].
```

<a id="sym-610283"></a>

## sqlite3_blob_reopen

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7850 · prototype

```
SQLITE_API int sqlite3_blob_reopen(sqlite3_blob *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Move a BLOB Handle to a New Row
* METHOD: sqlite3_blob
*
* ^This function is used to move an existing [BLOB handle] so that it points
* to a different row of the same database table. ^The new row is identified
* by the rowid value passed as the second argument. Only the row can be
* changed. ^The database, table and column on which the blob handle is open
* remain the same. Moving an existing [BLOB handle] to a new row is
* faster than closing the existing handle and opening a new one.
*
* ^(The new row must meet the same criteria as for [sqlite3_blob_open()] -
* it must exist and there must be either a blob or text value stored in
* the nominated column.)^ ^If the new row is not present in the table, or if
* it does not contain a blob or text value, or if another error occurs, an
* SQLite error code is returned and the blob handle is considered aborted.
* ^All subsequent calls to [sqlite3_blob_read()], [sqlite3_blob_write()] or
* [sqlite3_blob_reopen()] on an aborted blob handle immediately return
* SQLITE_ABORT. ^Calling [sqlite3_blob_bytes()] on an aborted blob handle
* always returns zero.
*
* ^This function sets the database handle error code and message.
```

<a id="sym-610284"></a>

## sqlite3_blob_close

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7873 · prototype

```
SQLITE_API int sqlite3_blob_close(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Close A BLOB Handle
* DESTRUCTOR: sqlite3_blob
*
* ^This function closes an open [BLOB handle]. ^(The BLOB handle is closed
* unconditionally.  Even if this routine returns an error code, the
* handle is still closed.)^
*
* ^If the blob handle being closed was opened for read-write access, and if
* the database is in auto-commit mode and there are no other open read-write
* blob handles or active write statements, the current transaction is
* committed. ^If an error occurs while committing the transaction, an error
* code is returned and the transaction rolled back.
*
* Calling this function with an argument that is not a NULL pointer or an
* open blob handle results in undefined behavior. ^Calling this routine
* with a null pointer (such as would be returned by a failed call to
* [sqlite3_blob_open()]) is a harmless no-op. ^Otherwise, if this function
* is passed a valid open blob handle, the values returned by the
* sqlite3_errcode() and sqlite3_errmsg() functions are set before returning.
```

<a id="sym-610285"></a>

## sqlite3_blob_bytes

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7889 · prototype

```
SQLITE_API int sqlite3_blob_bytes(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Return The Size Of An Open BLOB
* METHOD: sqlite3_blob
*
* ^Returns the size in bytes of the BLOB accessible via the
* successfully opened [BLOB handle] in its only argument.  ^The
* incremental blob I/O routines can only read or overwriting existing
* blob content; they cannot change the size of a blob.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
```

<a id="sym-610286"></a>

## sqlite3_blob_read

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7918 · prototype

```
SQLITE_API int sqlite3_blob_read(sqlite3_blob *,void * Z,int N,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Read Data From A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to read data from an open [BLOB handle] into a
* caller-supplied buffer. N bytes of data are copied into buffer Z
* from the open BLOB, starting at offset iOffset.)^
*
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is read.  ^If N or iOffset is
* less than zero, [SQLITE_ERROR] is returned and no data is read.
* ^The size of the blob (and hence the maximum value of N+iOffset)
* can be determined using the [sqlite3_blob_bytes()] interface.
*
* ^An attempt to read from an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].
*
* ^(On success, sqlite3_blob_read() returns SQLITE_OK.
* Otherwise, an [error code] or an [extended error code] is returned.)^
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_write()].
```

<a id="sym-610287"></a>

## sqlite3_blob_write

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7960 · prototype

```
SQLITE_API int sqlite3_blob_write(sqlite3_blob *,const void * z,int n,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Write Data Into A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to write data into an open [BLOB handle] from a
* caller-supplied buffer. N bytes of data are copied from the buffer Z
* into the open BLOB, starting at offset iOffset.)^
*
* ^(On success, sqlite3_blob_write() returns SQLITE_OK.
* Otherwise, an  [error code] or an [extended error code] is returned.)^
* ^Unless SQLITE_MISUSE is returned, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* ^If the [BLOB handle] passed as the first argument was not opened for
* writing (the flags parameter to [sqlite3_blob_open()] was zero),
* this function returns [SQLITE_READONLY].
*
* This function may only modify the contents of the BLOB; it is
* not possible to increase the size of a BLOB using this API.
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is written. The size of the
* BLOB (and hence the maximum value of N+iOffset) can be determined
* using the [sqlite3_blob_bytes()] interface. ^If N or iOffset are less
* than zero [SQLITE_ERROR] is returned and no data is written.
*
* ^An attempt to write to an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].  ^Writes to the BLOB that occurred
* before the [BLOB handle] expired are not rolled back by the
* expiration of the handle, though of course those changes might
* have been overwritten by the statement that expired the BLOB handle
* or by other independent statements.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_read()].
```

<a id="sym-610288"></a>

## sqlite3_vfs_find

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7991 · prototype

```
SQLITE_API sqlite3_vfs * sqlite3_vfs_find(const char * zVfsName)
```

Комментарий исходника

```
* CAPI3REF: Virtual File System Objects
*
* A virtual filesystem (VFS) is an [sqlite3_vfs] object
* that SQLite uses to interact
* with the underlying operating system.  Most SQLite builds come with a
* single default VFS that is appropriate for the host computer.
* New VFSes can be registered and existing VFSes can be unregistered.
* The following interfaces are provided.
*
* ^The sqlite3_vfs_find() interface returns a pointer to a VFS given its name.
* ^Names are case sensitive.
* ^Names are zero-terminated UTF-8 strings.
* ^If there is no match, a NULL pointer is returned.
* ^If zVfsName is NULL then the default VFS is returned.
*
* ^New VFSes are registered with sqlite3_vfs_register().
* ^Each new VFS becomes the default VFS if the makeDflt flag is set.
* ^The same VFS can be registered multiple times without injury.
* ^To make an existing VFS into the default VFS, register it again
* with the makeDflt flag set.  If two different VFSes with the
* same name are registered, the behavior is undefined.  If a
* VFS is registered with a name that is NULL or an empty string,
* then the behavior is undefined.
*
* ^Unregister a VFS with the sqlite3_vfs_unregister() interface.
* ^(If the default VFS is unregistered, another VFS is chosen as
* the default.  The choice for the new VFS is arbitrary.)^
```

<a id="sym-610289"></a>

## sqlite3_vfs_register

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7992 · prototype

```
SQLITE_API int sqlite3_vfs_register(sqlite3_vfs *,int makeDflt)
```

Реализация для этой записи пока не установлена.

<a id="sym-610290"></a>

## sqlite3_vfs_unregister

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 7993 · prototype

```
SQLITE_API int sqlite3_vfs_unregister(sqlite3_vfs *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610291"></a>

## sqlite3_mutex_alloc

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8111 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_mutex_alloc(int)
```

[Одноимённые определения макроса](macros.md#macro-2351)

Комментарий исходника

```
* CAPI3REF: Mutexes
*
* The SQLite core uses these routines for thread
* synchronization. Though they are intended for internal
* use by SQLite, code that links against SQLite is
* permitted to use any of these routines.
*
* The SQLite source code contains multiple implementations
* of these mutex routines.  An appropriate implementation
* is selected automatically at compile-time.  The following
* implementations are available in the SQLite core:
*
* <ul>
* <li>   SQLITE_MUTEX_PTHREADS
* <li>   SQLITE_MUTEX_W32
* <li>   SQLITE_MUTEX_NOOP
* </ul>
*
* The SQLITE_MUTEX_NOOP implementation is a set of routines
* that does no real locking and is appropriate for use in
* a single-threaded application.  The SQLITE_MUTEX_PTHREADS and
* SQLITE_MUTEX_W32 implementations are appropriate for use on Unix
* and Windows.
*
* If SQLite is compiled with the SQLITE_MUTEX_APPDEF preprocessor
* macro defined (with "-DSQLITE_MUTEX_APPDEF=1"), then no mutex
* implementation is included with the library. In this case the
* application must supply a custom mutex implementation using the
* [SQLITE_CONFIG_MUTEX] option of the sqlite3_config() function
* before calling sqlite3_initialize() or any other public sqlite3_
* function that calls sqlite3_initialize().
*
* ^The sqlite3_mutex_alloc() routine allocates a new
* mutex and returns a pointer to it. ^The sqlite3_mutex_alloc()
* routine returns NULL if it is unable to allocate the requested
* mutex.  The argument to sqlite3_mutex_alloc() must one of these
* integer constants:
*
* <ul>
* <li>  SQLITE_MUTEX_FAST
* <li>  SQLITE_MUTEX_RECURSIVE
* <li>  SQLITE_MUTEX_STATIC_MAIN
* <li>  SQLITE_MUTEX_STATIC_MEM
* <li>  SQLITE_MUTEX_STATIC_OPEN
* <li>  SQLITE_MUTEX_STATIC_PRNG
* <li>  SQLITE_MUTEX_STATIC_LRU
* <li>  SQLITE_MUTEX_STATIC_PMEM
* <li>  SQLITE_MUTEX_STATIC_APP1
* <li>  SQLITE_MUTEX_STATIC_APP2
* <li>  SQLITE_MUTEX_STATIC_APP3
* <li>  SQLITE_MUTEX_STATIC_VFS1
* <li>  SQLITE_MUTEX_STATIC_VFS2
* <li>  SQLITE_MUTEX_STATIC_VFS3
* </ul>
*
* ^The first two constants (SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE)
* cause sqlite3_mutex_alloc() to create
* a new mutex.  ^The new mutex is recursive when SQLITE_MUTEX_RECURSIVE
* is used but not necessarily so when SQLITE_MUTEX_FAST is used.
* The mutex implementation does not need to make a distinction
* between SQLITE_MUTEX_RECURSIVE and SQLITE_MUTEX_FAST if it does
* not want to.  SQLite will only request a recursive mutex in
* cases where it really needs one.  If a faster non-recursive mutex
* implementation is available on the host platform, the mutex subsystem
* might return such a mutex in response to SQLITE_MUTEX_FAST.
*
* ^The other allowed parameters to sqlite3_mutex_alloc() (anything other
* than SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE) each return
* a pointer to a static preexisting mutex.  ^Nine static mutexes are
* used by the current version of SQLite.  Future versions of SQLite
* may add additional static mutexes.  Static mutexes are for internal
* use by SQLite only.  Applications that use SQLite mutexes should
* use only the dynamic mutexes returned by SQLITE_MUTEX_FAST or
* SQLITE_MUTEX_RECURSIVE.
*
* ^Note that if one of the dynamic mutex parameters (SQLITE_MUTEX_FAST
* or SQLITE_MUTEX_RECURSIVE) is used then sqlite3_mutex_alloc()
* returns a different mutex on every call.  ^For the static
* mutex types, the same mutex is returned on every call that has
* the same type number.
*
* ^The sqlite3_mutex_free() routine deallocates a previously
* allocated dynamic mutex.  Attempting to deallocate a static
* mutex results in undefined behavior.
*
* ^The sqlite3_mutex_enter() and sqlite3_mutex_try() routines attempt
* to enter a mutex.  ^If another thread is already within the mutex,
* sqlite3_mutex_enter() will block and sqlite3_mutex_try() will return
* SQLITE_BUSY.  ^The sqlite3_mutex_try() interface returns [SQLITE_OK]
* upon successful entry.  ^(Mutexes created using
* SQLITE_MUTEX_RECURSIVE can be entered multiple times by the same thread.
* In such cases, the
* mutex must be exited an equal number of times before another thread
* can enter.)^  If the same thread tries to enter any mutex other
* than an SQLITE_MUTEX_RECURSIVE more than once, the behavior is undefined.
*
* ^(Some systems (for example, Windows 95) do not support the operation
* implemented by sqlite3_mutex_try().  On those systems, sqlite3_mutex_try()
* will always return SQLITE_BUSY. In most cases the SQLite core only uses
* sqlite3_mutex_try() as an optimization, so this is acceptable
* behavior. The exceptions are unix builds that set the
* SQLITE_ENABLE_SETLK_TIMEOUT build option. In that case a working
* sqlite3_mutex_try() is required.)^
*
* ^The sqlite3_mutex_leave() routine exits a mutex that was
* previously entered by the same thread.   The behavior
* is undefined if the mutex is not currently entered by the
* calling thread or is not currently allocated.
*
* ^If the argument to sqlite3_mutex_enter(), sqlite3_mutex_try(),
* sqlite3_mutex_leave(), or sqlite3_mutex_free() is a NULL pointer,
* then any of the four routines behaves as a no-op.
*
* See also: [sqlite3_mutex_held()] and [sqlite3_mutex_notheld()].
```

<a id="sym-610292"></a>

## sqlite3_mutex_free

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8112 · prototype

```
SQLITE_API void sqlite3_mutex_free(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2353)

<a id="sym-610293"></a>

## sqlite3_mutex_enter

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8113 · prototype

```
SQLITE_API void sqlite3_mutex_enter(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2352)

<a id="sym-610294"></a>

## sqlite3_mutex_try

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8114 · prototype

```
SQLITE_API int sqlite3_mutex_try(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2357)

<a id="sym-610295"></a>

## sqlite3_mutex_leave

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8115 · prototype

```
SQLITE_API void sqlite3_mutex_leave(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2355)

<a id="sym-610296"></a>

## sqlite3_mutex_held

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8225 · prototype

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2354)

<a id="sym-610297"></a>

## sqlite3_mutex_notheld

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8226 · prototype

```
SQLITE_API int sqlite3_mutex_notheld(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2356)

<a id="sym-610298"></a>

## sqlite3_db_mutex

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8270 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_db_mutex(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Retrieve the mutex for a database connection
* METHOD: sqlite3
*
* ^This interface returns a pointer the [sqlite3_mutex] object that
* serializes access to the [database connection] given in the argument
* when the [threading mode] is Serialized.
* ^If the [threading mode] is Single-thread or Multi-thread then this
* routine returns a NULL pointer.
```

<a id="sym-610299"></a>

## sqlite3_file_control

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8313 · prototype

```
SQLITE_API int sqlite3_file_control(sqlite3 *,const char * zDbName,int op,void *)
```

Комментарий исходника

```
* CAPI3REF: Low-Level Control Of Database Files
* METHOD: sqlite3
* KEYWORDS: {file control}
*
* ^The [sqlite3_file_control()] interface makes a direct call to the
* xFileControl method for the [sqlite3_io_methods] object associated
* with a particular database identified by the second argument. ^The
* name of the database is "main" for the main database or "temp" for the
* TEMP database, or the name that appears after the AS keyword for
* databases that are added using the [ATTACH] SQL command.
* ^A NULL pointer can be used in place of "main" to refer to the
* main database file.
* ^The third and fourth parameters to this routine
* are passed directly through to the second and third parameters of
* the xFileControl method.  ^The return value of the xFileControl
* method becomes the return value of this routine.
*
* A few opcodes for [sqlite3_file_control()] are handled directly
* by the SQLite core and never invoke the
* sqlite3_io_methods.xFileControl method.
* ^The [SQLITE_FCNTL_FILE_POINTER] value for the op parameter causes
* a pointer to the underlying [sqlite3_file] object to be written into
* the space pointed to by the 4th parameter.  The
* [SQLITE_FCNTL_JOURNAL_POINTER] works similarly except that it returns
* the [sqlite3_file] object associated with the journal file instead of
* the main database.  The [SQLITE_FCNTL_VFS_POINTER] opcode returns
* a pointer to the underlying [sqlite3_vfs] object for the file.
* The [SQLITE_FCNTL_DATA_VERSION] returns the data version counter
* from the pager.
*
* ^If the second parameter (zDbName) does not match the name of any
* open database file, then SQLITE_ERROR is returned.  ^This error
* code is not remembered and will not be recalled by [sqlite3_errcode()]
* or [sqlite3_errmsg()].  The underlying xFileControl method might
* also return SQLITE_ERROR.  There is no way to distinguish between
* an incorrect zDbName and an SQLITE_ERROR return from the underlying
* xFileControl method.
*
* See also: [file control opcodes]
```

<a id="sym-610300"></a>

## sqlite3_test_control

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8332 · prototype

```
SQLITE_API int sqlite3_test_control(int op,...)
```

Комментарий исходника

```
* CAPI3REF: Testing Interface
*
* ^The sqlite3_test_control() interface is used to read out internal
* state of SQLite and to inject faults into SQLite for testing
* purposes.  ^The first parameter is an operation code that determines
* the number, meaning, and operation of all subsequent parameters.
*
* This interface is not for use by applications.  It exists solely
* for verifying the correct operation of the SQLite library.  Depending
* on how the SQLite library is compiled, this interface might not exist.
*
* The details of the operation codes, their meanings, the parameters
* they take, and what they do are all subject to change without notice.
* Unlike most of the SQLite API, this function is not guaranteed to
* operate consistently from one release to the next.
```

<a id="sym-610301"></a>

## sqlite3_keyword_count

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8430 · prototype

```
SQLITE_API int sqlite3_keyword_count(void)
```

Комментарий исходника

```
* CAPI3REF: SQL Keyword Checking
*
* These routines provide access to the set of SQL language keywords
* recognized by SQLite.  Applications can uses these routines to determine
* whether or not a specific identifier needs to be escaped (for example,
* by enclosing in double-quotes) so as not to confuse the parser.
*
* The sqlite3_keyword_count() interface returns the number of distinct
* keywords understood by SQLite.
*
* The sqlite3_keyword_name(N,Z,L) interface finds the 0-based N-th keyword and
* makes *Z point to that keyword expressed as UTF8 and writes the number
* of bytes in the keyword into *L.  The string that *Z points to is not
* zero-terminated.  The sqlite3_keyword_name(N,Z,L) routine returns
* SQLITE_OK if N is within bounds and SQLITE_ERROR if not. If either Z
* or L are NULL or invalid pointers then calls to
* sqlite3_keyword_name(N,Z,L) result in undefined behavior.
*
* The sqlite3_keyword_check(Z,L) interface checks to see whether or not
* the L-byte UTF8 identifier that Z points to is a keyword, returning non-zero
* if it is and zero if not.
*
* The parser used by SQLite is forgiving.  It is often possible to use
* a keyword as an identifier as long as such use does not result in a
* parsing ambiguity.  For example, the statement
* "CREATE TABLE BEGIN(REPLACE,PRAGMA,END);" is accepted by SQLite, and
* creates a new table named "BEGIN" with three columns named
* "REPLACE", "PRAGMA", and "END".  Nevertheless, best practice is to avoid
* using keywords as identifiers.  Common techniques used to avoid keyword
* name collisions include:
* <ul>
* <li> Put all identifier names inside double-quotes.  This is the official
*      SQL way to escape identifier names.
* <li> Put identifier names inside &#91;...&#93;.  This is not standard SQL,
*      but it is what SQL Server does and so lots of programmers use this
*      technique.
* <li> Begin every identifier with the letter "Z" as no SQL keywords start
*      with "Z".
* <li> Include a digit somewhere in every identifier name.
* </ul>
*
* Note that the number of keywords understood by SQLite can depend on
* compile-time options.  For example, "VACUUM" is not a keyword if
* SQLite is compiled with the [-DSQLITE_OMIT_VACUUM] option.  Also,
* new keywords may be added to future releases of SQLite.
```

<a id="sym-610302"></a>

## sqlite3_keyword_name

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8431 · prototype

```
SQLITE_API int sqlite3_keyword_name(int,const char **,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610303"></a>

## sqlite3_keyword_check

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8432 · prototype

```
SQLITE_API int sqlite3_keyword_check(const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610304"></a>

## sqlite3_str_new

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8477 · prototype

```
SQLITE_API sqlite3_str * sqlite3_str_new(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Create A New Dynamic String Object
* CONSTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_new(D)] interface allocates and initializes
* a new [sqlite3_str] object.  To avoid memory leaks, the object returned by
* [sqlite3_str_new()] must be freed by a subsequent call to
* [sqlite3_str_finish(X)].
*
* ^The [sqlite3_str_new(D)] interface always returns a pointer to a
* valid [sqlite3_str] object, though in the event of an out-of-memory
* error the returned object might be a special singleton that will
* silently reject new text, always return SQLITE_NOMEM from
* [sqlite3_str_errcode()], always return 0 for
* [sqlite3_str_length()], and always return NULL from
* [sqlite3_str_finish(X)].  It is always safe to use the value
* returned by [sqlite3_str_new(D)] as the sqlite3_str parameter
* to any of the other [sqlite3_str] methods.
*
* The D parameter to [sqlite3_str_new(D)] may be NULL.  If the
* D parameter in [sqlite3_str_new(D)] is not NULL, then the maximum
* length of the string contained in the [sqlite3_str] object will be
* the value set for [sqlite3_limit](D,[SQLITE_LIMIT_LENGTH]) instead
* of [SQLITE_MAX_LENGTH].
```

<a id="sym-610305"></a>

## sqlite3_str_finish

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8492 · prototype

```
SQLITE_API char * sqlite3_str_finish(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Dynamic String
* DESTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_finish(X)] interface destroys the sqlite3_str object X
* and returns a pointer to a memory buffer obtained from [sqlite3_malloc64()]
* that contains the constructed string.  The calling application should
* pass the returned value to [sqlite3_free()] to avoid a memory leak.
* ^The [sqlite3_str_finish(X)] interface may return a NULL pointer if any
* errors were encountered during construction of the string.  ^The
* [sqlite3_str_finish(X)] interface will also return a NULL pointer if the
* string in [sqlite3_str] object X is zero bytes long.
```

<a id="sym-610306"></a>

## sqlite3_str_appendf

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8526 · prototype

```
SQLITE_API void sqlite3_str_appendf(sqlite3_str *,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Add Content To A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces add content to an sqlite3_str object previously obtained
* from [sqlite3_str_new()].
*
* ^The [sqlite3_str_appendf(X,F,...)] and
* [sqlite3_str_vappendf(X,F,V)] interfaces uses the [built-in printf]
* functionality of SQLite to append formatted text onto the end of
* [sqlite3_str] object X.
*
* ^The [sqlite3_str_append(X,S,N)] method appends exactly N bytes from string S
* onto the end of the [sqlite3_str] object X.  N must be non-negative.
* S must contain at least N non-zero bytes of content.  To append a
* zero-terminated string in its entirety, use the [sqlite3_str_appendall()]
* method instead.
*
* ^The [sqlite3_str_appendall(X,S)] method appends the complete content of
* zero-terminated string S onto the end of [sqlite3_str] object X.
*
* ^The [sqlite3_str_appendchar(X,N,C)] method appends N copies of the
* single-byte character C onto the end of [sqlite3_str] object X.
* ^This method can be used, for example, to add whitespace indentation.
*
* ^The [sqlite3_str_reset(X)] method resets the string under construction
* inside [sqlite3_str] object X back to zero bytes in length.
*
* These methods do not return a result code.  ^If an error occurs, that fact
* is recorded in the [sqlite3_str] object and can be recovered by a
* subsequent call to [sqlite3_str_errcode(X)].
```

<a id="sym-610307"></a>

## sqlite3_str_vappendf

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8527 · prototype

```
SQLITE_API void sqlite3_str_vappendf(sqlite3_str *,const char * zFormat,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-610308"></a>

## sqlite3_str_append

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8528 · prototype

```
SQLITE_API void sqlite3_str_append(sqlite3_str *,const char * zIn,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-610309"></a>

## sqlite3_str_appendall

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8529 · prototype

```
SQLITE_API void sqlite3_str_appendall(sqlite3_str *,const char * zIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-610310"></a>

## sqlite3_str_appendchar

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8530 · prototype

```
SQLITE_API void sqlite3_str_appendchar(sqlite3_str *,int N,char C)
```

Реализация для этой записи пока не установлена.

<a id="sym-610311"></a>

## sqlite3_str_reset

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8531 · prototype

```
SQLITE_API void sqlite3_str_reset(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610312"></a>

## sqlite3_str_errcode

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8562 · prototype

```
SQLITE_API int sqlite3_str_errcode(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Status Of A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces return the current status of an [sqlite3_str] object.
*
* ^If any prior errors have occurred while constructing the dynamic string
* in sqlite3_str X, then the [sqlite3_str_errcode(X)] method will return
* an appropriate error code.  ^The [sqlite3_str_errcode(X)] method returns
* [SQLITE_NOMEM] following any out-of-memory error, or
* [SQLITE_TOOBIG] if the size of the dynamic string exceeds
* [SQLITE_MAX_LENGTH], or [SQLITE_OK] if there have been no errors.
*
* ^The [sqlite3_str_length(X)] method returns the current length, in bytes,
* of the dynamic string under construction in [sqlite3_str] object X.
* ^The length returned by [sqlite3_str_length(X)] does not include the
* zero-termination byte.
*
* ^The [sqlite3_str_value(X)] method returns a pointer to the current
* content of the dynamic string under construction in X.  The value
* returned by [sqlite3_str_value(X)] is managed by the sqlite3_str object X
* and might be freed or altered by any subsequent method on the same
* [sqlite3_str] object.  Applications must not used the pointer returned
* [sqlite3_str_value(X)] after any subsequent method call on the same
* object.  ^Applications may change the content of the string returned
* by [sqlite3_str_value(X)] as long as they do not write into any bytes
* outside the range of 0 to [sqlite3_str_length(X)] and do not read or
* write any byte after any subsequent sqlite3_str method call.
```

<a id="sym-610313"></a>

## sqlite3_str_length

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8563 · prototype

```
SQLITE_API int sqlite3_str_length(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610314"></a>

## sqlite3_str_value

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8564 · prototype

```
SQLITE_API char * sqlite3_str_value(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610315"></a>

## sqlite3_status

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8592 · prototype

```
SQLITE_API int sqlite3_status(int op,int * pCurrent,int * pHighwater,int resetFlag)
```

Комментарий исходника

```
* CAPI3REF: SQLite Runtime Status
*
* ^These interfaces are used to retrieve runtime status information
* about the performance of SQLite, and optionally to reset various
* highwater marks.  ^The first argument is an integer code for
* the specific parameter to measure.  ^(Recognized integer codes
* are of the form [status parameters | SQLITE_STATUS_...].)^
* ^The current value of the parameter is returned into *pCurrent.
* ^The highest recorded value is returned in *pHighwater.  ^If the
* resetFlag is true, then the highest record value is reset after
* *pHighwater is written.  ^(Some parameters do not record the highest
* value.  For those parameters
* nothing is written into *pHighwater and the resetFlag is ignored.)^
* ^(Other parameters record only the highwater mark and not the current
* value.  For these latter parameters nothing is written into *pCurrent.)^
*
* ^The sqlite3_status() and sqlite3_status64() routines return
* SQLITE_OK on success and a non-zero [error code] on failure.
*
* If either the current value or the highwater mark is too large to
* be represented by a 32-bit integer, then the values returned by
* sqlite3_status() are undefined.
*
* See also: [sqlite3_db_status()]
```

<a id="sym-610316"></a>

## sqlite3_status64

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8593 · prototype

```
SQLITE_API int sqlite3_status64(int op,sqlite3_int64 * pCurrent,sqlite3_int64 * pHighwater,int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-610317"></a>

## sqlite3_db_status

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8702 · prototype

```
SQLITE_API int sqlite3_db_status(sqlite3 *,int op,int * pCur,int * pHiwtr,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Database Connection Status
* METHOD: sqlite3
*
* ^This interface is used to retrieve runtime status information
* about a single [database connection].  ^The first argument is the
* database connection object to be interrogated.  ^The second argument
* is an integer constant, taken from the set of
* [SQLITE_DBSTATUS options], that
* determines the parameter to interrogate.  The set of
* [SQLITE_DBSTATUS options] is likely
* to grow in future releases of SQLite.
*
* ^The current value of the requested parameter is written into *pCur
* and the highest instantaneous value is written into *pHiwtr.  ^If
* the resetFlg is true, then the highest instantaneous value is
* reset back down to the current value.
*
* ^The sqlite3_db_status() routine returns SQLITE_OK on success and a
* non-zero [error code] on failure.
*
* See also: [sqlite3_status()] and [sqlite3_stmt_status()].
```

<a id="sym-610318"></a>

## sqlite3_stmt_status

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 8855 · prototype

```
SQLITE_API int sqlite3_stmt_status(sqlite3_stmt *,int op,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Status
* METHOD: sqlite3_stmt
*
* ^(Each prepared statement maintains various
* [SQLITE_STMTSTATUS counters] that measure the number
* of times it has performed specific operations.)^  These counters can
* be used to monitor the performance characteristics of the prepared
* statements.  For example, if the number of table steps greatly exceeds
* the number of table searches or result rows, that would tend to indicate
* that the prepared statement is using a full table scan rather than
* an index.
*
* ^(This interface is used to retrieve and reset counter values from
* a [prepared statement].  The first argument is the prepared statement
* object to be interrogated.  The second argument
* is an integer code for a specific [SQLITE_STMTSTATUS counter]
* to be interrogated.)^
* ^The current value of the requested counter is returned.
* ^If the resetFlg is true, then the counter is reset to zero after this
* interface call returns.
*
* See also: [sqlite3_status()] and [sqlite3_db_status()].
```

<a id="sym-610319"></a>

## sqlite3_backup_init

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9367 · prototype

```
SQLITE_API sqlite3_backup * sqlite3_backup_init(sqlite3 * pDest,const char * zDestName,sqlite3 * pSource,const char * zSourceName)
```

Комментарий исходника

```
**
** ^(To perform a backup operation:
**   <ol>
**     <li><b>sqlite3_backup_init()</b> is called once to initialize the
**         backup,
**     <li><b>sqlite3_backup_step()</b> is called one or more times to transfer
**         the data between the two databases, and finally
**     <li><b>sqlite3_backup_finish()</b> is called to release all resources
**         associated with the backup operation.
**   </ol>)^
** There should be exactly one call to sqlite3_backup_finish() for each
** successful call to sqlite3_backup_init().
**
** [[sqlite3_backup_init()]] <b>sqlite3_backup_init()</b>
**
** ^The D and N arguments to sqlite3_backup_init(D,N,S,M) are the
** [database connection] associated with the destination database
** and the database name, respectively.
** ^The database name is "main" for the main database, "temp" for the
** temporary database, or the name specified after the AS keyword in
** an [ATTACH] statement for an attached database.
** ^The S and M arguments passed to
** sqlite3_backup_init(D,N,S,M) identify the [database connection]
** and database name of the source database, respectively.
** ^The source and destination [database connections] (parameters S and D)
** must be different or else sqlite3_backup_init(D,N,S,M) will fail with
** an error.
**
** ^A call to sqlite3_backup_init() will fail, returning NULL, if
** there is already a read or read-write transaction open on the
** destination database.
**
** ^If an error occurs within sqlite3_backup_init(D,N,S,M), then NULL is
** returned and an error code and error message are stored in the
** destination [database connection] D.
** ^The error code and message for the failed call to sqlite3_backup_init()
** can be retrieved using the [sqlite3_errcode()], [sqlite3_errmsg()], and/or
** [sqlite3_errmsg16()] functions.
** ^A successful call to sqlite3_backup_init() returns a pointer to an
** [sqlite3_backup] object.
** ^The [sqlite3_backup] object may be used with the sqlite3_backup_step() and
** sqlite3_backup_finish() functions to perform the specified backup
** operation.
**
** [[sqlite3_backup_step()]] <b>sqlite3_backup_step()</b>
**
** ^Function sqlite3_backup_step(B,N) will copy up to N pages between
** the source and destination databases specified by [sqlite3_backup] object B.
** ^If N is negative, all remaining source pages are copied.
** ^If sqlite3_backup_step(B,N) successfully copies N pages and there
** are still more pages to be copied, then the function returns [SQLITE_OK].
** ^If sqlite3_backup_step(B,N) successfully finishes copying all pages
** from source to destination, then it returns [SQLITE_DONE].
** ^If an error occurs while running sqlite3_backup_step(B,N),
** then an [error code] is returned. ^As well as [SQLITE_OK] and
** [SQLITE_DONE], a call to sqlite3_backup_step() may return [SQLITE_READONLY],
** [SQLITE_NOMEM], [SQLITE_BUSY], [SQLITE_LOCKED], or an
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX] extended error code.
**
** ^(The sqlite3_backup_step() might return [SQLITE_READONLY] if
** <ol>
** <li> the destination database was opened read-only, or
** <li> the destination database is using write-ahead-log journaling
** and the destination and source page sizes differ, or
** <li> the destination database is an in-memory database and the
** destination and source page sizes differ.
** </ol>)^
**
** ^If sqlite3_backup_step() cannot obtain a required file-system lock, then
** the [sqlite3_busy_handler | busy-handler function]
** is invoked (if one is specified). ^If the
** busy-handler returns non-zero before the lock is available, then
** [SQLITE_BUSY] is returned to the caller. ^In this case the call to
** sqlite3_backup_step() can be retried later. ^If the source
** [database connection]
** is being used to write to the source database when sqlite3_backup_step()
** is called, then [SQLITE_LOCKED] is returned immediately. ^Again, in this
** case the call to sqlite3_backup_step() can be retried later on. ^(If
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX], [SQLITE_NOMEM], or
** [SQLITE_READONLY] is returned, then
** there is no point in retrying the call to sqlite3_backup_step(). These
** errors are considered fatal.)^  The application must accept
** that the backup operation has failed and pass the backup operation handle
** to the sqlite3_backup_finish() to release associated resources.
**
** ^The first call to sqlite3_backup_step() obtains an exclusive lock
** on the destination file. ^The exclusive lock is not released until either
** sqlite3_backup_finish() is called or the backup operation is complete
** and sqlite3_backup_step() returns [SQLITE_DONE].  ^Every call to
** sqlite3_backup_step() obtains a [shared lock] on the source database that
** lasts for the duration of the sqlite3_backup_step() call.
** ^Because the source database is not locked between calls to
** sqlite3_backup_step(), the source database may be modified mid-way
** through the backup process.  ^If the source database is modified by an
** external process or via a database connection other than the one being
** used by the backup operation, then the backup will be automatically
** restarted by the next call to sqlite3_backup_step(). ^If the source
** database is modified by the using the same database connection as is used
** by the backup operation, then the backup database is automatically
** updated at the same time.
**
** [[sqlite3_backup_finish()]] <b>sqlite3_backup_finish()</b>
**
** When sqlite3_backup_step() has returned [SQLITE_DONE], or when the
** application wishes to abandon the backup operation, the application
** should destroy the [sqlite3_backup] by passing it to sqlite3_backup_finish().
** ^The sqlite3_backup_finish() interfaces releases all
** resources associated with the [sqlite3_backup] object.
** ^If sqlite3_backup_step() has not yet returned [SQLITE_DONE], then any
** active write-transaction on the destination database is rolled back.
** The [sqlite3_backup] object is invalid
** and may not be used following a call to sqlite3_backup_finish().
**
** ^The value returned by sqlite3_backup_finish is [SQLITE_OK] if no
** sqlite3_backup_step() errors occurred, regardless or whether or not
** sqlite3_backup_step() completed.
** ^If an out-of-memory condition or IO error occurred during any prior
** sqlite3_backup_step() call on the same [sqlite3_backup] object, then
** sqlite3_backup_finish() returns the corresponding [error code].
**
** ^A return of [SQLITE_BUSY] or [SQLITE_LOCKED] from sqlite3_backup_step()
** is not a permanent error and does not affect the return value of
** sqlite3_backup_finish().
**
** [[sqlite3_backup_remaining()]] [[sqlite3_backup_pagecount()]]
** <b>sqlite3_backup_remaining() and sqlite3_backup_pagecount()</b>
**
** ^The sqlite3_backup_remaining() routine returns the number of pages still
** to be backed up at the conclusion of the most recent sqlite3_backup_step().
** ^The sqlite3_backup_pagecount() routine returns the total number of pages
** in the source database at the conclusion of the most recent
** sqlite3_backup_step().
** ^(The values returned by these functions are only updated by
** sqlite3_backup_step(). If the source database is modified in a way that
** changes the size of the source database or the number of pages remaining,
** those changes are not reflected in the output of sqlite3_backup_pagecount()
** and sqlite3_backup_remaining() until after the next
** sqlite3_backup_step().)^
**
** <b>Concurrent Usage of Database Handles</b>
**
** ^The source [database connection] may be used by the application for other
** purposes while a backup operation is underway or being initialized.
** ^If SQLite is compiled and configured to support threadsafe database
** connections, then the source database connection may be used concurrently
** from within other threads.
**
** However, the application must guarantee that the destination
** [database connection] is not passed to any other API (by any thread) after
** sqlite3_backup_init() is called and before the corresponding call to
** sqlite3_backup_finish().  SQLite does not currently check to see
** if the application incorrectly accesses the destination [database connection]
** and so no error code is reported, but the operations may malfunction
** nevertheless.  Use of the destination database connection while a
** backup is in progress might also cause a mutex deadlock.
**
** If running in [shared cache mode], the application must
** guarantee that the shared cache used by the destination database
** is not accessed while the backup is running. In practice this means
** that the application must guarantee that the disk file being
** backed up to is not accessed by any connection within the process,
** not just the specific connection that was passed to sqlite3_backup_init().
**
** The [sqlite3_backup] object itself is partially threadsafe. Multiple
** threads may safely make multiple concurrent calls to sqlite3_backup_step().
** However, the sqlite3_backup_remaining() and sqlite3_backup_pagecount()
** APIs are not strictly speaking threadsafe. If they are invoked at the
** same time as another thread is invoking sqlite3_backup_step() it is
** possible that they return invalid values.
**
** <b>Alternatives To Using The Backup API</b>
**
** Other techniques for safely creating a consistent backup of an SQLite
** database include:
**
** <ul>
** <li> The [VACUUM INTO] command.
** <li> The [sqlite3_rsync] utility program.
** </ul>
*/
```

<a id="sym-610320"></a>

## sqlite3_backup_step

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9373 · prototype

```
SQLITE_API int sqlite3_backup_step(sqlite3_backup * p,int nPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-610321"></a>

## sqlite3_backup_finish

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9374 · prototype

```
SQLITE_API int sqlite3_backup_finish(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-610322"></a>

## sqlite3_backup_remaining

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9375 · prototype

```
SQLITE_API int sqlite3_backup_remaining(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-610323"></a>

## sqlite3_backup_pagecount

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9376 · prototype

```
SQLITE_API int sqlite3_backup_pagecount(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-610324"></a>

## sqlite3_unlock_notify

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9493 · prototype

```
SQLITE_API int sqlite3_unlock_notify(sqlite3 * pBlocked,void (* xNotify)(void ** apArg,int nArg),void * pNotifyArg)
```

Комментарий исходника

```
* CAPI3REF: Unlock Notification
* METHOD: sqlite3
*
* ^When running in shared-cache mode, a database operation may fail with
* an [SQLITE_LOCKED] error if the required locks on the shared-cache or
* individual tables within the shared-cache cannot be obtained. See
* [SQLite Shared-Cache Mode] for a description of shared-cache locking.
* ^This API may be used to register a callback that SQLite will invoke
* when the connection currently holding the required lock relinquishes it.
* ^This API is only available if the library was compiled with the
* [SQLITE_ENABLE_UNLOCK_NOTIFY] C-preprocessor symbol defined.
*
* See Also: [Using the SQLite Unlock Notification Feature].
*
* ^Shared-cache locks are released when a database connection concludes
* its current transaction, either by committing it or rolling it back.
*
* ^When a connection (known as the blocked connection) fails to obtain a
* shared-cache lock and SQLITE_LOCKED is returned to the caller, the
* identity of the database connection (the blocking connection) that
* has locked the required resource is stored internally. ^After an
* application receives an SQLITE_LOCKED error, it may call the
* sqlite3_unlock_notify() method with the blocked connection handle as
* the first argument to register for a callback that will be invoked
* when the blocking connections current transaction is concluded. ^The
* callback is invoked from within the [sqlite3_step] or [sqlite3_close]
* call that concludes the blocking connection's transaction.
*
* ^(If sqlite3_unlock_notify() is called in a multi-threaded application,
* there is a chance that the blocking connection will have already
* concluded its transaction by the time sqlite3_unlock_notify() is invoked.
* If this happens, then the specified callback is invoked immediately,
* from within the call to sqlite3_unlock_notify().)^
*
* ^If the blocked connection is attempting to obtain a write-lock on a
* shared-cache table, and more than one other connection currently holds
* a read-lock on the same table, then SQLite arbitrarily selects one of
* the other connections to use as the blocking connection.
*
* ^(There may be at most one unlock-notify callback registered by a
* blocked connection. If sqlite3_unlock_notify() is called when the
* blocked connection already has a registered unlock-notify callback,
* then the new callback replaces the old.)^ ^If sqlite3_unlock_notify() is
* called with a NULL pointer as its second argument, then any existing
* unlock-notify callback is canceled. ^The blocked connections
* unlock-notify callback may also be canceled by closing the blocked
* connection using [sqlite3_close()].
*
* The unlock-notify callback is not reentrant. If an application invokes
* any sqlite3_xxx API functions from within an unlock-notify callback, a
* crash or deadlock may be the result.
*
* ^Unless deadlock is detected (see below), sqlite3_unlock_notify() always
* returns SQLITE_OK.
*
* <b>Callback Invocation Details</b>
*
* When an unlock-notify callback is registered, the application provides a
* single void* pointer that is passed to the callback when it is invoked.
* However, the signature of the callback function allows SQLite to pass
* it an array of void* context pointers. The first argument passed to
* an unlock-notify callback is a pointer to an array of void* pointers,
* and the second is the number of entries in the array.
*
* When a blocking connection's transaction is concluded, there may be
* more than one blocked connection that has registered for an unlock-notify
* callback. ^If two or more such blocked connections have specified the
* same callback function, then instead of invoking the callback function
* multiple times, it is invoked once with the set of void* context pointers
* specified by the blocked connections bundled together into an array.
* This gives the application an opportunity to prioritize any actions
* related to the set of unblocked database connections.
*
* <b>Deadlock Detection</b>
*
* Assuming that after registering for an unlock-notify callback a
* database waits for the callback to be issued before taking any further
* action (a reasonable assumption), then using this API may cause the
* application to deadlock. For example, if connection X is waiting for
* connection Y's transaction to be concluded, and similarly connection
* Y is waiting on connection X's transaction, then neither connection
* will proceed and the system may remain deadlocked indefinitely.
*
* To avoid this scenario, the sqlite3_unlock_notify() performs deadlock
* detection. ^If a given call to sqlite3_unlock_notify() would put the
* system in a deadlocked state, then SQLITE_LOCKED is returned and no
* unlock-notify callback is registered. The system is said to be in
* a deadlocked state if connection A has registered for an unlock-notify
* callback on the conclusion of connection B's transaction, and connection
* B has itself registered for an unlock-notify callback when connection
* A's transaction is concluded. ^Indirect deadlock is also detected, so
* the system is also considered to be deadlocked if connection B has
* registered for an unlock-notify callback on the conclusion of connection
* C's transaction, where connection C is waiting on connection A. ^Any
* number of levels of indirection are allowed.
*
* <b>The "DROP TABLE" Exception</b>
*
* When a call to [sqlite3_step()] returns SQLITE_LOCKED, it is almost
* always appropriate to call sqlite3_unlock_notify(). There is however,
* one exception. When executing a "DROP TABLE" or "DROP INDEX" statement,
* SQLite checks if there are any currently executing SELECT statements
* that belong to the same connection. If there are, SQLITE_LOCKED is
* returned. In this case there is no "blocking connection", so invoking
* sqlite3_unlock_notify() results in the unlock-notify callback being
* invoked immediately. If the application then re-attempts the "DROP TABLE"
* or "DROP INDEX" query, an infinite loop might be the result.
*
* One way around this problem is to check the extended error code returned
* by an sqlite3_step() call. ^(If there is a blocking connection, then the
* extended error code is set to SQLITE_LOCKED_SHAREDCACHE. Otherwise, in
* the special "DROP TABLE/INDEX" case, the extended error code is just
* SQLITE_LOCKED.)^
```

<a id="sym-610325"></a>

## sqlite3_stricmp

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9508 · prototype

```
SQLITE_API int sqlite3_stricmp(const char *,const char *)
```

Комментарий исходника

```
* CAPI3REF: String Comparison
*
* ^The [sqlite3_stricmp()] and [sqlite3_strnicmp()] APIs allow applications
* and extensions to compare the contents of two buffers containing UTF-8
* strings in a case-independent fashion, using the same definition of "case
* independence" that SQLite uses internally when comparing identifiers.
```

<a id="sym-610326"></a>

## sqlite3_strnicmp

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9509 · prototype

```
SQLITE_API int sqlite3_strnicmp(const char *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-610327"></a>

## sqlite3_strglob

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9526 · prototype

```
SQLITE_API int sqlite3_strglob(const char * zGlob,const char * zStr)
```

Комментарий исходника

```
* CAPI3REF: String Globbing

* ^The [sqlite3_strglob(P,X)] interface returns zero if and only if
* string X matches the [GLOB] pattern P.
* ^The definition of [GLOB] pattern matching used in
* [sqlite3_strglob(P,X)] is the same as for the "X GLOB P" operator in the
* SQL dialect understood by SQLite.  ^The [sqlite3_strglob(P,X)] function
* is case sensitive.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strlike()].
```

<a id="sym-610328"></a>

## sqlite3_strlike

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9549 · prototype

```
SQLITE_API int sqlite3_strlike(const char * zGlob,const char * zStr,unsigned int cEsc)
```

Комментарий исходника

```
* CAPI3REF: String LIKE Matching

* ^The [sqlite3_strlike(P,X,E)] interface returns zero if and only if
* string X matches the [LIKE] pattern P with escape character E.
* ^The definition of [LIKE] pattern matching used in
* [sqlite3_strlike(P,X,E)] is the same as for the "X LIKE P ESCAPE E"
* operator in the SQL dialect understood by SQLite.  ^For "X LIKE P" without
* the ESCAPE clause, set the E parameter of [sqlite3_strlike(P,X,E)] to 0.
* ^As with the LIKE operator, the [sqlite3_strlike(P,X,E)] function is case
* insensitive - equivalent upper and lower case ASCII characters match
* one another.
*
* ^The [sqlite3_strlike(P,X,E)] function matches Unicode characters, though
* only ASCII characters are case folded.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strglob()].
```

<a id="sym-610329"></a>

## sqlite3_log

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9572 · prototype

```
SQLITE_API void sqlite3_log(int iErrCode,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Error Logging Interface
*
* ^The [sqlite3_log()] interface writes a message into the [error log]
* established by the [SQLITE_CONFIG_LOG] option to [sqlite3_config()].
* ^If logging is enabled, the zFormat string and subsequent arguments are
* used with [sqlite3_snprintf()] to generate the final output string.
*
* The sqlite3_log() interface is intended for use by extensions such as
* virtual tables, collating functions, and SQL functions.  While there is
* nothing to prevent an application from calling sqlite3_log(), doing so
* is considered bad form.
*
* The zFormat string must not be NULL.
*
* To avoid deadlocks and other threading problems, the sqlite3_log() routine
* will not use dynamically allocated memory.  The log message is stored in
* a fixed-length buffer on the stack.  If the log message is longer than
* a few hundred characters, it will be truncated to the length of the
* buffer.
```

<a id="sym-610330"></a>

## sqlite3_wal_hook

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9609 · prototype

```
SQLITE_API void * sqlite3_wal_hook(sqlite3 *,int (*)(void *,sqlite3 *,const char *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Write-Ahead Log Commit Hook
* METHOD: sqlite3
*
* ^The [sqlite3_wal_hook()] function is used to register a callback that
* is invoked each time data is committed to a database in wal mode.
*
* ^(The callback is invoked by SQLite after the commit has taken place and
* the associated write-lock on the database released)^, so the implementation
* may read, write or [checkpoint] the database as required.
*
* ^The first parameter passed to the callback function when it is invoked
* is a copy of the third parameter passed to sqlite3_wal_hook() when
* registering the callback. ^The second is a copy of the database handle.
* ^The third parameter is the name of the database that was written to -
* either "main" or the name of an [ATTACH]-ed database. ^The fourth parameter
* is the number of pages currently in the write-ahead log file,
* including those that were just committed.
*
* The callback function should normally return [SQLITE_OK].  ^If an error
* code is returned, that error will propagate back up through the
* SQLite code base to cause the statement that provoked the callback
* to report an error, though the commit will have still occurred. If the
* callback returns [SQLITE_ROW] or [SQLITE_DONE], or if it returns a value
* that does not correspond to any valid SQLite error code, the results
* are undefined.
*
* A single database handle may have at most a single write-ahead log callback
* registered at one time. ^Calling [sqlite3_wal_hook()] replaces any
* previously registered write-ahead log callback. ^The return value is
* a copy of the third parameter from the previous call, if any, or 0.
* ^Note that the [sqlite3_wal_autocheckpoint()] interface and the
* [wal_autocheckpoint pragma] both invoke [sqlite3_wal_hook()] and will
* overwrite any prior [sqlite3_wal_hook()] settings.
```

<a id="sym-610331"></a>

## sqlite3_wal_autocheckpoint

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9644 · prototype

```
SQLITE_API int sqlite3_wal_autocheckpoint(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Configure an auto-checkpoint
* METHOD: sqlite3
*
* ^The [sqlite3_wal_autocheckpoint(D,N)] is a wrapper around
* [sqlite3_wal_hook()] that causes any database on [database connection] D
* to automatically [checkpoint]
* after committing a transaction if there are N or
* more frames in the [write-ahead log] file.  ^Passing zero or
* a negative value as the nFrame parameter disables automatic
* checkpoints entirely.
*
* ^The callback registered by this function replaces any existing callback
* registered using [sqlite3_wal_hook()].  ^Likewise, registering a callback
* using [sqlite3_wal_hook()] disables the automatic checkpoint mechanism
* configured by this function.
*
* ^The [wal_autocheckpoint pragma] can be used to invoke this interface
* from SQL.
*
* ^Checkpoints initiated by this mechanism are
* [sqlite3_wal_checkpoint_v2|PASSIVE].
*
* ^Every new [database connection] defaults to having the auto-checkpoint
* enabled with a threshold of 1000 or [SQLITE_DEFAULT_WAL_AUTOCHECKPOINT]
* pages.  The use of this interface
* is only necessary if the default setting is found to be suboptimal
* for a particular application.
```

<a id="sym-610332"></a>

## sqlite3_wal_checkpoint

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9666 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint(D,X) is equivalent to
* [sqlite3_wal_checkpoint_v2](D,X,[SQLITE_CHECKPOINT_PASSIVE],0,0).)^
*
* In brief, sqlite3_wal_checkpoint(D,X) causes the content in the
* [write-ahead log] for database X on [database connection] D to be
* transferred into the database file and for the write-ahead log to
* be reset.  See the [checkpointing] documentation for addition
* information.
*
* This interface used to be the only way to cause a checkpoint to
* occur.  But then the newer and more powerful [sqlite3_wal_checkpoint_v2()]
* interface was added.  This interface is retained for backwards
* compatibility and as a convenience for applications that need to manually
* start a callback but which do not need the full power (and corresponding
* complication) of [sqlite3_wal_checkpoint_v2()].
```

<a id="sym-610333"></a>

## sqlite3_wal_checkpoint_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9760 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint_v2(sqlite3 * db,const char * zDb,int eMode,int * pnLog,int * pnCkpt)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint_v2(D,X,M,L,C) interface runs a checkpoint
* operation on database X of [database connection] D in mode M.  Status
* information is written back into integers pointed to by L and C.)^
* ^(The M parameter must be a valid [checkpoint mode]:)^
*
* <dl>
* <dt>SQLITE_CHECKPOINT_PASSIVE<dd>
*   ^Checkpoint as many frames as possible without waiting for any database
*   readers or writers to finish, then sync the database file if all frames
*   in the log were checkpointed. ^The [busy-handler callback]
*   is never invoked in the SQLITE_CHECKPOINT_PASSIVE mode.
*   ^On the other hand, passive mode might leave the checkpoint unfinished
*   if there are concurrent readers or writers.
*
* <dt>SQLITE_CHECKPOINT_FULL<dd>
*   ^This mode blocks (it invokes the
*   [sqlite3_busy_handler|busy-handler callback]) until there is no
*   database writer and all readers are reading from the most recent database
*   snapshot. ^It then checkpoints all frames in the log file and syncs the
*   database file. ^This mode blocks new database writers while it is pending,
*   but new database readers are allowed to continue unimpeded.
*
* <dt>SQLITE_CHECKPOINT_RESTART<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_FULL with the addition
*   that after checkpointing the log file it blocks (calls the
*   [busy-handler callback])
*   until all readers are reading from the database file only. ^This ensures
*   that the next writer will restart the log file from the beginning.
*   ^Like SQLITE_CHECKPOINT_FULL, this mode blocks new
*   database writer attempts while it is pending, but does not impede readers.
*
* <dt>SQLITE_CHECKPOINT_TRUNCATE<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_RESTART with the
*   addition that it also truncates the log file to zero bytes just prior
*   to a successful return.
* </dl>
*
* ^If pnLog is not NULL, then *pnLog is set to the total number of frames in
* the log file or to -1 if the checkpoint could not run because
* of an error or because the database is not in [WAL mode]. ^If pnCkpt is not
* NULL,then *pnCkpt is set to the total number of checkpointed frames in the
* log file (including any that were already checkpointed before the function
* was called) or to -1 if the checkpoint could not run due to an error or
* because the database is not in WAL mode. ^Note that upon successful
* completion of an SQLITE_CHECKPOINT_TRUNCATE, the log file will have been
* truncated to zero bytes and so both *pnLog and *pnCkpt will be set to zero.
*
* ^All calls obtain an exclusive "checkpoint" lock on the database file. ^If
* any other process is running a checkpoint operation at the same time, the
* lock cannot be obtained and SQLITE_BUSY is returned. ^Even if there is a
* busy-handler configured, it will not be invoked in this case.
*
* ^The SQLITE_CHECKPOINT_FULL, RESTART and TRUNCATE modes also obtain the
* exclusive "writer" lock on the database file. ^If the writer lock cannot be
* obtained immediately, and a busy-handler is configured, it is invoked and
* the writer lock retried until either the busy-handler returns 0 or the lock
* is successfully obtained. ^The busy-handler is also invoked while waiting for
* database readers as described above. ^If the busy-handler returns 0 before
* the writer lock is obtained or while waiting for database readers, the
* checkpoint operation proceeds from that point in the same way as
* SQLITE_CHECKPOINT_PASSIVE - checkpointing as many frames as possible
* without blocking any further. ^SQLITE_BUSY is returned in this case.
*
* ^If parameter zDb is NULL or points to a zero length string, then the
* specified operation is attempted on all WAL databases [attached] to
* [database connection] db.  In this case the
* values written to output parameters *pnLog and *pnCkpt are undefined. ^If
* an SQLITE_BUSY error is encountered when processing one or more of the
* attached WAL databases, the operation is still attempted on any remaining
* attached databases and SQLITE_BUSY is returned at the end. ^If any other
* error occurs while processing an attached database, processing is abandoned
* and the error code is returned to the caller immediately. ^If no error
* (SQLITE_BUSY or otherwise) is encountered while processing the attached
* databases, SQLITE_OK is returned.
*
* ^If database zDb is the name of an attached database that is not in WAL
* mode, SQLITE_OK is returned and both *pnLog and *pnCkpt set to -1. ^If
* zDb is not NULL (or a zero length string) and is not the name of any
* attached database, SQLITE_ERROR is returned to the caller.
*
* ^Unless it returns SQLITE_MISUSE,
* the sqlite3_wal_checkpoint_v2() interface
* sets the error information that is queried by
* [sqlite3_errcode()] and [sqlite3_errmsg()].
*
* ^The [PRAGMA wal_checkpoint] command can be used to invoke this interface
* from SQL.
```

<a id="sym-610334"></a>

## sqlite3_vtab_config

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9800 · prototype

```
SQLITE_API int sqlite3_vtab_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Virtual Table Interface Configuration
*
* This function may be called by either the [xConnect] or [xCreate] method
* of a [virtual table] implementation to configure
* various facets of the virtual table interface.
*
* If this interface is invoked outside the context of an xConnect or
* xCreate virtual table method then the behavior is undefined.
*
* In the call sqlite3_vtab_config(D,C,...) the D parameter is the
* [database connection] in which the virtual table is being created and
* which is passed in as the first argument to the [xConnect] or [xCreate]
* method that is invoking sqlite3_vtab_config().  The C parameter is one
* of the [virtual table configuration options].  The presence and meaning
* of parameters after C depend on which [virtual table configuration option]
* is used.
```

<a id="sym-610335"></a>

## sqlite3_vtab_on_conflict

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9888 · prototype

```
SQLITE_API int sqlite3_vtab_on_conflict(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Determine The Virtual Table Conflict Policy
*
* This function may only be called from within a call to the [xUpdate] method
* of a [virtual table] implementation for an INSERT or UPDATE operation. ^The
* value returned is one of [SQLITE_ROLLBACK], [SQLITE_IGNORE], [SQLITE_FAIL],
* [SQLITE_ABORT], or [SQLITE_REPLACE], according to the [ON CONFLICT] mode
* of the SQL statement that triggered the call to the [xUpdate] method of the
* [virtual table].
```

<a id="sym-610336"></a>

## sqlite3_vtab_nochange

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9914 · prototype

```
SQLITE_API int sqlite3_vtab_nochange(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Determine If Virtual Table Column Access Is For UPDATE
*
* If the sqlite3_vtab_nochange(X) routine is called within the [xColumn]
* method of a [virtual table], then it might return true if the
* column is being fetched as part of an UPDATE operation during which the
* column value will not change.  The virtual table implementation can use
* this hint as permission to substitute a return value that is less
* expensive to compute and that the corresponding
* [xUpdate] method understands as a "no-change" value.
*
* If the [xColumn] method calls sqlite3_vtab_nochange() and finds that
* the column is not changed by the UPDATE statement, then the xColumn
* method can optionally return without setting a result, without calling
* any of the [sqlite3_result_int|sqlite3_result_xxxxx() interfaces].
* In that case, [sqlite3_value_nochange(X)] will return true for the
* same column in the [xUpdate] method.
*
* The sqlite3_vtab_nochange() routine is an optimization.  Virtual table
* implementations should continue to give a correct answer even if the
* sqlite3_vtab_nochange() interface were to always return false.  In the
* current implementation, the sqlite3_vtab_nochange() interface does always
* returns false for the enhanced [UPDATE FROM] statement.
```

<a id="sym-610337"></a>

## sqlite3_vtab_collation

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 9949 · prototype

```
SQLITE_API const char * sqlite3_vtab_collation(sqlite3_index_info *,int)
```

Комментарий исходника

```
* CAPI3REF: Determine The Collation For a Virtual Table Constraint
* METHOD: sqlite3_index_info
*
* This function may only be called from within a call to the [xBestIndex]
* method of a [virtual table].  This function returns a pointer to a string
* that is the name of the appropriate collation sequence to use for text
* comparisons on the constraint identified by its arguments.
*
* The first argument must be the pointer to the [sqlite3_index_info] object
* that is the first parameter to the xBestIndex() method. The second argument
* must be an index into the aConstraint[] array belonging to the
* sqlite3_index_info structure passed to xBestIndex.
*
* Important:
* The first parameter must be the same pointer that is passed into the
* xBestMethod() method.  The first parameter may not be a pointer to a
* different [sqlite3_index_info] object, even an exact copy.
*
* The return value is computed as follows:
*
* <ol>
* <li><p> If the constraint comes from a WHERE clause expression that contains
*         a [COLLATE operator], then the name of the collation specified by
*         that COLLATE operator is returned.
* <li><p> If there is no COLLATE operator, but the column that is the subject
*         of the constraint specifies an alternative collating sequence via
*         a [COLLATE clause] on the column definition within the CREATE TABLE
*         statement that was passed into [sqlite3_declare_vtab()], then the
*         name of that alternative collating sequence is returned.
* <li><p> Otherwise, "BINARY" is returned.
* </ol>
```

<a id="sym-610338"></a>

## sqlite3_vtab_distinct

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10043 · prototype

```
SQLITE_API int sqlite3_vtab_distinct(sqlite3_index_info *)
```

Комментарий исходника

```
* CAPI3REF: Determine if a virtual table query is DISTINCT
* METHOD: sqlite3_index_info
*
* This API may only be used from within an [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this
* interface from outside of xBestIndex() is undefined and probably harmful.
*
* ^The sqlite3_vtab_distinct() interface returns an integer between 0 and
* 3.  The integer returned by sqlite3_vtab_distinct()
* gives the virtual table additional information about how the query
* planner wants the output to be ordered. As long as the virtual table
* can meet the ordering requirements of the query planner, it may set
* the "orderByConsumed" flag.
*
* <ol><li value="0"><p>
* ^If the sqlite3_vtab_distinct() interface returns 0, that means
* that the query planner needs the virtual table to return all rows in the
* sort order defined by the "nOrderBy" and "aOrderBy" fields of the
* [sqlite3_index_info] object.  This is the default expectation.  If the
* virtual table outputs all rows in sorted order, then it is always safe for
* the xBestIndex method to set the "orderByConsumed" flag, regardless of
* the return value from sqlite3_vtab_distinct().
* <li value="1"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 1, that means
* that the query planner does not need the rows to be returned in sorted order
* as long as all rows with the same values in all columns identified by the
* "aOrderBy" field are adjacent.)^  This mode is used when the query planner
* is doing a GROUP BY.
* <li value="2"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 2, that means
* that the query planner does not need the rows returned in any particular
* order, as long as rows with the same values in all columns identified
* by "aOrderBy" are adjacent.)^  ^(Furthermore, when two or more rows
* contain the same values for all columns identified by "colUsed", all but
* one such row may optionally be omitted from the result.)^
* The virtual table is not required to omit rows that are duplicates
* over the "colUsed" columns, but if the virtual table can do that without
* too much extra effort, it could potentially help the query to run faster.
* This mode is used for a DISTINCT query.
* <li value="3"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 3, that means the
* virtual table must return rows in the order defined by "aOrderBy" as
* if the sqlite3_vtab_distinct() interface had returned 0.  However if
* two or more rows in the result have the same values for all columns
* identified by "colUsed", then all but one such row may optionally be
* omitted.)^  Like when the return value is 2, the virtual table
* is not required to omit rows that are duplicates over the "colUsed"
* columns, but if the virtual table can do that without
* too much extra effort, it could potentially help the query to run faster.
* This mode is used for queries
* that have both DISTINCT and ORDER BY clauses.
* </ol>
*
* <p>The following table summarizes the conditions under which the
* virtual table is allowed to set the "orderByConsumed" flag based on
* the value returned by sqlite3_vtab_distinct().  This table is a
* restatement of the previous four paragraphs:
*
* <table border=1 cellspacing=0 cellpadding=10 width="90%">
* <tr>
* <td valign="top">sqlite3_vtab_distinct() return value
* <td valign="top">Rows are returned in aOrderBy order
* <td valign="top">Rows with the same value in all aOrderBy columns are adjacent
* <td valign="top">Duplicates over all colUsed columns may be omitted
* <tr><td>0<td>yes<td>yes<td>no
* <tr><td>1<td>no<td>yes<td>no
* <tr><td>2<td>no<td>yes<td>yes
* <tr><td>3<td>yes<td>yes<td>yes
* </table>
*
* ^For the purposes of comparing virtual table output values to see if the
* values are same value for sorting purposes, two NULL values are considered
* to be the same.  In other words, the comparison operator is "IS"
* (or "IS NOT DISTINCT FROM") and not "==".
*
* If a virtual table implementation is unable to meet the requirements
* specified above, then it must not set the "orderByConsumed" flag in the
* [sqlite3_index_info] object or an incorrect answer may result.
*
* ^A virtual table implementation is always free to return rows in any order
* it wants, as long as the "orderByConsumed" flag is not set.  ^When the
* the "orderByConsumed" flag is unset, the query planner will add extra
* [bytecode] to ensure that the final results returned by the SQL query are
* ordered correctly.  The use of the "orderByConsumed" flag and the
* sqlite3_vtab_distinct() interface is merely an optimization.  ^Careful
* use of the sqlite3_vtab_distinct() interface and the "orderByConsumed"
* flag might help queries against a virtual table to run faster.  Being
* overly aggressive and setting the "orderByConsumed" flag when it is not
* valid to do so, on the other hand, might cause SQLite to return incorrect
* results.
```

<a id="sym-610339"></a>

## sqlite3_vtab_in

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10116 · prototype

```
SQLITE_API int sqlite3_vtab_in(sqlite3_index_info *,int iCons,int bHandle)
```

Комментарий исходника

```
* CAPI3REF: Identify and handle IN constraints in xBestIndex
*
* This interface may only be used from within an
* [xBestIndex|xBestIndex() method] of a [virtual table] implementation.
* The result of invoking this interface from any other context is
* undefined and probably harmful.
*
* ^(A constraint on a virtual table of the form
* "[IN operator|column IN (...)]" is
* communicated to the xBestIndex method as a
* [SQLITE_INDEX_CONSTRAINT_EQ] constraint.)^  If xBestIndex wants to use
* this constraint, it must set the corresponding
* aConstraintUsage[].argvIndex to a positive integer.  ^(Then, under
* the usual mode of handling IN operators, SQLite generates [bytecode]
* that invokes the [xFilter|xFilter() method] once for each value
* on the right-hand side of the IN operator.)^  Thus the virtual table
* only sees a single value from the right-hand side of the IN operator
* at a time.
*
* In some cases, however, it would be advantageous for the virtual
* table to see all values on the right-hand of the IN operator all at
* once.  The sqlite3_vtab_in() interfaces facilitates this in two ways:
*
* <ol>
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,-1) will return true (non-zero)
*   if and only if the [sqlite3_index_info|P->aConstraint][N] constraint
*   is an [IN operator] that can be processed all at once.  ^In other words,
*   sqlite3_vtab_in() with -1 in the third argument is a mechanism
*   by which the virtual table can ask SQLite if all-at-once processing
*   of the IN operator is even possible.
*
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,F) with F==1 or F==0 indicates
*   to SQLite that the virtual table does or does not want to process
*   the IN operator all-at-once, respectively.  ^Thus when the third
*   parameter (F) is non-negative, this interface is the mechanism by
*   which the virtual table tells SQLite how it wants to process the
*   IN operator.
* </ol>
*
* ^The sqlite3_vtab_in(P,N,F) interface can be invoked multiple times
* within the same xBestIndex method call.  ^For any given P,N pair,
* the return value from sqlite3_vtab_in(P,N,F) will always be the same
* within the same xBestIndex call.  ^If the interface returns true
* (non-zero), that means that the constraint is an IN operator
* that can be processed all-at-once.  ^If the constraint is not an IN
* operator or cannot be processed all-at-once, then the interface returns
* false.
*
* ^(All-at-once processing of the IN operator is selected if both of the
* following conditions are met:
*
* <ol>
* <li><p> The P->aConstraintUsage[N].argvIndex value is set to a positive
* integer.  This is how the virtual table tells SQLite that it wants to
* use the N-th constraint.
*
* <li><p> The last call to sqlite3_vtab_in(P,N,F) for which F was
* non-negative had F>=1.
* </ol>)^
*
* ^If either or both of the conditions above are false, then SQLite uses
* the traditional one-at-a-time processing strategy for the IN constraint.
* ^If both conditions are true, then the argvIndex-th parameter to the
* xFilter method will be an [sqlite3_value] that appears to be NULL,
* but which can be passed to [sqlite3_vtab_in_first()] and
* [sqlite3_vtab_in_next()] to find all values on the right-hand side
* of the IN constraint.
```

<a id="sym-610340"></a>

## sqlite3_vtab_in_first

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10163 · prototype

```
SQLITE_API int sqlite3_vtab_in_first(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Find all elements on the right-hand side of an IN constraint.
*
* These interfaces are only useful from within the
* [xFilter|xFilter() method] of a [virtual table] implementation.
* The result of invoking these interfaces from any other context
* is undefined and probably harmful.
*
* The X parameter in a call to sqlite3_vtab_in_first(X,P) or
* sqlite3_vtab_in_next(X,P) should be one of the parameters to the
* xFilter method which invokes these routines, and specifically
* a parameter that was previously selected for all-at-once IN constraint
* processing use the [sqlite3_vtab_in()] interface in the
* [xBestIndex|xBestIndex method].  ^(If the X parameter is not
* an xFilter argument that was selected for all-at-once IN constraint
* processing, then these routines return [SQLITE_ERROR].)^
*
* ^(Use these routines to access all values on the right-hand side
* of the IN constraint using code like the following:
*
* <blockquote><pre>
* &nbsp;  for(rc=sqlite3_vtab_in_first(pList, &pVal);
* &nbsp;      rc==SQLITE_OK && pVal;
* &nbsp;      rc=sqlite3_vtab_in_next(pList, &pVal)
* &nbsp;  ){
* &nbsp;    // do something with pVal
* &nbsp;  }
* &nbsp;  if( rc!=SQLITE_OK ){
* &nbsp;    // an error has occurred
* &nbsp;  }
* </pre></blockquote>)^
*
* ^On success, the sqlite3_vtab_in_first(X,P) and sqlite3_vtab_in_next(X,P)
* routines return SQLITE_OK and set *P to point to the first or next value
* on the RHS of the IN constraint.  ^If there are no more values on the
* right hand side of the IN constraint, then *P is set to NULL and these
* routines return [SQLITE_DONE].  ^The return value might be
* some other value, such as SQLITE_NOMEM, in the event of a malfunction.
*
* The *ppOut values returned by these routines are only valid until the
* next call to either of these routines or until the end of the xFilter
* method from which these routines were called.  If the virtual table
* implementation needs to retain the *ppOut values for longer, it must make
* copies.  The *ppOut values are [protected sqlite3_value|protected].
```

<a id="sym-610341"></a>

## sqlite3_vtab_in_next

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10164 · prototype

```
SQLITE_API int sqlite3_vtab_in_next(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610342"></a>

## sqlite3_vtab_rhs_value

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10206 · prototype

```
SQLITE_API int sqlite3_vtab_rhs_value(sqlite3_index_info *,int,sqlite3_value ** ppVal)
```

Комментарий исходника

```
* CAPI3REF: Constraint values in xBestIndex()
* METHOD: sqlite3_index_info
*
* This API may only be used from within the [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this interface
* from outside of an xBestIndex method are undefined and probably harmful.
*
* ^When the sqlite3_vtab_rhs_value(P,J,V) interface is invoked from within
* the [xBestIndex] method of a [virtual table] implementation, with P being
* a copy of the [sqlite3_index_info] object pointer passed into xBestIndex and
* J being a 0-based index into P->aConstraint[], then this routine
* attempts to set *V to the value of the right-hand operand of
* that constraint if the right-hand operand is known.  ^If the
* right-hand operand is not known, then *V is set to a NULL pointer.
* ^The sqlite3_vtab_rhs_value(P,J,V) interface returns SQLITE_OK if
* and only if *V is set to a value.  ^The sqlite3_vtab_rhs_value(P,J,V)
* inteface returns SQLITE_NOTFOUND if the right-hand side of the J-th
* constraint is not available.  ^The sqlite3_vtab_rhs_value() interface
* can return an result code other than SQLITE_OK or SQLITE_NOTFOUND if
* something goes wrong.
*
* The sqlite3_vtab_rhs_value() interface is usually only successful if
* the right-hand operand of a constraint is a literal value in the original
* SQL statement.  If the right-hand operand is an expression or a reference
* to some other column or a [host parameter], then sqlite3_vtab_rhs_value()
* will probably return [SQLITE_NOTFOUND].
*
* ^(Some constraints, such as [SQLITE_INDEX_CONSTRAINT_ISNULL] and
* [SQLITE_INDEX_CONSTRAINT_ISNOTNULL], have no right-hand operand.  For such
* constraints, sqlite3_vtab_rhs_value() always returns SQLITE_NOTFOUND.)^
*
* ^The [sqlite3_value] object returned in *V is a protected sqlite3_value
* and remains valid for the duration of the xBestIndex method call.
* ^When xBestIndex returns, the sqlite3_value object returned by
* sqlite3_vtab_rhs_value() is automatically deallocated.
*
* The "_rhs_" in the name of this routine is an abbreviation for
* "Right-Hand Side".
```

<a id="sym-610343"></a>

## sqlite3_stmt_scanstatus

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10335 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,void * pOut)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Scan Status
* METHOD: sqlite3_stmt
*
* These interfaces return information about the predicted and measured
* performance for pStmt.  Advanced applications can use this
* interface to compare the predicted and the measured performance and
* issue warnings and/or rerun [ANALYZE] if discrepancies are found.
*
* Since this interface is expected to be rarely used, it is only
* available if SQLite is compiled using the [SQLITE_ENABLE_STMT_SCANSTATUS]
* compile-time option.
*
* The "iScanStatusOp" parameter determines which status information to return.
* The "iScanStatusOp" must be one of the [scanstatus options] or the behavior
* of this interface is undefined. ^The requested measurement is written into
* a variable pointed to by the "pOut" parameter.
*
* The "flags" parameter must be passed a mask of flags. At present only
* one flag is defined - SQLITE_SCANSTAT_COMPLEX. If SQLITE_SCANSTAT_COMPLEX
* is specified, then status information is available for all elements
* of a query plan that are reported by "EXPLAIN QUERY PLAN" output. If
* SQLITE_SCANSTAT_COMPLEX is not specified, then only query plan elements
* that correspond to query loops (the "SCAN..." and "SEARCH..." elements of
* the EXPLAIN QUERY PLAN output) are available. Invoking API
* sqlite3_stmt_scanstatus() is equivalent to calling
* sqlite3_stmt_scanstatus_v2() with a zeroed flags parameter.
*
* Parameter "idx" identifies the specific query element to retrieve statistics
* for. Query elements are numbered starting from zero. A value of -1 may be
* to query for statistics regarding the entire query. ^If idx is out of range
* - less than -1 or greater than or equal to the total number of query
* elements used to implement the statement - a non-zero value is returned and
* the variable that pOut points to is unchanged.
*
* See also: [sqlite3_stmt_scanstatus_reset()]
```

<a id="sym-610344"></a>

## sqlite3_stmt_scanstatus_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10341 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus_v2(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,int flags,void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610345"></a>

## sqlite3_stmt_scanstatus_reset

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10364 · prototype

```
SQLITE_API void sqlite3_stmt_scanstatus_reset(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Zero Scan-Status Counters
* METHOD: sqlite3_stmt
*
* ^Zero all [sqlite3_stmt_scanstatus()] related event counters.
*
* This API is only available if the library is built with pre-processor
* symbol [SQLITE_ENABLE_STMT_SCANSTATUS] defined.
```

<a id="sym-610346"></a>

## sqlite3_db_cacheflush

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10397 · prototype

```
SQLITE_API int sqlite3_db_cacheflush(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Flush caches to disk mid-transaction
* METHOD: sqlite3
*
* ^If a write-transaction is open on [database connection] D when the
* [sqlite3_db_cacheflush(D)] interface invoked, any dirty
* pages in the pager-cache that are not currently in use are written out
* to disk. A dirty page may be in use if a database cursor created by an
* active SQL statement is reading from it, or if it is page 1 of a database
* file (page 1 is always "in use").  ^The [sqlite3_db_cacheflush(D)]
* interface flushes caches for all schemas - "main", "temp", and
* any [attached] databases.
*
* ^If this function needs to obtain extra database locks before dirty pages
* can be flushed to disk, it does so. ^If those locks cannot be obtained
* immediately and there is a busy-handler callback configured, it is invoked
* in the usual manner. ^If the required lock still cannot be obtained, then
* the database is skipped and an attempt made to flush any dirty pages
* belonging to the next (if any) database. ^If any databases are skipped
* because locks cannot be obtained, but no other error occurs, this
* function returns SQLITE_BUSY.
*
* ^If any other error occurs while flushing dirty pages to disk (for
* example an IO error or out-of-memory condition), then processing is
* abandoned and an SQLite [error code] is returned to the caller immediately.
*
* ^Otherwise, if no error occurs, [sqlite3_db_cacheflush()] returns SQLITE_OK.
*
* ^This function does not set the database handle error code or message
* returned by the [sqlite3_errcode()] and [sqlite3_errmsg()] functions.
```

<a id="sym-610347"></a>

## sqlite3_preupdate_hook

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10496 · prototype

```
SQLITE_API void * sqlite3_preupdate_hook(sqlite3 * db,void (* xPreUpdate)(void * pCtx,sqlite3 * db,int op,char const * zDb,char const * zName,sqlite3_int64 iKey1,sqlite3_int64 iKey2),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610348"></a>

## sqlite3_preupdate_old

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10509 · prototype

```
SQLITE_API int sqlite3_preupdate_old(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-610349"></a>

## sqlite3_preupdate_count

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10510 · prototype

```
SQLITE_API int sqlite3_preupdate_count(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610350"></a>

## sqlite3_preupdate_depth

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10511 · prototype

```
SQLITE_API int sqlite3_preupdate_depth(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610351"></a>

## sqlite3_preupdate_new

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10512 · prototype

```
SQLITE_API int sqlite3_preupdate_new(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-610352"></a>

## sqlite3_preupdate_blobwrite

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10513 · prototype

```
SQLITE_API int sqlite3_preupdate_blobwrite(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-610353"></a>

## sqlite3_system_errno

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10527 · prototype

```
SQLITE_API int sqlite3_system_errno(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Low-level system error code
* METHOD: sqlite3
*
* ^Attempt to return the underlying operating system error code or error
* number that caused the most recent I/O error or failure to open a file.
* The return value is OS-dependent.  For example, on unix systems, after
* [sqlite3_open_v2()] returns [SQLITE_CANTOPEN], this interface could be
* called to get back the underlying "errno" that caused the problem, such
* as ENOSPC, EAUTH, EISDIR, and so forth.
```

<a id="sym-610354"></a>

## sqlite3_snapshot_get

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10604 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_get(sqlite3 * db,const char * zSchema,sqlite3_snapshot ** ppSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Record A Database Snapshot
* CONSTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_get(D,S,P)] interface attempts to make a
* new [sqlite3_snapshot] object that records the current state of
* schema S in database connection D.  ^On success, the
* [sqlite3_snapshot_get(D,S,P)] interface writes a pointer to the newly
* created [sqlite3_snapshot] object into *P and returns SQLITE_OK.
* If there is not already a read-transaction open on schema S when
* this function is called, one is opened automatically.
*
* If a read-transaction is opened by this function, then it is guaranteed
* that the returned snapshot object may not be invalidated by a database
* writer or checkpointer until after the read-transaction is closed. This
* is not guaranteed if a read-transaction is already open when this
* function is called. In that case, any subsequent write or checkpoint
* operation on the database may invalidate the returned snapshot handle,
* even while the read-transaction remains open.
*
* The following must be true for this function to succeed. If any of
* the following statements are false when sqlite3_snapshot_get() is
* called, SQLITE_ERROR is returned. The final value of *P is undefined
* in this case.
*
* <ul>
*   <li> The database handle must not be in [autocommit mode].
*
*   <li> Schema S of [database connection] D must be a [WAL mode] database.
*
*   <li> There must not be a write transaction open on schema S of database
*        connection D.
*
*   <li> One or more transactions must have been written to the current wal
*        file since it was created on disk (by any connection). This means
*        that a snapshot cannot be taken on a wal mode database with no wal
*        file immediately after it is first opened. At least one transaction
*        must be written to it first.
* </ul>
*
* This function may also return SQLITE_NOMEM.  If it is called with the
* database handle in autocommit mode but fails for some other reason,
* whether or not a read transaction is opened on schema S is undefined.
*
* The [sqlite3_snapshot] object returned from a successful call to
* [sqlite3_snapshot_get()] must be freed using [sqlite3_snapshot_free()]
* to avoid a memory leak.
*
* The [sqlite3_snapshot_get()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-610355"></a>

## sqlite3_snapshot_open

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10653 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_open(sqlite3 * db,const char * zSchema,sqlite3_snapshot * pSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Start a read transaction on an historical snapshot
* METHOD: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_open(D,S,P)] interface either starts a new read
* transaction or upgrades an existing one for schema S of
* [database connection] D such that the read transaction refers to
* historical [snapshot] P, rather than the most recent change to the
* database. ^The [sqlite3_snapshot_open()] interface returns SQLITE_OK
* on success or an appropriate [error code] if it fails.
*
* ^In order to succeed, the database connection must not be in
* [autocommit mode] when [sqlite3_snapshot_open(D,S,P)] is called. If there
* is already a read transaction open on schema S, then the database handle
* must have no active statements (SELECT statements that have been passed
* to sqlite3_step() but not sqlite3_reset() or sqlite3_finalize()).
* SQLITE_ERROR is returned if either of these conditions is violated, or
* if schema S does not exist, or if the snapshot object is invalid.
*
* ^A call to sqlite3_snapshot_open() will fail to open if the specified
* snapshot has been overwritten by a [checkpoint]. In this case
* SQLITE_ERROR_SNAPSHOT is returned.
*
* If there is already a read transaction open when this function is
* invoked, then the same read transaction remains open (on the same
* database snapshot) if SQLITE_ERROR, SQLITE_BUSY or SQLITE_ERROR_SNAPSHOT
* is returned. If another error code - for example SQLITE_PROTOCOL or an
* SQLITE_IOERR error code - is returned, then the final state of the
* read transaction is undefined. If SQLITE_OK is returned, then the
* read transaction is now open on database snapshot P.
*
* ^(A call to [sqlite3_snapshot_open(D,S,P)] will fail if the
* database connection D does not know that the database file for
* schema S is in [WAL mode].  A database connection might not know
* that the database file is in [WAL mode] if there has been no prior
* I/O on that database connection, or if the database entered [WAL mode]
* after the most recent I/O on the database connection.)^
* (Hint: Run "[PRAGMA application_id]" against a newly opened
* database connection in order to make it ready to use snapshots.)
*
* The [sqlite3_snapshot_open()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-610356"></a>

## sqlite3_snapshot_free

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10670 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL void sqlite3_snapshot_free(sqlite3_snapshot *)
```

Комментарий исходника

```
* CAPI3REF: Destroy a snapshot
* DESTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_free(P)] interface destroys [sqlite3_snapshot] P.
* The application must eventually free every [sqlite3_snapshot] object
* using this routine to avoid a memory leak.
*
* The [sqlite3_snapshot_free()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-610357"></a>

## sqlite3_snapshot_cmp

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10697 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_cmp(sqlite3_snapshot * p1,sqlite3_snapshot * p2)
```

Комментарий исходника

```
* CAPI3REF: Compare the ages of two snapshot handles.
* METHOD: sqlite3_snapshot
*
* The sqlite3_snapshot_cmp(P1, P2) interface is used to compare the ages
* of two valid snapshot handles.
*
* If the two snapshot handles are not associated with the same database
* file, the result of the comparison is undefined.
*
* Additionally, the result of the comparison is only valid if both of the
* snapshot handles were obtained by calling sqlite3_snapshot_get() since the
* last time the wal file was deleted. The wal file is deleted when the
* database is changed back to rollback mode or when the number of database
* clients drops to zero. If either snapshot handle was obtained before the
* wal file was last deleted, the value returned by this function
* is undefined.
*
* Otherwise, this API returns a negative value if P1 refers to an older
* snapshot than P2, zero if the two handles refer to the same database
* snapshot, and a positive value if P1 is a newer snapshot than P2.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-610358"></a>

## sqlite3_snapshot_recover

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10725 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_recover(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Recover snapshots from a wal file
* METHOD: sqlite3_snapshot
*
* If a [WAL file] remains on disk after all database connections close
* (either through the use of the [SQLITE_FCNTL_PERSIST_WAL] [file control]
* or because the last process to have the database opened exited without
* calling [sqlite3_close()]) and a new connection is subsequently opened
* on that database and [WAL file], the [sqlite3_snapshot_open()] interface
* will only be able to open the last transaction added to the WAL file
* even though the WAL file contains other valid transactions.
*
* This function attempts to scan the WAL file associated with database zDb
* of database handle db and make all valid snapshots available to
* sqlite3_snapshot_open(). It is an error if there is already a read
* transaction open on the database, or if the database is not a WAL mode
* database.
*
* SQLITE_OK is returned if successful, or an SQLite error code otherwise.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-610359"></a>

## sqlite3_serialize

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10770 · prototype

```
SQLITE_API unsigned char * sqlite3_serialize(sqlite3 * db,const char * zSchema,sqlite3_int64 * piSize,unsigned int mFlags)
```

Комментарий исходника

```
* CAPI3REF: Serialize a database
*
* The sqlite3_serialize(D,S,P,F) interface returns a pointer to memory
* that is a serialization of the S database on [database connection] D.
* If P is not a NULL pointer, then the size of the database in bytes
* is written into *P.
*
* For an ordinary on-disk database file, the serialization is just a
* copy of the disk file.  For an in-memory database or a "TEMP" database,
* the serialization is the same sequence of bytes which would be written
* to disk if that database where backed up to disk.
*
* The usual case is that sqlite3_serialize() copies the serialization of
* the database into memory obtained from [sqlite3_malloc64()] and returns
* a pointer to that memory.  The caller is responsible for freeing the
* returned value to avoid a memory leak.  However, if the F argument
* contains the SQLITE_SERIALIZE_NOCOPY bit, then no memory allocations
* are made, and the sqlite3_serialize() function will return a pointer
* to the contiguous memory representation of the database that SQLite
* is currently using for that database, or NULL if the no such contiguous
* memory representation of the database exists.  A contiguous memory
* representation of the database will usually only exist if there has
* been a prior call to [sqlite3_deserialize(D,S,...)] with the same
* values of D and S.
* The size of the database is written into *P even if the
* SQLITE_SERIALIZE_NOCOPY bit is set but no contiguous copy
* of the database exists.
*
* After the call, if the SQLITE_SERIALIZE_NOCOPY bit had been set,
* the returned buffer content will remain accessible and unchanged
* until either the next write operation on the connection or when
* the connection is closed, and applications must not modify the
* buffer. If the bit had been clear, the returned buffer will not
* be accessed by SQLite after the call.
*
* A call to sqlite3_serialize(D,S,P,F) might return NULL even if the
* SQLITE_SERIALIZE_NOCOPY bit is omitted from argument F if a memory
* allocation error occurs.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-610360"></a>

## sqlite3_deserialize

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10836 · prototype

```
SQLITE_API int sqlite3_deserialize(sqlite3 * db,const char * zSchema,unsigned char * pData,sqlite3_int64 szDb,sqlite3_int64 szBuf,unsigned mFlags)
```

Комментарий исходника

```
* CAPI3REF: Deserialize a database
*
* The sqlite3_deserialize(D,S,P,N,M,F) interface causes the
* [database connection] D to disconnect from database S and then
* reopen S as an in-memory database based on the serialization contained
* in P.  The serialized database P is N bytes in size.  M is the size of
* the buffer P, which might be larger than N.  If M is larger than N, and
* the SQLITE_DESERIALIZE_READONLY bit is not set in F, then SQLite is
* permitted to add content to the in-memory database as long as the total
* size does not exceed M bytes.
*
* If the SQLITE_DESERIALIZE_FREEONCLOSE bit is set in F, then SQLite will
* invoke sqlite3_free() on the serialization buffer when the database
* connection closes.  If the SQLITE_DESERIALIZE_RESIZEABLE bit is set, then
* SQLite will try to increase the buffer size using sqlite3_realloc64()
* if writes on the database cause it to grow larger than M bytes.
*
* Applications must not modify the buffer P or invalidate it before
* the database connection D is closed.
*
* The sqlite3_deserialize() interface will fail with SQLITE_BUSY if the
* database is currently in a read transaction or is involved in a backup
* operation.
*
* It is not possible to deserialized into the TEMP database.  If the
* S argument to sqlite3_deserialize(D,S,P,N,M,F) is "temp" then the
* function returns SQLITE_ERROR.
*
* The deserialized database should not be in [WAL mode].  If the database
* is in WAL mode, then any attempt to use the database file will result
* in an [SQLITE_CANTOPEN] error.  The application can set the
* [file format version numbers] (bytes 18 and 19) of the input database P
* to 0x01 prior to invoking sqlite3_deserialize(D,S,P,N,M,F) to force the
* database file into rollback mode and work around this limitation.
*
* If sqlite3_deserialize(D,S,P,N,M,F) fails for any reason and if the
* SQLITE_DESERIALIZE_FREEONCLOSE bit is set in argument F, then
* [sqlite3_free()] is invoked on argument P prior to returning.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-610361"></a>

## sqlite3_rtree_geometry_callback

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10934 · prototype

```
SQLITE_API int sqlite3_rtree_geometry_callback(sqlite3 * db,const char * zGeom,int (* xGeom)(sqlite3_rtree_geometry *,int,sqlite3_rtree_dbl *,int *),void * pContext)
```

Комментарий исходника

```
* Register a geometry callback named zGeom that can be used as part of an
* R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zGeom(... params ...)
```

<a id="sym-610362"></a>

## sqlite3_rtree_query_callback

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 10960 · prototype

```
SQLITE_API int sqlite3_rtree_query_callback(sqlite3 * db,const char * zQueryFunc,int (* xQueryFunc)(sqlite3_rtree_query_info *),void * pContext,void (* xDestructor)(void *))
```

Комментарий исходника

```
* Register a 2nd-generation geometry callback named zScore that can be
* used as part of an R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zQueryFunc(... params ...)
```

<a id="sym-610363"></a>

## sqlite3session_create

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11073 · prototype

```
SQLITE_API int sqlite3session_create(sqlite3 * db,const char * zDb,sqlite3_session ** ppSession)
```

Комментарий исходника

```
* CAPI3REF: Create A New Session Object
* CONSTRUCTOR: sqlite3_session
*
* Create a new session object attached to database handle db. If successful,
* a pointer to the new object is written to *ppSession and SQLITE_OK is
* returned. If an error occurs, *ppSession is set to NULL and an SQLite
* error code (e.g. SQLITE_NOMEM) is returned.
*
* It is possible to create multiple session objects attached to a single
* database handle.
*
* Session objects created using this function should be deleted using the
* [sqlite3session_delete()] function before the database handle that they
* are attached to is itself closed. If the database handle is closed before
* the session object is deleted, then the results of calling any session
* module function, including [sqlite3session_delete()] on the session object
* are undefined.
*
* Because the session module uses the [sqlite3_preupdate_hook()] API, it
* is not possible for an application to register a pre-update hook on a
* database handle that has one or more session objects attached. Nor is
* it possible to create a session object attached to a database handle for
* which a pre-update hook is already defined. The results of attempting
* either of these things are undefined.
*
* The session object will be used to create changesets for tables in
* database zDb, where zDb is either "main", or "temp", or the name of an
* attached database. It is not an error if database zDb is not attached
* to the database when the session object is created.
```

<a id="sym-610364"></a>

## sqlite3session_delete

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11092 · prototype

```
SQLITE_API void sqlite3session_delete(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Delete A Session Object
* DESTRUCTOR: sqlite3_session
*
* Delete a session object previously allocated using
* [sqlite3session_create()]. Once a session object has been deleted, the
* results of attempting to use pSession with any other session module
* function are undefined.
*
* Session objects must be deleted before the database handle to which they
* are attached is closed. Refer to the documentation for
* [sqlite3session_create()] for details.
```

<a id="sym-610365"></a>

## sqlite3session_object_config

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11103 · prototype

```
SQLITE_API int sqlite3session_object_config(sqlite3_session *,int op,void * pArg)
```

Комментарий исходника

```
* CAPI3REF: Configure a Session Object
* METHOD: sqlite3_session
*
* This method is used to configure a session object after it has been
* created. At present the only valid values for the second parameter are
* [SQLITE_SESSION_OBJCONFIG_SIZE] and [SQLITE_SESSION_OBJCONFIG_ROWID].
*
```

<a id="sym-610366"></a>

## sqlite3session_enable

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11158 · prototype

```
SQLITE_API int sqlite3session_enable(sqlite3_session * pSession,int bEnable)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable A Session Object
* METHOD: sqlite3_session
*
* Enable or disable the recording of changes by a session object. When
* enabled, a session object records changes made to the database. When
* disabled - it does not. A newly created session object is enabled.
* Refer to the documentation for [sqlite3session_changeset()] for further
* details regarding how enabling and disabling a session object affects
* the eventual changesets.
*
* Passing zero to this function disables the session. Passing a value
* greater than zero enables it. Passing a value less than zero is a
* no-op, and may be used to query the current state of the session.
*
* The return value indicates the final state of the session object: 0 if
* the session is disabled, or 1 if it is enabled.
```

<a id="sym-610367"></a>

## sqlite3session_indirect

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11188 · prototype

```
SQLITE_API int sqlite3session_indirect(sqlite3_session * pSession,int bIndirect)
```

Комментарий исходника

```
* CAPI3REF: Set Or Clear the Indirect Change Flag
* METHOD: sqlite3_session
*
* Each change recorded by a session object is marked as either direct or
* indirect. A change is marked as indirect if either:
*
* <ul>
*   <li> The session object "indirect" flag is set when the change is
*        made, or
*   <li> The change is made by an SQL trigger or foreign key action
*        instead of directly as a result of a users SQL statement.
* </ul>
*
* If a single row is affected by more than one operation within a session,
* then the change is considered indirect if all operations meet the criteria
* for an indirect change above, or direct otherwise.
*
* This function is used to set, clear or query the session object indirect
* flag.  If the second argument passed to this function is zero, then the
* indirect flag is cleared. If it is greater than zero, the indirect flag
* is set. Passing a value less than zero does not modify the current value
* of the indirect flag, and may be used to query the current state of the
* indirect flag for the specified session object.
*
* The return value indicates the final state of the indirect flag: 0 if
* it is clear, or 1 if it is set.
```

<a id="sym-610368"></a>

## sqlite3session_attach

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11248 · prototype

```
SQLITE_API int sqlite3session_attach(sqlite3_session * pSession,const char * zTab)
```

Комментарий исходника

```
* CAPI3REF: Attach A Table To A Session Object
* METHOD: sqlite3_session
*
* If argument zTab is not NULL, then it is the name of a table to attach
* to the session object passed as the first argument. All subsequent changes
* made to the table while the session object is enabled will be recorded. See
* documentation for [sqlite3session_changeset()] for further details.
*
* Or, if argument zTab is NULL, then changes are recorded for all tables
* in the database. If additional tables are added to the database (by
* executing "CREATE TABLE" statements) after this call is made, changes for
* the new tables are also recorded.
*
* Changes can only be recorded for tables that have a PRIMARY KEY explicitly
* defined as part of their CREATE TABLE statement. It does not matter if the
* PRIMARY KEY is an "INTEGER PRIMARY KEY" (rowid alias) or not. The PRIMARY
* KEY may consist of a single column, or may be a composite key.
*
* It is not an error if the named table does not exist in the database. Nor
* is it an error if the named table does not have a PRIMARY KEY. However,
* no changes will be recorded in either of these scenarios.
*
* Changes are not recorded for individual rows that have NULL values stored
* in one or more of their PRIMARY KEY columns.
*
* SQLITE_OK is returned if the call completes without error. Or, if an error
* occurs, an SQLite error code (e.g. SQLITE_NOMEM) is returned.
*
* <h3>Special sqlite_stat1 Handling</h3>
*
* As of SQLite version 3.22.0, the "sqlite_stat1" table is an exception to
* some of the rules above. In SQLite, the schema of sqlite_stat1 is:
*  <pre>
*  &nbsp;     CREATE TABLE sqlite_stat1(tbl,idx,stat)
*  </pre>
*
* Even though sqlite_stat1 does not have a PRIMARY KEY, changes are
* recorded for it as if the PRIMARY KEY is (tbl,idx). Additionally, changes
* are recorded for rows for which (idx IS NULL) is true. However, for such
* rows a zero-length blob (SQL value X'') is stored in the changeset or
* patchset instead of a NULL value. This allows such changesets to be
* manipulated by legacy implementations of sqlite3changeset_invert(),
* concat() and similar.
*
* The sqlite3changeset_apply() function automatically converts the
* zero-length blob back to a NULL value when updating the sqlite_stat1
* table. However, if the application calls sqlite3changeset_new(),
* sqlite3changeset_old() or sqlite3changeset_conflict on a changeset
* iterator directly (including on a changeset iterator passed to a
* conflict-handler callback) then the X'' value is returned. The application
* must translate X'' to NULL itself if required.
*
* Legacy (older than 3.22.0) versions of the sessions module cannot capture
* changes made to the sqlite_stat1 table. Legacy versions of the
* sqlite3changeset_apply() function silently ignore any modifications to the
* sqlite_stat1 table that are part of a changeset or patchset.
```

<a id="sym-610369"></a>

## sqlite3session_table_filter

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11263 · prototype

```
SQLITE_API void sqlite3session_table_filter(sqlite3_session * pSession,int (* xFilter)(void * pCtx,const char * zTab),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Set a table filter on a Session Object.
* METHOD: sqlite3_session
*
* The second argument (xFilter) is the "filter callback". For changes to rows
* in tables that are not attached to the Session object, the filter is called
* to determine whether changes to the table's rows should be tracked or not.
* If xFilter returns 0, changes are not tracked. Note that once a table is
* attached, xFilter will not be called again.
```

<a id="sym-610370"></a>

## sqlite3session_changeset

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11377 · prototype

```
SQLITE_API int sqlite3session_changeset(sqlite3_session * pSession,int * pnChangeset,void ** ppChangeset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Changeset From A Session Object
* METHOD: sqlite3_session
*
* Obtain a changeset containing changes to the tables attached to the
* session object passed as the first argument. If successful,
* set *ppChangeset to point to a buffer containing the changeset
* and *pnChangeset to the size of the changeset in bytes before returning
* SQLITE_OK. If an error occurs, set both *ppChangeset and *pnChangeset to
* zero and return an SQLite error code.
*
* A changeset consists of zero or more INSERT, UPDATE and/or DELETE changes,
* each representing a change to a single row of an attached table. An INSERT
* change contains the values of each field of a new database row. A DELETE
* contains the original values of each field of a deleted database row. An
* UPDATE change contains the original values of each field of an updated
* database row along with the updated values for each updated non-primary-key
* column. It is not possible for an UPDATE change to represent a change that
* modifies the values of primary key columns. If such a change is made, it
* is represented in a changeset as a DELETE followed by an INSERT.
*
* Changes are not recorded for rows that have NULL values stored in one or
* more of their PRIMARY KEY columns. If such a row is inserted or deleted,
* no corresponding change is present in the changesets returned by this
* function. If an existing row with one or more NULL values stored in
* PRIMARY KEY columns is updated so that all PRIMARY KEY columns are non-NULL,
* only an INSERT is appears in the changeset. Similarly, if an existing row
* with non-NULL PRIMARY KEY values is updated so that one or more of its
* PRIMARY KEY columns are set to NULL, the resulting changeset contains a
* DELETE change only.
*
* The contents of a changeset may be traversed using an iterator created
* using the [sqlite3changeset_start()] API. A changeset may be applied to
* a database with a compatible schema using the [sqlite3changeset_apply()]
* API.
*
* Within a changeset generated by this function, all changes related to a
* single table are grouped together. In other words, when iterating through
* a changeset or when applying a changeset to a database, all changes related
* to a single table are processed before moving on to the next table. Tables
* are sorted in the same order in which they were attached (or auto-attached)
* to the sqlite3_session object. The order in which the changes related to
* a single table are stored is undefined.
*
* Following a successful call to this function, it is the responsibility of
* the caller to eventually free the buffer that *ppChangeset points to using
* [sqlite3_free()].
*
* <h3>Changeset Generation</h3>
*
* Once a table has been attached to a session object, the session object
* records the primary key values of all new rows inserted into the table.
* It also records the original primary key and other column values of any
* deleted or updated rows. For each unique primary key value, data is only
* recorded once - the first time a row with said primary key is inserted,
* updated or deleted in the lifetime of the session.
*
* There is one exception to the previous paragraph: when a row is inserted,
* updated or deleted, if one or more of its primary key columns contain a
* NULL value, no record of the change is made.
*
* The session object therefore accumulates two types of records - those
* that consist of primary key values only (created when the user inserts
* a new record) and those that consist of the primary key values and the
* original values of other table columns (created when the users deletes
* or updates a record).
*
* When this function is called, the requested changeset is created using
* both the accumulated records and the current contents of the database
* file. Specifically:
*
* <ul>
*   <li> For each record generated by an insert, the database is queried
*        for a row with a matching primary key. If one is found, an INSERT
*        change is added to the changeset. If no such row is found, no change
*        is added to the changeset.
*
*   <li> For each record generated by an update or delete, the database is
*        queried for a row with a matching primary key. If such a row is
*        found and one or more of the non-primary key fields have been
*        modified from their original values, an UPDATE change is added to
*        the changeset. Or, if no such row is found in the table, a DELETE
*        change is added to the changeset. If there is a row with a matching
*        primary key in the database, but all fields contain their original
*        values, no change is added to the changeset.
* </ul>
*
* This means, amongst other things, that if a row is inserted and then later
* deleted while a session object is active, neither the insert nor the delete
* will be present in the changeset. Or if a row is deleted and then later a
* row with the same primary key values inserted while a session object is
* active, the resulting changeset will contain an UPDATE change instead of
* a DELETE and an INSERT.
*
* When a session object is disabled (see the [sqlite3session_enable()] API),
* it does not accumulate records when rows are inserted, updated or deleted.
* This may appear to have some counter-intuitive effects if a single row
* is written to more than once during a session. For example, if a row
* is inserted while a session object is enabled, then later deleted while
* the same session object is disabled, no INSERT record will appear in the
* changeset, even though the delete took place while the session was disabled.
* Or, if one field of a row is updated while a session is disabled, and
* another field of the same row is updated while the session is enabled, the
* resulting changeset will contain an UPDATE change that updates both fields.
```

<a id="sym-610371"></a>

## sqlite3session_changeset_size

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11397 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_changeset_size(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Return An Upper-limit For The Size Of The Changeset
* METHOD: sqlite3_session
*
* By default, this function always returns 0. For it to return
* a useful result, the sqlite3_session object must have been configured
* to enable this API using sqlite3session_object_config() with the
* SQLITE_SESSION_OBJCONFIG_SIZE verb.
*
* When enabled, this function returns an upper limit, in bytes, for the size
* of the changeset that might be produced if sqlite3session_changeset() were
* called. The final changeset size might be equal to or smaller than the
* size in bytes returned by this function.
```

<a id="sym-610372"></a>

## sqlite3session_diff

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11456 · prototype

```
SQLITE_API int sqlite3session_diff(sqlite3_session * pSession,const char * zFromDb,const char * zTbl,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load The Difference Between Tables Into A Session
* METHOD: sqlite3_session
*
* If it is not already attached to the session object passed as the first
* argument, this function attaches table zTbl in the same manner as the
* [sqlite3session_attach()] function. If zTbl does not exist, or if it
* does not have a primary key, this function is a no-op (but does not return
* an error).
*
* Argument zFromDb must be the name of a database ("main", "temp" etc.)
* attached to the same database handle as the session object that contains
* a table compatible with the table attached to the session by this function.
* A table is considered compatible if it:
*
* <ul>
*   <li> Has the same name,
*   <li> Has the same set of columns declared in the same order, and
*   <li> Has the same PRIMARY KEY definition.
* </ul>
*
* If the tables are not compatible, SQLITE_SCHEMA is returned. If the tables
* are compatible but do not have any PRIMARY KEY columns, it is not an error
* but no changes are added to the session object. As with other session
* APIs, tables without PRIMARY KEYs are simply ignored.
*
* This function adds a set of changes to the session object that could be
* used to update the table in database zFrom (call this the "from-table")
* so that its content is the same as the table attached to the session
* object (call this the "to-table"). Specifically:
*
* <ul>
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, an INSERT record is added to the session object.
*
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, a DELETE record is added to the session object.
*
*   <li> For each row (primary key) that exists in both tables, but features
*     different non-PK values in each, an UPDATE record is added to the
*     session.
* </ul>
*
* To clarify, if this function is called and then a changeset constructed
* using [sqlite3session_changeset()], then after applying that changeset to
* database zFrom the contents of the two compatible tables would be
* identical.
*
* It an error if database zFrom does not exist or does not contain the
* required compatible table.
*
* If the operation is successful, SQLITE_OK is returned. Otherwise, an SQLite
* error code. In this case, if argument pzErrMsg is not NULL, *pzErrMsg
* may be set to point to a buffer containing an English language error
* message. It is the responsibility of the caller to free this buffer using
* sqlite3_free().
```

<a id="sym-610373"></a>

## sqlite3session_patchset

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11493 · prototype

```
SQLITE_API int sqlite3session_patchset(sqlite3_session * pSession,int * pnPatchset,void ** ppPatchset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Patchset From A Session Object
* METHOD: sqlite3_session
*
* The differences between a patchset and a changeset are that:
*
* <ul>
*   <li> DELETE records consist of the primary key fields only. The
*        original values of other fields are omitted.
*   <li> The original values of any modified fields are omitted from
*        UPDATE records.
* </ul>
*
* A patchset blob may be used with up to date versions of all
* sqlite3changeset_xxx API functions except for sqlite3changeset_invert(),
* which returns SQLITE_CORRUPT if it is passed a patchset. Similarly,
* attempting to use a patchset blob with old versions of the
* sqlite3changeset_xxx APIs also provokes an SQLITE_CORRUPT error.
*
* Because the non-primary key "old.*" fields are omitted, no
* SQLITE_CHANGESET_DATA conflicts can be detected or reported if a patchset
* is passed to the sqlite3changeset_apply() API. Other conflict types work
* in the same way as for changesets.
*
* Changes within a patchset are ordered in the same way as for changesets
* generated by the sqlite3session_changeset() function (i.e. all changes for
* a single table are grouped together, tables appear in the order in which
* they were attached to the session object).
```

<a id="sym-610374"></a>

## sqlite3session_isempty

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11514 · prototype

```
SQLITE_API int sqlite3session_isempty(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Test if a changeset has recorded any changes.
*
* Return non-zero if no changes to attached tables have been recorded by
* the session object passed as the first argument. Otherwise, if one or
* more changes have been recorded, return zero.
*
* Even if this function returns zero, it is possible that calling
* [sqlite3session_changeset()] on the session handle may still return a
* changeset that contains no changes. This can happen when a row in
* an attached table is modified and then later on the original values
* are restored. However, if this function returns non-zero, then it is
* guaranteed that a call to sqlite3session_changeset() will return a
* changeset containing zero changes.
```

<a id="sym-610375"></a>

## sqlite3session_memory_used

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11522 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_memory_used(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Query for the amount of heap memory used by a session object.
*
* This API returns the total amount of heap memory in bytes currently
* used by the session object passed as the only argument.
```

<a id="sym-610376"></a>

## sqlite3changeset_start

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11565 · prototype

```
SQLITE_API int sqlite3changeset_start(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset)
```

Комментарий исходника

```
* CAPI3REF: Create An Iterator To Traverse A Changeset
* CONSTRUCTOR: sqlite3_changeset_iter
*
* Create an iterator used to iterate through the contents of a changeset.
* If successful, *pp is set to point to the iterator handle and SQLITE_OK
* is returned. Otherwise, if an error occurs, *pp is set to zero and an
* SQLite error code is returned.
*
* The following functions can be used to advance and query a changeset
* iterator created by this function:
*
* <ul>
*   <li> [sqlite3changeset_next()]
*   <li> [sqlite3changeset_op()]
*   <li> [sqlite3changeset_new()]
*   <li> [sqlite3changeset_old()]
* </ul>
*
* It is the responsibility of the caller to eventually destroy the iterator
* by passing it to [sqlite3changeset_finalize()]. The buffer containing the
* changeset (pChangeset) must remain valid until after the iterator is
* destroyed.
*
* Assuming the changeset blob was created by one of the
* [sqlite3session_changeset()], [sqlite3changeset_concat()] or
* [sqlite3changeset_invert()] functions, all changes within the changeset
* that apply to a single table are grouped together. This means that when
* an application iterates through a changeset using an iterator created by
* this function, all changes that relate to a single table are visited
* consecutively. There is no chance that the iterator will visit a change
* the applies to table X, then one for table Y, and then later on visit
* another change for table X.
*
* The behavior of sqlite3changeset_start_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETSTART_INVERT | supported flags] as the 4th parameter.
*
* Note that the sqlite3changeset_start_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-610377"></a>

## sqlite3changeset_start_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11570 · prototype

```
SQLITE_API int sqlite3changeset_start_v2(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-610378"></a>

## sqlite3changeset_next

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11614 · prototype

```
SQLITE_API int sqlite3changeset_next(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Advance A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function may only be used with iterators created by the function
* [sqlite3changeset_start()]. If it is called on an iterator passed to
* a conflict-handler callback by [sqlite3changeset_apply()], SQLITE_MISUSE
* is returned and the call has no effect.
*
* Immediately after an iterator is created by sqlite3changeset_start(), it
* does not point to any change in the changeset. Assuming the changeset
* is not empty, the first call to this function advances the iterator to
* point to the first change in the changeset. Each subsequent call advances
* the iterator to point to the next change in the changeset (if any). If
* no error occurs and the iterator points to a valid change after a call
* to sqlite3changeset_next() has advanced it, SQLITE_ROW is returned.
* Otherwise, if all changes in the changeset have already been visited,
* SQLITE_DONE is returned.
*
* If an error occurs, an SQLite error code is returned. Possible error
* codes include SQLITE_CORRUPT (if the changeset buffer is corrupt) or
* SQLITE_NOMEM.
```

<a id="sym-610379"></a>

## sqlite3changeset_op

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11648 · prototype

```
SQLITE_API int sqlite3changeset_op(sqlite3_changeset_iter * pIter,const char ** pzTab,int * pnCol,int * pOp,int * pbIndirect)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Current Operation From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned [SQLITE_ROW]. If this
* is not the case, this function returns [SQLITE_MISUSE].
*
* Arguments pOp, pnCol and pzTab may not be NULL. Upon return, three
* outputs are set through these pointers:
*
* *pOp is set to one of [SQLITE_INSERT], [SQLITE_DELETE] or [SQLITE_UPDATE],
* depending on the type of change that the iterator currently points to;
*
* *pnCol is set to the number of columns in the table affected by the change; and
*
* *pzTab is set to point to a nul-terminated utf-8 encoded string containing
* the name of the table affected by the current change. The buffer remains
* valid until either sqlite3changeset_next() is called on the iterator
* or until the conflict-handler function returns.
*
* If pbIndirect is not NULL, then *pbIndirect is set to true (1) if the change
* is an indirect change, or false (0) otherwise. See the documentation for
* [sqlite3session_indirect()] for a description of direct and indirect
* changes.
*
* If no error occurs, SQLITE_OK is returned. If an error does occur, an
* SQLite error code is returned. The values of the output variables may not
* be trusted in this case.
```

<a id="sym-610380"></a>

## sqlite3changeset_pk

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11682 · prototype

```
SQLITE_API int sqlite3changeset_pk(sqlite3_changeset_iter * pIter,unsigned char ** pabPK,int * pnCol)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Primary Key Definition Of A Table
* METHOD: sqlite3_changeset_iter
*
* For each modified table, a changeset includes the following:
*
* <ul>
*   <li> The number of columns in the table, and
*   <li> Which of those columns make up the tables PRIMARY KEY.
* </ul>
*
* This function is used to find which columns comprise the PRIMARY KEY of
* the table modified by the change that iterator pIter currently points to.
* If successful, *pabPK is set to point to an array of nCol entries, where
* nCol is the number of columns in the table. Elements of *pabPK are set to
* 0x01 if the corresponding column is part of the tables primary key, or
* 0x00 if it is not.
*
* If argument pnCol is not NULL, then *pnCol is set to the number of columns
* in the table.
*
* If this function is called when the iterator does not point to a valid
* entry, SQLITE_MISUSE is returned and the output variables zeroed. Otherwise,
* SQLITE_OK is returned and the output variables populated as described
* above.
```

<a id="sym-610381"></a>

## sqlite3changeset_old

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11713 · prototype

```
SQLITE_API int sqlite3changeset_old(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain old.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_DELETE] or [SQLITE_UPDATE]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* original row values stored as part of the UPDATE or DELETE change and
* returns SQLITE_OK. The name of the function comes from the fact that this
* is similar to the "old.*" columns available to update or delete triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-610382"></a>

## sqlite3changeset_new

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11747 · prototype

```
SQLITE_API int sqlite3changeset_new(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain new.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_UPDATE] or [SQLITE_INSERT]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* new row values stored as part of the UPDATE or INSERT change and
* returns SQLITE_OK. If the change is an UPDATE and does not include
* a new value for the requested column, *ppValue is set to NULL and
* SQLITE_OK returned. The name of the function comes from the fact that
* this is similar to the "new.*" columns available to update or delete
* triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-610383"></a>

## sqlite3changeset_conflict

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11775 · prototype

```
SQLITE_API int sqlite3changeset_conflict(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain Conflicting Row Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function should only be used with iterator objects passed to a
* conflict-handler callback by [sqlite3changeset_apply()] with either
* [SQLITE_CHANGESET_DATA] or [SQLITE_CHANGESET_CONFLICT]. If this function
* is called on any other iterator, [SQLITE_MISUSE] is returned and *ppValue
* is set to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the
* "conflicting row" associated with the current conflict-handler callback
* and returns SQLITE_OK.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-610384"></a>

## sqlite3changeset_fk_conflicts

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11792 · prototype

```
SQLITE_API int sqlite3changeset_fk_conflicts(sqlite3_changeset_iter * pIter,int * pnOut)
```

Комментарий исходника

```
* CAPI3REF: Determine The Number Of Foreign Key Constraint Violations
* METHOD: sqlite3_changeset_iter
*
* This function may only be called with an iterator passed to an
* SQLITE_CHANGESET_FOREIGN_KEY conflict handler callback. In this case
* it sets the output variable to the total number of known foreign key
* violations in the destination database and returns SQLITE_OK.
*
* In all other cases this function returns SQLITE_MISUSE.
```

<a id="sym-610385"></a>

## sqlite3changeset_finalize

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11828 · prototype

```
SQLITE_API int sqlite3changeset_finalize(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function is used to finalize an iterator allocated with
* [sqlite3changeset_start()].
*
* This function should only be called on iterators created using the
* [sqlite3changeset_start()] function. If an application calls this
* function with an iterator passed to a conflict-handler by
* [sqlite3changeset_apply()], [SQLITE_MISUSE] is immediately returned and the
* call has no effect.
*
* If an error was encountered within a call to an sqlite3changeset_xxx()
* function (for example an [SQLITE_CORRUPT] in [sqlite3changeset_next()] or an
* [SQLITE_NOMEM] in [sqlite3changeset_new()]) then an error code corresponding
* to that error is returned by this function. Otherwise, SQLITE_OK is
* returned. This is to allow the following pattern (pseudo-code):
*
* <pre>
*   sqlite3changeset_start();
*   while( SQLITE_ROW==sqlite3changeset_next() ){
*     // Do something with change.
*   }
*   rc = sqlite3changeset_finalize();
*   if( rc!=SQLITE_OK ){
*     // An error has occurred
*   }
* </pre>
```

<a id="sym-610386"></a>

## sqlite3changeset_invert

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11858 · prototype

```
SQLITE_API int sqlite3changeset_invert(int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Invert A Changeset
*
* This function is used to "invert" a changeset object. Applying an inverted
* changeset to a database reverses the effects of applying the uninverted
* changeset. Specifically:
*
* <ul>
*   <li> Each DELETE change is changed to an INSERT, and
*   <li> Each INSERT change is changed to a DELETE, and
*   <li> For each UPDATE change, the old.* and new.* values are exchanged.
* </ul>
*
* This function does not change the order in which changes appear within
* the changeset. It merely reverses the sense of each individual change.
*
* If successful, a pointer to a buffer containing the inverted changeset
* is stored in *ppOut, the size of the same buffer is stored in *pnOut, and
* SQLITE_OK is returned. If an error occurs, both *pnOut and *ppOut are
* zeroed and an SQLite error code returned.
*
* It is the responsibility of the caller to eventually call sqlite3_free()
* on the *ppOut pointer to free the buffer allocation following a successful
* call to this function.
*
* WARNING/TODO: This function currently assumes that the input is a valid
* changeset. If it is not, the results are undefined.
```

<a id="sym-610387"></a>

## sqlite3changeset_concat

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11889 · prototype

```
SQLITE_API int sqlite3changeset_concat(int nA,void * pA,int nB,void * pB,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Concatenate Two Changeset Objects
*
* This function is used to concatenate two changesets, A and B, into a
* single changeset. The result is a changeset equivalent to applying
* changeset A followed by changeset B.
*
* This function combines the two input changesets using an
* sqlite3_changegroup object. Calling it produces similar results as the
* following code fragment:
*
* <pre>
*   sqlite3_changegroup *pGrp;
*   rc = sqlite3_changegroup_new(&pGrp);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nA, pA);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nB, pB);
*   if( rc==SQLITE_OK ){
*     rc = sqlite3changegroup_output(pGrp, pnOut, ppOut);
*   }else{
*     *ppOut = 0;
*     *pnOut = 0;
*   }
* </pre>
*
* Refer to the sqlite3_changegroup documentation below for details.
```

<a id="sym-610388"></a>

## sqlite3changeset_upgrade

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11902 · prototype

```
SQLITE_API int sqlite3changeset_upgrade(sqlite3 * db,const char * zDb,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Upgrade the Schema of a Changeset/Patchset
```

<a id="sym-610389"></a>

## sqlite3changegroup_new

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11955 · prototype

```
SQLITE_API int sqlite3changegroup_new(sqlite3_changegroup ** pp)
```

Комментарий исходника

```
* CAPI3REF: Create A New Changegroup Object
* CONSTRUCTOR: sqlite3_changegroup
*
* An sqlite3_changegroup object is used to combine two or more changesets
* (or patchsets) into a single changeset (or patchset). A single changegroup
* object may combine changesets or patchsets, but not both. The output is
* always in the same format as the input.
*
* If successful, this function returns SQLITE_OK and populates (*pp) with
* a pointer to a new sqlite3_changegroup object before returning. The caller
* should eventually free the returned object using a call to
* sqlite3changegroup_delete(). If an error occurs, an SQLite error code
* (i.e. SQLITE_NOMEM) is returned and *pp is set to NULL.
*
* The usual usage pattern for an sqlite3_changegroup object is as follows:
*
* <ul>
*   <li> It is created using a call to sqlite3changegroup_new().
*
*   <li> Zero or more changesets (or patchsets) are added to the object
*        by calling sqlite3changegroup_add().
*
*   <li> The result of combining all input changesets together is obtained
*        by the application via a call to sqlite3changegroup_output().
*
*   <li> The object is deleted using a call to sqlite3changegroup_delete().
* </ul>
*
* Any number of calls to add() and output() may be made between the calls to
* new() and delete(), and in any order.
*
* As well as the regular sqlite3changegroup_add() and
* sqlite3changegroup_output() functions, also available are the streaming
* versions sqlite3changegroup_add_strm() and sqlite3changegroup_output_strm().
```

<a id="sym-610390"></a>

## sqlite3changegroup_schema

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 11987 · prototype

```
SQLITE_API int sqlite3changegroup_schema(sqlite3_changegroup *,sqlite3 *,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Add a Schema to a Changegroup
* METHOD: sqlite3_changegroup_schema
*
* This method may be used to optionally enforce the rule that the changesets
* added to the changegroup handle must match the schema of database zDb
* ("main", "temp", or the name of an attached database). If
* sqlite3changegroup_add() is called to add a changeset that is not compatible
* with the configured schema, SQLITE_SCHEMA is returned and the changegroup
* object is left in an undefined state.
*
* A changeset schema is considered compatible with the database schema in
* the same way as for sqlite3changeset_apply(). Specifically, for each
* table in the changeset, there exists a database table with:
*
* <ul>
*   <li> The name identified by the changeset, and
*   <li> at least as many columns as recorded in the changeset, and
*   <li> the primary key columns in the same position as recorded in
*        the changeset.
* </ul>
*
* The output of the changegroup object always has the same schema as the
* database nominated using this function. In cases where changesets passed
* to sqlite3changegroup_add() have fewer columns than the corresponding table
* in the database schema, these are filled in using the default column
* values from the database schema. This makes it possible to combined
* changesets that have different numbers of columns for a single table
* within a changegroup, provided that they are otherwise compatible.
```

<a id="sym-610391"></a>

## sqlite3changegroup_add

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12070 · prototype

```
SQLITE_API int sqlite3changegroup_add(sqlite3_changegroup *,int nData,void * pData)
```

Комментарий исходника

```
* CAPI3REF: Add A Changeset To A Changegroup
* METHOD: sqlite3_changegroup
*
* Add all changes within the changeset (or patchset) in buffer pData (size
* nData bytes) to the changegroup.
*
* If the buffer contains a patchset, then all prior calls to this function
* on the same changegroup object must also have specified patchsets. Or, if
* the buffer contains a changeset, so must have the earlier calls to this
* function. Otherwise, SQLITE_ERROR is returned and no changes are added
* to the changegroup.
*
* Rows within the changeset and changegroup are identified by the values in
* their PRIMARY KEY columns. A change in the changeset is considered to
* apply to the same row as a change already present in the changegroup if
* the two rows have the same primary key.
*
* Changes to rows that do not already appear in the changegroup are
* simply copied into it. Or, if both the new changeset and the changegroup
* contain changes that apply to a single row, the final contents of the
* changegroup depends on the type of each change, as follows:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th style="white-space:pre">Existing Change  </th>
*       <th style="white-space:pre">New Change       </th>
*       <th>Output Change
*   <tr><td>INSERT <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>INSERT <td>UPDATE <td>
*       The INSERT change remains in the changegroup. The values in the
*       INSERT change are modified as if the row was inserted by the
*       existing change and then updated according to the new change.
*   <tr><td>INSERT <td>DELETE <td>
*       The existing INSERT is removed from the changegroup. The DELETE is
*       not added.
*   <tr><td>UPDATE <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>UPDATE <td>UPDATE <td>
*       The existing UPDATE remains within the changegroup. It is amended
*       so that the accompanying values are as if the row was updated once
*       by the existing change and then again by the new change.
*   <tr><td>UPDATE <td>DELETE <td>
*       The existing UPDATE is replaced by the new DELETE within the
*       changegroup.
*   <tr><td>DELETE <td>INSERT <td>
*       If one or more of the column values in the row inserted by the
*       new change differ from those in the row deleted by the existing
*       change, the existing DELETE is replaced by an UPDATE within the
*       changegroup. Otherwise, if the inserted row is exactly the same
*       as the deleted row, the existing DELETE is simply discarded.
*   <tr><td>DELETE <td>UPDATE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>DELETE <td>DELETE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
* </table>
*
* If the new changeset contains changes to a table that is already present
* in the changegroup, then the number of columns and the position of the
* primary key columns for the table must be consistent. If this is not the
* case, this function fails with SQLITE_SCHEMA. Except, if the changegroup
* object has been configured with a database schema using the
* sqlite3changegroup_schema() API, then it is possible to combine changesets
* with different numbers of columns for a single table, provided that
* they are otherwise compatible.
*
* If the input changeset appears to be corrupt and the corruption is
* detected, SQLITE_CORRUPT is returned. Or, if an out-of-memory condition
* occurs during processing, this function returns SQLITE_NOMEM.
*
* In all cases, if an error occurs the state of the final contents of the
* changegroup is undefined. If no error occurs, SQLITE_OK is returned.
```

<a id="sym-610392"></a>

## sqlite3changegroup_add_change

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12089 · prototype

```
SQLITE_API int sqlite3changegroup_add_change(sqlite3_changegroup *,sqlite3_changeset_iter *)
```

Комментарий исходника

```
* CAPI3REF: Add A Single Change To A Changegroup
* METHOD: sqlite3_changegroup
*
* This function adds the single change currently indicated by the iterator
* passed as the second argument to the changegroup object. The rules for
* adding the change are just as described for [sqlite3changegroup_add()].
*
* If the change is successfully added to the changegroup, SQLITE_OK is
* returned. Otherwise, an SQLite error code is returned.
*
* The iterator must point to a valid entry when this function is called.
* If it does not, SQLITE_ERROR is returned and no change is added to the
* changegroup. Additionally, the iterator must not have been opened with
* the SQLITE_CHANGESETAPPLY_INVERT flag. In this case SQLITE_ERROR is also
* returned.
```

<a id="sym-610393"></a>

## sqlite3changegroup_output

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12121 · prototype

```
SQLITE_API int sqlite3changegroup_output(sqlite3_changegroup *,int * pnData,void ** ppData)
```

Комментарий исходника

```
* CAPI3REF: Obtain A Composite Changeset From A Changegroup
* METHOD: sqlite3_changegroup
*
* Obtain a buffer containing a changeset (or patchset) representing the
* current contents of the changegroup. If the inputs to the changegroup
* were themselves changesets, the output is a changeset. Or, if the
* inputs were patchsets, the output is also a patchset.
*
* As with the output of the sqlite3session_changeset() and
* sqlite3session_patchset() functions, all changes related to a single
* table are grouped together in the output of this function. Tables appear
* in the same order as for the very first changeset added to the changegroup.
* If the second or subsequent changesets added to the changegroup contain
* changes for tables that do not appear in the first changeset, they are
* appended onto the end of the output changeset, again in the order in
* which they are first encountered.
*
* If an error occurs, an SQLite error code is returned and the output
* variables (*pnData) and (*ppData) are set to 0. Otherwise, SQLITE_OK
* is returned and the output variables are set to the size of and a
* pointer to the output buffer, respectively. In this case it is the
* responsibility of the caller to eventually free the buffer using a
* call to sqlite3_free().
```

<a id="sym-610394"></a>

## sqlite3changegroup_delete

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12131 · prototype

```
SQLITE_API void sqlite3changegroup_delete(sqlite3_changegroup *)
```

Комментарий исходника

```
* CAPI3REF: Delete A Changegroup Object
* DESTRUCTOR: sqlite3_changegroup
```

<a id="sym-610395"></a>

## sqlite3changeset_apply

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12291 · prototype

```
SQLITE_API int sqlite3changeset_apply(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Apply A Changeset To A Database
*
* Apply a changeset or patchset to a database. These functions attempt to
* update the "main" database attached to handle db with the changes found in
* the changeset passed via the second and third arguments.
*
* The fourth argument (xFilter) passed to these functions is the "filter
* callback". If it is not NULL, then for each table affected by at least one
* change in the changeset, the filter callback is invoked with
* the table name as the second argument, and a copy of the context pointer
* passed as the sixth argument as the first. If the "filter callback"
* returns zero, then no attempt is made to apply any changes to the table.
* Otherwise, if the return value is non-zero or the xFilter argument to
* is NULL, all changes related to the table are attempted.
*
* For each table that is not excluded by the filter callback, this function
* tests that the target database contains a compatible table. A table is
* considered compatible if all of the following are true:
*
* <ul>
*   <li> The table has the same name as the name recorded in the
*        changeset, and
*   <li> The table has at least as many columns as recorded in the
*        changeset, and
*   <li> The table has primary key columns in the same position as
*        recorded in the changeset.
* </ul>
*
* If there is no compatible table, it is not an error, but none of the
* changes associated with the table are applied. A warning message is issued
* via the sqlite3_log() mechanism with the error code SQLITE_SCHEMA. At most
* one such warning is issued for each table in the changeset.
*
* For each change for which there is a compatible table, an attempt is made
* to modify the table contents according to the UPDATE, INSERT or DELETE
* change. If a change cannot be applied cleanly, the conflict handler
* function passed as the fifth argument to sqlite3changeset_apply() may be
* invoked. A description of exactly when the conflict handler is invoked for
* each type of change is below.
*
* Unlike the xFilter argument, xConflict may not be passed NULL. The results
* of passing anything other than a valid function pointer as the xConflict
* argument are undefined.
*
* Each time the conflict handler function is invoked, it must return one
* of [SQLITE_CHANGESET_OMIT], [SQLITE_CHANGESET_ABORT] or
* [SQLITE_CHANGESET_REPLACE]. SQLITE_CHANGESET_REPLACE may only be returned
* if the second argument passed to the conflict handler is either
* SQLITE_CHANGESET_DATA or SQLITE_CHANGESET_CONFLICT. If the conflict-handler
* returns an illegal value, any changes already made are rolled back and
* the call to sqlite3changeset_apply() returns SQLITE_MISUSE. Different
* actions are taken by sqlite3changeset_apply() depending on the value
* returned by each invocation of the conflict-handler function. Refer to
* the documentation for the three
* [SQLITE_CHANGESET_OMIT|available return values] for details.
*
* <dl>
* <dt>DELETE Changes<dd>
*   For each DELETE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all non-primary key columns also match the values stored in
*   the changeset the row is deleted from the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the non-primary key fields contains a value different from the original
*   row value stored in the changeset, the conflict-handler function is
*   invoked with [SQLITE_CHANGESET_DATA] as the second argument. If the
*   database table has more columns than are recorded in the changeset,
*   only the values of those non-primary key fields are compared against
*   the current database contents - any trailing database table columns
*   are ignored.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the DELETE operation is attempted, but SQLite returns SQLITE_CONSTRAINT
*   (which can only happen if a foreign key constraint is violated), the
*   conflict-handler function is invoked with [SQLITE_CHANGESET_CONSTRAINT]
*   passed as the second argument. This includes the case where the DELETE
*   operation is attempted because an earlier call to the conflict handler
*   function returned [SQLITE_CHANGESET_REPLACE].
*
* <dt>INSERT Changes<dd>
*   For each INSERT change, an attempt is made to insert the new row into
*   the database. If the changeset row contains fewer fields than the
*   database table, the trailing fields are populated with their default
*   values.
*
*   If the attempt to insert the row fails because the database already
*   contains a row with the same primary key values, the conflict handler
*   function is invoked with the second argument set to
*   [SQLITE_CHANGESET_CONFLICT].
*
*   If the attempt to insert the row fails because of some other constraint
*   violation (e.g. NOT NULL or UNIQUE), the conflict handler function is
*   invoked with the second argument set to [SQLITE_CHANGESET_CONSTRAINT].
*   This includes the case where the INSERT operation is re-attempted because
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
*
* <dt>UPDATE Changes<dd>
*   For each UPDATE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all modified non-primary key columns also match the values
*   stored in the changeset the row is updated within the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the modified non-primary key fields contains a value different from an
*   original row value stored in the changeset, the conflict-handler function
*   is invoked with [SQLITE_CHANGESET_DATA] as the second argument. Since
*   UPDATE changes only contain values for non-primary key fields that are
*   to be modified, only those fields need to match the original values to
*   avoid the SQLITE_CHANGESET_DATA conflict-handler callback.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the UPDATE operation is attempted, but SQLite returns
*   SQLITE_CONSTRAINT, the conflict-handler function is invoked with
*   [SQLITE_CHANGESET_CONSTRAINT] passed as the second argument.
*   This includes the case where the UPDATE operation is attempted after
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
* </dl>
*
* It is safe to execute SQL statements, including those that write to the
* table that the callback related to, from within the xConflict callback.
* This can be used to further customize the application's conflict
* resolution strategy.
*
* All changes made by these functions are enclosed in a savepoint transaction.
* If any other error (aside from a constraint failure when attempting to
* write to the target database) occurs, then the savepoint transaction is
* rolled back, restoring the target database to its original state, and an
* SQLite error code returned.
*
* If the output parameters (ppRebase) and (pnRebase) are non-NULL and
* the input is a changeset (not a patchset), then sqlite3changeset_apply_v2()
* may set (*ppRebase) to point to a "rebase" that may be used with the
* sqlite3_rebaser APIs buffer before returning. In this case (*pnRebase)
* is set to the size of the buffer in bytes. It is the responsibility of the
* caller to eventually free any such buffer using sqlite3_free(). The buffer
* is only allocated and populated if one or more conflicts were encountered
* while applying the patchset. See comments surrounding the sqlite3_rebaser
* APIs for further details.
*
* The behavior of sqlite3changeset_apply_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETAPPLY_NOSAVEPOINT | supported flags] as the 9th parameter.
*
* Note that the sqlite3changeset_apply_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-610396"></a>

## sqlite3changeset_apply_v2

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12306 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-610397"></a>

## sqlite3rebaser_create

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12574 · prototype

```
SQLITE_API int sqlite3rebaser_create(sqlite3_rebaser ** ppNew)
```

Комментарий исходника

```
* CAPI3REF: Create a changeset rebaser object.
* EXPERIMENTAL
*
* Allocate a new changeset rebaser object. If successful, set (*ppNew) to
* point to the new object and return SQLITE_OK. Otherwise, if an error
* occurs, return an SQLite error code (e.g. SQLITE_NOMEM) and set (*ppNew)
* to NULL.
```

<a id="sym-610398"></a>

## sqlite3rebaser_configure

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12585 · prototype

```
SQLITE_API int sqlite3rebaser_configure(sqlite3_rebaser *,int nRebase,const void * pRebase)
```

Комментарий исходника

```
* CAPI3REF: Configure a changeset rebaser object.
* EXPERIMENTAL
*
* Configure the changeset rebaser object to rebase changesets according
* to the conflict resolutions described by buffer pRebase (size nRebase
* bytes), which must have been obtained from a previous call to
* sqlite3changeset_apply_v2().
```

<a id="sym-610399"></a>

## sqlite3rebaser_rebase

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12604 · prototype

```
SQLITE_API int sqlite3rebaser_rebase(sqlite3_rebaser *,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Rebase a changeset
* EXPERIMENTAL
*
* Argument pIn must point to a buffer containing a changeset nIn bytes
* in size. This function allocates and populates a buffer with a copy
* of the changeset rebased according to the configuration of the
* rebaser object passed as the first argument. If successful, (*ppOut)
* is set to point to the new buffer containing the rebased changeset and
* (*pnOut) to its size in bytes and SQLITE_OK returned. It is the
* responsibility of the caller to eventually free the new buffer using
* sqlite3_free(). Otherwise, if an error occurs, (*ppOut) and (*pnOut)
* are set to zero and an SQLite error code returned.
```

<a id="sym-610400"></a>

## sqlite3rebaser_delete

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12618 · prototype

```
SQLITE_API void sqlite3rebaser_delete(sqlite3_rebaser * p)
```

Комментарий исходника

```
* CAPI3REF: Delete a changeset rebaser object.
* EXPERIMENTAL
*
* Delete the changeset rebaser object and all associated resources. There
* should be one call to this function for each successful invocation
* of sqlite3rebaser_create().
```

<a id="sym-610401"></a>

## sqlite3changeset_apply_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12710 · prototype

```
SQLITE_API int sqlite3changeset_apply_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Streaming Versions of API functions.
*
* The six streaming API xxx_strm() functions serve similar purposes to the
* corresponding non-streaming API functions:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th>Streaming function<th>Non-streaming equivalent</th>
*   <tr><td>sqlite3changeset_apply_strm<td>[sqlite3changeset_apply]
*   <tr><td>sqlite3changeset_apply_strm_v2<td>[sqlite3changeset_apply_v2]
*   <tr><td>sqlite3changeset_concat_strm<td>[sqlite3changeset_concat]
*   <tr><td>sqlite3changeset_invert_strm<td>[sqlite3changeset_invert]
*   <tr><td>sqlite3changeset_start_strm<td>[sqlite3changeset_start]
*   <tr><td>sqlite3session_changeset_strm<td>[sqlite3session_changeset]
*   <tr><td>sqlite3session_patchset_strm<td>[sqlite3session_patchset]
* </table>
*
* Non-streaming functions that accept changesets (or patchsets) as input
* require that the entire changeset be stored in a single buffer in memory.
* Similarly, those that return a changeset or patchset do so by returning
* a pointer to a single large buffer allocated using sqlite3_malloc().
* Normally this is convenient. However, if an application running in a
* low-memory environment is required to handle very large changesets, the
* large contiguous memory allocations required can become onerous.
*
* In order to avoid this problem, instead of a single large buffer, input
* is passed to a streaming API functions by way of a callback function that
* the sessions module invokes to incrementally request input data as it is
* required. In all cases, a pair of API function parameters such as
*
*  <pre>
*  &nbsp;     int nChangeset,
*  &nbsp;     void *pChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xInput)(void *pIn, void *pData, int *pnData),
*  &nbsp;     void *pIn,
*  </pre>
*
* Each time the xInput callback is invoked by the sessions module, the first
* argument passed is a copy of the supplied pIn context pointer. The second
* argument, pData, points to a buffer (*pnData) bytes in size. Assuming no
* error occurs the xInput method should copy up to (*pnData) bytes of data
* into the buffer and set (*pnData) to the actual number of bytes copied
* before returning SQLITE_OK. If the input is completely exhausted, (*pnData)
* should be set to zero to indicate this. Or, if an error occurs, an SQLite
* error code should be returned. In all cases, if an xInput callback returns
* an error, all processing is abandoned and the streaming API function
* returns a copy of the error code to the caller.
*
* In the case of sqlite3changeset_start_strm(), the xInput callback may be
* invoked by the sessions module at any point during the lifetime of the
* iterator. If such an xInput callback returns an error, the iterator enters
* an error state, whereby all subsequent calls to iterator functions
* immediately fail with the same error code as returned by xInput.
*
* Similarly, streaming API functions that return changesets (or patchsets)
* return them in chunks by way of a callback function instead of via a
* pointer to a single large buffer. In this case, a pair of parameters such
* as:
*
*  <pre>
*  &nbsp;     int *pnChangeset,
*  &nbsp;     void **ppChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xOutput)(void *pOut, const void *pData, int nData),
*  &nbsp;     void *pOut
*  </pre>
*
* The xOutput callback is invoked zero or more times to return data to
* the application. The first parameter passed to each call is a copy of the
* pOut pointer supplied by the application. The second parameter, pData,
* points to a buffer nData bytes in size containing the chunk of output
* data being returned. If the xOutput callback successfully processes the
* supplied data, it should return SQLITE_OK to indicate success. Otherwise,
* it should return some other SQLite error code. In this case processing
* is immediately abandoned and the streaming API function returns a copy
* of the xOutput error code to the application.
*
* The sessions module never invokes an xOutput callback with the third
* parameter set to a value less than or equal to zero. Other than this,
* no guarantees are made as to the size of the chunks of data returned.
```

<a id="sym-610402"></a>

## sqlite3changeset_apply_v2_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12725 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-610403"></a>

## sqlite3changeset_concat_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12742 · prototype

```
SQLITE_API int sqlite3changeset_concat_strm(int (* xInputA)(void * pIn,void * pData,int * pnData),void * pInA,int (* xInputB)(void * pIn,void * pData,int * pnData),void * pInB,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610404"></a>

## sqlite3changeset_invert_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12750 · prototype

```
SQLITE_API int sqlite3changeset_invert_strm(int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610405"></a>

## sqlite3changeset_start_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12756 · prototype

```
SQLITE_API int sqlite3changeset_start_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-610406"></a>

## sqlite3changeset_start_v2_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12761 · prototype

```
SQLITE_API int sqlite3changeset_start_v2_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-610407"></a>

## sqlite3session_changeset_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12767 · prototype

```
SQLITE_API int sqlite3session_changeset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610408"></a>

## sqlite3session_patchset_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12772 · prototype

```
SQLITE_API int sqlite3session_patchset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610409"></a>

## sqlite3changegroup_add_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12777 · prototype

```
SQLITE_API int sqlite3changegroup_add_strm(sqlite3_changegroup *,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-610410"></a>

## sqlite3changegroup_output_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12781 · prototype

```
SQLITE_API int sqlite3changegroup_output_strm(sqlite3_changegroup *,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610411"></a>

## sqlite3rebaser_rebase_strm

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12785 · prototype

```
SQLITE_API int sqlite3rebaser_rebase_strm(sqlite3_rebaser * pRebaser,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-610412"></a>

## sqlite3session_config

Plugins/Runtime/Database/SQLiteCore/Source/ThirdParty/sqlite/sqlite3.h, строка 12826 · prototype

```
SQLITE_API int sqlite3session_config(int op,void * pArg)
```

Комментарий исходника

```
* CAPI3REF: Configure global parameters
*
* The sqlite3session_config() interface is used to make global configuration
* changes to the sessions module in order to tune it to the specific needs
* of the application.
*
* The sqlite3session_config() interface is not threadsafe. If it is invoked
* while any other thread is inside any other sessions method then the
* results are undefined. Furthermore, if it is invoked after any sessions
* related objects have been created, the results are also undefined.
*
* The first argument to the sqlite3session_config() function must be one
* of the SQLITE_SESSION_CONFIG_XXX constants defined below. The
* interpretation of the (void*) value passed as the second parameter and
* the effect of calling this function depends on the value of the first
* parameter.
*
* <dl>
* <dt>SQLITE_SESSION_CONFIG_STRMSIZE<dd>
*    By default, the sessions module streaming interfaces attempt to input
*    and output data in approximately 1 KiB chunks. This operand may be used
*    to set and query the value of this configuration setting. The pointer
*    passed as the second argument must point to a value of type (int).
*    If this value is greater than 0, it is used as the new streaming data
*    chunk size for both input and output. Before returning, the (int) value
*    pointed to by pArg is set to the final value of the streaming interface
*    chunk size.
* </dl>
*
* This function returns SQLITE_OK if successful, or an SQLite error code
* otherwise.
```

<a id="sym-610413"></a>

## FSQLiteDatabaseConnection::Execute

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteDatabaseConnection.cpp, строка 6 · function

```
bool FSQLiteDatabaseConnection::Execute(const TCHAR * CommandString,FSQLiteResultSet * & RecordSet)
```

AST · строки 6–23

```
8 Записывает в RecordSet значение nullptr
10 Если (Database.IsValid())
13   Объявляет — FSQLitePreparedStatement PreparedStatement = Database.PrepareStatement(CommandString);
14   Если (PreparedStatement.IsValid())
17     Записывает в RecordSet значение new FSQLiteResultSet(MoveTemp(PreparedStatement))
18     Возвращает true
22 Возвращает false
```

<a id="sym-610414"></a>

## FSQLiteDatabaseConnection::Execute

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteDatabaseConnection.cpp, строка 25 · function

```
bool FSQLiteDatabaseConnection::Execute(const TCHAR * CommandString)
```

AST · строки 25–28

```
27 Возвращает Database.IsValid() && Database.Execute(CommandString)
```

<a id="sym-610415"></a>

## FSQLiteDatabaseConnection::Execute

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteDatabaseConnection.cpp, строка 30 · function

```
bool FSQLiteDatabaseConnection::Execute(const TCHAR * CommandString,FDataBaseRecordSet * & RecordSet)
```

AST · строки 30–33

```
32 Возвращает Execute(CommandString, (FSQLiteResultSet*&)RecordSet)
```

<a id="sym-610416"></a>

## FSQLiteDatabaseConnection::Close

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteDatabaseConnection.cpp, строка 35 · function

```
void FSQLiteDatabaseConnection::Close()
```

Передаёт управление Database.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Database.Close()
```

<a id="sym-610417"></a>

## FSQLiteDatabaseConnection::Open

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteDatabaseConnection.cpp, строка 40 · function

```
bool FSQLiteDatabaseConnection::Open(const TCHAR * ConnectionString,const TCHAR * RemoteConnectionIP,const TCHAR * RemoteConnectionStringOverride)
```

Возвращает результат Database.Open с аргументами ConnectionString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Database.Open(ConnectionString)
```

<a id="sym-610418"></a>

## FSQLiteDatabaseConnection::GetLastError

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteDatabaseConnection.cpp, строка 45 · function

```
FString FSQLiteDatabaseConnection::GetLastError()
```

Возвращает результат Database.GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Database.GetLastError()
```

<a id="sym-610419"></a>

## FSQLiteResultSet::FSQLiteResultSet

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 8 · function

```
FSQLiteResultSet::FSQLiteResultSet(FSQLitePreparedStatement && InPreparedStatement)
```

AST · строки 8–55

```
9 Инициализирует — : PreparedStatement(MoveTemp(InPreparedStatement))
11 Вызывает check(PreparedStatement.IsValid())
13 Записывает в StepResult значение PreparedStatement.Step(&StepResultErrorCode)
14 Если (StepResult == ESQLitePreparedStatementStepResult::Row)
16   Объявляет — const TArray<FString>& ColumnNames = PreparedStatement.GetColumnNames();
17   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ColumnNames.Num(); ++ColumnIndex)
19     Объявляет — FDatabaseColumnInfo& ColumnInfo = ColumnInfos.AddDefaulted_GetRef();
20     Записывает в ColumnInfo.ColumnName значение ColumnNames[ColumnIndex]
22     Объявляет — ESQLiteColumnType ColumnType = ESQLiteColumnType::Null;
23     Вызывает PreparedStatement.GetColumnTypeByIndex(ColumnIndex, ColumnType)
24     Выбор ветви — switch (ColumnType)
26       Ветка ESQLiteColumnType::Integer
27         Записывает в ColumnInfo.DataType значение DBT_INT
28         Выходит из ближайшего цикла или switch — break;
30       Ветка ESQLiteColumnType::Float
31         Записывает в ColumnInfo.DataType значение DBT_FLOAT
32         Выходит из ближайшего цикла или switch — break;
34       Ветка ESQLiteColumnType::String
35         Записывает в ColumnInfo.DataType значение DBT_STRING
36         Выходит из ближайшего цикла или switch — break;
38       Ветка ESQLiteColumnType::Blob
39         Записывает в ColumnInfo.DataType значение DBT_UNKOWN
40         Выходит из ближайшего цикла или switch — break;
42       Ветка ESQLiteColumnType::Null
43       Ветка default
44         Записывает в ColumnInfo.DataType значение DBT_UNKOWN
45         Выходит из ближайшего цикла или switch — break;
48   Операция — ++NumberOfRecords
50 Цикл с условием — while (PreparedStatement.Step() == ESQLitePreparedStatementStepResult::Row)
52   Операция — ++NumberOfRecords
54 Вызывает PreparedStatement.Reset()
```

<a id="sym-610420"></a>

## FSQLiteResultSet::GetColumnNames

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 57 · function

```
TArray<FDatabaseColumnInfo> FSQLiteResultSet::GetColumnNames() const
```

AST · строки 57–60

```
59 Возвращает ColumnInfos
```

<a id="sym-610421"></a>

## FSQLiteResultSet::GetBigInt

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 62 · function

```
int64 FSQLiteResultSet::GetBigInt(const TCHAR * Column) const
```

AST · строки 62–70

```
64 Объявляет — int64 Value = 0;
65 Если (!PreparedStatement.GetColumnValueByName(Column, Value))
69 Возвращает Value
```

<a id="sym-610422"></a>

## FSQLiteResultSet::GetFloat

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 72 · function

```
float FSQLiteResultSet::GetFloat(const TCHAR * Column) const
```

AST · строки 72–80

```
74 Объявляет — float Value = 0.0f;
75 Если (!PreparedStatement.GetColumnValueByName(Column, Value))
79 Возвращает Value
```

<a id="sym-610423"></a>

## FSQLiteResultSet::GetInt

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 82 · function

```
int32 FSQLiteResultSet::GetInt(const TCHAR * Column) const
```

AST · строки 82–90

```
84 Объявляет — int32 Value = 0;
85 Если (!PreparedStatement.GetColumnValueByName(Column, Value))
89 Возвращает Value
```

<a id="sym-610424"></a>

## FSQLiteResultSet::GetString

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 92 · function

```
FString FSQLiteResultSet::GetString(const TCHAR * Column) const
```

AST · строки 92–100

```
94 Объявляет — FString Value;
95 Если (!PreparedStatement.GetColumnValueByName(Column, Value))
99 Возвращает Value
```

<a id="sym-610425"></a>

## FSQLiteResultSet::GetRecordCount

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 102 · function

```
int32 FSQLiteResultSet::GetRecordCount() const
```

AST · строки 102–105

```
104 Возвращает NumberOfRecords
```

<a id="sym-610426"></a>

## FSQLiteResultSet::IsAtEnd

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 107 · function

```
bool FSQLiteResultSet::IsAtEnd() const
```

Результат определяет оператор == для левого операнда StepResult и правого операнда ESQLitePreparedStatementStepResult::Done.

AST · строки 107–110

```
109 Возвращает StepResult == ESQLitePreparedStatementStepResult::Done
```

<a id="sym-610427"></a>

## FSQLiteResultSet::HasError

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 112 · function

```
bool FSQLiteResultSet::HasError() const
```

Результат определяет оператор == для левого операнда StepResult и правого операнда ESQLitePreparedStatementStepResult::Error.

AST · строки 112–115

```
114 Возвращает StepResult == ESQLitePreparedStatementStepResult::Error
```

<a id="sym-610428"></a>

## FSQLiteResultSet::GetErrorCode

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 117 · function

```
int32 FSQLiteResultSet::GetErrorCode() const
```

AST · строки 117–120

```
119 Возвращает StepResultErrorCode
```

<a id="sym-610429"></a>

## FSQLiteResultSet::GetErrorMessage

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 122 · function

```
FString FSQLiteResultSet::GetErrorMessage() const
```

AST · строки 122–125

```
124 Возвращает FString::Printf(TEXT("%s(%d)"), *FSQLiteDatabase::GetErrorForCode(StepResultErrorCode), StepResultErrorCode)
```

<a id="sym-610430"></a>

## FSQLiteResultSet::MoveToNext

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 127 · function

```
void FSQLiteResultSet::MoveToNext()
```

AST · строки 127–130

```
129 Записывает в StepResult значение PreparedStatement.Step(&StepResultErrorCode)
```

<a id="sym-610431"></a>

## FSQLiteResultSet::MoveToFirst

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteResultSet.cpp, строка 132 · function

```
void FSQLiteResultSet::MoveToFirst()
```

AST · строки 132–136

```
134 Вызывает PreparedStatement.Reset()
135 Записывает в StepResult значение PreparedStatement.Step(&StepResultErrorCode)
```

<a id="sym-610432"></a>

## FSQLiteSupport::StartupModule

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteSupport.cpp, строка 9 · prototype

```
void FSQLiteSupport::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-610433"></a>

## FSQLiteSupport::ShutdownModule

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteSupport.cpp, строка 10 · prototype

```
void FSQLiteSupport::ShutdownModule()
```

[Разбор связанной реализации](symbols-0611.md#sym-610435)

<a id="sym-610434"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteSupport.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FSQLiteSupport,SQLiteSupport)
```

Границы Ctags · строки 13–20

```
18 Пустое тело функции.
```

<a id="sym-610435"></a>

## FSQLiteSupport::ShutdownModule

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Private/SQLiteSupport.cpp, строка 23 · function

```
void FSQLiteSupport::ShutdownModule()
```

AST · строки 23–27

```
24 Пустое тело функции.
```

<a id="sym-610436"></a>

## FSQLiteDatabaseConnection::Close

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteDatabaseConnection.h, строка 17 · prototype

```
void FSQLiteDatabaseConnection::Close()
```

[Разбор связанной реализации](symbols-0611.md#sym-610416)

Комментарий исходника

```
Closes the database handle and unlocks the file
```

<a id="sym-610437"></a>

## FSQLiteDatabaseConnection::Execute

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteDatabaseConnection.h, строка 20 · prototype

```
bool FSQLiteDatabaseConnection::Execute(const TCHAR * CommandString)
```

[Разбор связанной реализации](symbols-0611.md#sym-610414)

Комментарий исходника

```
Execute a command on the database without storing the result set (if any)
```

<a id="sym-610438"></a>

## FSQLiteDatabaseConnection::Execute

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteDatabaseConnection.h, строка 23 · prototype

```
bool FSQLiteDatabaseConnection::Execute(const TCHAR * CommandString,FSQLiteResultSet * & RecordSet)
```

[Разбор связанной реализации](symbols-0611.md#sym-610413)

Комментарий исходника

```
Executes the command string on the currently opened database, returning a FSQLiteResultSet in RecordSet. Caller is responsible for freeing RecordSet
```

<a id="sym-610439"></a>

## FSQLiteDatabaseConnection::Open

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteDatabaseConnection.h, строка 30 · prototype

```
bool FSQLiteDatabaseConnection::Open(const TCHAR * ConnectionString,const TCHAR * RemoteConnectionIP,const TCHAR * RemoteConnectionStringOverride)
```

[Разбор связанной реализации](symbols-0611.md#sym-610417)

Комментарий исходника

```
Open a SQLite file 
@param	ConnectionString	Path to the file that should be opened
@param	RemoteConnectionIP	Unused with this implementation
@param	ConnectionString	Unused with this implementation
```

<a id="sym-610440"></a>

## FSQLiteDatabaseConnection::Execute

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteDatabaseConnection.h, строка 33 · prototype

```
bool FSQLiteDatabaseConnection::Execute(const TCHAR * CommandString,FDataBaseRecordSet * & RecordSet)
```

[Разбор связанной реализации](symbols-0611.md#sym-610415)

Комментарий исходника

```
Overriding to address warning C4264 - SQLite databases should call Execute(const TCHAR* CommandString, FSQLiteResultSet*& RecordSet) instead
```

<a id="sym-610441"></a>

## FSQLiteDatabaseConnection::GetLastError

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteDatabaseConnection.h, строка 35 · prototype

```
FString FSQLiteDatabaseConnection::GetLastError()
```

[Разбор связанной реализации](symbols-0611.md#sym-610418)

<a id="sym-610442"></a>

## FSQLiteResultSet::MoveToFirst

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 16 · prototype

```
void FSQLiteResultSet::MoveToFirst()
```

[Разбор связанной реализации](symbols-0611.md#sym-610431)

<a id="sym-610443"></a>

## FSQLiteResultSet::MoveToNext

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 17 · prototype

```
void FSQLiteResultSet::MoveToNext()
```

[Разбор связанной реализации](symbols-0611.md#sym-610430)

<a id="sym-610444"></a>

## FSQLiteResultSet::IsAtEnd

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 18 · prototype

```
bool FSQLiteResultSet::IsAtEnd() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610426)

<a id="sym-610445"></a>

## FSQLiteResultSet::HasError

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 21 · prototype

```
bool FSQLiteResultSet::HasError() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610427)

<a id="sym-610446"></a>

## FSQLiteResultSet::GetErrorCode

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 22 · prototype

```
int32 FSQLiteResultSet::GetErrorCode() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610428)

<a id="sym-610447"></a>

## FSQLiteResultSet::GetErrorMessage

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 23 · prototype

```
FString FSQLiteResultSet::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610429)

<a id="sym-610448"></a>

## FSQLiteResultSet::GetRecordCount

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 24 · prototype

```
int32 FSQLiteResultSet::GetRecordCount() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610425)

<a id="sym-610449"></a>

## FSQLiteResultSet::GetString

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 25 · prototype

```
FString FSQLiteResultSet::GetString(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610424)

<a id="sym-610450"></a>

## FSQLiteResultSet::GetInt

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 26 · prototype

```
int32 FSQLiteResultSet::GetInt(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610423)

<a id="sym-610451"></a>

## FSQLiteResultSet::GetFloat

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 27 · prototype

```
float FSQLiteResultSet::GetFloat(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610422)

<a id="sym-610452"></a>

## FSQLiteResultSet::GetBigInt

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 28 · prototype

```
int64 FSQLiteResultSet::GetBigInt(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610421)

<a id="sym-610453"></a>

## FSQLiteResultSet::GetColumnNames

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 29 · prototype

```
TArray<FDatabaseColumnInfo> FSQLiteResultSet::GetColumnNames() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610420)

<a id="sym-610454"></a>

## FSQLiteResultSet::FSQLiteResultSet

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteResultSet.h, строка 32 · prototype

```
FSQLiteResultSet::FSQLiteResultSet(FSQLitePreparedStatement && InPreparedStatement)
```

[Разбор связанной реализации](symbols-0611.md#sym-610419)

<a id="sym-610455"></a>

## ISQLiteSupport::Get

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteSupport.h, строка 22 · function

```
ISQLiteSupport & ISQLiteSupport::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked< ISQLiteSupport >( "SQLiteSupport" )
```

<a id="sym-610456"></a>

## ISQLiteSupport::IsAvailable

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/Public/SQLiteSupport.h, строка 32 · function

```
bool ISQLiteSupport::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded( "SQLiteSupport" )
```

<a id="sym-610457"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryCollectionAdapter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-610458"></a>

## FAdaptorTriangleID::FAdaptorTriangleID

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 21 · function

```
FAdaptorTriangleID::FAdaptorTriangleID()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-610459"></a>

## FAdaptorTriangleID::FAdaptorTriangleID

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 25 · function

```
FAdaptorTriangleID::FAdaptorTriangleID(const FElementID InitElementID)
```

AST · строки 25–28

```
26 Инициализирует — : FElementID( InitElementID.GetValue() )
27 Пустое тело функции.
```

<a id="sym-610460"></a>

## FAdaptorTriangleID::FAdaptorTriangleID

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 30 · function

```
FAdaptorTriangleID::FAdaptorTriangleID(const uint32 InitIDValue)
```

AST · строки 30–33

```
31 Инициализирует — : FElementID( InitIDValue )
32 Пустое тело функции.
```

<a id="sym-610461"></a>

## GetTypeHash

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 35 · function

```
uint32 GetTypeHash(const FAdaptorTriangleID & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.IDValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetTypeHash( Other.IDValue )
```

<a id="sym-610462"></a>

## operator <<

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 60 · function

```
FArchive & operator <<(FArchive & Ar,FAdaptorPolygon & Polygon)
```

Границы Ctags · строки 60–65

```
62 Операция — Ar << Polygon.PolygonGroupID
63 Операция — Ar << Polygon.TriangulatedPolygonTriangleIndices
64 Возвращает Ar
```

<a id="sym-610463"></a>

## operator <<

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,FAdaptorPolygon2Group & Section)
```

Границы Ctags · строки 91–98

```
93 Операция — Ar << Section.RenderingSectionIndex
94 Операция — Ar << Section.MaterialIndex
95 Операция — Ar << Section.MaxTriangles
96 Операция — Ar << Section.Triangles
97 Возвращает Ar
```

<a id="sym-610464"></a>

## UEditableGeometryCollectionAdapter::UEditableGeometryCollectionAdapter

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 110 · prototype

```
UEditableGeometryCollectionAdapter::UEditableGeometryCollectionAdapter()
```

Комментарий исходника

```
Default constructor that initializes good defaults for UEditableGeometryCollectionAdapter
```

<a id="sym-610465"></a>

## UEditableGeometryCollectionAdapter::Serialize

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 112 · prototype

```
void UEditableGeometryCollectionAdapter::Serialize(FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-610466"></a>

## UEditableGeometryCollectionAdapter::InitEditableGeometryCollection

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 115 · prototype

```
void UEditableGeometryCollectionAdapter::InitEditableGeometryCollection(UEditableMesh * EditableMesh,class UPrimitiveComponent & Component,const FEditableMeshSubMeshAddress & InitSubMeshAddress)
```

Комментарий исходника

```
Creates a editable mesh from the specified component and sub-mesh address
```

<a id="sym-610467"></a>

## UEditableGeometryCollectionAdapter::InitFromBlankGeometryCollection

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 116 · prototype

```
EDITABLEMESH_API void UEditableGeometryCollectionAdapter::InitFromBlankGeometryCollection(UEditableMesh * EditableMesh,UGeometryCollection & InGeometryCollection)
```

Реализация для этой записи пока не установлена.

<a id="sym-610468"></a>

## UEditableGeometryCollectionAdapter::InitializeFromEditableMesh

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 118 · prototype

```
void UEditableGeometryCollectionAdapter::InitializeFromEditableMesh(const UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610469"></a>

## UEditableGeometryCollectionAdapter::OnRebuildRenderMeshStart

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 119 · prototype

```
void UEditableGeometryCollectionAdapter::OnRebuildRenderMeshStart(const UEditableMesh * EditableMesh,const bool bInvalidateLighting)
```

Реализация для этой записи пока не установлена.

<a id="sym-610470"></a>

## UEditableGeometryCollectionAdapter::OnRebuildRenderMesh

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 120 · prototype

```
void UEditableGeometryCollectionAdapter::OnRebuildRenderMesh(const UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610471"></a>

## UEditableGeometryCollectionAdapter::OnRebuildRenderMeshFinish

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 121 · prototype

```
void UEditableGeometryCollectionAdapter::OnRebuildRenderMeshFinish(const UEditableMesh * EditableMesh,const bool bRebuildBoundsAndCollision,const bool bIsPreviewRollback)
```

Реализация для этой записи пока не установлена.

<a id="sym-610472"></a>

## UEditableGeometryCollectionAdapter::OnStartModification

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 122 · prototype

```
void UEditableGeometryCollectionAdapter::OnStartModification(const UEditableMesh * EditableMesh,const EMeshModificationType MeshModificationType,const EMeshTopologyChange MeshTopologyChange)
```

Реализация для этой записи пока не установлена.

<a id="sym-610473"></a>

## UEditableGeometryCollectionAdapter::OnEndModification

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 123 · prototype

```
void UEditableGeometryCollectionAdapter::OnEndModification(const UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610474"></a>

## UEditableGeometryCollectionAdapter::OnReindexElements

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 124 · prototype

```
void UEditableGeometryCollectionAdapter::OnReindexElements(const UEditableMesh * EditableMesh,const FElementIDRemappings & Remappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-610475"></a>

## UEditableGeometryCollectionAdapter::IsCommitted

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 125 · prototype

```
bool UEditableGeometryCollectionAdapter::IsCommitted(const UEditableMesh * EditableMesh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-610476"></a>

## UEditableGeometryCollectionAdapter::IsCommittedAsInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 126 · prototype

```
bool UEditableGeometryCollectionAdapter::IsCommittedAsInstance(const UEditableMesh * EditableMesh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-610477"></a>

## UEditableGeometryCollectionAdapter::OnCommit

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 127 · prototype

```
void UEditableGeometryCollectionAdapter::OnCommit(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610478"></a>

## UEditableGeometryCollectionAdapter::OnCommitInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 128 · prototype

```
UEditableMesh * UEditableGeometryCollectionAdapter::OnCommitInstance(UEditableMesh * EditableMesh,UPrimitiveComponent * ComponentToInstanceTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-610479"></a>

## UEditableGeometryCollectionAdapter::OnRevert

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 129 · prototype

```
void UEditableGeometryCollectionAdapter::OnRevert(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610480"></a>

## UEditableGeometryCollectionAdapter::OnRevertInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 130 · prototype

```
UEditableMesh * UEditableGeometryCollectionAdapter::OnRevertInstance(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610481"></a>

## UEditableGeometryCollectionAdapter::OnPropagateInstanceChanges

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 131 · prototype

```
void UEditableGeometryCollectionAdapter::OnPropagateInstanceChanges(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610482"></a>

## UEditableGeometryCollectionAdapter::OnDeleteVertexInstances

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 133 · prototype

```
void UEditableGeometryCollectionAdapter::OnDeleteVertexInstances(const UEditableMesh * EditableMesh,const TArray<FVertexInstanceID> & VertexInstanceIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610483"></a>

## UEditableGeometryCollectionAdapter::OnDeleteOrphanVertices

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 134 · prototype

```
void UEditableGeometryCollectionAdapter::OnDeleteOrphanVertices(const UEditableMesh * EditableMesh,const TArray<FVertexID> & VertexIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610484"></a>

## UEditableGeometryCollectionAdapter::OnCreateEmptyVertexRange

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 135 · prototype

```
void UEditableGeometryCollectionAdapter::OnCreateEmptyVertexRange(const UEditableMesh * EditableMesh,const TArray<FVertexID> & VertexIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610485"></a>

## UEditableGeometryCollectionAdapter::OnCreateVertices

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 136 · prototype

```
void UEditableGeometryCollectionAdapter::OnCreateVertices(const UEditableMesh * EditableMesh,const TArray<FVertexID> & VertexIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610486"></a>

## UEditableGeometryCollectionAdapter::OnCreateVertexInstances

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 137 · prototype

```
void UEditableGeometryCollectionAdapter::OnCreateVertexInstances(const UEditableMesh * EditableMesh,const TArray<FVertexInstanceID> & VertexInstanceIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610487"></a>

## UEditableGeometryCollectionAdapter::OnSetVertexAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 138 · prototype

```
void UEditableGeometryCollectionAdapter::OnSetVertexAttribute(const UEditableMesh * EditableMesh,const FVertexID VertexID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610488"></a>

## UEditableGeometryCollectionAdapter::OnSetVertexInstanceAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 139 · prototype

```
void UEditableGeometryCollectionAdapter::OnSetVertexInstanceAttribute(const UEditableMesh * EditableMesh,const FVertexInstanceID VertexInstanceID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610489"></a>

## UEditableGeometryCollectionAdapter::OnCreateEdges

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 140 · prototype

```
void UEditableGeometryCollectionAdapter::OnCreateEdges(const UEditableMesh * EditableMesh,const TArray<FEdgeID> & EdgeIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610490"></a>

## UEditableGeometryCollectionAdapter::OnDeleteEdges

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 141 · prototype

```
void UEditableGeometryCollectionAdapter::OnDeleteEdges(const UEditableMesh * EditableMesh,const TArray<FEdgeID> & EdgeIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610491"></a>

## UEditableGeometryCollectionAdapter::OnSetEdgesVertices

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 142 · prototype

```
void UEditableGeometryCollectionAdapter::OnSetEdgesVertices(const UEditableMesh * EditableMesh,const TArray<FEdgeID> & EdgeIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610492"></a>

## UEditableGeometryCollectionAdapter::OnSetEdgeAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 143 · prototype

```
void UEditableGeometryCollectionAdapter::OnSetEdgeAttribute(const UEditableMesh * EditableMesh,const FEdgeID EdgeID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610493"></a>

## UEditableGeometryCollectionAdapter::OnCreatePolygons

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 144 · prototype

```
void UEditableGeometryCollectionAdapter::OnCreatePolygons(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610494"></a>

## UEditableGeometryCollectionAdapter::OnDeletePolygons

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 145 · prototype

```
void UEditableGeometryCollectionAdapter::OnDeletePolygons(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610495"></a>

## UEditableGeometryCollectionAdapter::OnChangePolygonVertexInstances

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 146 · prototype

```
void UEditableGeometryCollectionAdapter::OnChangePolygonVertexInstances(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610496"></a>

## UEditableGeometryCollectionAdapter::OnSetPolygonAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 147 · function

```
void UEditableGeometryCollectionAdapter::OnSetPolygonAttribute(const UEditableMesh * EditableMesh,const FPolygonID PolygonID,const FMeshElementAttributeData & Attribute)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-610497"></a>

## UEditableGeometryCollectionAdapter::OnCreatePolygonGroups

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 148 · prototype

```
void UEditableGeometryCollectionAdapter::OnCreatePolygonGroups(const UEditableMesh * EditableMesh,const TArray<FPolygonGroupID> & PolygonGroupIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610498"></a>

## UEditableGeometryCollectionAdapter::OnDeletePolygonGroups

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 149 · prototype

```
void UEditableGeometryCollectionAdapter::OnDeletePolygonGroups(const UEditableMesh * EditableMesh,const TArray<FPolygonGroupID> & PolygonGroupIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610499"></a>

## UEditableGeometryCollectionAdapter::OnSetPolygonGroupAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 150 · prototype

```
void UEditableGeometryCollectionAdapter::OnSetPolygonGroupAttribute(const UEditableMesh * EditableMesh,const FPolygonGroupID PolygonGroupID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610500"></a>

## UEditableGeometryCollectionAdapter::OnAssignPolygonsToPolygonGroups

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 151 · prototype

```
void UEditableGeometryCollectionAdapter::OnAssignPolygonsToPolygonGroups(const UEditableMesh * EditableMesh,const TArray<FPolygonGroupForPolygon> & PolygonGroupForPolygons)
```

Реализация для этой записи пока не установлена.

<a id="sym-610501"></a>

## UEditableGeometryCollectionAdapter::OnRetriangulatePolygons

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 152 · prototype

```
void UEditableGeometryCollectionAdapter::OnRetriangulatePolygons(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610502"></a>

## UEditableGeometryCollectionAdapter::GeometryHitTest

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 155 · prototype

```
void UEditableGeometryCollectionAdapter::GeometryHitTest(const FHitParamsIn & InParams,FHitParamsOut & OutParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-610503"></a>

## UEditableGeometryCollectionAdapter::DeletePolygonTriangles

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 162 · prototype

```
void UEditableGeometryCollectionAdapter::DeletePolygonTriangles(const UEditableMesh * EditableMesh,const FPolygonID PolygonID)
```

Комментарий исходника

```
Deletes all of a polygon's triangles (including rendering triangles from the index buffer.)
```

<a id="sym-610504"></a>

## UEditableGeometryCollectionAdapter::UpdateBounds

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 165 · prototype

```
void UEditableGeometryCollectionAdapter::UpdateBounds(const UEditableMesh * EditableMesh,const bool bShouldRecompute)
```

Комментарий исходника

```
Rebuilds bounds
```

<a id="sym-610505"></a>

## UEditableGeometryCollectionAdapter::UpdateCollision

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 168 · prototype

```
void UEditableGeometryCollectionAdapter::UpdateCollision()
```

Комментарий исходника

```
Rebuilds collision.  Bounds should always be updated first.
```

<a id="sym-610506"></a>

## UEditableGeometryCollectionAdapter::GetSectionForRenderingSectionIndex

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 171 · prototype

```
FPolygonGroupID UEditableGeometryCollectionAdapter::GetSectionForRenderingSectionIndex(const int32 RenderingSectionIndex) const
```

Комментарий исходника

```
Gets the editable mesh section index which corresponds to the given rendering section index
```

<a id="sym-610507"></a>

## UEditableGeometryCollectionAdapter::LogGeometryCollectionStats

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableGeometryCollectionAdapter.h, строка 198 · prototype

```
void UEditableGeometryCollectionAdapter::LogGeometryCollectionStats(const FString & SourceString)
```

Реализация для этой записи пока не установлена.

<a id="sym-610508"></a>

## operator <<

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 27 · function

```
FArchive & operator <<(FArchive & Ar,FRenderingPolygon & Polygon)
```

Границы Ctags · строки 27–32

```
29 Операция — Ar << Polygon.PolygonGroupID
30 Операция — Ar << Polygon.TriangulatedPolygonTriangleIndices
31 Возвращает Ar
```

<a id="sym-610509"></a>

## FRenderingPolygonGroup::RenderingTriangleFirstIndexToTriangleIndex

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 59 · function

```
FTriangleID FRenderingPolygonGroup::RenderingTriangleFirstIndexToTriangleIndex(const FStaticMeshSection & RenderingSection,const uint32 RenderingTriangleFirstIndex)
```

AST · строки 59–62

```
61 Возвращает FTriangleID( ( RenderingTriangleFirstIndex - RenderingSection.FirstIndex ) / 3 )
```

<a id="sym-610510"></a>

## FRenderingPolygonGroup::TriangleIndexToRenderingTriangleFirstIndex

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 65 · function

```
uint32 FRenderingPolygonGroup::TriangleIndexToRenderingTriangleFirstIndex(const FStaticMeshSection & RenderingSection,const FTriangleID TriangleIndex)
```

AST · строки 65–68

```
67 Возвращает TriangleIndex.GetValue() * 3 + RenderingSection.FirstIndex
```

<a id="sym-610511"></a>

## operator <<

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 71 · function

```
FArchive & operator <<(FArchive & Ar,FRenderingPolygonGroup & Section)
```

Границы Ctags · строки 71–78

```
73 Операция — Ar << Section.RenderingSectionIndex
74 Операция — Ar << Section.MaterialIndex
75 Операция — Ar << Section.MaxTriangles
76 Операция — Ar << Section.Triangles
77 Возвращает Ar
```

<a id="sym-610512"></a>

## UEditableStaticMeshAdapter::UEditableStaticMeshAdapter

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 92 · prototype

```
UEditableStaticMeshAdapter::UEditableStaticMeshAdapter()
```

Комментарий исходника

```
Default constructor that initializes good defaults for UEditableStaticMeshAdapter
```

<a id="sym-610513"></a>

## UEditableStaticMeshAdapter::Serialize

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 94 · prototype

```
void UEditableStaticMeshAdapter::Serialize(FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-610514"></a>

## UEditableStaticMeshAdapter::InitEditableStaticMesh

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 97 · prototype

```
void UEditableStaticMeshAdapter::InitEditableStaticMesh(UEditableMesh * EditableMesh,class UPrimitiveComponent & Component,const FEditableMeshSubMeshAddress & InitSubMeshAddress)
```

Комментарий исходника

```
Creates a editable static mesh from the specified component and sub-mesh address
```

<a id="sym-610515"></a>

## UEditableStaticMeshAdapter::InitFromBlankStaticMesh

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 98 · prototype

```
EDITABLEMESH_API void UEditableStaticMeshAdapter::InitFromBlankStaticMesh(UEditableMesh * EditableMesh,UStaticMesh & InStaticMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610516"></a>

## UEditableStaticMeshAdapter::InitializeFromEditableMesh

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 100 · prototype

```
void UEditableStaticMeshAdapter::InitializeFromEditableMesh(const UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610517"></a>

## UEditableStaticMeshAdapter::OnRebuildRenderMeshStart

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 101 · prototype

```
void UEditableStaticMeshAdapter::OnRebuildRenderMeshStart(const UEditableMesh * EditableMesh,const bool bInvalidateLighting)
```

Реализация для этой записи пока не установлена.

<a id="sym-610518"></a>

## UEditableStaticMeshAdapter::OnRebuildRenderMesh

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 102 · prototype

```
void UEditableStaticMeshAdapter::OnRebuildRenderMesh(const UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610519"></a>

## UEditableStaticMeshAdapter::OnRebuildRenderMeshFinish

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 103 · prototype

```
void UEditableStaticMeshAdapter::OnRebuildRenderMeshFinish(const UEditableMesh * EditableMesh,const bool bRebuildBoundsAndCollision,const bool bIsPreviewRollback)
```

Реализация для этой записи пока не установлена.

<a id="sym-610520"></a>

## UEditableStaticMeshAdapter::OnStartModification

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 104 · prototype

```
void UEditableStaticMeshAdapter::OnStartModification(const UEditableMesh * EditableMesh,const EMeshModificationType MeshModificationType,const EMeshTopologyChange MeshTopologyChange)
```

Реализация для этой записи пока не установлена.

<a id="sym-610521"></a>

## UEditableStaticMeshAdapter::OnEndModification

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 105 · prototype

```
void UEditableStaticMeshAdapter::OnEndModification(const UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610522"></a>

## UEditableStaticMeshAdapter::OnReindexElements

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 106 · prototype

```
void UEditableStaticMeshAdapter::OnReindexElements(const UEditableMesh * EditableMesh,const FElementIDRemappings & Remappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-610523"></a>

## UEditableStaticMeshAdapter::IsCommitted

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 107 · prototype

```
bool UEditableStaticMeshAdapter::IsCommitted(const UEditableMesh * EditableMesh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-610524"></a>

## UEditableStaticMeshAdapter::IsCommittedAsInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 108 · prototype

```
bool UEditableStaticMeshAdapter::IsCommittedAsInstance(const UEditableMesh * EditableMesh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-610525"></a>

## UEditableStaticMeshAdapter::OnCommit

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 109 · prototype

```
void UEditableStaticMeshAdapter::OnCommit(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610526"></a>

## UEditableStaticMeshAdapter::OnCommitInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 110 · prototype

```
UEditableMesh * UEditableStaticMeshAdapter::OnCommitInstance(UEditableMesh * EditableMesh,UPrimitiveComponent * ComponentToInstanceTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-610527"></a>

## UEditableStaticMeshAdapter::OnRevert

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 111 · prototype

```
void UEditableStaticMeshAdapter::OnRevert(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610528"></a>

## UEditableStaticMeshAdapter::OnRevertInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 112 · prototype

```
UEditableMesh * UEditableStaticMeshAdapter::OnRevertInstance(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610529"></a>

## UEditableStaticMeshAdapter::OnPropagateInstanceChanges

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 113 · prototype

```
void UEditableStaticMeshAdapter::OnPropagateInstanceChanges(UEditableMesh * EditableMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-610530"></a>

## UEditableStaticMeshAdapter::OnDeleteVertexInstances

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 115 · prototype

```
void UEditableStaticMeshAdapter::OnDeleteVertexInstances(const UEditableMesh * EditableMesh,const TArray<FVertexInstanceID> & VertexInstanceIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610531"></a>

## UEditableStaticMeshAdapter::OnDeleteOrphanVertices

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 116 · prototype

```
void UEditableStaticMeshAdapter::OnDeleteOrphanVertices(const UEditableMesh * EditableMesh,const TArray<FVertexID> & VertexIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610532"></a>

## UEditableStaticMeshAdapter::OnCreateEmptyVertexRange

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 117 · prototype

```
void UEditableStaticMeshAdapter::OnCreateEmptyVertexRange(const UEditableMesh * EditableMesh,const TArray<FVertexID> & VertexIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610533"></a>

## UEditableStaticMeshAdapter::OnCreateVertices

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 118 · prototype

```
void UEditableStaticMeshAdapter::OnCreateVertices(const UEditableMesh * EditableMesh,const TArray<FVertexID> & VertexIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610534"></a>

## UEditableStaticMeshAdapter::OnCreateVertexInstances

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 119 · prototype

```
void UEditableStaticMeshAdapter::OnCreateVertexInstances(const UEditableMesh * EditableMesh,const TArray<FVertexInstanceID> & VertexInstanceIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610535"></a>

## UEditableStaticMeshAdapter::OnSetVertexAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 120 · prototype

```
void UEditableStaticMeshAdapter::OnSetVertexAttribute(const UEditableMesh * EditableMesh,const FVertexID VertexID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610536"></a>

## UEditableStaticMeshAdapter::OnSetVertexInstanceAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 121 · prototype

```
void UEditableStaticMeshAdapter::OnSetVertexInstanceAttribute(const UEditableMesh * EditableMesh,const FVertexInstanceID VertexInstanceID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610537"></a>

## UEditableStaticMeshAdapter::OnCreateEdges

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 122 · prototype

```
void UEditableStaticMeshAdapter::OnCreateEdges(const UEditableMesh * EditableMesh,const TArray<FEdgeID> & EdgeIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610538"></a>

## UEditableStaticMeshAdapter::OnDeleteEdges

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 123 · prototype

```
void UEditableStaticMeshAdapter::OnDeleteEdges(const UEditableMesh * EditableMesh,const TArray<FEdgeID> & EdgeIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610539"></a>

## UEditableStaticMeshAdapter::OnSetEdgesVertices

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 124 · prototype

```
void UEditableStaticMeshAdapter::OnSetEdgesVertices(const UEditableMesh * EditableMesh,const TArray<FEdgeID> & EdgeIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610540"></a>

## UEditableStaticMeshAdapter::OnSetEdgeAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 125 · prototype

```
void UEditableStaticMeshAdapter::OnSetEdgeAttribute(const UEditableMesh * EditableMesh,const FEdgeID EdgeID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610541"></a>

## UEditableStaticMeshAdapter::OnCreatePolygons

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 126 · prototype

```
void UEditableStaticMeshAdapter::OnCreatePolygons(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610542"></a>

## UEditableStaticMeshAdapter::OnDeletePolygons

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 127 · prototype

```
void UEditableStaticMeshAdapter::OnDeletePolygons(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610543"></a>

## UEditableStaticMeshAdapter::OnChangePolygonVertexInstances

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 128 · prototype

```
void UEditableStaticMeshAdapter::OnChangePolygonVertexInstances(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610544"></a>

## UEditableStaticMeshAdapter::OnSetPolygonAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 129 · function

```
void UEditableStaticMeshAdapter::OnSetPolygonAttribute(const UEditableMesh * EditableMesh,const FPolygonID PolygonID,const FMeshElementAttributeData & Attribute)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-610545"></a>

## UEditableStaticMeshAdapter::OnCreatePolygonGroups

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 130 · prototype

```
void UEditableStaticMeshAdapter::OnCreatePolygonGroups(const UEditableMesh * EditableMesh,const TArray<FPolygonGroupID> & PolygonGroupIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610546"></a>

## UEditableStaticMeshAdapter::OnDeletePolygonGroups

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 131 · prototype

```
void UEditableStaticMeshAdapter::OnDeletePolygonGroups(const UEditableMesh * EditableMesh,const TArray<FPolygonGroupID> & PolygonGroupIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610547"></a>

## UEditableStaticMeshAdapter::OnSetPolygonGroupAttribute

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 132 · prototype

```
void UEditableStaticMeshAdapter::OnSetPolygonGroupAttribute(const UEditableMesh * EditableMesh,const FPolygonGroupID PolygonGroupID,const FMeshElementAttributeData & Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-610548"></a>

## UEditableStaticMeshAdapter::OnAssignPolygonsToPolygonGroups

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 133 · prototype

```
void UEditableStaticMeshAdapter::OnAssignPolygonsToPolygonGroups(const UEditableMesh * EditableMesh,const TArray<FPolygonGroupForPolygon> & PolygonGroupForPolygons)
```

Реализация для этой записи пока не установлена.

<a id="sym-610549"></a>

## UEditableStaticMeshAdapter::OnRetriangulatePolygons

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 134 · prototype

```
void UEditableStaticMeshAdapter::OnRetriangulatePolygons(const UEditableMesh * EditableMesh,const TArray<FPolygonID> & PolygonIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-610550"></a>

## UEditableStaticMeshAdapter::GeometryHitTest

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 137 · prototype

```
void UEditableStaticMeshAdapter::GeometryHitTest(const FHitParamsIn & InParams,FHitParamsOut & OutParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-610551"></a>

## UEditableStaticMeshAdapter::SetRecreateSimpleCollision

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 140 · function

```
void UEditableStaticMeshAdapter::SetRecreateSimpleCollision(bool bInRecreateSimplifiedCollision)
```

Выполняет присваивание bRecreateSimplifiedCollision из bInRecreateSimplifiedCollision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в bRecreateSimplifiedCollision значение bInRecreateSimplifiedCollision
```

<a id="sym-610552"></a>

## UEditableStaticMeshAdapter::GetRecreateSimpleCollision

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 141 · function

```
bool UEditableStaticMeshAdapter::GetRecreateSimpleCollision() const
```

AST · строки 141–141

```
141 Возвращает bRecreateSimplifiedCollision
```

<a id="sym-610553"></a>

## UEditableStaticMeshAdapter::DeletePolygonTriangles

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 147 · prototype

```
void UEditableStaticMeshAdapter::DeletePolygonTriangles(const UEditableMesh * EditableMesh,const FPolygonID PolygonID)
```

Комментарий исходника

```
Deletes all of a polygon's triangles (including rendering triangles from the index buffer.)
```

<a id="sym-610554"></a>

## UEditableStaticMeshAdapter::GetStaticMeshLOD

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 150 · prototype

```
const struct FStaticMeshLODResources & UEditableStaticMeshAdapter::GetStaticMeshLOD() const
```

Комментарий исходника

```
Helper function to get a specific static mesh LOD structure for a mesh
```

<a id="sym-610555"></a>

## UEditableStaticMeshAdapter::GetStaticMeshLOD

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 151 · prototype

```
struct:FStaticMeshLODResources & UEditableStaticMeshAdapter::GetStaticMeshLOD()
```

Реализация для этой записи пока не установлена.

<a id="sym-610556"></a>

## UEditableStaticMeshAdapter::EnsureIndexBufferIs32Bit

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 154 · prototype

```
void UEditableStaticMeshAdapter::EnsureIndexBufferIs32Bit()
```

Комментарий исходника

```
Makes sure our mesh's index buffer is 32-bit, converting if needed
```

<a id="sym-610557"></a>

## UEditableStaticMeshAdapter::UpdateBounds

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 157 · prototype

```
void UEditableStaticMeshAdapter::UpdateBounds(const UEditableMesh * EditableMesh,const bool bShouldRecompute)
```

Комментарий исходника

```
Rebuilds bounds
```

<a id="sym-610558"></a>

## UEditableStaticMeshAdapter::UpdateCollision

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 160 · prototype

```
void UEditableStaticMeshAdapter::UpdateCollision()
```

Комментарий исходника

```
Rebuilds collision.  Bounds should always be updated first.
```

<a id="sym-610559"></a>

## UEditableStaticMeshAdapter::GetSectionForRenderingSectionIndex

Plugins/Runtime/EditableMesh/Source/EditableMesh/EditableStaticMeshAdapter.h, строка 163 · prototype

```
FPolygonGroupID UEditableStaticMeshAdapter::GetSectionForRenderingSectionIndex(const int32 RenderingSectionIndex) const
```

Комментарий исходника

```
Gets the editable mesh section index which corresponds to the given rendering section index
```

<a id="sym-610560"></a>

## LogHelpers::ElementToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 18 · function

```
FString LogHelpers::ElementToString(const ElementType & Element)
```

Возвращает результат Element.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Element.ToString()
```

<a id="sym-610561"></a>

## LogHelpers::ElementToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 24 · function

```
FString LogHelpers::ElementToString(const ElementType & Element)
```

Возвращает результат LexToString с аргументами  Element . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LexToString( Element )
```

<a id="sym-610562"></a>

## LogHelpers::ArrayToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 30 · function

```
FString LogHelpers::ArrayToString(const TArray<ArrayType> & Array)
```

AST · строки 30–50

```
32 Объявляет — FString String;
33 Если ( Array.Num() == 0 )
35   Записывает в String значение TEXT( "Empty" )
37 Иначе
39   Перебор — for( const ArrayType& Element : Array )
41     Если ( !String.IsEmpty() )
43       Вызывает String.Append( TEXT( ", " ) )
45     Вызывает String.Append( ElementToString( Element ) )
47   Записывает в String значение TEXT( "[" ) + String + TEXT( "]" )
49 Возвращает String
```

<a id="sym-610563"></a>

## LogHelpers::ArrayToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 53 · function

```
FString LogHelpers::ArrayToString(const TArray<TArray<ArrayType>> & Array)
```

AST · строки 53–73

```
55 Объявляет — FString String;
56 Если ( Array.Num() == 0 )
58   Записывает в String значение TEXT( "Empty" )
60 Иначе
62   Перебор — for( const TArray<ArrayType>& SubArray : Array )
64     Если ( !String.IsEmpty() )
66       Вызывает String.Append( TEXT( ", " ) )
68     Вызывает String.Append( FString::Printf( TEXT( "%s" ), *ArrayToString( SubArray ) ) )
70   Записывает в String значение TEXT( "[" ) + String + TEXT( "]" )
72 Возвращает String
```

<a id="sym-610564"></a>

## LogHelpers::BoolToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 75 · function

```
FString LogHelpers::BoolToString(const bool Bool)
```

AST · строки 75–78

```
77 Возвращает Bool ? TEXT( "true" ) : TEXT( "false" )
```

<a id="sym-610565"></a>

## FEditableMeshSubMeshAddress::FEditableMeshSubMeshAddress

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 127 · function

```
FEditableMeshSubMeshAddress::FEditableMeshSubMeshAddress()
```

AST · строки 127–133

```
128 Инициализирует — : MeshObjectPtr( nullptr ), EditableMeshFormat( nullptr ), MeshIndex( 0 ), LODIndex( 0 )
132 Пустое тело функции.
```

<a id="sym-610566"></a>

## FEditableMeshSubMeshAddress::operator ==

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 136 · function

```
bool FEditableMeshSubMeshAddress::operator ==(const FEditableMeshSubMeshAddress & Other) const
```

AST · строки 136–143

```
138 Возвращает MeshObjectPtr == Other.MeshObjectPtr && EditableMeshFormat == Other.EditableMeshFormat && MeshIndex == Other.MeshIndex && LODIndex == Other.LODIndex
```

<a id="sym-610567"></a>

## GetTypeHash

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 146 · function

```
uint32 GetTypeHash(const FEditableMeshSubMeshAddress & Other)
```

Возвращает результат GetTypeHash с аргументами  Other.MeshObjectPtr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–150

```
149 Возвращает GetTypeHash( Other.MeshObjectPtr )
```

<a id="sym-610568"></a>

## FEditableMeshSubMeshAddress::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 153 · function

```
FString FEditableMeshSubMeshAddress::ToString() const
```

AST · строки 153–161

```
155 Возвращает FString::Printf( TEXT( "PtrHash:%lu, FmtHash:%lu, MeshIndex:%lu, LODIndex:%lu" ), GetTypeHash( MeshObjectPtr ), GetTypeHash( EditableMeshFormat ), MeshIndex, LODIndex )
```

<a id="sym-610569"></a>

## FSubdividedQuad::GetQuadVertex

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 230 · function

```
const FSubdividedQuadVertex & FSubdividedQuad::GetQuadVertex(const int32 Index) const
```

Границы Ctags · строки 230–247

```
232 Выбор ветви — switch( Index )
234   Ветка default
235   Ветка 0
236     Возвращает QuadVertex0
238   Ветка 1
239     Возвращает QuadVertex1
241   Ветка 2
242     Возвращает QuadVertex2
244   Ветка 3
245     Возвращает QuadVertex3
```

<a id="sym-610570"></a>

## FSubdividedQuad::AccessQuadVertex

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 249 · function

```
FSubdividedQuadVertex & FSubdividedQuad::AccessQuadVertex(const int32 Index)
```

Границы Ctags · строки 249–266

```
251 Выбор ветви — switch( Index )
253   Ветка default
254   Ветка 0
255     Возвращает QuadVertex0
257   Ветка 1
258     Возвращает QuadVertex1
260   Ветка 2
261     Возвращает QuadVertex2
263   Ветка 3
264     Возвращает QuadVertex3
```

<a id="sym-610571"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 341 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue()
```

AST · строки 341–341

```
341 Инициализирует — : Type( EMeshElementAttributeType::None )
341 Пустое тело функции.
```

<a id="sym-610572"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 342 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const FVector4 & Value)
```

AST · строки 342–342

```
342 Инициализирует — : Type( EMeshElementAttributeType::FVector4 ), Value_FVector4( Value )
342 Пустое тело функции.
```

<a id="sym-610573"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 343 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const FVector Value)
```

AST · строки 343–343

```
343 Инициализирует — : Type( EMeshElementAttributeType::FVector ), Value_FVector( Value )
343 Пустое тело функции.
```

<a id="sym-610574"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 344 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const FVector2D Value)
```

AST · строки 344–344

```
344 Инициализирует — : Type( EMeshElementAttributeType::FVector2D ), Value_FVector2D( Value )
344 Пустое тело функции.
```

<a id="sym-610575"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 345 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const float Value)
```

AST · строки 345–345

```
345 Инициализирует — : Type( EMeshElementAttributeType::Float ), Value_Float( Value )
345 Пустое тело функции.
```

<a id="sym-610576"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 346 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const int Value)
```

AST · строки 346–346

```
346 Инициализирует — : Type( EMeshElementAttributeType::Int ), Value_Int( Value )
346 Пустое тело функции.
```

<a id="sym-610577"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 347 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const bool Value)
```

AST · строки 347–347

```
347 Инициализирует — : Type( EMeshElementAttributeType::Bool ), Value_Bool( Value )
347 Пустое тело функции.
```

<a id="sym-610578"></a>

## FMeshElementAttributeValue::FMeshElementAttributeValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 348 · function

```
FMeshElementAttributeValue::FMeshElementAttributeValue(const FName Value)
```

AST · строки 348–348

```
348 Инициализирует — : Type( EMeshElementAttributeType::FName ), Value_FName( Value )
348 Пустое тело функции.
```

<a id="sym-610579"></a>

## FMeshElementAttributeValue::GetType

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 351 · function

```
EMeshElementAttributeType FMeshElementAttributeValue::GetType() const
```

AST · строки 351–354

```
353 Возвращает Type
```

<a id="sym-610580"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 357 · prototype

```
T FMeshElementAttributeValue::GetValue() const
```

Комментарий исходника

```
Accessors for known types. There will be a runtime error if the attribute value is not of the specified type.
```

<a id="sym-610581"></a>

## FMeshElementAttributeValue::Visit

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 366 · function

```
void FMeshElementAttributeValue::Visit(const FuncType & Func) const
```

AST · строки 366–378

```
368 Выбор ветви — switch( Type )
370   Ветка EMeshElementAttributeType::FVector4
370     Вызывает Func( Value_FVector4 )
370     Выходит из ближайшего цикла или switch — break;
371   Ветка EMeshElementAttributeType::FVector
371     Вызывает Func( Value_FVector )
371     Выходит из ближайшего цикла или switch — break;
372   Ветка EMeshElementAttributeType::FVector2D
372     Вызывает Func( Value_FVector2D )
372     Выходит из ближайшего цикла или switch — break;
373   Ветка EMeshElementAttributeType::Float
373     Вызывает Func( Value_Float )
373     Выходит из ближайшего цикла или switch — break;
374   Ветка EMeshElementAttributeType::Int
374     Вызывает Func( Value_Int )
374     Выходит из ближайшего цикла или switch — break;
375   Ветка EMeshElementAttributeType::Bool
375     Вызывает Func( Value_Bool )
375     Выходит из ближайшего цикла или switch — break;
376   Ветка EMeshElementAttributeType::FName
376     Вызывает Func( Value_FName )
376     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-610582"></a>

## FMeshElementAttributeValue::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 381 · function

```
FString FMeshElementAttributeValue::ToString() const
```

AST · строки 381–396

```
383 Выбор ветви — switch( Type )
385   Ветка EMeshElementAttributeType::None
385     Возвращает FString( "<none>" )
386   Ветка EMeshElementAttributeType::FVector4
386     Возвращает Value_FVector4.ToString()
387   Ветка EMeshElementAttributeType::FVector
387     Возвращает Value_FVector.ToString()
388   Ветка EMeshElementAttributeType::FVector2D
388     Возвращает Value_FVector2D.ToString()
389   Ветка EMeshElementAttributeType::Float
389     Возвращает LexToString( Value_Float )
390   Ветка EMeshElementAttributeType::Int
390     Возвращает LexToString( Value_Int )
391   Ветка EMeshElementAttributeType::Bool
391     Возвращает LexToString( Value_Bool )
392   Ветка EMeshElementAttributeType::FName
392     Возвращает Value_FName.ToString()
395 Возвращает FString()
```

<a id="sym-610583"></a>

## operator <<

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 399 · function

```
FArchive & operator <<(FArchive & Ar,FMeshElementAttributeValue & AttributeValue)
```

Границы Ctags · строки 399–415

```
401 Операция — Ar << AttributeValue.Type
403 Выбор ветви — switch( AttributeValue.Type )
405   Ветка EMeshElementAttributeType::FVector4
405     Операция — Ar << AttributeValue.Value_FVector4
405     Выходит из ближайшего цикла или switch — break;
406   Ветка EMeshElementAttributeType::FVector
406     Операция — Ar << AttributeValue.Value_FVector
406     Выходит из ближайшего цикла или switch — break;
407   Ветка EMeshElementAttributeType::FVector2D
407     Операция — Ar << AttributeValue.Value_FVector2D
407     Выходит из ближайшего цикла или switch — break;
408   Ветка EMeshElementAttributeType::Float
408     Операция — Ar << AttributeValue.Value_Float
408     Выходит из ближайшего цикла или switch — break;
409   Ветка EMeshElementAttributeType::Int
409     Операция — Ar << AttributeValue.Value_Int
409     Выходит из ближайшего цикла или switch — break;
410   Ветка EMeshElementAttributeType::Bool
410     Операция — Ar << AttributeValue.Value_Bool
410     Выходит из ближайшего цикла или switch — break;
411   Ветка EMeshElementAttributeType::FName
411     Операция — Ar << AttributeValue.Value_FName
411     Выходит из ближайшего цикла или switch — break;
414 Возвращает Ar
```

<a id="sym-610584"></a>

## operator ==

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 418 · function

```
bool operator ==(const FMeshElementAttributeValue & Value1,const FMeshElementAttributeValue & Value2)
```

AST · строки 418–438

```
420 Если ( Value1.Type != Value2.Type )
422   Возвращает false
425 Выбор ветви — switch( Value1.Type )
427   Ветка EMeshElementAttributeType::None
427     Возвращает true
428   Ветка EMeshElementAttributeType::FVector4
428     Возвращает Value1.Value_FVector4 == Value2.Value_FVector4
429   Ветка EMeshElementAttributeType::FVector
429     Возвращает Value1.Value_FVector == Value2.Value_FVector
430   Ветка EMeshElementAttributeType::FVector2D
430     Возвращает Value1.Value_FVector2D == Value2.Value_FVector2D
431   Ветка EMeshElementAttributeType::Float
431     Возвращает Value1.Value_Float == Value2.Value_Float
432   Ветка EMeshElementAttributeType::Int
432     Возвращает Value1.Value_Int == Value2.Value_Int
433   Ветка EMeshElementAttributeType::Bool
433     Возвращает Value1.Value_Bool == Value2.Value_Bool
434   Ветка EMeshElementAttributeType::FName
434     Возвращает Value1.Value_FName == Value2.Value_FName
437 Возвращает false
```

<a id="sym-610585"></a>

## operator !=

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 440 · function

```
bool operator !=(const FMeshElementAttributeValue & Value1,const FMeshElementAttributeValue & Value2)
```

AST · строки 440–443

```
442 Возвращает !( Value1 == Value2 )
```

<a id="sym-610586"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 458 · function

```
FVector4 FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 458–458

```
458 Вызывает check( Type == EMeshElementAttributeType::FVector4 )
458 Возвращает Value_FVector4
```

<a id="sym-610587"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 459 · function

```
FVector FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 459–459

```
459 Вызывает check( Type == EMeshElementAttributeType::FVector )
459 Возвращает Value_FVector
```

<a id="sym-610588"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 460 · function

```
FVector2D FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 460–460

```
460 Вызывает check( Type == EMeshElementAttributeType::FVector2D )
460 Возвращает Value_FVector2D
```

<a id="sym-610589"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 461 · function

```
float FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 461–461

```
461 Вызывает check( Type == EMeshElementAttributeType::Float )
461 Возвращает Value_Float
```

<a id="sym-610590"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 462 · function

```
int FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 462–462

```
462 Вызывает check( Type == EMeshElementAttributeType::Int )
462 Возвращает Value_Int
```

<a id="sym-610591"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 463 · function

```
bool FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 463–463

```
463 Вызывает check( Type == EMeshElementAttributeType::Bool )
463 Возвращает Value_Bool
```

<a id="sym-610592"></a>

## FMeshElementAttributeValue::GetValue

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 464 · function

```
FName FMeshElementAttributeValue::GetValue() const
```

Границы Ctags · строки 464–464

```
464 Вызывает check( Type == EMeshElementAttributeType::FName )
464 Возвращает Value_FName
```

<a id="sym-610593"></a>

## FMeshElementAttributeData::FMeshElementAttributeData

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 486 · function

```
FMeshElementAttributeData::FMeshElementAttributeData()
```

AST · строки 486–490

```
487 Инициализирует — : AttributeName( NAME_None ), AttributeIndex( 0 ), AttributeValue()
490 Пустое тело функции.
```

<a id="sym-610594"></a>

## FMeshElementAttributeData::FMeshElementAttributeData

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 493 · function

```
FMeshElementAttributeData::FMeshElementAttributeData(const FName InitAttributeName,const int32 InitAttributeIndex,const FMeshElementAttributeValue & InitAttributeValue)
```

AST · строки 493–497

```
494 Инициализирует — : AttributeName( InitAttributeName ), AttributeIndex( InitAttributeIndex ), AttributeValue( InitAttributeValue )
497 Пустое тело функции.
```

<a id="sym-610595"></a>

## FMeshElementAttributeData::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 499 · function

```
FString FMeshElementAttributeData::ToString() const
```

AST · строки 499–506

```
501 Возвращает FString::Printf( TEXT( "Name:%s, Index:%lu, Value:%s" ), *AttributeName.ToString(), AttributeIndex, *AttributeValue.ToString() )
```

<a id="sym-610596"></a>

## FMeshElementAttributeList::FMeshElementAttributeList

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 520 · function

```
FMeshElementAttributeList::FMeshElementAttributeList()
```

AST · строки 520–523

```
521 Инициализирует — : Attributes()
522 Пустое тело функции.
```

<a id="sym-610597"></a>

## FMeshElementAttributeList::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 525 · function

```
FString FMeshElementAttributeList::ToString() const
```

AST · строки 525–530

```
527 Возвращает FString::Printf( TEXT( "Attributes:%s" ), *LogHelpers::ArrayToString( Attributes ) )
```

<a id="sym-610598"></a>

## FVertexToCreate::FVertexToCreate

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 547 · function

```
FVertexToCreate::FVertexToCreate()
```

AST · строки 547–551

```
548 Инициализирует — : VertexAttributes(), OriginalVertexID( FVertexID::Invalid )
550 Пустое тело функции.
```

<a id="sym-610599"></a>

## FVertexToCreate::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 553 · function

```
FString FVertexToCreate::ToString() const
```

AST · строки 553–559

```
555 Возвращает FString::Printf( TEXT( "VertexAttributes:%s, OriginalVertexID:%s" ), *VertexAttributes.ToString(), *OriginalVertexID.ToString() )
```

<a id="sym-610600"></a>

## FVertexInstanceToCreate::FVertexInstanceToCreate

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 580 · function

```
FVertexInstanceToCreate::FVertexInstanceToCreate()
```

AST · строки 580–585

```
581 Инициализирует — : VertexID( FVertexID::Invalid ), VertexInstanceAttributes(), OriginalVertexInstanceID( FVertexInstanceID::Invalid )
584 Пустое тело функции.
```

<a id="sym-610601"></a>

## FVertexInstanceToCreate::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 587 · function

```
FString FVertexInstanceToCreate::ToString() const
```

AST · строки 587–594

```
589 Возвращает FString::Printf( TEXT( "VertexID:%s, VertexInstanceAttributes:%s, OriginalVertexInstanceID:%s" ), *VertexID.ToString(), *VertexInstanceAttributes.ToString(), *OriginalVertexInstanceID.ToString() )
```

<a id="sym-610602"></a>

## FEdgeToCreate::FEdgeToCreate

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 624 · function

```
FEdgeToCreate::FEdgeToCreate()
```

AST · строки 624–631

```
625 Инициализирует — : VertexID0( FVertexID::Invalid ), VertexID1( FVertexID::Invalid ), // ConnectedPolygons(), EdgeAttributes(), OriginalEdgeID( FEdgeID::Invalid )
630 Пустое тело функции.
```

<a id="sym-610603"></a>

## FEdgeToCreate::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 633 · function

```
FString FEdgeToCreate::ToString() const
```

AST · строки 633–642

```
635 Возвращает FString::Printf( TEXT( "VertexID0:%s, VertexID1:%s, EdgeAttributes:%s, OriginalEdgeID:%s" ), *VertexID0.ToString(), *VertexID1.ToString(), // *LogHelpers::ArrayToString( ConnectedPolygons ), *EdgeAttributes.ToString(), *OriginalEdgeID.ToString() )
```

<a id="sym-610604"></a>

## FVertexAndAttributes::FVertexAndAttributes

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 665 · function

```
FVertexAndAttributes::FVertexAndAttributes()
```

AST · строки 665–670

```
666 Инициализирует — : VertexInstanceID( FVertexInstanceID::Invalid ), VertexID( FVertexID::Invalid ), PolygonVertexAttributes()
669 Пустое тело функции.
```

<a id="sym-610605"></a>

## FVertexAndAttributes::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 672 · function

```
FString FVertexAndAttributes::ToString() const
```

AST · строки 672–679

```
674 Возвращает FString::Printf( TEXT( "VertexInstanceID:%s, VertexID:%s, PolygonVertexAttributes:%s" ), *VertexInstanceID.ToString(), *VertexID.ToString(), *PolygonVertexAttributes.ToString() )
```

<a id="sym-610606"></a>

## FPolygonToCreate::FPolygonToCreate

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 722 · function

```
FPolygonToCreate::FPolygonToCreate()
```

AST · строки 722–728

```
723 Инициализирует — : PolygonGroupID( FPolygonGroupID::Invalid ), PerimeterVertices(), OriginalPolygonID( FPolygonID::Invalid ), PolygonEdgeHardness( EPolygonEdgeHardness::NewEdgesSoft )
727 Пустое тело функции.
```

<a id="sym-610607"></a>

## FPolygonToCreate::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 730 · function

```
FString FPolygonToCreate::ToString() const
```

AST · строки 730–737

```
732 Возвращает FString::Printf( TEXT( "PolygonGroupID:%s, PerimeterVertices:%s, OriginalPolygonID:%s" ), *PolygonGroupID.ToString(), *LogHelpers::ArrayToString( PerimeterVertices ), *OriginalPolygonID.ToString() )
```

<a id="sym-610608"></a>

## FVertexPair::FVertexPair

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 756 · function

```
FVertexPair::FVertexPair()
```

AST · строки 756–760

```
757 Инициализирует — : VertexID0( FVertexID::Invalid ), VertexID1( FVertexID::Invalid )
759 Пустое тело функции.
```

<a id="sym-610609"></a>

## FVertexPair::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 762 · function

```
FString FVertexPair::ToString() const
```

AST · строки 762–768

```
764 Возвращает FString::Printf( TEXT( "VertexID0:%s, VertexID1:%s" ), *VertexID0.ToString(), *VertexID1.ToString() )
```

<a id="sym-610610"></a>

## FPolygonToSplit::FPolygonToSplit

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 787 · function

```
FPolygonToSplit::FPolygonToSplit()
```

AST · строки 787–791

```
788 Инициализирует — : PolygonID( FPolygonID::Invalid ), VertexPairsToSplitAt()
790 Пустое тело функции.
```

<a id="sym-610611"></a>

## FPolygonToSplit::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 793 · function

```
FString FPolygonToSplit::ToString() const
```

AST · строки 793–799

```
795 Возвращает FString::Printf( TEXT( "PolygonID:%s, VertexPairsToSplitAt:%s" ), *PolygonID.ToString(), *LogHelpers::ArrayToString( VertexPairsToSplitAt ) )
```

<a id="sym-610612"></a>

## FAttributesForVertex::FAttributesForVertex

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 817 · function

```
FAttributesForVertex::FAttributesForVertex()
```

AST · строки 817–821

```
818 Инициализирует — : VertexID( 0 ), VertexAttributes()
820 Пустое тело функции.
```

<a id="sym-610613"></a>

## FAttributesForVertex::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 823 · function

```
FString FAttributesForVertex::ToString() const
```

AST · строки 823–829

```
825 Возвращает FString::Printf( TEXT( "VertexID:%s, VertexAttributes:%s" ), *VertexID.ToString(), *VertexAttributes.ToString() )
```

<a id="sym-610614"></a>

## FAttributesForVertexInstance::FAttributesForVertexInstance

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 847 · function

```
FAttributesForVertexInstance::FAttributesForVertexInstance()
```

AST · строки 847–851

```
848 Инициализирует — : VertexInstanceID( 0 ), VertexInstanceAttributes()
850 Пустое тело функции.
```

<a id="sym-610615"></a>

## FAttributesForVertexInstance::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 853 · function

```
FString FAttributesForVertexInstance::ToString() const
```

AST · строки 853–859

```
855 Возвращает FString::Printf( TEXT( "VertexInstanceID:%s, VertexInstanceAttributes:%s" ), *VertexInstanceID.ToString(), *VertexInstanceAttributes.ToString() )
```

<a id="sym-610616"></a>

## FAttributesForEdge::FAttributesForEdge

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 877 · function

```
FAttributesForEdge::FAttributesForEdge()
```

AST · строки 877–881

```
878 Инициализирует — : EdgeID( 0 ), EdgeAttributes()
880 Пустое тело функции.
```

<a id="sym-610617"></a>

## FAttributesForEdge::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 883 · function

```
FString FAttributesForEdge::ToString() const
```

AST · строки 883–889

```
885 Возвращает FString::Printf( TEXT( "EdgeID:%s, EdgeAttributes:%s" ), *EdgeID.ToString(), *EdgeAttributes.ToString() )
```

<a id="sym-610618"></a>

## FVertexAttributesForPolygonHole::FVertexAttributesForPolygonHole

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 904 · function

```
FVertexAttributesForPolygonHole::FVertexAttributesForPolygonHole()
```

AST · строки 904–907

```
905 Инициализирует — : VertexAttributeList()
906 Пустое тело функции.
```

<a id="sym-610619"></a>

## FVertexAttributesForPolygonHole::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 909 · function

```
FString FVertexAttributesForPolygonHole::ToString() const
```

AST · строки 909–914

```
911 Возвращает FString::Printf( TEXT( "VertexAttributeList:%s" ), *LogHelpers::ArrayToString( VertexAttributeList ) )
```

<a id="sym-610620"></a>

## FVertexAttributesForPolygon::FVertexAttributesForPolygon

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 937 · function

```
FVertexAttributesForPolygon::FVertexAttributesForPolygon()
```

AST · строки 937–942

```
938 Инициализирует — : PolygonID( FPolygonID::Invalid ), PerimeterVertexAttributeLists(), VertexAttributeListsForEachHole()
941 Пустое тело функции.
```

<a id="sym-610621"></a>

## FVertexAttributesForPolygon::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 944 · function

```
FString FVertexAttributesForPolygon::ToString() const
```

AST · строки 944–951

```
946 Возвращает FString::Printf( TEXT( "PolygonID:%s, PerimeterVertexAttributeLists:%s, VertexAttributeListsForEachHole:%s" ), *PolygonID.ToString(), *LogHelpers::ArrayToString( PerimeterVertexAttributeLists ), *LogHelpers::ArrayToString( VertexAttributeListsForEachHole ) )
```

<a id="sym-610622"></a>

## FVertexIndexAndInstanceID::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 968 · function

```
FString FVertexIndexAndInstanceID::ToString() const
```

AST · строки 968–974

```
970 Возвращает FString::Printf( TEXT( "ContourIndex:%d, VertexInstanceIDs:%s" ), ContourIndex, *VertexInstanceID.ToString() )
```

<a id="sym-610623"></a>

## FVertexInstancesForPolygonHole::FVertexInstancesForPolygonHole

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 988 · function

```
FVertexInstancesForPolygonHole::FVertexInstancesForPolygonHole()
```

AST · строки 988–991

```
989 Инициализирует — : VertexIndicesAndInstanceIDs()
990 Пустое тело функции.
```

<a id="sym-610624"></a>

## FVertexInstancesForPolygonHole::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 993 · function

```
FString FVertexInstancesForPolygonHole::ToString() const
```

AST · строки 993–998

```
995 Возвращает FString::Printf( TEXT( "VertexInstanceIDs:%s" ), *LogHelpers::ArrayToString( VertexIndicesAndInstanceIDs ) )
```

<a id="sym-610625"></a>

## FChangeVertexInstancesForPolygon::FChangeVertexInstancesForPolygon

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1020 · function

```
FChangeVertexInstancesForPolygon::FChangeVertexInstancesForPolygon()
```

AST · строки 1020–1025

```
1021 Инициализирует — : PolygonID( FPolygonID::Invalid ), PerimeterVertexIndicesAndInstanceIDs(), VertexIndicesAndInstanceIDsForEachHole()
1024 Пустое тело функции.
```

<a id="sym-610626"></a>

## FChangeVertexInstancesForPolygon::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1027 · function

```
FString FChangeVertexInstancesForPolygon::ToString() const
```

AST · строки 1027–1034

```
1029 Возвращает FString::Printf( TEXT( "PolygonID:%s, PerimeterVertexIndicesAndInstanceIDs:%s, VertexIndicesAndInstanceIDsForEachHole:%s" ), *PolygonID.ToString(), *LogHelpers::ArrayToString( PerimeterVertexIndicesAndInstanceIDs ), *LogHelpers::ArrayToString( VertexIndicesAndInstanceIDsForEachHole ) )
```

<a id="sym-610627"></a>

## FVertexToMove::FVertexToMove

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1090 · function

```
FVertexToMove::FVertexToMove()
```

AST · строки 1090–1094

```
1091 Инициализирует — : VertexID( FVertexID::Invalid ), NewVertexPosition( FVector::ZeroVector )
1093 Пустое тело функции.
```

<a id="sym-610628"></a>

## FVertexToMove::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1096 · function

```
FString FVertexToMove::ToString() const
```

AST · строки 1096–1102

```
1098 Возвращает FString::Printf( TEXT( "VertexID:%s, NewVertexPosition:%s" ), *VertexID.ToString(), *NewVertexPosition.ToString() )
```

<a id="sym-610629"></a>

## FPolygonGroupToCreate::FPolygonGroupToCreate

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1120 · function

```
FPolygonGroupToCreate::FPolygonGroupToCreate()
```

AST · строки 1120–1123

```
1121 Инициализирует — : OriginalPolygonGroupID( FPolygonGroupID::Invalid )
1122 Пустое тело функции.
```

<a id="sym-610630"></a>

## FPolygonGroupToCreate::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1125 · function

```
FString FPolygonGroupToCreate::ToString() const
```

AST · строки 1125–1131

```
1127 Возвращает FString::Printf( TEXT( "PolygonGroupAttributes:%s, OriginalPolygonGroupID:%s" ), *PolygonGroupAttributes.ToString(), *OriginalPolygonGroupID.ToString() )
```

<a id="sym-610631"></a>

## FPolygonGroupForPolygon::FPolygonGroupForPolygon

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1149 · function

```
FPolygonGroupForPolygon::FPolygonGroupForPolygon()
```

AST · строки 1149–1153

```
1150 Инициализирует — : PolygonID( FPolygonID::Invalid ) , PolygonGroupID( FPolygonGroupID::Invalid )
1152 Пустое тело функции.
```

<a id="sym-610632"></a>

## FPolygonGroupForPolygon::ToString

Plugins/Runtime/EditableMesh/Source/EditableMesh/Public/EditableMeshTypes.h, строка 1155 · function

```
FString FPolygonGroupForPolygon::ToString() const
```

AST · строки 1155–1161

```
1157 Возвращает FString::Printf( TEXT( "PolygonID:%s, PolygonGroupID:%s" ), *PolygonID.ToString(), *PolygonGroupID.ToString() )
```

<a id="sym-610633"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FExampleDeviceProfileSelectorModule,ExampleDeviceProfileSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-610634"></a>

## FExampleDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.cpp, строка 10 · function

```
void FExampleDeviceProfileSelectorModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-610635"></a>

## FExampleDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.cpp, строка 15 · function

```
void FExampleDeviceProfileSelectorModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-610636"></a>

## FExampleDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.cpp, строка 20 · function

```
const FString FExampleDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

AST · строки 20–25

```
22 Объявляет — FString ProfileName = FPlatformProperties::PlatformName();
23 Вызывает UE_LOGF(LogInit, Log, "Selected Device Profile: [%ls]", *ProfileName)
24 Возвращает ProfileName
```

<a id="sym-610637"></a>

## FExampleDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.h, строка 16 · prototype

```
const FString FExampleDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

[Разбор связанной реализации](symbols-0611.md#sym-610636)

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-610638"></a>

## FExampleDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.h, строка 21 · prototype

```
void FExampleDeviceProfileSelectorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0611.md#sym-610634)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-610639"></a>

## FExampleDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.h, строка 22 · prototype

```
void FExampleDeviceProfileSelectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0611.md#sym-610635)

<a id="sym-610640"></a>

## FExampleDeviceProfileSelectorModule::~FExampleDeviceProfileSelectorModule

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/Private/ExampleDeviceProfileSelectorModule.h, строка 29 · function

```
FExampleDeviceProfileSelectorModule::~FExampleDeviceProfileSelectorModule()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-610641"></a>

## __anon41c3cb300111::GIsASyncUpdating

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 72 · prototype

```
TAtomic<bool> __anon41c3cb300111::GIsASyncUpdating(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-610642"></a>

## __anon41c3cb300111::ShutdownIntel

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 79 · function

```
bool __anon41c3cb300111::ShutdownIntel()
```

AST · строки 79–117

```
81 Ветка препроцессора — #if WITH_VENDOR_INTEL
82   Если (IntelDevices.Num() > 0)
84     Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
86       Вызывает IntelMetrics[GPUIndex].Empty()
87       Перебор — for (UE::GPUStats::Intel::FIntelMetricsStreamer & MetricsStreamer : IntelMetricsStreamers[GPUIndex])
89         Если (MetricsStreamer.MetricStreamerHandle != nullptr)
91           Вызывает UE::GPUStats::Intel::ShutdownMetricStreamer(MetricsStreamer)
94       Вызывает IntelMetricsStreamers[GPUIndex].Empty()
98   Вызывает IntelMetrics.Empty()
99   Вызывает IntelMetricsStreamers.Empty()
100   Вызывает IntelDevices.Empty()
103   Цикл — for (int32 Index = 0; Index < IntelDrivers.Num(); Index++)
105     Объявляет — UE::GPUStats::Intel::FIntelDriver & Driver = IntelDrivers[Index];
106     Если (Driver.ContextHandle != nullptr)
108       Вызывает UE::GPUStats::Intel::ShutdownDriver(Driver)
112   Вызывает IntelDrivers.Empty()
116 Возвращает true
```

<a id="sym-610643"></a>

## __anon41c3cb300111::QueryGlobalGPUStatistics

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 119 · function

```
bool __anon41c3cb300111::QueryGlobalGPUStatistics(uint32 GPUIndex,float & OutCurrentGPUUtilization,uint64_t & OutCurrentGPUMemoryUsage,float & OutFrequencyScaling)
```

AST · строки 119–168

```
121 Объявляет — bool Result = false;
122 Записывает в OutFrequencyScaling значение OutCurrentGPUUtilization = OutCurrentGPUMemoryUsage = 0
124 Если (IsRHIDeviceNVIDIA())
126   Ветка препроцессора — #if WITH_VENDOR_NVIDIA
127     Объявляет — uint32 MaxClock;
128     Записывает в Result значение Clocker.GetGpuMaxClock(GPUIndex, MaxClock)
129     Если (!Result)
131       Возвращает false
134     Объявляет — uint32 GraphicsMHz, MemoryMHz;
135     Записывает в Result значение Clocker.GetGpuMHz(GPUIndex, GraphicsMHz, MemoryMHz)
136     Если (!Result)
138       Возвращает false
141     Записывает в OutFrequencyScaling значение static_cast<float>(GraphicsMHz)/ static_cast<float>(MaxClock)
143     Объявляет — uint32 CurrentGPUUtilization, CurrentGPUMemoryWrites;
144     Записывает в Result значение Clocker.GetGpuUsage(GPUIndex, CurrentGPUUtilization, CurrentGPUMemoryWrites)
145     Если (!Result)
147       Возвращает false
149     Записывает в OutCurrentGPUUtilization значение CurrentGPUUtilization/100.0f
151     Объявляет — uint64_t TotalMemory, FreeMemory;
152     Записывает в Result значение Clocker.GetGpuMemoryUsage(GPUIndex, TotalMemory, FreeMemory, OutCurrentGPUMemoryUsage)
154     Если (!Result)
156       Возвращает false
160 Если (IsRHIDeviceIntel())
162   Ветка препроцессора — #if WITH_VENDOR_INTEL
163     Записывает в Result значение UE::GPUStats::Intel::CalculateMetrics(IntelDevices[GPUIndex], IntelMetrics[GPUIndex], IntelMetricsStreamers[GPUIndex], OutFrequencyScaling, OutCurrentGPUUtilization, OutCurrentGPUMemoryUsage)
167 Возвращает Result
```

<a id="sym-610644"></a>

## __anon41c3cb300111::QueryCurrentProcessGPUStatistics

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 170 · function

```
bool __anon41c3cb300111::QueryCurrentProcessGPUStatistics(uint32 GPUIndex,float & OutCurrentProcessUtilization,uint64_t & OutCurrentProcessMemoryUsage,uint64_t LastSeenTimestamp,uint64_t & OutLastSeenTimestamp)
```

AST · строки 170–194

```
172 Объявляет — bool Result = false;
174 Объявляет — int32 PID = FPlatformProcess::GetCurrentProcessId();
175 Если (IsRHIDeviceNVIDIA())
177   Ветка препроцессора — #if WITH_VENDOR_NVIDIA
178     Объявляет — uint32 CurrentProcessUtilization;
179     Объявляет — uint32 CurrentProcessMemoryWrites;
181     Записывает в Result значение Clocker.GetGpuProcessMHz(GPUIndex, FPlatformProcess::GetCurrentProcessId(), LastSeenTimestamp, CurrentProcessUtilization, CurrentProcessMemoryWrites, OutLastSeenTimestamp)
182     Если (!Result)
184       Возвращает false
186     Записывает в OutCurrentProcessUtilization значение CurrentProcessUtilization/100.0f
187     Записывает в OutCurrentProcessMemoryUsage значение CurrentProcessMemoryWrites/100.0f
189     Записывает в Result значение Clocker.GetGpuProcessMemoryUsage(GPUIndex, PID, OutCurrentProcessMemoryUsage)
193 Возвращает Result
```

<a id="sym-610645"></a>

## __anon41c3cb300111::UpdateGPUUsageCache

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 196 · function

```
void __anon41c3cb300111::UpdateGPUUsageCache()
```

AST · строки 196–268

```
198 Объявляет — FScopeLock Lock(&MTQueryStatisticsCriticalSection);
200 Если (!GRHISupportsGPUUsage)
202   Завершает вызов без значения
205 Объявляет — const bool bIsPerFrameProcessDataEnabled = CVarPerProcessGPUStatisticsEnable->GetBool();
207 Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
211   Если (GVirtualMGPU && GPUIndex > 0)
213     Записывает в GGPUStatistics[GPUIndex].UsageFractionsCache значение GGPUStatistics[0].UsageFractionsCache
214     Переходит к следующей итерации — continue;
217   Объявляет — float CurrentGPUMhz, CurrentProcessMHz;
218   Записывает в CurrentGPUMhz значение CurrentProcessMHz = 0.0f
219   Объявляет — uint64_t CurrentGPUMemoryUsage, CurrentProcessMemoryUsage;
220   Записывает в CurrentGPUMemoryUsage значение CurrentProcessMemoryUsage = 0
221   Объявляет — float GlobalGPUFrequencyScaling = 0;
222   Объявляет — bool Result = QueryGlobalGPUStatistics(GPUIndex, CurrentGPUMhz, CurrentGPUMemoryUsage, GlobalGPUFrequencyScaling);
223   Если (!Result)
225     Вызывает UE_LOGF(LogRHI, Error, "QueryStatistics failed for the entire GPU%d use", GPUIndex)
226     Переходит к следующей итерации — continue;
229   Объявляет — FRHIGPUUsageFractions NewFractions;
230   Записывает в NewFractions.ClockScaling значение GlobalGPUFrequencyScaling
232   Записывает в NewFractions.ExternalProcessesMHz значение CurrentGPUMhz
233   Записывает в NewFractions.ExternalProcessMemoryUsage значение CurrentGPUMemoryUsage
235   Если (bIsPerFrameProcessDataEnabled && bIsPerProcessDataExpectedToWork)
238     Объявляет — uint64_t LastSeenTimestamp = GGPUStatistics[GPUIndex].LastSeenTimestamp;
239     Записывает в Result значение QueryCurrentProcessGPUStatistics(GPUIndex, CurrentProcessMHz, CurrentProcessMemoryUsage, LastSeenTimestamp, GGPUStatistics[GPUIndex].LastSeenTimestamp)
240     Если (!Result)
243       Переходит к следующей итерации — continue;
247     Обновляет NewFractions.ExternalProcessesMHz операцией -= с CurrentProcessMHz
248     Если (NewFractions.ExternalProcessesMHz < 0.0f)
250       Записывает в NewFractions.ExternalProcessesMHz значение 0.0f
252     Обновляет NewFractions.ExternalProcessMemoryUsage операцией -= с CurrentProcessMemoryUsage
253     Записывает в NewFractions.CurrentProcessMHz значение CurrentProcessMHz
254     Записывает в NewFractions.CurrentProcessMemoryUsage значение CurrentProcessMemoryUsage
258   Если (!bIsPerProcessDataExpectedToWork)
260     Записывает в NewFractions.CurrentProcessMHz значение NewFractions.ExternalProcessesMHz
261     Записывает в NewFractions.CurrentProcessMemoryUsage значение NewFractions.ExternalProcessMemoryUsage
264   Записывает в GGPUStatistics[GPUIndex].UsageFractionsCache значение NewFractions
267 Записывает в GTicksToSkip значение CVarGPUStatisticsSkipFrames.GetValueOnAnyThread()
```

<a id="sym-610646"></a>

## __anon41c3cb300111::FUpdateGPUUsageCacheTask::FUpdateGPUUsageCacheTask

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 274 · prototype

```
__anon41c3cb300111::FUpdateGPUUsageCacheTask::FUpdateGPUUsageCacheTask()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-610647"></a>

## __anon41c3cb300111::FUpdateGPUUsageCacheTask::DoWork

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 276 · function

```
void __anon41c3cb300111::FUpdateGPUUsageCacheTask::DoWork()
```

AST · строки 276–280

```
278 Вызывает UpdateGPUUsageCache()
279 Записывает в GIsASyncUpdating значение false
```

<a id="sym-610648"></a>

## __anon41c3cb300111::FUpdateGPUUsageCacheTask::GetStatId

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 282 · function

```
TStatId __anon41c3cb300111::FUpdateGPUUsageCacheTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FUpdateGPUUsageCacheTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FUpdateGPUUsageCacheTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-610649"></a>

## __anon41c3cb300111::InitGetGPUUsage

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 288 · prototype

```
void __anon41c3cb300111::InitGetGPUUsage()
```

[Разбор связанной реализации](symbols-0611.md#sym-610653)

<a id="sym-610650"></a>

## __anon41c3cb300111::CheckForDelayedInit

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 290 · function

```
void __anon41c3cb300111::CheckForDelayedInit()
```

AST · строки 290–305

```
292 Если (!bAttemptedDelayedInit)
294   Если (NumSecondsElapsed < NumSecondsToWait)
296     Обновляет NumSecondsElapsed операцией += с FApp::GetDeltaTime()
298   Иначе
300     Записывает в bAttemptedDelayedInit значение true
301     Вызывает FCoreDelegates::OnBeginFrame.Remove(DelayedStartHandle)
302     Вызывает InitGetGPUUsage()
```

<a id="sym-610651"></a>

## __anon41c3cb300111::TickGPUUsageCache

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 307 · function

```
void __anon41c3cb300111::TickGPUUsageCache()
```

AST · строки 307–335

```
309 Вызывает check(IsInRenderingThread())
311 Если (!GRHISupportsGPUUsage)
313   Завершает вызов без значения
316 Если (GTicksToSkip > 0)
318   Операция — GTicksToSkip--
319   Завершает вызов без значения
322 Если (GIsASyncUpdating)
326 Иначе
326   Если (CVarGPUStatisticsAsync.GetValueOnRenderThread())
328     Записывает в GIsASyncUpdating значение true
329     Вызывает (new FAutoDeleteAsyncTask<FUpdateGPUUsageCacheTask>())->StartBackgroundTask()
331   Иначе
333     Вызывает UpdateGPUUsageCache()
```

<a id="sym-610652"></a>

## __anon41c3cb300111::GetGPUUsage

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 337 · function

```
FRHIGPUUsageFractions __anon41c3cb300111::GetGPUUsage(uint32 GPUIndex)
```

AST · строки 337–343

```
339 Вызывает check(GRHISupportsGPUUsage)
340 Вызывает check(GPUIndex < GNumExplicitGPUsForRendering)
341 Вызывает check(IsInGameThread() || IsInRenderingThread())
342 Возвращает GGPUStatistics[GPUIndex].UsageFractionsCache
```

<a id="sym-610653"></a>

## __anon41c3cb300111::InitGetGPUUsage

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 345 · function

```
void __anon41c3cb300111::InitGetGPUUsage()
```

AST · строки 345–493

```
347 Вызывает check(IsInGameThread())
348 Вызывает FlushRenderingCommands()
350 Вызывает check(GDynamicRHI)
353 Если (GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Null)
355   Вызывает UE_LOGF(LogRHI, Display, "FExternalGPUStatistics disabled due to null RHI.")
356   Завершает вызов без значения
359 Если (IsRunningCommandlet())
361   Вызывает UE_LOGF(LogRHI, Display, "FExternalGPUStatistics doesn't matter in any commandlets.")
362   Завершает вызов без значения
365 Объявляет — static bool bAllowSoftwareRendering = FParse::Param(FCommandLine::Get(), TEXT("AllowSoftwareRendering"));
366 Если (bAllowSoftwareRendering)
368   Вызывает UE_LOGF(LogRHI, Display, "FExternalGPUStatistics is not supported with software rendering.")
369   Завершает вызов без значения
375 Если (IsRHIDeviceNVIDIA())
377   Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
381   Записывает в bIsPerProcessDataExpectedToWork значение true
383 Иначе
383   Если (IsRHIDeviceAMD())
385     Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
390   Иначе
390     Если (IsRHIDeviceIntel())
392       Ветка препроцессора — #if WITH_VENDOR_INTEL
393         Объявляет — using namespace UE::GPUStats::Intel;
396         Если (!GetDrivers(IntelDrivers))
398           Вызывает UE_LOGF(LogRHI, Error, "Failed to initialize Intel Level Zero API!")
399           Вызывает ShutdownIntel()
400           Завершает вызов без значения
404         Цикл — for (int32 Index = 0; Index < IntelDrivers.Num(); Index++)
406           Если (!GetDevicesForDriver(IntelDrivers[Index],IntelDevices))
408             Вызывает UE_LOGF(LogRHI, Error, "Failed to initialize devices for driver %u!", Index)
409             Вызывает ShutdownIntel()
410             Завершает вызов без значения
414         Если (GNumExplicitGPUsForRendering > static_cast<uint32>(IntelDevices.Num()))
416           Вызывает UE_LOGF(LogRHI, Error, "Discovered %u GPUs that can render, expected at least %u", IntelDevices.Num(), GNumExplicitGPUsForRendering)
417           Вызывает ShutdownIntel()
418           Завершает вызов без значения
422         Вызывает IntelMetrics.Reserve(GNumExplicitGPUsForRendering)
423         Вызывает IntelMetricsStreamers.Reserve(GNumExplicitGPUsForRendering)
426         Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
428           Объявляет — FIntelDevice & Device = IntelDevices[GPUIndex];
429           Вызывает IntelMetrics.Add(TArray<zet_metric_group_handle_t>())
430           Вызывает IntelMetricsStreamers.Add(TArray<FIntelMetricsStreamer>())
432           Если (!SetupMetricsForDevice(Device, IntelMetrics[GPUIndex]))
434             Вызывает UE_LOGF(LogRHI, Error, "Failed to setup metrics for GPU %u", GPUIndex)
435             Вызывает ShutdownIntel()
436             Завершает вызов без значения
439           Если (zetContextActivateMetricGroups(Device.Driver.ContextHandle, Device.DeviceHandle, IntelMetrics[GPUIndex].Num(), IntelMetrics[GPUIndex].GetData()) != ZE_RESULT_SUCCESS)
441             Вызывает UE_LOGF(LogRHI,Error, "Could not activate metrics for GPU %u", GPUIndex)
442             Вызывает ShutdownIntel()
443             Завершает вызов без значения
447           Вызывает IntelMetricsStreamers[GPUIndex].SetNum(IntelMetrics[GPUIndex].Num())
449           Если (!SetupMetricsStreamersForDevice(Device, IntelMetrics[GPUIndex], IntelMetricsStreamers[GPUIndex]))
451             Вызывает UE_LOGF(LogRHI, Error, "Failed to setup metrics streamers for GPU %u", GPUIndex)
452             Вызывает ShutdownIntel()
453             Завершает вызов без значения
458     Иначе
460       Вызывает UE_LOGF(LogRHI, Error, "FExternalGPUStatistics could not be initialized on unsupported vendor!")
461       Завершает вызов без значения
464 Объявляет — FScopeLock Lock(&MTQueryStatisticsCriticalSection);
467 Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
469   Объявляет — float CurrentGPUMHz, CurrentProcessMHz;
470   Объявляет — uint64_t CurrentGPUMemoryUsage, CurrentProcessMemoryUsage;
471   Объявляет — float GPUFrequencyScaling;
472   Если (!QueryGlobalGPUStatistics(GPUIndex, CurrentGPUMHz, CurrentGPUMemoryUsage, GPUFrequencyScaling))
474     Вызывает UE_LOGF(LogRHI, Error, "QueryStatistics failed for the entire GPU%d use", GPUIndex)
475     Завершает вызов без значения
479   Если (CVarPerProcessGPUStatisticsEnable.GetValueOnAnyThread() && bIsPerProcessDataExpectedToWork)
481     Объявляет — uint64_t LasSeenTimeStamp = 0;
482     Если (!QueryCurrentProcessGPUStatistics(GPUIndex, CurrentProcessMHz, CurrentProcessMemoryUsage, 0, LasSeenTimeStamp))
484       Вызывает UE_LOGF(LogRHI, Error, "QueryStatistics failed for the current process use of GPU%d", GPUIndex)
485       Завершает вызов без значения
490 Записывает в RHIGetGPUUsage значение &GetGPUUsage
491 Записывает в GRHISupportsGPUUsage значение true
492 Вызывает UE_LOGF(LogRHI, Display, "ExternalGPUStatistics module fully operational")
```

<a id="sym-610654"></a>

## __anon41c3cb300111::ShutdownGetGPUUsage

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 496 · function

```
void __anon41c3cb300111::ShutdownGetGPUUsage()
```

AST · строки 496–518

```
498 Вызывает check(IsInGameThread())
499 Если (!GRHISupportsGPUUsage)
501   Завершает вызов без значения
504 Если (IsRHIDeviceIntel())
506   Ветка препроцессора — #if WITH_VENDOR_INTEL
507     Вызывает ShutdownIntel()
511 Вызывает FlushRenderingCommands()
513 Объявляет — FScopeLock Lock(&MTQueryStatisticsCriticalSection);
515 Записывает в GRHISupportsGPUUsage значение false
516 Записывает в RHIGetGPUUsage значение nullptr
517 Вызывает UE_LOGF(LogRHI, Display, "ExternalGPUStatistics module is no longer operational")
```

<a id="sym-610655"></a>

## __anon41c3cb300111::OnChangeGPUStatisticsEnable

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 520 · function

```
void __anon41c3cb300111::OnChangeGPUStatisticsEnable(IConsoleVariable * CVar)
```

AST · строки 520–536

```
522 Вызывает check(IsInGameThread())
523 Объявляет — bool bDesireEnabled = CVar->GetInt() != 0;
525 Если (bDesireEnabled != GRHISupportsGPUUsage)
527   Если (bDesireEnabled)
529     Вызывает InitGetGPUUsage()
531   Иначе
533     Вызывает ShutdownGetGPUUsage()
```

<a id="sym-610656"></a>

## __anon41c3cb300111::InitExternalGPUStatisticsModule

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 538 · function

```
void __anon41c3cb300111::InitExternalGPUStatisticsModule()
```

AST · строки 538–553

```
540 Если (CVarGPUStatisticsEnable.GetValueOnGameThread() != 0)
543   Записывает в bAttemptedDelayedInit значение false
545 Иначе
547   Вызывает UE_LOGF(LogRHI, Display, "FExternalGPUStatistics has been disabled with r.GPUStatistics=0")
550 Записывает в DelayedStartHandle значение FCoreDelegates::OnBeginFrame.AddStatic(CheckForDelayedInit)
551 Вызывает FCoreDelegates::OnBeginFrameRT.AddStatic(TickGPUUsageCache)
552 Вызывает CVarGPUStatisticsEnable.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeGPUStatisticsEnable))
```

<a id="sym-610657"></a>

## FExternalGPUStatistics::StartupModule

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 561 · function

```
void FExternalGPUStatistics::StartupModule()
```

Передаёт управление InitExternalGPUStatisticsModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает InitExternalGPUStatisticsModule()
```

<a id="sym-610658"></a>

## FExternalGPUStatistics::ShutdownModule

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 566 · function

```
void FExternalGPUStatistics::ShutdownModule()
```

AST · строки 566–569

```
567 Пустое тело функции.
```

<a id="sym-610659"></a>

## FExternalGPUStatisticsModuleInit::FExternalGPUStatisticsModuleInit

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/ExternalGPUStatistics.cpp, строка 580 · function

```
FExternalGPUStatisticsModuleInit::FExternalGPUStatisticsModuleInit()
```

AST · строки 580–583

```
582 Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(&InitExternalGPUStatisticsModule)
```

<a id="sym-610660"></a>

## UE::GPUStats::Intel::GetDrivers

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 36 · function

```
bool UE::GPUStats::Intel::GetDrivers(TArray<FIntelDriver> & Drivers)
```

AST · строки 36–78

```
38 Объявляет — uint32 DriverCount = 0;
40 Объявляет — ze_init_driver_type_desc_t DriverTypeDesc = {};
41 Записывает в DriverTypeDesc.stype значение ZE_STRUCTURE_TYPE_INIT_DRIVER_TYPE_DESC
42 Записывает в DriverTypeDesc.flags значение ZE_INIT_DRIVER_TYPE_FLAG_GPU
43 Записывает в DriverTypeDesc.pNext значение nullptr
46 Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("ZET_ENABLE_METRICS"), TEXT("1"))
48 Объявляет — ze_result_t Result = zeInitDrivers(&DriverCount, nullptr, &DriverTypeDesc);
49 Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not initialize Level Zero!")
52 Объявляет — TArray<ze_driver_handle_t> TempDrivers;
53 Вызывает TempDrivers.SetNum(DriverCount)
54 Записывает в Result значение zeInitDrivers(&DriverCount, TempDrivers.GetData(), &DriverTypeDesc)
55 Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get drivers from Level Zero!")
59 Цикл — for (int32 DriverIndex = 0; DriverIndex < TempDrivers.Num(); DriverIndex++)
61   Объявляет — ze_driver_handle_t Driver = TempDrivers[DriverIndex];
62   Объявляет — ze_context_desc_t ContextDesc = {};
63   Записывает в ContextDesc.stype значение ZE_STRUCTURE_TYPE_CONTEXT_DESC
64   Записывает в ContextDesc.pNext значение nullptr
65   Объявляет — zet_context_handle_t Context;
67   Записывает в Result значение zeContextCreate(Driver, &ContextDesc, &Context)
68   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not create context for driver index: %u!", DriverIndex)
70   Объявляет — FIntelDriver Info = {};
71   Записывает в Info.DriverHandle значение Driver
72   Записывает в Info.ContextHandle значение Context
74   Вызывает Drivers.Add(Info)
77 Возвращает true
```

<a id="sym-610661"></a>

## UE::GPUStats::Intel::GetDevicesForDriver

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 80 · function

```
bool UE::GPUStats::Intel::GetDevicesForDriver(const FIntelDriver Driver,TArray<FIntelDevice> & Devices)
```

AST · строки 80–112

```
82 Объявляет — uint32_t DeviceCount = 0;
84 Объявляет — ze_result_t Result = zeDeviceGet(Driver.DriverHandle, &DeviceCount, nullptr);
85 Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get number of devices for driver!")
87 Объявляет — TArray<ze_device_handle_t> TempDevices;
88 Вызывает TempDevices.SetNum(DeviceCount)
90 Записывает в Result значение zeDeviceGet(Driver.DriverHandle, &DeviceCount, TempDevices.GetData())
91 Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get handles to devices for driver!")
93 Цикл — for (uint32 DeviceIndex = 0; DeviceIndex < DeviceCount; DeviceIndex++)
95   Объявляет — ze_device_handle_t Device = TempDevices[DeviceIndex];
96   Объявляет — ze_device_properties_t DeviceProperties = {};
97   Записывает в DeviceProperties.stype значение ZE_STRUCTURE_TYPE_DEVICE_PROPERTIES
98   Записывает в Result значение zeDeviceGetProperties(Device, &DeviceProperties)
99   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get properties of device %u for driver!", DeviceIndex)
101   Если (Device && DeviceProperties.type == ZE_DEVICE_TYPE_GPU)
103     Объявляет — FIntelDevice IntelDeviceInfo = {};
104     Записывает в IntelDeviceInfo.Driver значение Driver
105     Записывает в IntelDeviceInfo.DeviceHandle значение Device
106     Записывает в IntelDeviceInfo.CoreClockRate значение DeviceProperties.coreClockRate
107     Вызывает Devices.Add(IntelDeviceInfo)
111 Возвращает true
```

<a id="sym-610662"></a>

## UE::GPUStats::Intel::SetupMetricsForDevice

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 114 · function

```
bool UE::GPUStats::Intel::SetupMetricsForDevice(const FIntelDevice & Device,TArray<zet_metric_group_handle_t> & MetricsForDevice)
```

AST · строки 114–155

```
116 Объявляет — constexpr zet_metric_group_sampling_type_flag_t SamplingType = ZET_METRIC_GROUP_SAMPLING_TYPE_FLAG_TIME_BASED;
118 Объявляет — uint32 MetricGroupCount = 0;
119 Объявляет — ze_result_t Result = zetMetricGroupGet(Device.DeviceHandle, &MetricGroupCount, nullptr);
120 Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get number of metrics for device!")
122 Объявляет — TArray<zet_metric_group_handle_t> MetricGroups;
123 Вызывает MetricGroups.SetNum(MetricGroupCount)
125 Записывает в Result значение zetMetricGroupGet(Device.DeviceHandle, &MetricGroupCount, MetricGroups.GetData())
126 Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get metrics group handles for device!")
129 Цикл — for(uint32 Index = 0; Index < MetricGroupCount; Index++)
132   Объявляет — zet_metric_group_properties_t MetricGroupProperties {};
133   Записывает в MetricGroupProperties.stype значение ZET_STRUCTURE_TYPE_METRIC_GROUP_PROPERTIES
134   Записывает в Result значение zetMetricGroupGetProperties(MetricGroups[Index], &MetricGroupProperties)
135   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get metrics group properties for index %u on device!", Index)
137   Объявляет — FString MetricGroupName = StringCast<TCHAR>(MetricGroupProperties.name).Get();
139   Вызывает UE_LOGF(LogRHI, Log, "Found metric group \"%ls\" for device", *MetricGroupName)
143   Если ((MetricGroupProperties.samplingType & SamplingType) == SamplingType && (strcmp(RENDER_BASIC, MetricGroupProperties.name) == 0))
149     Вызывает MetricsForDevice.Add(MetricGroups[Index])
150     Выходит из ближайшего цикла или switch — break;
154 Возвращает true
```

<a id="sym-610663"></a>

## UE::GPUStats::Intel::SetupMetricsStreamersForDevice

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 157 · function

```
bool UE::GPUStats::Intel::SetupMetricsStreamersForDevice(const FIntelDevice & Device,TArray<zet_metric_group_handle_t> & MetricsForDevice,TArray<FIntelMetricsStreamer> & MetricsStreamersForDevice)
```

AST · строки 157–229

```
159 Объявляет — zet_metric_streamer_desc_t StreamerDesc = {};
160 Записывает в StreamerDesc.samplingPeriod значение 1000000
161 Записывает в StreamerDesc.notifyEveryNReports значение 32768
162 Записывает в StreamerDesc.pNext значение nullptr
165 Цикл — for (int32 GroupIndex = 0; GroupIndex < MetricsForDevice.Num(); GroupIndex++)
167   Объявляет — zet_metric_group_handle_t MetricGroup = MetricsForDevice[GroupIndex];
168   Объявляет — zet_metric_streamer_handle_t Streamer = nullptr;
169   Объявляет — ze_result_t Result = zetMetricStreamerOpen(Device.Driver.ContextHandle, Device.DeviceHandle, MetricGroup, &StreamerDesc, nullptr, &Streamer);
170   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not open metrics streamer for metrics group %u on device!", GroupIndex)
172   Объявляет — uint32 NumMetricsInGroup = 0;
173   Записывает в Result значение zetMetricGet(MetricGroup, &NumMetricsInGroup, nullptr)
174   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get number of metrics in group %u on device!", GroupIndex)
176   Объявляет — FIntelMetricsStreamer & MetricsStreamer = MetricsStreamersForDevice[GroupIndex];
177   Записывает в MetricsStreamer.MetricStreamerHandle значение Streamer
178   Записывает в MetricsStreamer.NumMetrics значение NumMetricsInGroup
181   Объявляет — TArray<zet_metric_handle_t> MetricsInGroup;
182   Вызывает MetricsInGroup.SetNum(NumMetricsInGroup)
183   Записывает в Result значение zetMetricGet(MetricGroup, &NumMetricsInGroup, MetricsInGroup.GetData())
184   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get all metrics in group %u on device!", GroupIndex)
187   Цикл — for (uint8 MetricToLookForIndex = 0; MetricToLookForIndex < MAX_METRICS; MetricToLookForIndex++)
189     Записывает в MetricsStreamer.MetricIndices[MetricToLookForIndex] значение -1
193   Объявляет — uint32 NumMetricsToLookFor = MAX_METRICS;
195   Цикл — for (uint32 MetricIndex = 0; MetricIndex < NumMetricsInGroup; MetricIndex++)
197     Объявляет — zet_metric_properties_t MetricProperties = {};
198     Записывает в Result значение zetMetricGetProperties(MetricsInGroup[MetricIndex], &MetricProperties)
199     Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Could not get properties for metric %u in group %u on device!", MetricIndex, GroupIndex)
201     Вызывает UE_LOGF(LogRHI, Log, "Found metric property: %ls", ANSI_TO_TCHAR(MetricProperties.name))
204     Цикл — for (uint8 MetricToLookForIndex = 0; MetricToLookForIndex < MAX_METRICS; MetricToLookForIndex++)
206       Если (strncmp(MetricProperties.name, INTEL_METRICS_STRINGS[MetricToLookForIndex], strlen(INTEL_METRICS_STRINGS[MetricToLookForIndex])) == 0)
208         Операция — NumMetricsToLookFor--
209         Записывает в MetricsStreamer.MetricIndices[MetricToLookForIndex] значение MetricIndex
210         Выходит из ближайшего цикла или switch — break;
215     Если (NumMetricsToLookFor == 0)
217       Выходит из ближайшего цикла или switch — break;
221   Если (NumMetricsToLookFor > 0)
223     Вызывает UE_LOGF(LogRHI, Log, "Could not find all metrics required for gathering data in metrics group %u on device!", GroupIndex)
224     Возвращает true
228 Возвращает true
```

<a id="sym-610664"></a>

## UE::GPUStats::Intel::CalculateMetrics

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 231 · function

```
bool UE::GPUStats::Intel::CalculateMetrics(const FIntelDevice & Device,const TArray<zet_metric_group_handle_t> & Metrics,TArray<FIntelMetricsStreamer> & MetricsStreamers,float & OutFrequencyScaling,float & OutCurrentGPUUtilization,uint64_t & OutCurrentGPUMemoryUsage)
```

AST · строки 231–362

```
233 Цикл — for (int32 Index = 0; Index < Metrics.Num(); Index++)
235   Объявляет — ze_result_t IntelResult;
237   Объявляет — zet_metric_group_handle_t MetricGroup = Metrics[Index];
238   Объявляет — FIntelMetricsStreamer & MetricsStreamer = MetricsStreamers[Index];
240   Объявляет — size_t RawDataSize = 0;
242   Записывает в IntelResult значение zetMetricStreamerReadData(MetricsStreamer.MetricStreamerHandle, UINT32_MAX, &RawDataSize, nullptr)
244   Если (IntelResult == ZE_RESULT_NOT_READY || RawDataSize == 0)
246     Возвращает true
249   Если (IntelResult != ZE_RESULT_SUCCESS)
251     Вызывает UE_LOGF(LogRHI, Error, "Failed to get size of raw data for streamer %u!", Index)
252     Возвращает false
254   Вызывает MetricsStreamer.RawData.SetNum(RawDataSize)
256   Записывает в IntelResult значение zetMetricStreamerReadData(MetricsStreamer.MetricStreamerHandle, RawDataSize, &RawDataSize, MetricsStreamer.RawData.GetData())
257   Если (IntelResult == ZE_RESULT_NOT_READY)
259     Возвращает true
262   Если (IntelResult != ZE_RESULT_SUCCESS)
264     Вызывает UE_LOGF(LogRHI, Error, "Failed to get actual raw data for streamer %u!", Index)
265     Возвращает false
268   Объявляет — uint32 NumMetrics = 0;
269   Записывает в IntelResult значение zetMetricGroupCalculateMetricValues(MetricGroup, ZET_METRIC_GROUP_CALCULATION_TYPE_METRIC_VALUES, RawDataSize, MetricsStreamer.RawData.GetData(), &NumMetrics, nullptr)
270   Если (IntelResult == ZE_RESULT_NOT_READY)
272     Возвращает true
275   Если (IntelResult != ZE_RESULT_SUCCESS)
277     Вызывает UE_LOGF(LogRHI, Error, "Failed to get number of calculated metrics for streamer %u!", Index)
278     Возвращает false
281   Вызывает MetricsStreamer.CollectedMetrics.SetNum(NumMetrics)
282   Записывает в IntelResult значение zetMetricGroupCalculateMetricValues(MetricGroup, ZET_METRIC_GROUP_CALCULATION_TYPE_METRIC_VALUES, RawDataSize, MetricsStreamer.RawData.GetData(), &NumMetrics, MetricsStreamer.CollectedMetrics.GetData())
283   Если (IntelResult == ZE_RESULT_NOT_READY)
285     Возвращает true
288   Если (IntelResult != ZE_RESULT_SUCCESS)
290     Вызывает UE_LOGF(LogRHI, Error, "Failed to get calculated metrics for index %u", Index)
291     Возвращает false
294   Объявляет — uint64 AverageClockFrequencyAccumulated = 0;
295   Объявляет — float UtilizationAccumulated = 0.0f;
298   Объявляет — const uint32 NumReports = NumMetrics / MetricsStreamer.NumMetrics;
299   Цикл — for( uint32 Report = 0; Report < NumReports; Report++ )
301     Цикл — for( uint32 Metric = 0; Metric < MetricsStreamer.NumMetrics; Metric++ )
303       Объявляет — zet_typed_value_t Data = MetricsStreamer.CollectedMetrics[Report * MetricsStreamer.NumMetrics + Metric];
304       Если (Metric == MetricsStreamer.MetricIndices[AvgGpuCoreFrequencyMHz])
307         Выбор ветви — switch (Data.type)
309           Ветка ZET_VALUE_TYPE_UINT64
311             Обновляет AverageClockFrequencyAccumulated операцией += с Data.value.ui64
312             Выходит из ближайшего цикла или switch — break;
314           Ветка default
315             Выходит из ближайшего цикла или switch — break;
318       Иначе
318         Если (Metric == MetricsStreamer.MetricIndices[GpuBusy])
320           Выбор ветви — switch (Data.type)
322             Ветка ZET_VALUE_TYPE_FLOAT32
324               Обновляет UtilizationAccumulated операцией += с Data.value.fp32
325               Выходит из ближайшего цикла или switch — break;
327             Ветка default
328               Выходит из ближайшего цикла или switch — break;
331         Иначе
331           Если (Metric == MetricsStreamer.MetricIndices[SlmBytesWritten])
335             Выбор ветви — switch (Data.type)
337               Ветка ZET_VALUE_TYPE_UINT32
339                 Записывает в OutCurrentGPUMemoryUsage значение Data.value.ui32
340                 Выходит из ближайшего цикла или switch — break;
342               Ветка ZET_VALUE_TYPE_UINT64
344                 Записывает в OutCurrentGPUMemoryUsage значение Data.value.ui64
345                 Выходит из ближайшего цикла или switch — break;
347               Ветка default
348                 Выходит из ближайшего цикла или switch — break;
355   Объявляет — float AverageClockFrequency = static_cast<float>(AverageClockFrequencyAccumulated) / NumReports;
356   Записывает в OutFrequencyScaling значение AverageClockFrequency / Device.CoreClockRate
358   Записывает в OutCurrentGPUUtilization значение UtilizationAccumulated / (100*NumReports)
361 Возвращает true
```

<a id="sym-610665"></a>

## UE::GPUStats::Intel::ShutdownMetricStreamer

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 364 · function

```
bool UE::GPUStats::Intel::ShutdownMetricStreamer(FIntelMetricsStreamer & MetricsStreamer)
```

AST · строки 364–373

```
366 Если (MetricsStreamer.MetricStreamerHandle != nullptr)
369   Вызывает zetMetricStreamerClose(MetricsStreamer.MetricStreamerHandle)
372 Возвращает true
```

<a id="sym-610666"></a>

## UE::GPUStats::Intel::ShutdownDriver

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.cpp, строка 375 · function

```
bool UE::GPUStats::Intel::ShutdownDriver(FIntelDriver & Driver)
```

AST · строки 375–386

```
377 Если (Driver.ContextHandle != nullptr)
379   Объявляет — ze_result_t Result = zeContextDestroy(Driver.ContextHandle);
380   Вызывает INTEL_RETURN_FALSE_IF_NOT_SUCCESS(Result, "Failed to destroy driver!")
381   Записывает в Driver.ContextHandle значение nullptr
382   Записывает в Driver.DriverHandle значение nullptr
385 Возвращает true
```

<a id="sym-610667"></a>

## UE::GPUStats::Intel::GetDrivers

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 54 · prototype

```
bool UE::GPUStats::Intel::GetDrivers(TArray<FIntelDriver> & Drivers)
```

[Разбор связанной реализации](symbols-0611.md#sym-610660)

<a id="sym-610668"></a>

## UE::GPUStats::Intel::GetDevicesForDriver

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 55 · prototype

```
bool UE::GPUStats::Intel::GetDevicesForDriver(const FIntelDriver Driver,TArray<FIntelDevice> & Devices)
```

[Разбор связанной реализации](symbols-0611.md#sym-610661)

<a id="sym-610669"></a>

## UE::GPUStats::Intel::SetupMetricsForDevice

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 56 · prototype

```
bool UE::GPUStats::Intel::SetupMetricsForDevice(const FIntelDevice & Device,TArray<zet_metric_group_handle_t> & MetricsForDevice)
```

[Разбор связанной реализации](symbols-0611.md#sym-610662)

<a id="sym-610670"></a>

## UE::GPUStats::Intel::SetupMetricsStreamersForDevice

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 57 · prototype

```
bool UE::GPUStats::Intel::SetupMetricsStreamersForDevice(const FIntelDevice & Device,TArray<zet_metric_group_handle_t> & MetricsForDevice,TArray<FIntelMetricsStreamer> & MetricsStreamersForDevice)
```

[Разбор связанной реализации](symbols-0611.md#sym-610663)

<a id="sym-610671"></a>

## UE::GPUStats::Intel::CalculateMetrics

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 58 · prototype

```
bool UE::GPUStats::Intel::CalculateMetrics(const FIntelDevice & Device,const TArray<zet_metric_group_handle_t> & Metrics,TArray<FIntelMetricsStreamer> & MetricsStreamers,float & OutFrequencyScaling,float & OutCurrentGPUUtilization,uint64_t & OutCurrentGPUMemoryUsage)
```

[Разбор связанной реализации](symbols-0611.md#sym-610664)

<a id="sym-610672"></a>

## UE::GPUStats::Intel::ShutdownMetricStreamer

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 60 · prototype

```
bool UE::GPUStats::Intel::ShutdownMetricStreamer(FIntelMetricsStreamer & MetricsStreamer)
```

[Разбор связанной реализации](symbols-0611.md#sym-610665)

Комментарий исходника

```
Only these two have Level Zero API functions that special attention, the Metric Streamer may not even need it
```

<a id="sym-610673"></a>

## UE::GPUStats::Intel::ShutdownDriver

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Private/Vendors/Intel.h, строка 61 · prototype

```
bool UE::GPUStats::Intel::ShutdownDriver(FIntelDriver & Driver)
```

[Разбор связанной реализации](symbols-0611.md#sym-610666)

<a id="sym-610674"></a>

## IExternalGPUStatistics::Get

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Public/IExternalGPUStatistics.h, строка 25 · function

```
IExternalGPUStatistics & IExternalGPUStatistics::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IExternalGPUStatistics >("ExternalGPUStatistics")
```

<a id="sym-610675"></a>

## IExternalGPUStatistics::IsAvailable

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/Public/IExternalGPUStatistics.h, строка 35 · function

```
bool IExternalGPUStatistics::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded("ExternalGPUStatistics")
```

<a id="sym-610676"></a>

## FFirebaseIOSNotifications::SetFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 112 · prototype

```
FFirebaseIOSNotifications::SetFirebaseToken(Token)
```

Реализация для этой записи пока не установлена.

<a id="sym-610677"></a>

## FFirebaseIOSNotifications::SetFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 139 · prototype

```
FFirebaseIOSNotifications::SetFirebaseToken(Token)
```

Реализация для этой записи пока не установлена.

<a id="sym-610678"></a>

## FFirebaseIOSNotifications::ConfigureFirebase

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 166 · function

```
@end void FFirebaseIOSNotifications::ConfigureFirebase()
```

AST с фрагментами · строки 166–172

```
168 Если (!IsConfigured())
170   Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] ConfigureFirebase]
170   Операция — ;
```

<a id="sym-610679"></a>

## FFirebaseIOSNotifications::ConfigureFirebaseWithCustomFile

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 174 · function

```
void FFirebaseIOSNotifications::ConfigureFirebaseWithCustomFile(const FString & FileName)
```

AST с фрагментами · строки 174–187

```
176 Если (IsConfigured())
178   Вызывает UE_LOGF(LogFirebase, Warning, "Failed to configure Firebase with custom file. Firebase is already configured!")
179   Завершает вызов без значения
182 Объявляет — FString Name = FPaths::GetBaseFilename(FileName);
183 Объявляет — FString Extension = FPaths::GetExtension(FileName);
184 Объявляет — CFStringRef NameStr = FPlatformString::TCHARToCFString(*Name);
185 Объявляет — CFStringRef ExtensionStr = FPlatformString::TCHARToCFString(*Extension);
186 Операция — [[IOSAppDelegate GetDelegate] ConfigureFirebaseWithCustomFile:(NSString*)NameStr fileExtension:(NSString*)ExtensionStr];
```

<a id="sym-610680"></a>

## FFirebaseIOSNotifications::Initialize

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 189 · function

```
void FFirebaseIOSNotifications::Initialize(uint64 TokenQueryTimeoutNanoseconds,bool bEnableAnalytics)
```

AST с фрагментами · строки 189–206

```
191 Если (!IsConfigured())
193   Вызывает ConfigureFirebase()
196 Если (!bIsInitialized)
198   Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] SetupFirebase:bEnableAnalytics]
198   Операция — ;
199   Записывает в bIsInitialized значение true
201 Иначе
204   Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] ScheduleFirebaseTokenUpdate]
204   Операция — ;
```

<a id="sym-610681"></a>

## FFirebaseIOSNotifications::SetFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 208 · function

```
void FFirebaseIOSNotifications::SetFirebaseToken(FString Token)
```

AST файла с фрагментами · строки 208–237

```
210 Фрагмент с неоднозначным синтаксисом — @
210 Вызывает synchronized ([IOSAppDelegate GetDelegate]) { if (IFirebaseModuleInterface::Get().OnTokenUpdate.IsBound()) { FFunctionGraphTask::CreateAndDispatchWhenReady([OldToken = IOSFirebaseToken, NewToken = Token]() { IFirebaseModuleInterface::Get().OnTokenUpdate.Broadcast(OldToken, NewToken); }, TStatId(), NULL, ENamedThreads::GameThread); } IOSFirebaseToken = Token; } } FString FFirebaseIOSNotifications::GetFirebaseToken()
225 Объявляет — FString Token;
226 Фрагмент с неоднозначным синтаксисом — @
226 Операция — synchronized
234 Объявляет — void FFirebaseIOSNotifications::EnableFirebaseAutoInit() { [FIRMessaging messaging].autoInitEnabled = YES;
```

<a id="sym-610682"></a>

## FFirebaseIOSNotifications::SetFirebaseToken::__anon9b1f2ef40102

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 215 · function

```
FFirebaseIOSNotifications::SetFirebaseToken::__anon9b1f2ef40102()
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [OldToken = IOSFirebaseToken, NewToken = Token]
216 Вызывает IFirebaseModuleInterface::Get().OnTokenUpdate.Broadcast(OldToken, NewToken)
```

<a id="sym-610683"></a>

## FFirebaseIOSNotifications::GetFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 223 · function

```
FString FFirebaseIOSNotifications::GetFirebaseToken()
```

AST с фрагментами · строки 223–232

```
225 Объявляет — FString Token;
226 Фрагмент с неоднозначным синтаксисом — @
226 Операция — synchronized
```

<a id="sym-610684"></a>

## FFirebaseIOSNotifications::EnableFirebaseAutoInit

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 234 · function

```
void FFirebaseIOSNotifications::EnableFirebaseAutoInit()
```

AST с фрагментами · строки 234–237

```
236 Фрагмент с неоднозначным синтаксисом — [FIRMessaging messaging].autoInitEnabled = YES
236 Операция — ;
```

<a id="sym-610685"></a>

## FFirebaseIOSNotifications::IsConfigured

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 239 · function

```
bool FFirebaseIOSNotifications::IsConfigured()
```

AST с фрагментами · строки 239–242

```
241 Возвращает [[FIRApp allApps] count] != 0
```

<a id="sym-610686"></a>

## FFirebaseIOSNotifications::DeleteFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 244 · function

```
void FFirebaseIOSNotifications::DeleteFirebaseToken()
```

AST с фрагментами · строки 244–261

```
246 Если (!IsConfigured())
248   Вызывает UE_LOGF(LogFirebase, Warning, "Trying to delete Firebase token, but Firebase is not configured.")
252 Операция — [[NSUserDefaults standardUserDefaults] removeObjectForKey:KEY_FIREBASE_TOKEN]; [[NSUserDefaults standardUserDefaults] synchronize]; [[FIRMessaging messaging] deleteTokenWithCompletion:^(NSError *error) { #if !UE_BUILD_SHIPPING NSLog(@"Error when deleting Firebase token: %@", error);
259 Операция — #endif
```

<a id="sym-610687"></a>

## FFirebaseIOSNotifications::OnAPNSTokenReceived

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.cpp, строка 263 · function

```
void FFirebaseIOSNotifications::OnAPNSTokenReceived(TArrayView<uint8> Token)
```

AST с фрагментами · строки 263–273

```
265 Объявляет — NSData* apnsToken = Token.IsEmpty() ? nil : [NSData dataWithBytes:Token.GetData()
265 Операция — length:Token.Num()];
267 Если (apnsToken != nil)
269   Фрагмент с неоднозначным синтаксисом — [[FIRMessaging messaging] setAPNSToken:apnsToken]
269   Операция — ;
272 Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] ScheduleFirebaseTokenUpdate]
272 Операция — ;
```

<a id="sym-610688"></a>

## FFirebaseIOSNotifications::IsConfigured

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 20 · prototype

```
bool FFirebaseIOSNotifications::IsConfigured()
```

[Разбор связанной реализации](symbols-0611.md#sym-610685)

<a id="sym-610689"></a>

## FFirebaseIOSNotifications::ConfigureFirebase

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 23 · prototype

```
void FFirebaseIOSNotifications::ConfigureFirebase()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-0611.md#sym-610680)

<a id="sym-610690"></a>

## FFirebaseIOSNotifications::ConfigureFirebaseWithCustomFile

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 24 · prototype

```
void FFirebaseIOSNotifications::ConfigureFirebaseWithCustomFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0611.md#sym-610679)

<a id="sym-610691"></a>

## FFirebaseIOSNotifications::EnableFirebaseAutoInit

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 25 · prototype

```
void FFirebaseIOSNotifications::EnableFirebaseAutoInit()
```

[Разбор связанной реализации](symbols-0611.md#sym-610684)

<a id="sym-610692"></a>

## FFirebaseIOSNotifications::Initialize

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 26 · prototype

```
void FFirebaseIOSNotifications::Initialize(uint64 TokenQueryTimeoutNanoseconds,bool bEnableAnalytics)
```

[Разбор связанной реализации](symbols-0611.md#sym-610680)

<a id="sym-610693"></a>

## FFirebaseIOSNotifications::SetFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 27 · prototype

```
void FFirebaseIOSNotifications::SetFirebaseToken(FString Token)
```

[Разбор связанной реализации](symbols-0611.md#sym-610681)

<a id="sym-610694"></a>

## FFirebaseIOSNotifications::GetFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 28 · prototype

```
FString FFirebaseIOSNotifications::GetFirebaseToken()
```

[Разбор связанной реализации](symbols-0611.md#sym-610683)

<a id="sym-610695"></a>

## FFirebaseIOSNotifications::DeleteFirebaseToken

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 29 · prototype

```
void FFirebaseIOSNotifications::DeleteFirebaseToken()
```

[Разбор связанной реализации](symbols-0611.md#sym-610686)

<a id="sym-610696"></a>

## FFirebaseIOSNotifications::OnAPNSTokenReceived

Plugins/Runtime/Firebase/Source/IOS/notifications/EpicFirebaseIOSNotifications.h, строка 30 · prototype

```
void FFirebaseIOSNotifications::OnAPNSTokenReceived(TArrayView<uint8> Token)
```

[Разбор связанной реализации](symbols-0611.md#sym-610687)

<a id="sym-610697"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogFirebase)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-610698"></a>

## IFirebaseModuleInterface::StartupModule

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 12 · function

```
void IFirebaseModuleInterface::StartupModule()
```

AST · строки 12–19

```
14 Ветка препроцессора — #if PLATFORM_IOS && WITH_IOS_FIREBASE_INTEGRATION
15   Записывает в ApplicationRegisteredForRemoteNotificationsHandle значение FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.AddLambda([](TArray<uint8> Token){ FFirebaseIOSNotifications::OnAPNSTokenReceived(Token); })
```

<a id="sym-610699"></a>

## IFirebaseModuleInterface::StartupModule::__anon5e5cfad50102

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 15 · function

```
IFirebaseModuleInterface::StartupModule::__anon5e5cfad50102(TArray<uint8> Token)
```

Лямбда AST · строки 15–17

```
15 Захват лямбды — []
16 Вызывает FFirebaseIOSNotifications::OnAPNSTokenReceived(Token)
```

<a id="sym-610700"></a>

## IFirebaseModuleInterface::ShutdownModule

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 21 · function

```
void IFirebaseModuleInterface::ShutdownModule()
```

AST · строки 21–27

```
23 Ветка препроцессора — #if PLATFORM_IOS && WITH_IOS_FIREBASE_INTEGRATION
24   Вызывает FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.Remove(ApplicationRegisteredForRemoteNotificationsHandle)
25   Записывает в ApplicationRegisteredForRemoteNotificationsHandle значение {}
```

<a id="sym-610701"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FFirebaseModule,Firebase)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-610702"></a>

## Java_com_epicgames_unreal_notifications_EpicFirebaseMessagingService_OnFirebaseTokenChange

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 43 · function

```
JNIEXPORT void Java_com_epicgames_unreal_notifications_EpicFirebaseMessagingService_OnFirebaseTokenChange(JNIEnv * jenv,jobject thiz,jstring jPreviousToken,jstring jNewToken)
```

AST · строки 43–54

```
45 Если (IFirebaseModuleInterface::Get().OnTokenUpdate.IsBound())
47   Объявляет — FString PreviousToken = FJavaHelper::FStringFromParam(jenv, jPreviousToken);
48   Объявляет — FString NewToken = FJavaHelper::FStringFromParam(jenv, jNewToken);
49   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([PreviousToken, NewToken]() { IFirebaseModuleInterface::Get().OnTokenUpdate.Broadcast(PreviousToken, NewToken); }, TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-610703"></a>

## Java_com_epicgames_unreal_notifications_EpicFirebaseMessagingService_OnFirebaseTokenChange::__anon5e5cfad50202

Plugins/Runtime/Firebase/Source/Private/Firebase.cpp, строка 50 · function

```
Java_com_epicgames_unreal_notifications_EpicFirebaseMessagingService_OnFirebaseTokenChange::__anon5e5cfad50202()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [PreviousToken, NewToken]
51 Вызывает IFirebaseModuleInterface::Get().OnTokenUpdate.Broadcast(PreviousToken, NewToken)
```

<a id="sym-610704"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Firebase/Source/Public/Firebase.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFirebase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-610705"></a>

## IFirebaseModuleInterface::Get

Plugins/Runtime/Firebase/Source/Public/Firebase.h, строка 26 · function

```
IFirebaseModuleInterface & IFirebaseModuleInterface::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IFirebaseModuleInterface>(FIREBASE_MODULE_NAME)
```

<a id="sym-610706"></a>

## IFirebaseModuleInterface::IsAvailable

Plugins/Runtime/Firebase/Source/Public/Firebase.h, строка 36 · function

```
bool IFirebaseModuleInterface::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded(FIREBASE_MODULE_NAME)
```

<a id="sym-610707"></a>

## IFirebaseModuleInterface::StartupModule

Plugins/Runtime/Firebase/Source/Public/Firebase.h, строка 42 · prototype

```
void IFirebaseModuleInterface::StartupModule()
```

[Разбор связанной реализации](symbols-0611.md#sym-610698)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-610708"></a>

## IFirebaseModuleInterface::ShutdownModule

Plugins/Runtime/Firebase/Source/Public/Firebase.h, строка 43 · prototype

```
void IFirebaseModuleInterface::ShutdownModule()
```

[Разбор связанной реализации](symbols-0611.md#sym-610700)

<a id="sym-610709"></a>

## UGameFeatureAction::GetGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction.cpp, строка 8 · function

```
UGameFeatureData * UGameFeatureAction::GetGameFeatureData() const
```

AST · строки 8–19

```
10 Цикл — for (UObject* Obj = GetOuter(); Obj; Obj = Obj->GetOuter())
12   Если (UGameFeatureData* GFD = Cast<UGameFeatureData>(Obj))
14     Возвращает GFD
18 Возвращает nullptr
```

<a id="sym-610710"></a>

## UGameFeatureAction::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction.cpp, строка 21 · function

```
void UGameFeatureAction::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

Передаёт управление OnGameFeatureActivating без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает OnGameFeatureActivating()
```

<a id="sym-610711"></a>

## UGameFeatureAction::IsGameFeaturePluginRegistered

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction.cpp, строка 27 · function

```
bool UGameFeatureAction::IsGameFeaturePluginRegistered(bool bCheckForRegistering) const
```

AST · строки 27–31

```
29 Объявляет — UGameFeatureData* GameFeatureData = GetGameFeatureData();
30 Возвращает !!GameFeatureData ? GameFeatureData->IsGameFeaturePluginRegistered(bCheckForRegistering) : false
```

<a id="sym-610712"></a>

## UGameFeatureAction::IsGameFeaturePluginActive

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction.cpp, строка 33 · function

```
bool UGameFeatureAction::IsGameFeaturePluginActive(bool bCheckForActivating) const
```

AST · строки 33–37

```
35 Объявляет — UGameFeatureData* GameFeatureData = GetGameFeatureData();
36 Возвращает !!GameFeatureData ? GameFeatureData->IsGameFeaturePluginActive(bCheckForActivating) : false
```

<a id="sym-610713"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAddActorFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-610714"></a>

## UGameFeatureAction_AddActorFactory::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 20 · function

```
void UGameFeatureAction_AddActorFactory::OnGameFeatureRegistering()
```

Передаёт управление AddActorFactory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает AddActorFactory()
```

<a id="sym-610715"></a>

## UGameFeatureAction_AddActorFactory::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 25 · function

```
void UGameFeatureAction_AddActorFactory::OnGameFeatureUnregistering()
```

Передаёт управление RemoveActorFactory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RemoveActorFactory()
```

<a id="sym-610716"></a>

## UGameFeatureAction_AddActorFactory::PostRename

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 31 · function

```
void UGameFeatureAction_AddActorFactory::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 31–42

```
33 Вызывает Super::PostRename(OldOuter, OldName)
36 Объявляет — const UObject* MyOuter = GetOuter();
37 Объявляет — const UPackage* TransientPackage = GetTransientPackage();
38 Если (OldOuter != TransientPackage && MyOuter == TransientPackage)
40   Вызывает RemoveActorFactory()
```

<a id="sym-610717"></a>

## UGameFeatureAction_AddActorFactory::PostEditChangeProperty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 44 · function

```
void UGameFeatureAction_AddActorFactory::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–54

```
46 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
48 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
49 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGameFeatureAction_AddActorFactory, ActorFactory))
51   Вызывает RemoveActorFactory()
52   Вызывает AddActorFactory()
```

<a id="sym-610718"></a>

## UGameFeatureAction_AddActorFactory::AddActorFactory

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 57 · function

```
void UGameFeatureAction_AddActorFactory::AddActorFactory()
```

AST · строки 57–92

```
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (ActorFactory.IsNull())
62     Вызывает UE_LOGF(LogAddActorFactory, Warning, "ActorFactory is null. Unable to add factory")
63     Завершает вызов без значения
65   Если (UClass* FactoryClass = ActorFactory.LoadSynchronous())
67     Если (!FactoryClass->IsChildOf(UActorFactory::StaticClass()))
69       Вызывает UE_LOGF(LogAddActorFactory, Error, "ActorFactory (%ls) was not an ActorFactory class", *FactoryClass->GetName())
70       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddActorFactory_BadSubclass", "Selected class was not an ActorFactory class."))
71       Вызывает ActorFactory.Reset()
72       Завершает вызов без значения
74     Вызывает UE_LOGF(LogAddActorFactory, Verbose, "Adding actor factory %ls", *FactoryClass->GetName())
76     Объявляет — UActorFactory* NewFactory = NewObject<UActorFactory>(GetTransientPackage(), FactoryClass);
77     Если (NewFactory->bShouldAutoRegister)
79       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddActorFactory_AutoRegister", "The selected actor factory is set to auto register. Set the config variable bShouldAutoRegister to false before using this action."))
80       Вызывает ActorFactory.Reset()
81       Завершает вызов без значения
83     Вызывает GEditor->ActorFactories.Add(NewFactory)
84     Записывает в AddedFactory значение NewFactory
86     Если (IPlacementModeModule::IsAvailable())
88       Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory(FBuiltInPlacementCategories::AllClasses())
```

<a id="sym-610719"></a>

## UGameFeatureAction_AddActorFactory::RemoveActorFactory

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddActorFactory.cpp, строка 94 · function

```
void UGameFeatureAction_AddActorFactory::RemoveActorFactory()
```

AST · строки 94–110

```
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (UActorFactory* FactoryToRemove = Cast<UActorFactory>(AddedFactory.Get()))
99     Вызывает UE_LOGF(LogAddActorFactory, Verbose, "Removing actor factory %ls", *FactoryToRemove->GetName())
101     Вызывает GEditor->ActorFactories.Remove(FactoryToRemove)
102     Вызывает AddedFactory.Reset()
104     Если (IPlacementModeModule::IsAvailable())
106       Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory(FBuiltInPlacementCategories::AllClasses())
```

<a id="sym-610720"></a>

## UGameFeatureAction_AddCheats::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddCheats.cpp, строка 17 · function

```
void UGameFeatureAction_AddCheats::OnGameFeatureActivating()
```

AST · строки 17–23

```
19 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
20   Записывает в bIsActive значение true
21   Записывает в CheatManagerRegistrationHandle значение UCheatManager::RegisterForOnCheatManagerCreated(FOnCheatManagerCreated::FDelegate::CreateUObject(this, &ThisClass::OnCheatManagerCreated))
```

<a id="sym-610721"></a>

## UGameFeatureAction_AddCheats::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddCheats.cpp, строка 25 · function

```
void UGameFeatureAction_AddCheats::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 25–41

```
27 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
28   Вызывает UCheatManager::UnregisterFromOnCheatManagerCreated(CheatManagerRegistrationHandle)
30   Перебор — for (TWeakObjectPtr<UCheatManagerExtension> ExtensionPtr : SpawnedCheatManagers)
32     Если (UCheatManagerExtension* Extension = ExtensionPtr.Get())
34       Объявляет — UCheatManager* CheatManager = CastChecked<UCheatManager>(Extension->GetOuter());
35       Вызывает CheatManager->RemoveCheatManagerExtension(Extension)
38   Вызывает SpawnedCheatManagers.Empty()
39   Записывает в bIsActive значение false
```

<a id="sym-610722"></a>

## UGameFeatureAction_AddCheats::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddCheats.cpp, строка 44 · function

```
EDataValidationResult UGameFeatureAction_AddCheats::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 44–60

```
46 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
48 Объявляет — int32 EntryIndex = 0;
49 Перебор — for (const TSoftClassPtr<UCheatManagerExtension>& CheatManagerClassPtr : CheatManagers)
51   Если (CheatManagerClassPtr.IsNull())
53     Записывает в Result значение EDataValidationResult::Invalid
54     Вызывает Context.AddError(FText::Format(LOCTEXT("CheatEntryIsNull", "Null entry at index {0} in CheatManagers"), FText::AsNumber(EntryIndex)))
56   Операция — ++EntryIndex
59 Возвращает Result
```

<a id="sym-610723"></a>

## UGameFeatureAction_AddCheats::OnCheatManagerCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddCheats.cpp, строка 63 · function

```
void UGameFeatureAction_AddCheats::OnCheatManagerCreated(UCheatManager * CheatManager)
```

AST · строки 63–120

```
65 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
67   Цикл — for (int32 ManagerIdx = SpawnedCheatManagers.Num() - 1; ManagerIdx >= 0; --ManagerIdx)
69     Если (!SpawnedCheatManagers[ManagerIdx].IsValid())
71       Вызывает SpawnedCheatManagers.RemoveAtSwap(ManagerIdx)
75   Перебор — for (const TSoftClassPtr<UCheatManagerExtension>& CheatManagerClassPtr : CheatManagers)
77     Если (!CheatManagerClassPtr.IsNull())
79       Объявляет — TSubclassOf<UCheatManagerExtension> CheatManagerClass = CheatManagerClassPtr.Get();
80       Если (CheatManagerClass != nullptr)
83         Вызывает SpawnCheatManagerExtension(CheatManager, CheatManagerClass)
85       Иначе
85         Если (bLoadCheatManagersAsync)
88           Объявляет — TWeakObjectPtr<UGameFeatureAction_AddCheats> WeakThis(this);
89           Объявляет — TWeakObjectPtr<UCheatManager> WeakCheatManager(CheatManager);
90           Вызывает LoadPackageAsync(CheatManagerClassPtr.GetLongPackageName(), FLoadPackageAsyncDelegate::CreateLambda( [WeakThis, WeakCheatManager, CheatManagerClassPtr](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) { if (Result == EAsyncLoadingResult::Succeeded) { UGameFeatureAction_AddCheats* StrongThis = WeakThis.Get(); UCheatManager* StrongCheatManager = WeakCheatManager.Get(); if (StrongThis && StrongThis->bIsActive && StrongCheatManager) { if (TSubclassOf<UCheatManagerExtension> LoadedCheatManagerClass = CheatManagerClassPtr.Get()) { StrongThis->SpawnCheatManagerExtension(StrongCheatManager, LoadedCheatManagerClass); } } } } ))
108         Иначе
111           Записывает в CheatManagerClass значение CheatManagerClassPtr.LoadSynchronous()
112           Если (CheatManagerClass != nullptr)
114             Вызывает SpawnCheatManagerExtension(CheatManager, CheatManagerClass)
```

<a id="sym-610724"></a>

## UGameFeatureAction_AddCheats::OnCheatManagerCreated::__anon6d91baf80102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddCheats.cpp, строка 92 · function

```
UGameFeatureAction_AddCheats::OnCheatManagerCreated::__anon6d91baf80102(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 92–105

```
91 Захват лямбды — [WeakThis, WeakCheatManager, CheatManagerClassPtr]
93 Если (Result == EAsyncLoadingResult::Succeeded)
95   Объявляет — UGameFeatureAction_AddCheats* StrongThis = WeakThis.Get();
96   Объявляет — UCheatManager* StrongCheatManager = WeakCheatManager.Get();
97   Если (StrongThis && StrongThis->bIsActive && StrongCheatManager)
99     Если (TSubclassOf<UCheatManagerExtension> LoadedCheatManagerClass = CheatManagerClassPtr.Get())
101       Вызывает StrongThis->SpawnCheatManagerExtension(StrongCheatManager, LoadedCheatManagerClass)
```

<a id="sym-610725"></a>

## UGameFeatureAction_AddCheats::SpawnCheatManagerExtension

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddCheats.cpp, строка 122 · function

```
void UGameFeatureAction_AddCheats::SpawnCheatManagerExtension(UCheatManager * CheatManager,const TSubclassOf<UCheatManagerExtension> & CheatManagerClass)
```

AST · строки 122–132

```
124 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
125   Если ((CheatManagerClass->ClassWithin == nullptr) || CheatManager->IsA(CheatManagerClass->ClassWithin))
127     Объявляет — UCheatManagerExtension* Extension = NewObject<UCheatManagerExtension>(CheatManager, CheatManagerClass);
128     Вызывает SpawnedCheatManagers.Add(Extension)
129     Вызывает CheatManager->AddCheatManagerExtension(Extension)
```

<a id="sym-610726"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAddChunkOverride,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-610727"></a>

## UGameFeatureAction_AddChunkOverride::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 31 · function

```
void UGameFeatureAction_AddChunkOverride::OnGameFeatureRegistering()
```

AST · строки 31–39

```
33 Объявляет — const bool bShouldAddChunkOverride = ShouldAddChunkOverride.IsBound() ? ShouldAddChunkOverride.Execute(GetTypedOuter<UGameFeatureData>()) : true;
34 Если (bShouldAddChunkOverride)
36   Объявляет — TWeakObjectPtr<UGameFeatureAction_AddChunkOverride> WeakThis(this);
37   Вызывает UAssetManager::CallOrRegister_OnCompletedInitialScan(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UGameFeatureAction_AddChunkOverride::AddChunkIdOverride))
```

<a id="sym-610728"></a>

## UGameFeatureAction_AddChunkOverride::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 41 · function

```
void UGameFeatureAction_AddChunkOverride::OnGameFeatureUnregistering()
```

Передаёт управление RemoveChunkIdOverride без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RemoveChunkIdOverride()
```

<a id="sym-610729"></a>

## UGameFeatureAction_AddChunkOverride::GetChunkForPackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 47 · function

```
TOptional<int32> UGameFeatureAction_AddChunkOverride::GetChunkForPackage(const FString & PackageName)
```

AST · строки 47–74

```
49 Если (GameFeatureAction_AddChunkOverride::PluginToChunkId.Num() == 0)
51   Возвращает TOptional<int32>()
54 Объявляет — static const FString EngineDir(TEXT("/Engine/"));
55 Объявляет — static const FString GameDir(TEXT("/Game/"));
56 Если (PackageName.StartsWith(EngineDir, ESearchCase::CaseSensitive))
58   Возвращает TOptional<int32>()
60 Иначе
60   Если (PackageName.StartsWith(GameDir, ESearchCase::CaseSensitive))
62     Возвращает TOptional<int32>()
64   Иначе
66     Объявляет — FString MountPointName = FString(FPathViews::GetMountPointNameFromPath(PackageName));
67     Если (GameFeatureAction_AddChunkOverride::PluginToChunkId.Contains(MountPointName))
69       Объявляет — const int32 ExpectedChunkId = GameFeatureAction_AddChunkOverride::PluginToChunkId[MountPointName];
70       Возвращает TOptional<int32>(ExpectedChunkId)
73 Возвращает TOptional<int32>()
```

<a id="sym-610730"></a>

## UGameFeatureAction_AddChunkOverride::GetPluginNameFromChunkID

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 76 · function

```
TArray<FString> UGameFeatureAction_AddChunkOverride::GetPluginNameFromChunkID(int32 ChunkID)
```

Возвращает результат GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap.FindRef с аргументами ChunkID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap.FindRef(ChunkID)
```

<a id="sym-610731"></a>

## UGameFeatureAction_AddChunkOverride::PostRename

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 81 · function

```
void UGameFeatureAction_AddChunkOverride::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 81–92

```
83 Вызывает Super::PostRename(OldOuter, OldName)
86 Объявляет — const UObject* MyOuter = GetOuter();
87 Объявляет — const UPackage* TransientPackage = GetTransientPackage();
88 Если (OldOuter != TransientPackage && MyOuter == TransientPackage)
90   Вызывает RemoveChunkIdOverride()
```

<a id="sym-610732"></a>

## UGameFeatureAction_AddChunkOverride::PostEditChangeProperty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 94 · function

```
void UGameFeatureAction_AddChunkOverride::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 94–118

```
96 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
98 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
99 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGameFeatureAction_AddChunkOverride, bShouldOverrideChunk))
101   Вызывает RemoveChunkIdOverride()
103   Если (bShouldOverrideChunk && ChunkId < 0)
105     Вызывает UE_LOGF(LogAddChunkOverride, Log, "Detected invalid ChunkId autogenerating new ID based on PluginName")
106     Записывает в ChunkId значение GenerateUniqueChunkId()
108   Если (ChunkId >= 0)
110     Вызывает AddChunkIdOverride()
113 Иначе
113   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGameFeatureAction_AddChunkOverride, ChunkId))
115     Вызывает RemoveChunkIdOverride()
116     Вызывает AddChunkIdOverride()
```

<a id="sym-610733"></a>

## UGameFeatureAction_AddChunkOverride::GetLowestAllowedChunkId

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 120 · function

```
int32 UGameFeatureAction_AddChunkOverride::GetLowestAllowedChunkId()
```

AST · строки 120–131

```
122 Если (const UGameFeatureAction_AddChunkOverride* Action = UGameFeatureAction_AddChunkOverride::StaticClass()->GetDefaultObject<UGameFeatureAction_AddChunkOverride>())
124   Возвращает Action->LowestAllowedChunkIndexForAutoGeneration
126 Иначе
128   Вызывает ensureMsgf(false, TEXT("Unable to get class default object for UGameFeatureAction_AddChunkOverride"))
129   Возвращает INDEX_NONE
```

<a id="sym-610734"></a>

## UGameFeatureAction_AddChunkOverride::AddChunkIdOverride

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 135 · function

```
void UGameFeatureAction_AddChunkOverride::AddChunkIdOverride()
```

AST · строки 135–196

```
137 Ветка препроцессора — #if WITH_EDITOR
138   Если (!bShouldOverrideChunk)
140     Завершает вызов без значения
142   Если (ChunkId < 0)
144     Вызывает UE_LOGF(LogAddChunkOverride, Error, "ChunkId is negative. Unable to override to a negative chunk")
145     Завершает вызов без значения
148   Если (UGameFeatureData* GameFeatureData = GetTypedOuter<UGameFeatureData>())
150     Объявляет — UChunkDependencyInfo* DependencyInfo = GetMutableDefault<UChunkDependencyInfo>();
153     Если (FChunkDependency* ExistingDep = DependencyInfo->DependencyArray.FindByPredicate([CheckChunk = ChunkId](const FChunkDependency& ChunkDep) { return ChunkDep.ChunkID == CheckChunk; }))
159       Если (ExistingDep->ParentChunkID == 0)
161         Записывает в ExistingDep->ParentChunkID значение ParentChunk
164     Иначе
166       Объявляет — FChunkDependency NewChunkDependency;
167       Записывает в NewChunkDependency.ChunkID значение ChunkId
168       Записывает в NewChunkDependency.ParentChunkID значение ParentChunk
169       Вызывает DependencyInfo->DependencyArray.Add(NewChunkDependency)
171     Вызывает DependencyInfo->GetOrBuildChunkDependencyGraph(ChunkId, true)
173     Объявляет — FString PluginName;
174     Вызывает GameFeatureData->GetPluginName(PluginName)
175     Объявляет — TArray<FString>& PluginsInChunk = GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap.FindOrAdd(ChunkId);
176     Вызывает PluginsInChunk.Add(PluginName)
177     Вызывает GameFeatureAction_AddChunkOverride::PluginToChunkId.Add(PluginName, ChunkId)
178     Вызывает UE_LOGF(LogAddChunkOverride, Log, "Plugin(%ls) will cook assets into chunk(%d)", *PluginName, ChunkId)
180     Объявляет — UAssetManager& Manager = UAssetManager::Get();
182     Объявляет — FPrimaryAssetRules GFDRules;
183     Записывает в GFDRules.ChunkId значение ChunkId
184     Вызывает Manager.SetPrimaryAssetRules(GameFeatureData->GetPrimaryAssetId(), GFDRules)
186     Перебор — for (const FPrimaryAssetTypeInfo& AssetTypeInfo : GameFeatureData->GetPrimaryAssetTypesToScan())
188       Объявляет — FPrimaryAssetRulesCustomOverride Override;
189       Записывает в Override.PrimaryAssetType значение FPrimaryAssetType(AssetTypeInfo.PrimaryAssetType)
190       Записывает в Override.FilterDirectory.Path значение FString::Printf(TEXT("/%s"), *PluginName)
191       Записывает в Override.Rules.ChunkId значение ChunkId
192       Вызывает Manager.ApplyCustomPrimaryAssetRulesOverride(Override)
```

<a id="sym-610735"></a>

## UGameFeatureAction_AddChunkOverride::AddChunkIdOverride::__anon6dd610b90102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 154 · function

```
UGameFeatureAction_AddChunkOverride::AddChunkIdOverride::__anon6dd610b90102(const FChunkDependency& ChunkDep)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [CheckChunk = ChunkId]
155 Возвращает ChunkDep.ChunkID == CheckChunk
```

<a id="sym-610736"></a>

## UGameFeatureAction_AddChunkOverride::RemoveChunkIdOverride

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 198 · function

```
void UGameFeatureAction_AddChunkOverride::RemoveChunkIdOverride()
```

AST · строки 198–235

```
200 Ветка препроцессора — #if WITH_EDITOR
202   Если (UGameFeatureData* GameFeatureData = GetTypedOuter<UGameFeatureData>())
204     Объявляет — FString PluginName;
205     Вызывает GameFeatureData->GetPluginName(PluginName)
206     Если (!GameFeatureAction_AddChunkOverride::PluginToChunkId.Contains(PluginName))
208       Вызывает UE_LOGF(LogAddChunkOverride, Verbose, "No chunk override found for (%ls) Skipping override removal", *PluginName)
209       Завершает вызов без значения
212     Объявляет — const int32 ChunkIdOverride = GameFeatureAction_AddChunkOverride::PluginToChunkId[PluginName];
213     Если (GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap.Contains(ChunkIdOverride))
215       Вызывает GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap[ChunkIdOverride].Remove(PluginName)
216       Если (GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap[ChunkIdOverride].IsEmpty())
218         Вызывает GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap.Remove(ChunkIdOverride)
221     Вызывает UE_LOGF(LogAddChunkOverride, Log, "Removing ChunkId override (%d) for Plugin (%ls)", ChunkIdOverride, *PluginName)
223     Объявляет — UAssetManager& Manager = UAssetManager::Get();
225     Вызывает Manager.SetPrimaryAssetRules(GameFeatureData->GetPrimaryAssetId(), FPrimaryAssetRules())
226     Перебор — for (const FPrimaryAssetTypeInfo& AssetTypeInfo : GameFeatureData->GetPrimaryAssetTypesToScan())
228       Объявляет — FPrimaryAssetRulesCustomOverride Override;
229       Записывает в Override.PrimaryAssetType значение FPrimaryAssetType(AssetTypeInfo.PrimaryAssetType)
230       Записывает в Override.FilterDirectory.Path значение FString::Printf(TEXT("/%s"), *PluginName)
231       Вызывает Manager.ApplyCustomPrimaryAssetRulesOverride(Override)
```

<a id="sym-610737"></a>

## UGameFeatureAction_AddChunkOverride::GenerateUniqueChunkId

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddChunkOverride.cpp, строка 238 · function

```
int32 UGameFeatureAction_AddChunkOverride::GenerateUniqueChunkId() const
```

AST · строки 238–271

```
241 Объявляет — int32 NewChunkId = -1;
242 Объявляет — UGameFeatureData* GameFeatureData = GetTypedOuter<UGameFeatureData>();
243 Если (ensure(GameFeatureData))
245   Объявляет — FString PluginName;
246   Вызывает GameFeatureData->GetPluginName(PluginName)
248   Объявляет — uint32 NewId = GetTypeHash(PluginName);
249   Объявляет — int16 SignedId = NewId;
250   Если (SignedId < 0)
252     Записывает в SignedId значение -SignedId
254   Записывает в NewChunkId значение SignedId
257 Если (NewChunkId < LowestAllowedChunkIndexForAutoGeneration)
259   Вызывает UE_LOGF(LogAddChunkOverride, Warning, "Autogenerated ChunkId(%d) is lower than the config specified LowestAllowedChunkIndexForAutoGeneration(%d)", NewChunkId, LowestAllowedChunkIndexForAutoGeneration)
260   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddChunkOverride_InvalidId", "Autogenerated ChunkID is lower than config specified LowestAllowedChunkIndexForAutoGeneration. Please manually assign a valid Chunk Id"))
261   Записывает в NewChunkId значение -1
263 Иначе
263   Если (GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap.Contains(NewChunkId))
265     Вызывает UE_LOGF(LogAddChunkOverride, Warning, "ChunkId(%d) is in use by %ls. Unable to autogenerate unique id. Lowest allowed ChunkId(%d)", NewChunkId, *FString::Join(GameFeatureAction_AddChunkOverride::ChunkIdToPluginMap[ChunkId], TEXT(",")), LowestAllowedChunkIndexForAutoGeneration)
266     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddChunkOverride_UsedChunkId", "Unable to auto generate unique valid Chunk Id. Please manually assign a valid Chunk Id"))
267     Записывает в NewChunkId значение -1
270 Возвращает NewChunkId
```

<a id="sym-610738"></a>

## FGameFeatureComponentEntry::FGameFeatureComponentEntry

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 26 · function

```
FGameFeatureComponentEntry::FGameFeatureComponentEntry()
```

AST · строки 26–31

```
27 Инициализирует — : bClientComponent(true) , bServerComponent(true) , AdditionFlags(static_cast<uint8>(EGameFrameworkAddComponentFlags::None))
30 Пустое тело функции.
```

<a id="sym-610739"></a>

## UGameFeatureAction_AddComponents::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 36 · function

```
void UGameFeatureAction_AddComponents::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

AST · строки 36–80

```
38 Если (CVarUseNewWorldTracking.GetValueOnAnyThread())
41   Если (ActivationContextDataMap.Num() == 0)
43     Записывает в GameInstanceStartHandle значение FWorldDelegates::OnStartGameInstance.AddUObject(this, &UGameFeatureAction_AddComponents::HandleGameInstanceStart_NewWorldTracking)
44     Записывает в GameInstanceWorldChangedHandle значение FWorldDelegates::OnGameInstanceWorldChanged.AddUObject(this, &UGameFeatureAction_AddComponents::HandleGameInstanceWorldChanged)
48   Объявляет — FActivationContextData& ActivationContextData = ActivationContextDataMap.Add(Context);
51   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
53     Если (Context.ShouldApplyToWorldContext(WorldContext))
55       Если (WorldContext.OwningGameInstance)
57         Вызывает AddGameInstanceForActivation(WorldContext.OwningGameInstance, ActivationContextData)
62 Иначе
64   Объявляет — FContextHandles& Handles = ContextHandles.FindOrAdd(Context);
66   Записывает в Handles.GameInstanceStartHandle значение FWorldDelegates::OnStartGameInstance.AddUObject(this, &UGameFeatureAction_AddComponents::HandleGameInstanceStart, FGameFeatureStateChangeContext(Context))
69   Вызывает ensure(Handles.ComponentRequestHandles.Num() == 0)
72   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
74     Если (Context.ShouldApplyToWorldContext(WorldContext))
76       Вызывает AddToWorld(WorldContext, Handles)
```

<a id="sym-610740"></a>

## UGameFeatureAction_AddComponents::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 82 · function

```
void UGameFeatureAction_AddComponents::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 82–106

```
84 Если (CVarUseNewWorldTracking.GetValueOnAnyThread())
86   Вызывает ActivationContextDataMap.Remove(Context)
88   Если (ActivationContextDataMap.Num() == 0)
90     Вызывает FWorldDelegates::OnStartGameInstance.Remove(GameInstanceStartHandle)
91     Вызывает GameInstanceStartHandle.Reset()
93     Вызывает FWorldDelegates::OnGameInstanceWorldChanged.Remove(GameInstanceWorldChangedHandle)
94     Вызывает GameInstanceWorldChangedHandle.Reset()
97 Иначе
99   Объявляет — FContextHandles& Handles = ContextHandles.FindOrAdd(Context);
101   Вызывает FWorldDelegates::OnStartGameInstance.Remove(Handles.GameInstanceStartHandle)
104   Вызывает Handles.ComponentRequestHandles.Empty()
```

<a id="sym-610741"></a>

## UGameFeatureAction_AddComponents::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 109 · function

```
void UGameFeatureAction_AddComponents::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

AST · строки 109–125

```
111 Если (UAssetManager::IsInitialized())
113   Перебор — for (const FGameFeatureComponentEntry& Entry : ComponentList)
115     Если (Entry.bClientComponent)
117       Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateClient, Entry.ComponentClass.ToSoftObjectPath().GetAssetPath())
119     Если (Entry.bServerComponent)
121       Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateServer, Entry.ComponentClass.ToSoftObjectPath().GetAssetPath())
```

<a id="sym-610742"></a>

## UGameFeatureAction_AddComponents::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 129 · function

```
EDataValidationResult UGameFeatureAction_AddComponents::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 129–152

```
131 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
133 Объявляет — int32 EntryIndex = 0;
134 Перебор — for (const FGameFeatureComponentEntry& Entry : ComponentList)
136   Если (Entry.ActorClass.IsNull())
138     Записывает в Result значение EDataValidationResult::Invalid
139     Вызывает Context.AddError(FText::Format(LOCTEXT("ComponentEntryHasNullActor", "Null ActorClass at index {0} in ComponentList"), FText::AsNumber(EntryIndex)))
142   Если (Entry.ComponentClass.IsNull())
144     Записывает в Result значение EDataValidationResult::Invalid
145     Вызывает Context.AddError(FText::Format(LOCTEXT("ComponentEntryHasNullComponent", "Null ComponentClass at index {0} in ComponentList"), FText::AsNumber(EntryIndex)))
148   Операция — ++EntryIndex
151 Возвращает Result
```

<a id="sym-610743"></a>

## UGameFeatureAction_AddComponents::AddToWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 155 · function

```
void UGameFeatureAction_AddComponents::AddToWorld(const FWorldContext & WorldContext,FContextHandles & Handles)
```

AST · строки 155–193

```
157 Объявляет — UWorld* World = WorldContext.World();
158 Объявляет — UGameInstance* GameInstance = WorldContext.OwningGameInstance;
160 Если ((GameInstance != nullptr) && (World != nullptr) && World->IsGameWorld())
162   Если (UGameFrameworkComponentManager* GFCM = UGameInstance::GetSubsystem<UGameFrameworkComponentManager>(GameInstance))
164     Объявляет — const ENetMode NetMode = World->GetNetMode();
165     Объявляет — const bool bIsServer = NetMode != NM_Client;
166     Объявляет — const bool bIsClient = NetMode != NM_DedicatedServer;
168     Вызывает UE_LOGF(LogGameFeatures, Verbose, "Adding components for %ls to world %ls (client: %d, server: %d)", *GetPathNameSafe(this), *World->GetDebugDisplayName(), bIsClient ? 1 : 0, bIsServer ? 1 : 0)
170     Перебор — for (const FGameFeatureComponentEntry& Entry : ComponentList)
172       Объявляет — const bool bShouldAddRequest = (bIsServer && Entry.bServerComponent) || (bIsClient && Entry.bClientComponent);
173       Если (bShouldAddRequest)
175         Если (!Entry.ActorClass.IsNull())
177           Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Adding component to world %ls (%ls)", *World->GetDebugDisplayName(), *Entry.ComponentClass.ToString())
178           Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Adding component to world %s (%s)"), *World->GetDebugDisplayName(), *Entry.ComponentClass.ToString())
179           Объявляет — TSubclassOf<UActorComponent> ComponentClass = Entry.ComponentClass.LoadSynchronous();
180           Если (ComponentClass)
182             Вызывает Handles.ComponentRequestHandles.Add(GFCM->AddComponentRequest(Entry.ActorClass, ComponentClass, static_cast<EGameFrameworkAddComponentFlags>(Entry.AdditionFlags)))
184           Иначе
184             Если (!Entry.ComponentClass.IsNull())
186               Вызывает UE_LOGF(LogGameFeatures, Error, "[GameFeatureData %ls]: Failed to load component class %ls. Not applying component.", *GetPathNameSafe(this), *Entry.ComponentClass.ToString())
```

<a id="sym-610744"></a>

## UGameFeatureAction_AddComponents::HandleGameInstanceStart

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 195 · function

```
void UGameFeatureAction_AddComponents::HandleGameInstanceStart(UGameInstance * GameInstance,FGameFeatureStateChangeContext ChangeContext)
```

AST · строки 195–208

```
197 Если (FWorldContext* WorldContext = GameInstance->GetWorldContext())
199   Если (ChangeContext.ShouldApplyToWorldContext(*WorldContext))
201     Объявляет — FContextHandles* Handles = ContextHandles.Find(ChangeContext);
202     Если (ensure(Handles))
204       Вызывает AddToWorld(*WorldContext, *Handles)
```

<a id="sym-610745"></a>

## UGameFeatureAction_AddComponents::HandleGameInstanceStart_NewWorldTracking

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 210 · function

```
void UGameFeatureAction_AddComponents::HandleGameInstanceStart_NewWorldTracking(UGameInstance * GameInstance)
```

AST · строки 210–228

```
212 Если (FWorldContext* WorldContext = GameInstance->GetWorldContext())
214   Объявляет — FObjectKey GameInstanceKey(GameInstance);
217   Перебор — for (TPair<FGameFeatureStateChangeContext, FActivationContextData>& ActivationContextPair : ActivationContextDataMap)
219     Объявляет — const FGameFeatureStateChangeContext& ActivationContext = ActivationContextPair.Key;
220     Объявляет — FActivationContextData& ActivationContextData = ActivationContextPair.Value;
222     Если (ActivationContext.ShouldApplyToWorldContext(*WorldContext))
224       Вызывает AddGameInstanceForActivation(GameInstance, ActivationContextData)
```

<a id="sym-610746"></a>

## UGameFeatureAction_AddComponents::HandleGameInstanceWorldChanged

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 230 · function

```
void UGameFeatureAction_AddComponents::HandleGameInstanceWorldChanged(UGameInstance * GameInstance,UWorld * OldWorld,UWorld * NewWorld)
```

AST · строки 230–253

```
232 Объявляет — FObjectKey GameInstanceKey(GameInstance);
234 Перебор — for (TPair<FGameFeatureStateChangeContext, FActivationContextData>& ActivationContextPair : ActivationContextDataMap)
236   Если (FGameInstanceData* GameInstanceData = ActivationContextPair.Value.GameInstanceDataMap.Find(FObjectKey(GameInstance)))
238     Объявляет — UGameFrameworkComponentManager* GFCM = UGameInstance::GetSubsystem<UGameFrameworkComponentManager>(GameInstance);
239     Если (NewWorld && NewWorld->IsGameWorld() && GFCM)
242       Вызывает UpdateComponentsOnManager(NewWorld, GFCM, *GameInstanceData)
244     Иначе
247       Записывает в GameInstanceData->WorldNetMode значение NM_MAX
248       Вызывает GameInstanceData->ComponentRequestHandles.Reset()
```

<a id="sym-610747"></a>

## UGameFeatureAction_AddComponents::AddGameInstanceForActivation

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 255 · function

```
void UGameFeatureAction_AddComponents::AddGameInstanceForActivation(TNotNull<UGameInstance * > GameInstance,FActivationContextData & ActivationContextData)
```

AST · строки 255–267

```
257 Объявляет — FGameInstanceData& GameInstanceData = ActivationContextData.GameInstanceDataMap.FindOrAdd(FObjectKey(GameInstance));
259 Объявляет — UWorld* World = GameInstance->GetWorld();
260 Объявляет — UGameFrameworkComponentManager* GFCM = UGameInstance::GetSubsystem<UGameFrameworkComponentManager>(GameInstance);
261 Если (!World || !World->IsGameWorld() || !GFCM)
263   Завершает вызов без значения
266 Вызывает UpdateComponentsOnManager(World, GFCM, GameInstanceData)
```

<a id="sym-610748"></a>

## UGameFeatureAction_AddComponents::UpdateComponentsOnManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 269 · function

```
void UGameFeatureAction_AddComponents::UpdateComponentsOnManager(TNotNull<UWorld * > World,TNotNull<UGameFrameworkComponentManager * > Manager,FGameInstanceData & GameInstanceData)
```

AST · строки 269–322

```
271 Объявляет — const bool bInitialAdd = (GameInstanceData.WorldNetMode == NM_MAX);
272 Объявляет — const bool bWasServer = !bInitialAdd && (GameInstanceData.WorldNetMode != NM_Client);
273 Объявляет — const bool bWasClient = !bInitialAdd && (GameInstanceData.WorldNetMode != NM_DedicatedServer);
275 Объявляет — const ENetMode NetMode = World->GetNetMode();
276 Объявляет — const bool bIsServer = NetMode != NM_Client;
277 Объявляет — const bool bIsClient = NetMode != NM_DedicatedServer;
278 Записывает в GameInstanceData.WorldNetMode значение NetMode
281 Если ((bWasServer == bIsServer) && (bWasClient == bIsClient))
283   Завершает вызов без значения
286 Если (bInitialAdd)
289   Вызывает GameInstanceData.ComponentRequestHandles.AddDefaulted(ComponentList.Num())
291   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Adding components for %ls to world %ls (client: %d, server: %d)", *GetPathNameSafe(this), *World->GetDebugDisplayName(), bIsClient ? 1 : 0, bIsServer ? 1 : 0)
293 Иначе
295   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Updating components for %ls to world %ls (client: %d->%d, server: %d->%d)", *GetPathNameSafe(this), *World->GetDebugDisplayName(), bWasClient ? 1 : 0, bIsClient ? 1 : 0, bWasServer ? 1 : 0, bIsServer ? 1 : 0)
300 Если (!ensure(ComponentList.Num() == GameInstanceData.ComponentRequestHandles.Num()))
302   Завершает вызов без значения
305 Цикл — for (int32 i = 0; i < ComponentList.Num(); ++i)
307   Объявляет — const FGameFeatureComponentEntry& Entry = ComponentList[i];
308   Объявляет — TSharedPtr<FComponentRequestHandle>& RequestHandle = GameInstanceData.ComponentRequestHandles[i];
310   Объявляет — const bool bShouldAddRequest = (bIsServer && Entry.bServerComponent) || (bIsClient && Entry.bClientComponent);
311   Если (bShouldAddRequest && !RequestHandle.IsValid())
313     Записывает в RequestHandle значение AddComponentRequest(World, Manager, Entry)
315   Иначе
315     Если (!bShouldAddRequest && RequestHandle.IsValid())
317       Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Removing component to world %ls (%ls)", *World->GetDebugDisplayName(), *Entry.ComponentClass.ToString())
318       Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Removing component from world %s (%s)"), *World->GetDebugDisplayName(), *Entry.ComponentClass.ToString())
319       Вызывает RequestHandle.Reset()
```

<a id="sym-610749"></a>

## UGameFeatureAction_AddComponents::AddComponentRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddComponents.cpp, строка 324 · function

```
TSharedPtr<FComponentRequestHandle> UGameFeatureAction_AddComponents::AddComponentRequest(TNotNull<UWorld * > World,TNotNull<UGameFrameworkComponentManager * > Manager,const FGameFeatureComponentEntry & Entry)
```

AST · строки 324–342

```
326 Если (!Entry.ActorClass.IsNull())
328   Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Adding component to world %ls (%ls)", *World->GetDebugDisplayName(), *Entry.ComponentClass.ToString())
329   Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Adding component to world %s (%s)"), *World->GetDebugDisplayName(), *Entry.ComponentClass.ToString())
330   Объявляет — TSubclassOf<UActorComponent> ComponentClass = Entry.ComponentClass.LoadSynchronous();
331   Если (ComponentClass)
333     Возвращает Manager->AddComponentRequest(Entry.ActorClass, ComponentClass, static_cast<EGameFrameworkAddComponentFlags>(Entry.AdditionFlags))
335   Иначе
335     Если (!Entry.ComponentClass.IsNull())
337       Вызывает UE_LOGF(LogGameFeatures, Error, "[GameFeatureData %ls]: Failed to load component class %ls. Not applying component.", *GetPathNameSafe(this), *Entry.ComponentClass.ToString())
341 Возвращает nullptr
```

<a id="sym-610750"></a>

## UGameFeatureAction_AddWPContent::UGameFeatureAction_AddWPContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWPContent.cpp, строка 14 · function

```
UGameFeatureAction_AddWPContent::UGameFeatureAction_AddWPContent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–25

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в ContentBundleDescriptor значение ObjectInitializer.CreateDefaultSubobject<UContentBundleDescriptor>(this, TEXT("ContentBundleDescriptor"))
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (UGameFeatureData* GameFeatureData = GetTypedOuter<UGameFeatureData>())
22     Вызывает ContentBundleDescriptor->InitializeObject(GameFeatureData->GetName())
```

<a id="sym-610751"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWPContent.cpp, строка 27 · function

```
void UGameFeatureAction_AddWPContent::OnGameFeatureRegistering()
```

AST · строки 27–39

```
29 Вызывает Super::OnGameFeatureRegistering()
31 Записывает в ContentBundleClient значение FContentBundleClient::CreateClient(ContentBundleDescriptor, GetTypedOuter<UGameFeatureData>()->GetName())
33 Ветка препроцессора — #if WITH_EDITOR
34   Если (IsRunningCommandlet() && ContentBundleClient != nullptr)
36     Вызывает ContentBundleClient->RequestContentInjection()
```

<a id="sym-610752"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWPContent.cpp, строка 41 · function

```
void UGameFeatureAction_AddWPContent::OnGameFeatureUnregistering()
```

AST · строки 41–50

```
43 Если (ContentBundleClient != nullptr)
45   Вызывает ContentBundleClient->RequestUnregister()
46   Записывает в ContentBundleClient значение nullptr
49 Вызывает Super::OnGameFeatureUnregistering()
```

<a id="sym-610753"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWPContent.cpp, строка 52 · function

```
void UGameFeatureAction_AddWPContent::OnGameFeatureActivating()
```

AST · строки 52–60

```
54 Вызывает Super::OnGameFeatureActivating()
56 Если (ContentBundleClient)
58   Вызывает ContentBundleClient->RequestContentInjection()
```

<a id="sym-610754"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWPContent.cpp, строка 62 · function

```
void UGameFeatureAction_AddWPContent::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 62–70

```
64 Если (ContentBundleClient)
66   Вызывает ContentBundleClient->RequestRemoveContent()
69 Вызывает Super::OnGameFeatureDeactivating(Context)
```

<a id="sym-610755"></a>

## UGameFeatureAction_AddWorldPartitionContent::UGameFeatureAction_AddWorldPartitionContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 13 · function

```
UGameFeatureAction_AddWorldPartitionContent::UGameFeatureAction_AddWorldPartitionContent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-610756"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 18 · function

```
void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureRegistering()
```

AST · строки 18–26

```
20 Вызывает Super::OnGameFeatureRegistering()
21 Если (ExternalDataLayerAsset)
23   Вызывает check(IsValid(ExternalDataLayerAsset))
24   Вызывает UExternalDataLayerEngineSubsystem::Get().RegisterExternalDataLayerAsset(ExternalDataLayerAsset, this)
```

<a id="sym-610757"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 28 · function

```
void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureUnregistering()
```

AST · строки 28–36

```
30 Если (ExternalDataLayerAsset)
32   Вызывает check(IsValid(ExternalDataLayerAsset))
33   Вызывает UExternalDataLayerEngineSubsystem::Get().UnregisterExternalDataLayerAsset(ExternalDataLayerAsset, this)
35 Вызывает Super::OnGameFeatureUnregistering()
```

<a id="sym-610758"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 38 · function

```
void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

AST · строки 38–47

```
40 Вызывает Super::OnGameFeatureActivating(Context)
42 Если (ExternalDataLayerAsset && ShouldActivateExternalDataLayer())
44   Вызывает check(IsValid(ExternalDataLayerAsset))
45   Вызывает UExternalDataLayerEngineSubsystem::Get().ActivateExternalDataLayerAsset(ExternalDataLayerAsset, this)
```

<a id="sym-610759"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 49 · function

```
void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 49–57

```
51 Если (ExternalDataLayerAsset)
53   Вызывает check(IsValid(ExternalDataLayerAsset))
54   Вызывает UExternalDataLayerEngineSubsystem::Get().DeactivateExternalDataLayerAsset(ExternalDataLayerAsset, this)
56 Вызывает Super::OnGameFeatureDeactivating(Context)
```

<a id="sym-610760"></a>

## UGameFeatureAction_AddWorldPartitionContent::ShouldActivateExternalDataLayer

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 59 · function

```
bool UGameFeatureAction_AddWorldPartitionContent::ShouldActivateExternalDataLayer() const
```

AST · строки 59–75

```
61 Если (RequiredCVar.IsNone())
63   Возвращает true
66 Объявляет — const IConsoleVariable* RequiredCVarPtr = IConsoleManager::Get().FindConsoleVariable(*RequiredCVar.ToString());
67 Если (!RequiredCVarPtr)
69   Вызывает UE_LOG(LogGameFeatures, Display, TEXT("[%ls] RequiredCVarName '%ls' could not be found; treating ExternalDataLayer as inactive."), *GetFullName(), *RequiredCVar.ToString())
71   Возвращает false
74 Возвращает RequiredCVarPtr->GetBool()
```

<a id="sym-610761"></a>

## UGameFeatureAction_AddWorldPartitionContent::PreEditChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 79 · function

```
void UGameFeatureAction_AddWorldPartitionContent::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 79–88

```
81 Вызывает Super::PreEditChange(PropertyThatWillChange)
83 Вызывает PreEditChangeExternalDataLayerAsset.Reset()
84 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(UGameFeatureAction_AddWorldPartitionContent, ExternalDataLayerAsset))
86   Записывает в PreEditChangeExternalDataLayerAsset значение ExternalDataLayerAsset
```

<a id="sym-610762"></a>

## UGameFeatureAction_AddWorldPartitionContent::PostEditChangeProperty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 90 · function

```
void UGameFeatureAction_AddWorldPartitionContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 90–102

```
92 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UGameFeatureAction_AddWorldPartitionContent, ExternalDataLayerAsset))
94   Если (PreEditChangeExternalDataLayerAsset != ExternalDataLayerAsset)
96     Вызывает OnExternalDataLayerAssetChanged(PreEditChangeExternalDataLayerAsset.Get(), ExternalDataLayerAsset)
99 Вызывает PreEditChangeExternalDataLayerAsset.Reset()
101 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-610763"></a>

## UGameFeatureAction_AddWorldPartitionContent::PreEditUndo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 104 · function

```
void UGameFeatureAction_AddWorldPartitionContent::PreEditUndo()
```

AST · строки 104–109

```
106 Вызывает Super::PreEditUndo()
108 Записывает в PreEditUndoExternalDataLayerAsset значение ExternalDataLayerAsset
```

<a id="sym-610764"></a>

## UGameFeatureAction_AddWorldPartitionContent::PostEditUndo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 111 · function

```
void UGameFeatureAction_AddWorldPartitionContent::PostEditUndo()
```

AST · строки 111–120

```
113 Если (PreEditUndoExternalDataLayerAsset != ExternalDataLayerAsset)
115   Вызывает OnExternalDataLayerAssetChanged(PreEditUndoExternalDataLayerAsset.Get(), ExternalDataLayerAsset)
117 Вызывает PreEditUndoExternalDataLayerAsset.Reset()
119 Вызывает Super::PostEditUndo()
```

<a id="sym-610765"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnExternalDataLayerAssetChanged

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AddWorldPartitionContent.cpp, строка 122 · function

```
void UGameFeatureAction_AddWorldPartitionContent::OnExternalDataLayerAssetChanged(const UExternalDataLayerAsset * OldAsset,const UExternalDataLayerAsset * NewAsset)
```

AST · строки 122–148

```
126 Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get();
127 Если (OldAsset)
129   Вызывает check(IsValid(OldAsset))
130   Если (ExternalDataLayerEngineSubsystem.IsExternalDataLayerAssetRegistered(OldAsset, this))
132     Вызывает ExternalDataLayerEngineSubsystem.UnregisterExternalDataLayerAsset(OldAsset, this)
136 Если (NewAsset)
138   Вызывает check(IsValid(NewAsset))
139   Если (IsGameFeaturePluginRegistered() && !ExternalDataLayerEngineSubsystem.IsExternalDataLayerAssetRegistered(NewAsset, this))
141     Вызывает ExternalDataLayerEngineSubsystem.RegisterExternalDataLayerAsset(NewAsset, this)
143   Если (IsGameFeaturePluginActive() && !ExternalDataLayerEngineSubsystem.IsExternalDataLayerAssetActive(NewAsset, this))
145     Вызывает ExternalDataLayerEngineSubsystem.ActivateExternalDataLayerAsset(NewAsset, this)
```

<a id="sym-610766"></a>

## UGameFeatureAction_AudioActionBase::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AudioActionBase.cpp, строка 10 · function

```
void UGameFeatureAction_AudioActionBase::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

AST · строки 10–23

```
12 Записывает в DeviceCreatedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddUObject(this, &UGameFeatureAction_AudioActionBase::OnDeviceCreated)
13 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddUObject(this, &UGameFeatureAction_AudioActionBase::OnDeviceDestroyed)
16 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
18   Вызывает AudioDeviceManager->IterateOverAllDevices([this](Audio::FDeviceId DeviceId, FAudioDevice* InDevice) { AddToDevice(FAudioDeviceManager::Get()->GetAudioDevice(DeviceId)); })
```

<a id="sym-610767"></a>

## UGameFeatureAction_AudioActionBase::OnGameFeatureActivating::__anon48509a020102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AudioActionBase.cpp, строка 19 · function

```
UGameFeatureAction_AudioActionBase::OnGameFeatureActivating::__anon48509a020102(Audio::FDeviceId DeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [this]
20 Вызывает AddToDevice(FAudioDeviceManager::Get()->GetAudioDevice(DeviceId))
```

<a id="sym-610768"></a>

## UGameFeatureAction_AudioActionBase::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AudioActionBase.cpp, строка 25 · function

```
void UGameFeatureAction_AudioActionBase::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 25–38

```
28 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
30   Вызывает AudioDeviceManager->IterateOverAllDevices([this](Audio::FDeviceId DeviceId, FAudioDevice* InDevice) { RemoveFromDevice(FAudioDeviceManager::Get()->GetAudioDevice(DeviceId)); })
36 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle)
37 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-610769"></a>

## UGameFeatureAction_AudioActionBase::OnGameFeatureDeactivating::__anon48509a020202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AudioActionBase.cpp, строка 31 · function

```
UGameFeatureAction_AudioActionBase::OnGameFeatureDeactivating::__anon48509a020202(Audio::FDeviceId DeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [this]
32 Вызывает RemoveFromDevice(FAudioDeviceManager::Get()->GetAudioDevice(DeviceId))
```

<a id="sym-610770"></a>

## UGameFeatureAction_AudioActionBase::OnDeviceCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AudioActionBase.cpp, строка 40 · function

```
void UGameFeatureAction_AudioActionBase::OnDeviceCreated(Audio::FDeviceId InDeviceId)
```

AST · строки 40–46

```
42 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
44   Вызывает AddToDevice(AudioDeviceManager->GetAudioDevice(InDeviceId))
```

<a id="sym-610771"></a>

## UGameFeatureAction_AudioActionBase::OnDeviceDestroyed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_AudioActionBase.cpp, строка 48 · function

```
void UGameFeatureAction_AudioActionBase::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

AST · строки 48–58

```
50 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
52   Объявляет — FAudioDeviceHandle AudioDeviceHandle = AudioDeviceManager->GetAudioDevice(InDeviceId);
53   Если (AudioDeviceHandle.IsValid())
55     Вызывает RemoveFromDevice(AudioDeviceHandle)
```

<a id="sym-610772"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 17 · function

```
void UGameFeatureAction_DataRegistry::OnGameFeatureRegistering()
```

AST с фрагментами · строки 17–40

```
19 Вызывает Super::OnGameFeatureRegistering()
21 Если (ShouldPreloadAtRegistration())
25   Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
26   Если (ensure(DataRegistrySubsystem))
28     Перебор — for (const TSoftObjectPtr<UDataRegistry>& RegistryToAdd : RegistriesToAdd)
30       Если (!RegistryToAdd.IsNull())
32         Объявляет — const FSoftObjectPath RegistryPath = RegistryToAdd.ToSoftObjectPath();
34         Вызывает UE_LOGF(LogGameFeatures, Log, "OnGameFeatureRegistering %ls: Preloading DataRegistry %ls for editor preview", *GetPathName(), *RegistryPath.ToString())
35         Вызывает DataRegistrySubsystem->LoadRegistryPath(RegistryPath)
```

<a id="sym-610773"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 42 · function

```
void UGameFeatureAction_DataRegistry::OnGameFeatureActivating()
```

AST с фрагментами · строки 42–88

```
44 Вызывает Super::OnGameFeatureActivating()
46 Если (ShouldPreloadAtRegistration())
49   Завершает вызов без значения
52 Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
53 Если (ensure(DataRegistrySubsystem))
55   Перебор — for (const TSoftObjectPtr<UDataRegistry>& RegistryToAdd : RegistriesToAdd)
57     Если (!RegistryToAdd.IsNull())
59       Объявляет — const FSoftObjectPath RegistryPath = RegistryToAdd.ToSoftObjectPath();
61       Ветка препроцессора — #if !UE_BUILD_SHIPPING
63         Если (DataRegistrySubsystem->AreRegistriesInitialized())
65           Объявляет — UDataRegistry* LoadedRegistry = RegistryToAdd.Get();
66           Если (!LoadedRegistry)
68             Вызывает UE_LOGF(LogGameFeatures, Log, "OnGameFeatureActivating %ls: DataRegistry %ls was not loaded before activation, this may cause a long hitch", *GetPathName(), *RegistryPath.ToString())
70           Иначе
73             Объявляет — TArray<UDataRegistry*> RegistryList;
74             Вызывает DataRegistrySubsystem->GetAllRegistries(RegistryList)
76             Если (RegistryList.Contains(LoadedRegistry))
78               Вызывает UE_LOGF(LogGameFeatures, Log, "OnGameFeatureActivating %ls: DataRegistry %ls is already enabled from another source! This can cause problems on deactivation", *GetPathName(), *RegistryPath.ToString())
84       Вызывает DataRegistrySubsystem->LoadRegistryPath(RegistryPath)
```

<a id="sym-610774"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 90 · function

```
void UGameFeatureAction_DataRegistry::OnGameFeatureUnregistering()
```

AST с фрагментами · строки 90–113

```
92 Вызывает Super::OnGameFeatureUnregistering()
94 Если (ShouldPreloadAtRegistration())
96   Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
97   Если (ensure(DataRegistrySubsystem))
99     Перебор — for (const TSoftObjectPtr<UDataRegistry>& RegistryToAdd : RegistriesToAdd)
101       Если (!RegistryToAdd.IsNull())
103         Объявляет — const FSoftObjectPath RegistryPath = RegistryToAdd.ToSoftObjectPath();
106         Вызывает UE_LOGF(LogGameFeatures, Log, "OnGameFeatureUnregistering %ls: Temporarily disabling preloaded DataRegistry %ls", *GetPathName(), *RegistryPath.ToString())
108         Вызывает DataRegistrySubsystem->IgnoreRegistryPath(RegistryPath)
```

<a id="sym-610775"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 115 · function

```
void UGameFeatureAction_DataRegistry::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 115–138

```
117 Вызывает Super::OnGameFeatureDeactivating(Context)
119 Если (ShouldPreloadAtRegistration())
122   Завершает вызов без значения
125 Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
126 Если (ensure(DataRegistrySubsystem))
128   Перебор — for (const TSoftObjectPtr<UDataRegistry>& RegistryToAdd : RegistriesToAdd)
130     Если (!RegistryToAdd.IsNull())
133       Объявляет — const FSoftObjectPath RegistryPath = RegistryToAdd.ToSoftObjectPath();
134       Вызывает DataRegistrySubsystem->IgnoreRegistryPath(RegistryPath)
```

<a id="sym-610776"></a>

## UGameFeatureAction_DataRegistry::ShouldPreloadAtRegistration

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 140 · function

```
bool UGameFeatureAction_DataRegistry::ShouldPreloadAtRegistration()
```

AST · строки 140–150

```
142 Если (IsRunningCommandlet())
144   Возвращает bPreloadInCommandlets
146 Иначе
148   Возвращает GIsEditor && bPreloadInEditor
```

<a id="sym-610777"></a>

## UGameFeatureAction_DataRegistry::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 153 · function

```
void UGameFeatureAction_DataRegistry::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

AST · строки 153–168

```
155 Вызывает Super::AddAdditionalAssetBundleData(AssetBundleData)
156 Перебор — for (const TSoftObjectPtr<UDataRegistry>& RegistryToAdd : RegistriesToAdd)
158   Если (!RegistryToAdd.IsNull())
160     Объявляет — const FTopLevelAssetPath RegistryPath = RegistryToAdd.ToSoftObjectPath().GetAssetPath();
164     Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateClient, RegistryPath)
165     Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateServer, RegistryPath)
```

<a id="sym-610778"></a>

## UGameFeatureAction_DataRegistry::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistry.cpp, строка 172 · function

```
EDataValidationResult UGameFeatureAction_DataRegistry::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 172–189

```
174 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
176 Объявляет — int32 EntryIndex = 0;
177 Перебор — for (const TSoftObjectPtr<UDataRegistry>& RegistryToAdd : RegistriesToAdd)
179   Если (RegistryToAdd.IsNull())
181     Вызывает Context.AddError(FText::Format(LOCTEXT("DataRegistryMissingSource", "No valid data registry specified at index {0} in RegistriesToAdd"), FText::AsNumber(EntryIndex)))
182     Записывает в Result значение EDataValidationResult::Invalid
185   Операция — ++EntryIndex
188 Возвращает Result
```

<a id="sym-610779"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 21 · function

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureRegistering()
```

AST с фрагментами · строки 21–54

```
23 Вызывает Super::OnGameFeatureRegistering()
25 Если (ShouldPreloadAtRegistration())
29   Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
30   Если (ensure(DataRegistrySubsystem))
32     Перебор — for (const FDataRegistrySourceToAdd& RegistrySource : SourcesToAdd)
35       Объявляет — TMap<FDataRegistryType, TArray<FSoftObjectPath>> AssetMap;
36       Объявляет — TArray<FSoftObjectPath>& AssetList = AssetMap.Add(RegistrySource.RegistryToAddTo);
38       Если (!RegistrySource.DataTableToAdd.IsNull())
40         Вызывает UE_LOGF(LogGameFeatures, Log, "OnGameFeatureRegistering %ls: Preloading DataRegistrySource %ls for editor preview", *GetPathName(), *RegistrySource.DataTableToAdd.ToString()) AssetList.Add(RegistrySource.DataTableToAdd.ToSoftObjectPath())
44       Если (!RegistrySource.CurveTableToAdd.IsNull())
46         Вызывает UE_LOGF(LogGameFeatures, Log, "OnGameFeatureRegistering %ls: Preloading DataRegistrySource %ls for editor preview", *GetPathName(), *RegistrySource.CurveTableToAdd.ToString()) AssetList.Add(RegistrySource.CurveTableToAdd.ToSoftObjectPath())
50       Вызывает DataRegistrySubsystem->PreregisterSpecificAssets(AssetMap, RegistrySource.AssetPriority)
```

<a id="sym-610780"></a>

## UGameFeatureAction_DataRegistrySource::RegisterRuntimeSources

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 56 · function

```
void UGameFeatureAction_DataRegistrySource::RegisterRuntimeSources()
```

AST с фрагментами · строки 56–111

```
58 Если (ShouldPreloadAtRegistration())
61   Завершает вызов без значения
64 Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
65 Если (ensure(DataRegistrySubsystem))
67   Объявляет — UGameFeaturesProjectPolicies& Policy = UGameFeaturesSubsystem::Get().GetPolicy<UGameFeaturesProjectPolicies>();
68   Объявляет — bool bIsClient, bIsServer;
70   Вызывает Policy.GetGameFeatureLoadingMode(bIsClient, bIsServer)
72   Перебор — for (const FDataRegistrySourceToAdd& RegistrySource : SourcesToAdd)
74     Объявляет — const bool bShouldAdd = (bIsServer && RegistrySource.bServerSource) || (bIsClient && RegistrySource.bClientSource);
75     Если (bShouldAdd)
77       Объявляет — TMap<FDataRegistryType, TArray<FSoftObjectPath>> AssetMap;
78       Объявляет — TArray<FSoftObjectPath>& AssetList = AssetMap.Add(RegistrySource.RegistryToAddTo);
80       Если (!RegistrySource.DataTableToAdd.IsNull())
82         Вызывает AssetList.Add(RegistrySource.DataTableToAdd.ToSoftObjectPath())
85       Если (!RegistrySource.CurveTableToAdd.IsNull())
87         Вызывает AssetList.Add(RegistrySource.CurveTableToAdd.ToSoftObjectPath())
90       Ветка препроцессора — #if !UE_BUILD_SHIPPING
92         Если (DataRegistrySubsystem->AreRegistriesInitialized())
94           Если (!RegistrySource.DataTableToAdd.IsNull() && !RegistrySource.DataTableToAdd.IsValid())
96             Вызывает UE_LOGF(LogGameFeatures, Log, "RegisterRuntimeSources %ls: DataRegistry source asset %ls was not loaded before activation, this may cause a long hitch", *GetPathName(), *RegistrySource.DataTableToAdd.ToString())
99           Если (!RegistrySource.CurveTableToAdd.IsNull() && !RegistrySource.CurveTableToAdd.IsValid())
101             Вызывает UE_LOGF(LogGameFeatures, Log, "RegisterRuntimeSources %ls: DataRegistry source asset %ls was not loaded before activation, this may cause a long hitch", *GetPathName(), *RegistrySource.DataTableToAdd.ToString())
107       Вызывает DataRegistrySubsystem->PreregisterSpecificAssets(AssetMap, RegistrySource.AssetPriority)
```

<a id="sym-610781"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 113 · function

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

AST · строки 113–118

```
115 Вызывает Super::OnGameFeatureActivating(Context)
117 Вызывает RegisterRuntimeSources()
```

<a id="sym-610782"></a>

## UGameFeatureAction_DataRegistrySource::UnregisterSources

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 120 · function

```
void UGameFeatureAction_DataRegistrySource::UnregisterSources()
```

AST с фрагментами · строки 120–152

```
122 Объявляет — UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get();
123 Если (ensure(DataRegistrySubsystem))
125   Перебор — for (const FDataRegistrySourceToAdd& RegistrySource : SourcesToAdd)
127     Если (!RegistrySource.DataTableToAdd.IsNull())
129       Если (!DataRegistrySubsystem->UnregisterSpecificAsset(RegistrySource.RegistryToAddTo, RegistrySource.DataTableToAdd.ToSoftObjectPath()))
131         Вызывает UE_LOGF(LogGameFeatures, Log, "UnregisterSources %ls: DataRegistry data table %ls failed to unregister", *GetPathName(), *RegistrySource.DataTableToAdd.ToString())
133       Иначе
135         Вызывает UE_LOGF(LogGameFeatures, Log, "UnregisterSources %ls: Temporarily disabling data table %ls", *GetPathName(), *RegistrySource.DataTableToAdd.ToString())
139     Если (!RegistrySource.CurveTableToAdd.IsNull())
141       Если (!DataRegistrySubsystem->UnregisterSpecificAsset(RegistrySource.RegistryToAddTo, RegistrySource.CurveTableToAdd.ToSoftObjectPath()))
143         Вызывает UE_LOGF(LogGameFeatures, Log, "UnregisterSources %ls: DataRegistry curve table %ls failed to unregister", *GetPathName(), *RegistrySource.CurveTableToAdd.ToString())
145       Иначе
147         Вызывает UE_LOGF(LogGameFeatures, Log, "UnregisterSources %ls: Temporarily disabling curve table %ls", *GetPathName(), *RegistrySource.CurveTableToAdd.ToString())
```

<a id="sym-610783"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 154 · function

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureUnregistering()
```

AST · строки 154–163

```
156 Вызывает Super::OnGameFeatureUnregistering()
158 Если (ShouldPreloadAtRegistration())
161   Вызывает UnregisterSources()
```

<a id="sym-610784"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 165 · function

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 165–176

```
167 Вызывает Super::OnGameFeatureDeactivating(Context)
169 Если (ShouldPreloadAtRegistration())
172   Завершает вызов без значения
175 Вызывает UnregisterSources()
```

<a id="sym-610785"></a>

## UGameFeatureAction_DataRegistrySource::ShouldPreloadAtRegistration

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 178 · function

```
bool UGameFeatureAction_DataRegistrySource::ShouldPreloadAtRegistration()
```

AST · строки 178–182

```
181 Возвращает (GIsEditor && !IsRunningCommandlet() && bPreloadInEditor)
```

<a id="sym-610786"></a>

## UGameFeatureAction_DataRegistrySource::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 185 · function

```
void UGameFeatureAction_DataRegistrySource::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

AST · строки 185–219

```
187 Вызывает Super::AddAdditionalAssetBundleData(AssetBundleData)
188 Перебор — for (const FDataRegistrySourceToAdd& RegistrySource : SourcesToAdd)
193   Если (!RegistrySource.DataTableToAdd.IsNull())
195     Объявляет — const FTopLevelAssetPath DataTableSourcePath = RegistrySource.DataTableToAdd.ToSoftObjectPath().GetAssetPath();
196     Если (RegistrySource.bClientSource)
198       Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateClient, DataTableSourcePath)
200     Если (RegistrySource.bServerSource)
202       Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateServer, DataTableSourcePath)
206   Если (!RegistrySource.CurveTableToAdd.IsNull())
208     Объявляет — const FTopLevelAssetPath CurveTableSourcePath = RegistrySource.CurveTableToAdd.ToSoftObjectPath().GetAssetPath();
209     Если (RegistrySource.bClientSource)
211       Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateClient, CurveTableSourcePath)
213     Если (RegistrySource.bServerSource)
215       Вызывает AssetBundleData.AddBundleAsset(UGameFeaturesSubsystemSettings::LoadStateServer, CurveTableSourcePath)
```

<a id="sym-610787"></a>

## UGameFeatureAction_DataRegistrySource::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 223 · function

```
EDataValidationResult UGameFeatureAction_DataRegistrySource::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 223–276

```
225 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
227 Объявляет — int32 EntryIndex = 0;
228 Перебор — for (const FDataRegistrySourceToAdd& Entry : SourcesToAdd)
230   Если (Entry.CurveTableToAdd.IsNull() && Entry.DataTableToAdd.IsNull())
232     Вызывает Context.AddError(FText::Format(LOCTEXT("DataRegistrySourceMissingSource", "No valid data table or curve table specified at index {0} in SourcesToAdd"), FText::AsNumber(EntryIndex)))
233     Записывает в Result значение EDataValidationResult::Invalid
236   Если (!Entry.CurveTableToAdd.IsNull())
238     Объявляет — FAssetData TableAssetData = IAssetRegistry::Get()->GetAssetByObjectPath(Entry.CurveTableToAdd.ToSoftObjectPath());
241     Если (!TableAssetData.IsValid() || !TableAssetData.AssetClassPath.GetAssetName().ToString().Contains(TEXT("CurveTable")))
243       Вызывает Context.AddError(FText::Format(LOCTEXT("DataRegistrySourceMissingCurveTable", "Path {0} does not point to valid curvetable at index {1} in SourcesToAdd"), FText::FromString(Entry.CurveTableToAdd.ToString()), FText::AsNumber(EntryIndex)))
244       Записывает в Result значение EDataValidationResult::Invalid
248   Если (!Entry.DataTableToAdd.IsNull())
250     Объявляет — FAssetData TableAssetData = IAssetRegistry::Get()->GetAssetByObjectPath(Entry.DataTableToAdd.ToSoftObjectPath());
253     Если (!TableAssetData.IsValid() || !TableAssetData.AssetClassPath.GetAssetName().ToString().Contains(TEXT("DataTable")))
255       Вызывает Context.AddError(FText::Format(LOCTEXT("DataRegistrySourceMissingDataTable", "Path {0} does not point to valid datatable at index {1} in SourcesToAdd"), FText::FromString(Entry.DataTableToAdd.ToString()), FText::AsNumber(EntryIndex)))
256       Записывает в Result значение EDataValidationResult::Invalid
260   Если (Entry.bServerSource == false && Entry.bClientSource == false)
262     Вызывает Context.AddError(FText::Format(LOCTEXT("DataRegistrySourceNeverUsed", "Source not specified to load on either client or server, it will be unused at index {0} in SourcesToAdd"), FText::AsNumber(EntryIndex)))
263     Записывает в Result значение EDataValidationResult::Invalid
266   Если (Entry.RegistryToAddTo.IsNone())
268     Вызывает Context.AddError(FText::Format(LOCTEXT("DataRegistrySourceInvalidRegistry", "Source specified an invalid name (NONE) as the target registry at index {0} in SourcesToAdd"), FText::AsNumber(EntryIndex)))
269     Записывает в Result значение EDataValidationResult::Invalid
272   Операция — ++EntryIndex
275 Возвращает Result
```

<a id="sym-610788"></a>

## UGameFeatureAction_DataRegistrySource::AddSource

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureAction_DataRegistrySource.cpp, строка 280 · function

```
void UGameFeatureAction_DataRegistrySource::AddSource(const FDataRegistrySourceToAdd & NewSource)
```

Передаёт управление SourcesToAdd.Add с аргументами NewSource. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает SourcesToAdd.Add(NewSource)
```

<a id="sym-610789"></a>

## UGameFeatureData::UpdateAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 45 · function

```
void UGameFeatureData::UpdateAssetBundleData()
```

AST · строки 45–56

```
47 Вызывает Super::UpdateAssetBundleData()
49 Перебор — for (UGameFeatureAction* Action : Actions)
51   Если (Action)
53     Вызывает Action->AddAdditionalAssetBundleData(AssetBundleData)
```

<a id="sym-610790"></a>

## UGameFeatureData::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 60 · function

```
EDataValidationResult UGameFeatureData::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 60–82

```
62 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
64 Объявляет — int32 EntryIndex = 0;
65 Перебор — for (const UGameFeatureAction* Action : Actions)
67   Если (Action)
69     Объявляет — EDataValidationResult ChildResult = Action->IsDataValid(Context);
70     Записывает в Result значение CombineDataValidationResults(Result, ChildResult)
72   Иначе
74     Записывает в Result значение EDataValidationResult::Invalid
75     Вызывает Context.AddError(FText::Format(LOCTEXT("ActionEntryIsNull", "Null entry at index {0} in Actions"), FText::AsNumber(EntryIndex)))
78   Операция — ++EntryIndex
81 Возвращает Result
```

<a id="sym-610791"></a>

## GameFeatureData::FScopeGlobalCoreRedirectAdded::FScopeGlobalCoreRedirectAdded

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 97 · function

```
GameFeatureData::FScopeGlobalCoreRedirectAdded::FScopeGlobalCoreRedirectAdded(const FString & PluginName,const FString & PluginConfigFilename)
```

AST · строки 97–115

```
99 Если (!IsRunningCookCommandlet())
101   Завершает вызов без значения
104 Объявляет — FCoreRedirects::FGlobalCoreRedirectAddedEvent* Event = FCoreRedirects::GetOnGlobalCoreRedirectAdded();
105 Если (!Event)
107   Завершает вызов без значения
110 Записывает в OnGlobalCoreRedirectAddedHandle значение Event->AddLambda([&PluginName, &PluginConfigFilename](const FCoreRedirect& CoreRedirect) { UE_LOGF(LogGameFeatures, Warning, "Plugin %ls added global core redirect defined in file %ls (%ls -> %ls). This will trigger useless recooks.", *PluginName, *PluginConfigFilename, *CoreRedirect.OldName.ToString(), *CoreRedirect.NewName.ToString()); })
```

<a id="sym-610792"></a>

## GameFeatureData::FScopeGlobalCoreRedirectAdded::FScopeGlobalCoreRedirectAdded::__anonea3412f40102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 111 · function

```
GameFeatureData::FScopeGlobalCoreRedirectAdded::FScopeGlobalCoreRedirectAdded::__anonea3412f40102(const FCoreRedirect& CoreRedirect)
```

Лямбда AST · строки 111–114

```
110 Захват лямбды — [&PluginName, &PluginConfigFilename]
112 Вызывает UE_LOGF(LogGameFeatures, Warning, "Plugin %ls added global core redirect defined in file %ls (%ls -> %ls). This will trigger useless recooks.", *PluginName, *PluginConfigFilename, *CoreRedirect.OldName.ToString(), *CoreRedirect.NewName.ToString())
```

<a id="sym-610793"></a>

## GameFeatureData::FScopeGlobalCoreRedirectAdded::~FScopeGlobalCoreRedirectAdded

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 117 · function

```
GameFeatureData::FScopeGlobalCoreRedirectAdded::~FScopeGlobalCoreRedirectAdded()
```

AST · строки 117–123

```
119 Если (OnGlobalCoreRedirectAddedHandle.IsValid())
121   Вызывает FCoreRedirects::GetOnGlobalCoreRedirectAdded()->Remove(OnGlobalCoreRedirectAddedHandle)
```

<a id="sym-610794"></a>

## ProcessDeprecation

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 141 · function

```
void ProcessDeprecation(const FString & File)
```

AST · строки 141–171

```
143 Если (!IsInGameThread())
145   Вызывает AsyncTask(ENamedThreads::GameThread, [File]() { ProcessDeprecation(File); })
146   Завершает вызов без значения
149 Объявляет — FFormatNamedArguments Arguments;
150 Вызывает Arguments.Add(TEXT("File"), FText::FromString(File))
151 Объявляет — FText Msg = FText::Format(LOCTEXT("DeprecatedGFPConfig", "Found a deprecated, old-style, GFP config file '{File}'. Rename if to the new Default<PluginName>.ini style, and MAKE SURE to add + tokens before array properties (like other ini files would have). In the future, this file will not be loaded."), Arguments);
169 Вызывает UE_LOGF(LogConfig, Warning, "%ls", *Msg.ToString())
```

<a id="sym-610795"></a>

## ProcessDeprecation::__anonea3412f40202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 145 · function

```
ProcessDeprecation::__anonea3412f40202()
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [File]
145 Вызывает ProcessDeprecation(File)
```

<a id="sym-610796"></a>

## UGameFeatureData::InitializeBasePluginIniFile

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 173 · function

```
void UGameFeatureData::InitializeBasePluginIniFile(const FString & PluginInstalledFilename)
```

AST · строки 173–269

```
175 Объявляет — const FString PluginName = FPaths::GetBaseFilename(PluginInstalledFilename);
177 Объявляет — static bool bUseNewDynamicLayers = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewDynamicLayers"))->GetInt() != 0;
178 Объявляет — bool bIncludePluginNameInBranchName = true;
184 Объявляет — const FString PluginConfigDir = FPaths::GetPath(PluginInstalledFilename) / TEXT("Config/");
185 Объявляет — const FString EngineConfigDir = FPaths::EngineConfigDir();
187 Объявляет — const bool bIsBaseIniName = false;
188 Объявляет — const bool bForceReloadFromDisk = false;
189 Объявляет — const bool bWriteDestIni = false;
192 Объявляет — FString PluginConfigFilename = GConfig->GetConfigFilename(*PluginName);
195 Объявляет — FConfigFile& PluginConfig = GConfig->Add(PluginConfigFilename, FConfigFile());
196 Если (FConfigCacheIni::LoadExternalIniFile(PluginConfig, *PluginName, *EngineConfigDir, *PluginConfigDir, bIsBaseIniName, nullptr, bForceReloadFromDisk, bWriteDestIni))
198   Вызывает ProcessDeprecation(PluginConfigFilename)
201   Если (bUseNewDynamicLayers)
203     Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
204     Вызывает FConfigCacheIni::RegisterPlugin(*Plugin->GetName(), Plugin->GetBaseDir(), Plugin->GetExtensionBaseDirs(), DynamicLayerPriority::GameFeature, bIncludePluginNameInBranchName)
207   Объявляет — GameFeatureData::FScopeGlobalCoreRedirectAdded ScopeWarnOnDlcAddingGlobalCoreRedirect(PluginName, PluginConfigFilename);
209   Вызывает FCoreRedirects::ReadRedirectsFromIni(PluginConfigFilename)
210   Вызывает ReloadConfigs(PluginConfig)
212   Завершает вызов без значения
216 Вызывает GConfig->Remove(PluginConfigFilename)
219 Если (bUseNewDynamicLayers)
221   Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
225   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Loading GameFeature base plugin hierarchy for %ls", *PluginName)
228   Вызывает FConfigCacheIni::RegisterPlugin(*Plugin->GetName(), Plugin->GetBaseDir(), Plugin->GetExtensionBaseDirs(), DynamicLayerPriority::GameFeature, bIncludePluginNameInBranchName)
231   Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
232   Объявляет — FString PluginConfigFilename;
233   Записывает в Context.ConfigFileTag значение *Plugin->GetName()
234   Вызывает Context.Load(*PluginName, PluginConfigFilename)
236   Объявляет — FConfigFile* PluginConfig = GConfig->Find(PluginConfigFilename);
237   Если (PluginConfig)
239     Вызывает ReloadConfigs(*PluginConfig)
242   Объявляет — GameFeatureData::FScopeGlobalCoreRedirectAdded ScopeWarnOnDlcAddingGlobalCoreRedirect(PluginName, PluginConfigFilename);
245   Вызывает FCoreRedirects::ReadRedirectsFromIni(PluginConfigFilename)
247   Завершает вызов без значения
252 Объявляет — FString PluginConfigFilename = GConfig->GetConfigFilename(*PluginName);
253 Объявляет — FConfigFile& PluginConfig = GConfig->Add(PluginConfigFilename, FConfigFile());
254 Объявляет — FConfigContext Context = FConfigContext::ReadIntoPluginFile(PluginConfig, *FPaths::GetPath(PluginInstalledFilename), IPluginManager::Get().FindPluginFromPath(PluginName)->GetExtensionBaseDirs());
257 Если (!Context.Load(*PluginName))
260   Вызывает GConfig->Remove(PluginConfigFilename)
262 Иначе
264   Объявляет — GameFeatureData::FScopeGlobalCoreRedirectAdded ScopeWarnOnDlcAddingGlobalCoreRedirect(PluginName, PluginConfigFilename);
265   Вызывает FCoreRedirects::ReadRedirectsFromIni(PluginConfigFilename)
266   Вызывает ReloadConfigs(PluginConfig)
```

<a id="sym-610797"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 271 · function

```
void UGameFeatureData::InitializeHierarchicalPluginIniFiles(const FString & PluginInstalledFilename)
```

AST с фрагментами · строки 271–689

```
273 Объявляет — static bool bUseNewDynamicLayers = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewDynamicLayers"))->GetInt() != 0;
274 Если (bUseNewDynamicLayers)
276   Объявляет — const FName PluginName = *FPaths::GetBaseFilename(PluginInstalledFilename);
280   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Loading GameFeature config modification for %ls", *PluginName.ToString())
282   Вызывает UE::DynamicConfig::PerformDynamicConfig(PluginName, [PluginName](FConfigModificationTracker* ChangeTracker) { // set which sections to track for cvars, with their priority ChangeTracker->CVars.Add(TEXT("PluginCVars_LowPriority")).CVarPriority = (int)ECVF_SetByPluginLowPriority; ChangeTracker->CVars.Add(TEXT("PluginCVars_HighPriority")).CVarPriority = (int)ECVF_SetByPluginHighPriority; #if !UE_BUILD_SHIPPING // track the loaded files so we can log potential filenames below in the ensure ChangeTracker->bTrackLoadedFiles = true; #endif // apply plugin modifications from this plugin to the everything FConfigCacheIni::AddPluginToAllBranches(PluginName, ChangeTracker); #if !UE_BUILD_SHIPPING for (const TPair<FName, TSet<FString>>& Pair : ChangeTracker->ModifiedSectionsPerBranch) { ensureAlwaysMsgf(!Pair.Value.Contains(TEXT("ConsoleVariables")) && !Pair.Value.Contains(TEXT("ConsoleVariables_HighPriority")), TEXT("GameFeaturePlugins .ini files should no longer use [ConsoleVariables] or [ConsoleVariables_HighPriority] sections. Instead, use [PluginCVars_LowPriority] and [PluginCVars_HighPriority]. The old naming is in one or more of: '%s'."), *FString::Join(ChangeTracker->LoadedFiles, TEXT(", "))); } #endif })
305   Вызывает UE::DynamicConfig::PerformDynamicConfig(PluginName, [PluginName](FConfigModificationTracker* ChangeTracker) { { // Hotfixes still use [ConsoleVariables], not PluginCVars_Low/HighPriority - since these are set at Hotfix priority, // we use the HF style naming ChangeTracker->CVars.Add(TEXT("ConsoleVariables")).CVarPriority = (int)ECVF_SetByHotfix; // give hotfix a chance to run at that point #define HOTFIX_BRANCH(Ini) UE::DynamicConfig::HotfixPluginForBranch.Broadcast(PluginName, #Ini, ChangeTracker); ENUMERATE_KNOWN_INI_FILES(HOTFIX_BRANCH); #undef HOTFIX_BRANCH } })
320   Завершает вызов без значения
323 Объявляет — UDeviceProfileManager& DeviceProfileManager = UDeviceProfileManager::Get();
324 Объявляет — FString PlatformName = FPlatformProperties::IniPlatformName();
326 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
327   Объявляет — const UDeviceProfile* PreviewDeviceProfile = DeviceProfileManager.GetPreviewDeviceProfile();
328   Если (PreviewDeviceProfile)
330     Записывает в PlatformName значение PreviewDeviceProfile->ConfigPlatform.IsEmpty() ? PreviewDeviceProfile->DeviceType : PreviewDeviceProfile->ConfigPlatform
334 Объявляет — FString PluginInstalledStandardFilename = PluginInstalledFilename;
335 Если (!FPaths::IsRelative(PluginInstalledStandardFilename))
337   Вызывает FPaths::MakeStandardFilename(PluginInstalledStandardFilename)
340 Объявляет — const FString PluginName = FPaths::GetBaseFilename(PluginInstalledStandardFilename);
341 Объявляет — const FString PlatformExtensionDir = FPaths::ProjectPlatformExtensionDir(*PlatformName);
342 Объявляет — const FString EngineConfigDir = FPaths::EngineConfigDir();
343 Объявляет — const FString PluginConfigDir = FPaths::GetPath(PluginInstalledStandardFilename) / TEXT("Config/");
344 Объявляет — const FString PluginPlatformConfigDir = FPaths::Combine(PluginConfigDir, PlatformName);
345 Объявляет — const FString PluginPlatformExtensionDir = FPaths::GetPath(PluginInstalledStandardFilename).Replace(*FPaths::ProjectDir(), *PlatformExtensionDir) / TEXT("Config");
348 Если (!FPaths::DirectoryExists(PluginConfigDir) && !FPaths::DirectoryExists(PluginPlatformConfigDir) && !FPaths::DirectoryExists(PluginPlatformExtensionDir))
350   Завершает вызов без значения
353 Объявляет — const bool bIsBaseIniName = false;
354 Объявляет — const bool bForceReloadFromDisk = false;
355 Объявляет — const bool bWriteDestIni = false;
356 Объявляет — const bool bCreateDeviceProfiles = CVarAllowRuntimeDeviceProfiles->GetBool();
358 Операция — struct FIniLoadingParams { FIniLoadingParams(const FString& InName, bool bInUsePlatformDir = false, bool bInCreateDeviceProfiles = false) : Name(InName), bUsePlatformDir(bInUsePlatformDir), bCreateDeviceProfiles(bInCreateDeviceProfiles) {} FString Name; bool bUsePlatformDir; bool bCreateDeviceProfiles; }
370 Объявляет — TArray<FIniLoadingParams> IniFilesToLoad = { FIniLoadingParams(TEXT("Input")), FIniLoadingParams(TEXT("Game")), FIniLoadingParams(TEXT("Game"), true), FIniLoadingParams(TEXT("Engine")), FIniLoadingParams(TEXT("Engine"), true), #if UE_EDITOR FIniLoadingParams(TEXT("Editor")), #endif FIniLoadingParams(TEXT("DeviceProfiles"), false, bCreateDeviceProfiles), FIniLoadingParams(TEXT("DeviceProfiles"), true, bCreateDeviceProfiles) };
381 Объявляет — auto InsertRuntimeDeviceProfilesIntoConfig = [&](FConfigFile& PluginConfig, const FConfigFile& ExistingConfig) { TMap<FString, FConfigSection> ConfigSectionsToAdd; TArray<FString> ResultingProfiles; for (auto& Section : AsConst(PluginConfig)) { FString RuleName, ParentClass; if (Section.Key.Split(TEXT(" "), &RuleName, &ParentClass)) { // Early reject anything that's not handled in here
				const bool bIsRuntimeDeviceProfileRule = (ParentClass == "RuntimeDeviceProfileRule");
				const bool bIsDeviceProfileFragment = (ParentClass == UDeviceProfileFragment::StaticClass()->GetName());
				if (!(bIsRuntimeDeviceProfileRule || bIsDeviceProfileFragment))
				{
					continue;
				}

				// Check the existing config because at this point in time it has already been hotfixed from the base empty config
				// Those CVars are also always without a +-. prefix because they're the result of the hotfix applied to the empty config. // @todo: we cannot use hotfixes to remove CVars because HF happens way before GFPs have a chance to load. // The hotfix process is destructive and doesn't leave us an opportunity to read the hotfix delta when loading GFPs.
				TArray<FConfigValue> HotfixCVars;
				if (const FConfigSection* HotfixSection = ExistingConfig.FindSection(Section.Key))
				{
					HotfixSection->MultiFind("CVars", HotfixCVars);
				}

				// Extract key-value pairs for CVars and FragmentIncludes, keeping the +-. prefix
				TMultiMap<FName, FConfigValue> PluginCVars;
				TMultiMap<FName, FConfigValue> FragmentIncludes;
				for (const auto& Entry : Section.Value)
				{
					const FString& EntryKey = Entry.Key.ToString();
					if (EntryKey.RightChop(1).StartsWith("CVars"))
					{
						PluginCVars.Add(Entry.Key, Entry.Value);
					}
					else if (EntryKey.RightChop(1).StartsWith("FragmentIncludes"))
					{
						FragmentIncludes.Add(Entry.Key, Entry.Value);
					}
				}

				// Check if a CVar should be either included, or removed for a new hotfix value
				auto ShouldKeepCVar = [&HotfixCVars](const FString& Key, FString& Value) -> bool
				{
					for (const FConfigValue& HotfixCVarData : HotfixCVars)
					{
						FString HotfixCVarKey, HotfixCVarValue;
						if (HotfixCVarData.GetValue().Split(TEXT("="), &HotfixCVarKey, &HotfixCVarValue) && HotfixCVarKey == Key && HotfixCVarValue != Value)
						{
							Value = HotfixCVarValue;
							return false;
						}
					}
					return true;
				};

				// Process new runtime device profile
				if (bIsRuntimeDeviceProfileRule)
				{
					UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' found runtime device profile rule %ls", *PluginName, *RuleName);

					// Extract metadata
					const FConfigValue* ParentProfileName = Section.Value.Find("ParentProfileName");
					const FConfigValue* ProfileSuffix = Section.Value.Find("ProfileSuffix");

					if (ParentProfileName && ProfileSuffix)
					{
						// We need to load all candidate device profiles here or else we won't be able to create a child for them TArray<FString> LoadableProfileNames = DeviceProfileManager.GetLoadableProfileNames(*PlatformName); for (const FString& ProfileName : LoadableProfileNames) { DeviceProfileManager.FindProfile(ProfileName, true, *PlatformName); } for (const UDeviceProfile* Profile : DeviceProfileManager.Profiles) { // Check if one of the parents for this profile is the one this rule applies to bool bProfileHasCompatibleParent = false; const UDeviceProfile* CurrentProfile = Profile; do { bProfileHasCompatibleParent = CurrentProfile->GetName() == ParentProfileName->GetValue(); CurrentProfile = CurrentProfile->GetParentProfile(); } while (!bProfileHasCompatibleParent && CurrentProfile != nullptr); // Create the config for a runtime profile if (bProfileHasCompatibleParent && !Profile->GetName().EndsWith(ProfileSuffix->GetValue())) { // Ignore duplicates: only the first match in a given config file will be accepted const FString FinalProfileName = Profile->GetName() + ProfileSuffix->GetValue(); if (ResultingProfiles.Contains(FinalProfileName)) { UE_LOGF(LogGameFeatures, Log, "Ignoring profile %ls that has already been overriden as %ls", *Profile->GetName(), *FinalProfileName); continue; } FConfigSection RuntimeProfile; RuntimeProfile.Add("DeviceType", PlatformName); RuntimeProfile.Add("BaseProfileName", FConfigValue(Profile->GetName())); UE_LOGF(LogGameFeatures, Log, "Creating override for base profile %ls", *Profile->GetName()); // Inject the parent's matched fragments into the config, if any
								if (Profile->GetName().Contains("MatchedFragments"))
								{
									FString MatchingRulesSectionName = Profile->GetName() + TEXT(" ") + UDeviceProfile::StaticClass()->GetName();
									FString MatchingRulesArrayName = TEXT("MatchingRules");
									TArray<FString> MatchingRulesArray;

#if ALLOW_OTHER_PLATFORM_CONFIG
									FConfigCacheIni* PlatformConfigSystem = FConfigCacheIni::ForPlatform(*PlatformName);
#else
									FConfigCacheIni* PlatformConfigSystem = GConfig;
#endif

									PlatformConfigSystem->GetArray(*MatchingRulesSectionName, *MatchingRulesArrayName, MatchingRulesArray, GDeviceProfilesIni);
									UE_LOGF(LogGameFeatures, Log, "Found %d fragment matching rules", MatchingRulesArray.Num());

									for (const FString& Rule : MatchingRulesArray)
									{
										RuntimeProfile.Add("+MatchingRules", FConfigValue(Rule));
									}
								}

								// Add fragment includes
								for (const auto& FragmentInclude : FragmentIncludes)
								{
									RuntimeProfile.Add(FragmentInclude.Key, FConfigValue(FragmentInclude.Value.GetValue()));
								}

								// Add direct CVars
								for (const auto& CVar : PluginCVars)
								{
									FString CVarKey, CVarValue;
									if (CVar.Value.GetValue().Split(TEXT("="), &CVarKey, &CVarValue) && ShouldKeepCVar(CVarKey, CVarValue))
									{
										UE_LOGF(LogGameFeatures, Log, " Found CVar: %ls=%ls", *CVarKey, *CVarValue);
										RuntimeProfile.Add(CVar.Key, FConfigValue(CVarKey + "=" + CVarValue));
									}
								}

								// Add hotfix CVars
								for (const auto& CVar : HotfixCVars)
								{
									FString CVarKey, CVarValue;
									if (CVar.GetValue().Split(TEXT("="), &CVarKey, &CVarValue) && !PluginCVars.Contains(FName(*CVarKey)))
									{
										UE_LOGF(LogGameFeatures, Log, " Added CVar: %ls=%ls", *CVarKey, *CVarValue);
										RuntimeProfile.Add("+CVars", FConfigValue(CVarKey + "=" + CVarValue));
									}
								}

								ConfigSectionsToAdd.Add(FinalProfileName + TEXT(" ") + UDeviceProfile::StaticClass()->GetName(), RuntimeProfile);
								ResultingProfiles.Add(FinalProfileName);
							}
						}
					}
					else
					{
						UE_LOGF(LogGameFeatures, Warning, "Game feature '%ls' has invalid runtime device profile with parent %ls, suffix %ls, %d CVars, %d fragments",
							*PluginName, ParentProfileName ? *ParentProfileName->GetValue() : TEXT("null"), ProfileSuffix ? *ProfileSuffix->GetValue() : TEXT("null"),
							FragmentIncludes.Num(), PluginCVars.Num());
					}
				}

				// Hotfix device profile fragments
				else if (bIsDeviceProfileFragment)
				{
					UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' found device profile fragment %ls", *PluginName, *RuleName);

					if (HotfixCVars.Num() > 0)
					{
						// Update existing CVars
						for (const auto& CVar : PluginCVars)
						{
							FString PluginCVarKey, PluginCVarValue;
							if (CVar.Value.GetValue().Split(TEXT("="), &PluginCVarKey, &PluginCVarValue) && !ShouldKeepCVar(PluginCVarKey, PluginCVarValue))
							{
								UE_LOGF(LogGameFeatures, Log, " Removed CVar: %ls", *CVar.Value.GetValue());
								PluginConfig.RemoveFromSection(*Section.Key, CVar.Key, CVar.Value.GetValue());
							}
							else
							{
								UE_LOGF(LogGameFeatures, Log, " Kept CVar: %ls=%ls", *PluginCVarKey, *PluginCVarValue);
							}
						}

						// Add new hotfix CVars
						for (const auto& CVar : HotfixCVars)
						{
							FString HotfixCVarKey, HotfixCVarValue;
							if (CVar.GetValue().Split(TEXT("="), &HotfixCVarKey, &HotfixCVarValue) && !PluginCVars.Contains(FName(*HotfixCVarKey)))
							{
								UE_LOGF(LogGameFeatures, Log, " Added CVar: %ls=%ls", *HotfixCVarKey, *HotfixCVarValue);
								PluginConfig.AddToSection(*Section.Key, "+CVars", HotfixCVarKey + "=" + HotfixCVarValue); } } } } } } PluginConfig.Append(ConfigSectionsToAdd); };
591 Объявляет — auto LoadDeviceProfilesFromConfig = [&](const FConfigFile& Config) { for (TPair<const FString&, const FConfigSection&> Section : Config) { FString ProfileName; FString ParentClass; if (Section.Key.Split(TEXT(" "), &ProfileName, &ParentClass) && ParentClass == UDeviceProfile::StaticClass()->GetName()) { const FConfigValue* DeviceType = Section.Value.Find("DeviceType"); if (DeviceType) { UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' adding new device profile %ls", *PluginName, *ProfileName); DeviceProfileManager.CreateProfile(ProfileName, DeviceType->GetValue(), FString(), *PlatformName); } } } };
610 Перебор — for (const FIniLoadingParams& Ini : IniFilesToLoad)
612   Объявляет — const FString PluginIniName = Ini.bUsePlatformDir ? (PlatformName + PluginName + Ini.Name) : PluginName + Ini.Name;
614   Объявляет — FString ConfigDirectory;
615   Если (Ini.bUsePlatformDir)
618     Если (FPaths::FileExists(FPaths::Combine(PluginPlatformExtensionDir, PluginIniName + ".ini")))
620       Записывает в ConfigDirectory значение PluginPlatformExtensionDir
622     Иначе
624       Записывает в ConfigDirectory значение PluginPlatformConfigDir
627   Иначе
629     Записывает в ConfigDirectory значение PluginConfigDir
631   Обновляет ConfigDirectory операцией += с TEXT("/")
637   Объявляет — FConfigFile Config;
638   Если (FConfigCacheIni::LoadExternalIniFile(Config, *PluginIniName, *EngineConfigDir, *ConfigDirectory, bIsBaseIniName, nullptr, bForceReloadFromDisk, bWriteDestIni) && (Config.Num() > 0))
640     Вызывает UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' loaded config file %ls", *PluginName, *PluginIniName)
643     Объявляет — FString IniFile = GConfig->GetConfigFilename(*Ini.Name);
646     Объявляет — FConfigFile* ExistingConfig = nullptr;
647     Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
648       Если (Ini.bCreateDeviceProfiles && Ini.bUsePlatformDir && !FPlatformProperties::RequiresCookedData())
650         Объявляет — FConfigCacheIni* PlatformConfigSystem = FConfigCacheIni::ForPlatform(*PlatformName);
651         Записывает в ExistingConfig значение PlatformConfigSystem->FindConfigFile(GDeviceProfilesIni)
655     Если (ExistingConfig == nullptr)
657       Записывает в ExistingConfig значение GConfig->FindConfigFile(IniFile)
660     Если (ExistingConfig)
662       Если (Ini.bCreateDeviceProfiles)
664         Вызывает InsertRuntimeDeviceProfilesIntoConfig(Config, *ExistingConfig)
667       Объявляет — FString ConfigAsString;
668       Вызывает Config.WriteToString(ConfigAsString, PluginIniName)
673       Объявляет — const FString PluginIniPath = FString::Printf(TEXT("%s%s.ini"), *ConfigDirectory, *PluginIniName);
674       Вызывает ExistingConfig->CombineFromBuffer(ConfigAsString, PluginIniPath)
676       Вызывает FConfigFile::OverrideFromCommandline(ExistingConfig, Ini.Name)
678       Если (Ini.bCreateDeviceProfiles)
680         Вызывает LoadDeviceProfilesFromConfig(Config)
682       Иначе
684         Вызывает ReloadConfigs(Config)
```

<a id="sym-610798"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 283 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40302(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 283–304

```
282 Захват лямбды — [PluginName]
285 Записывает в ChangeTracker->CVars.Add(TEXT("PluginCVars_LowPriority")).CVarPriority значение (int)ECVF_SetByPluginLowPriority
286 Записывает в ChangeTracker->CVars.Add(TEXT("PluginCVars_HighPriority")).CVarPriority значение (int)ECVF_SetByPluginHighPriority
288 Ветка препроцессора — #if !UE_BUILD_SHIPPING
290   Записывает в ChangeTracker->bTrackLoadedFiles значение true
294 Вызывает FConfigCacheIni::AddPluginToAllBranches(PluginName, ChangeTracker)
296 Ветка препроцессора — #if !UE_BUILD_SHIPPING
297   Перебор — for (const TPair<FName, TSet<FString>>& Pair : ChangeTracker->ModifiedSectionsPerBranch)
299     Вызывает ensureAlwaysMsgf(!Pair.Value.Contains(TEXT("ConsoleVariables")) && !Pair.Value.Contains(TEXT("ConsoleVariables_HighPriority")), TEXT("GameFeaturePlugins .ini files should no longer use [ConsoleVariables] or [ConsoleVariables_HighPriority] sections. Instead, use [PluginCVars_LowPriority] and [PluginCVars_HighPriority]. The old naming is in one or more of: '%s'."), *FString::Join(ChangeTracker->LoadedFiles, TEXT(", ")))
```

<a id="sym-610799"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 306 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40402(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 306–317

```
305 Захват лямбды — [PluginName]
310 Записывает в ChangeTracker->CVars.Add(TEXT("ConsoleVariables")).CVarPriority значение (int)ECVF_SetByHotfix
313 Операция — #define HOTFIX_BRANCH(Ini) UE::DynamicConfig::HotfixPluginForBranch.Broadcast(PluginName, #Ini, ChangeTracker);
314 Вызывает ENUMERATE_KNOWN_INI_FILES(HOTFIX_BRANCH)
315 Операция — #undef HOTFIX_BRANCH
```

<a id="sym-610800"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::FIniLoadingParams::FIniLoadingParams

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 360 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::FIniLoadingParams::FIniLoadingParams(const FString & InName,bool bInUsePlatformDir=false,bool bInCreateDeviceProfiles=false)
```

AST · строки 360–362

```
361 Инициализирует — : Name(InName), bUsePlatformDir(bInUsePlatformDir), bCreateDeviceProfiles(bInCreateDeviceProfiles)
362 Пустое тело функции.
```

<a id="sym-610801"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 382 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40502(FConfigFile& PluginConfig, const FConfigFile& ExistingConfig)
```

Лямбда AST · строки 382–588

```
381 Захват лямбды — [&]
383 Объявляет — TMap<FString, FConfigSection> ConfigSectionsToAdd;
385 Объявляет — TArray<FString> ResultingProfiles;
387 Перебор — for (auto& Section : AsConst(PluginConfig))
389   Объявляет — FString RuleName, ParentClass;
390   Если (Section.Key.Split(TEXT(" "), &RuleName, &ParentClass))
393     Объявляет — const bool bIsRuntimeDeviceProfileRule = (ParentClass == "RuntimeDeviceProfileRule");
394     Объявляет — const bool bIsDeviceProfileFragment = (ParentClass == UDeviceProfileFragment::StaticClass()->GetName());
395     Если (!(bIsRuntimeDeviceProfileRule || bIsDeviceProfileFragment))
397       Переходит к следующей итерации — continue;
404     Объявляет — TArray<FConfigValue> HotfixCVars;
405     Если (const FConfigSection* HotfixSection = ExistingConfig.FindSection(Section.Key))
407       Вызывает HotfixSection->MultiFind("CVars", HotfixCVars)
411     Объявляет — TMultiMap<FName, FConfigValue> PluginCVars;
412     Объявляет — TMultiMap<FName, FConfigValue> FragmentIncludes;
413     Перебор — for (const auto& Entry : Section.Value)
415       Объявляет — const FString& EntryKey = Entry.Key.ToString();
416       Если (EntryKey.RightChop(1).StartsWith("CVars"))
418         Вызывает PluginCVars.Add(Entry.Key, Entry.Value)
420       Иначе
420         Если (EntryKey.RightChop(1).StartsWith("FragmentIncludes"))
422           Вызывает FragmentIncludes.Add(Entry.Key, Entry.Value)
427     Объявляет — auto ShouldKeepCVar = [&HotfixCVars](const FString& Key, FString& Value) -> bool { for (const FConfigValue& HotfixCVarData : HotfixCVars) { FString HotfixCVarKey, HotfixCVarValue; if (HotfixCVarData.GetValue().Split(TEXT("="), &HotfixCVarKey, &HotfixCVarValue) && HotfixCVarKey == Key && HotfixCVarValue != Value) { Value = HotfixCVarValue; return false; } } return true; };
442     Если (bIsRuntimeDeviceProfileRule)
444       Вызывает UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' found runtime device profile rule %ls", *PluginName, *RuleName)
447       Объявляет — const FConfigValue* ParentProfileName = Section.Value.Find("ParentProfileName");
448       Объявляет — const FConfigValue* ProfileSuffix = Section.Value.Find("ProfileSuffix");
450       Если (ParentProfileName && ProfileSuffix)
453         Объявляет — TArray<FString> LoadableProfileNames = DeviceProfileManager.GetLoadableProfileNames(*PlatformName);
454         Перебор — for (const FString& ProfileName : LoadableProfileNames)
456           Вызывает DeviceProfileManager.FindProfile(ProfileName, true, *PlatformName)
459         Перебор — for (const UDeviceProfile* Profile : DeviceProfileManager.Profiles)
462           Объявляет — bool bProfileHasCompatibleParent = false;
463           Объявляет — const UDeviceProfile* CurrentProfile = Profile;
464           Тело цикла — do
466             Записывает в bProfileHasCompatibleParent значение CurrentProfile->GetName() == ParentProfileName->GetValue()
467             Записывает в CurrentProfile значение CurrentProfile->GetParentProfile()
464           Условие продолжения — (!bProfileHasCompatibleParent && CurrentProfile != nullptr)
471           Если (bProfileHasCompatibleParent && !Profile->GetName().EndsWith(ProfileSuffix->GetValue()))
474             Объявляет — const FString FinalProfileName = Profile->GetName() + ProfileSuffix->GetValue();
475             Если (ResultingProfiles.Contains(FinalProfileName))
477               Вызывает UE_LOGF(LogGameFeatures, Log, "Ignoring profile %ls that has already been overriden as %ls", *Profile->GetName(), *FinalProfileName)
478               Переходит к следующей итерации — continue;
481             Объявляет — FConfigSection RuntimeProfile;
482             Вызывает RuntimeProfile.Add("DeviceType", PlatformName)
483             Вызывает RuntimeProfile.Add("BaseProfileName", FConfigValue(Profile->GetName()))
485             Вызывает UE_LOGF(LogGameFeatures, Log, "Creating override for base profile %ls", *Profile->GetName())
488             Если (Profile->GetName().Contains("MatchedFragments"))
490               Объявляет — FString MatchingRulesSectionName = Profile->GetName() + TEXT(" ") + UDeviceProfile::StaticClass()->GetName();
491               Объявляет — FString MatchingRulesArrayName = TEXT("MatchingRules");
492               Объявляет — TArray<FString> MatchingRulesArray;
494               Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
495                 Объявляет — FConfigCacheIni* PlatformConfigSystem = FConfigCacheIni::ForPlatform(*PlatformName);
496                 Ветка препроцессора — #else
497                   Объявляет — FConfigCacheIni* PlatformConfigSystem = GConfig;
500               Вызывает PlatformConfigSystem->GetArray(*MatchingRulesSectionName, *MatchingRulesArrayName, MatchingRulesArray, GDeviceProfilesIni)
501               Вызывает UE_LOGF(LogGameFeatures, Log, "Found %d fragment matching rules", MatchingRulesArray.Num())
503               Перебор — for (const FString& Rule : MatchingRulesArray)
505                 Вызывает RuntimeProfile.Add("+MatchingRules", FConfigValue(Rule))
510             Перебор — for (const auto& FragmentInclude : FragmentIncludes)
512               Вызывает RuntimeProfile.Add(FragmentInclude.Key, FConfigValue(FragmentInclude.Value.GetValue()))
516             Перебор — for (const auto& CVar : PluginCVars)
518               Объявляет — FString CVarKey, CVarValue;
519               Если (CVar.Value.GetValue().Split(TEXT("="), &CVarKey, &CVarValue) && ShouldKeepCVar(CVarKey, CVarValue))
521                 Вызывает UE_LOGF(LogGameFeatures, Log, " Found CVar: %ls=%ls", *CVarKey, *CVarValue)
522                 Вызывает RuntimeProfile.Add(CVar.Key, FConfigValue(CVarKey + "=" + CVarValue))
527             Перебор — for (const auto& CVar : HotfixCVars)
529               Объявляет — FString CVarKey, CVarValue;
530               Если (CVar.GetValue().Split(TEXT("="), &CVarKey, &CVarValue) && !PluginCVars.Contains(FName(*CVarKey)))
532                 Вызывает UE_LOGF(LogGameFeatures, Log, " Added CVar: %ls=%ls", *CVarKey, *CVarValue)
533                 Вызывает RuntimeProfile.Add("+CVars", FConfigValue(CVarKey + "=" + CVarValue))
537             Вызывает ConfigSectionsToAdd.Add(FinalProfileName + TEXT(" ") + UDeviceProfile::StaticClass()->GetName(), RuntimeProfile)
538             Вызывает ResultingProfiles.Add(FinalProfileName)
542       Иначе
544         Вызывает UE_LOGF(LogGameFeatures, Warning, "Game feature '%ls' has invalid runtime device profile with parent %ls, suffix %ls, %d CVars, %d fragments", *PluginName, ParentProfileName ? *ParentProfileName->GetValue() : TEXT("null"), ProfileSuffix ? *ProfileSuffix->GetValue() : TEXT("null"), FragmentIncludes.Num(), PluginCVars.Num())
551     Иначе
551       Если (bIsDeviceProfileFragment)
553         Вызывает UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' found device profile fragment %ls", *PluginName, *RuleName)
555         Если (HotfixCVars.Num() > 0)
558           Перебор — for (const auto& CVar : PluginCVars)
560             Объявляет — FString PluginCVarKey, PluginCVarValue;
561             Если (CVar.Value.GetValue().Split(TEXT("="), &PluginCVarKey, &PluginCVarValue) && !ShouldKeepCVar(PluginCVarKey, PluginCVarValue))
563               Вызывает UE_LOGF(LogGameFeatures, Log, " Removed CVar: %ls", *CVar.Value.GetValue())
564               Вызывает PluginConfig.RemoveFromSection(*Section.Key, CVar.Key, CVar.Value.GetValue())
566             Иначе
568               Вызывает UE_LOGF(LogGameFeatures, Log, " Kept CVar: %ls=%ls", *PluginCVarKey, *PluginCVarValue)
573           Перебор — for (const auto& CVar : HotfixCVars)
575             Объявляет — FString HotfixCVarKey, HotfixCVarValue;
576             Если (CVar.GetValue().Split(TEXT("="), &HotfixCVarKey, &HotfixCVarValue) && !PluginCVars.Contains(FName(*HotfixCVarKey)))
578               Вызывает UE_LOGF(LogGameFeatures, Log, " Added CVar: %ls=%ls", *HotfixCVarKey, *HotfixCVarValue)
579               Вызывает PluginConfig.AddToSection(*Section.Key, "+CVars", HotfixCVarKey + "=" + HotfixCVarValue)
587 Вызывает PluginConfig.Append(ConfigSectionsToAdd)
```

<a id="sym-610802"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40502::__anonea3412f40602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 428 · function

```
bool UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40502::__anonea3412f40602(const FString& Key, FString& Value)
```

Лямбда AST · строки 428–439

```
427 Захват лямбды — [&HotfixCVars]
429 Перебор — for (const FConfigValue& HotfixCVarData : HotfixCVars)
431   Объявляет — FString HotfixCVarKey, HotfixCVarValue;
432   Если (HotfixCVarData.GetValue().Split(TEXT("="), &HotfixCVarKey, &HotfixCVarValue) && HotfixCVarKey == Key && HotfixCVarValue != Value)
434     Записывает в Value значение HotfixCVarValue
435     Возвращает false
438 Возвращает true
```

<a id="sym-610803"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 592 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40702(const FConfigFile& Config)
```

Лямбда AST · строки 592–607

```
591 Захват лямбды — [&]
593 Перебор — for (TPair<const FString&, const FConfigSection&> Section : Config)
595   Объявляет — FString ProfileName;
596   Объявляет — FString ParentClass;
597   Если (Section.Key.Split(TEXT(" "), &ProfileName, &ParentClass) && ParentClass == UDeviceProfile::StaticClass()->GetName())
599     Объявляет — const FConfigValue* DeviceType = Section.Value.Find("DeviceType");
600     Если (DeviceType)
602       Вызывает UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' adding new device profile %ls", *PluginName, *ProfileName)
603       Вызывает DeviceProfileManager.CreateProfile(ProfileName, DeviceType->GetValue(), FString(), *PlatformName)
```

<a id="sym-610804"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 691 · function

```
void UGameFeatureData::InitializeHierarchicalPluginIniFiles(const TArrayView<FString> & PluginInstalledFilenames)
```

AST · строки 691–763

```
693 Объявляет — static bool bUseNewDynamicLayers = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewDynamicLayers"))->GetInt() != 0;
694 Если (bUseNewDynamicLayers)
696   Объявляет — TArray<FName> PluginNames;
697   Вызывает PluginNames.Reserve(PluginInstalledFilenames.Num())
698   Перебор — for (const FString& PluginInstalledFilename : PluginInstalledFilenames)
700     Вызывает PluginNames.Emplace(*FPaths::GetBaseFilename(PluginInstalledFilename))
703   Ветка препроцессора — #if !NO_LOGGING
704     Если (UE_GET_LOG_VERBOSITY(LogGameFeatures) >= ELogVerbosity::Verbose)
706       Объявляет — FString PluginList = FString::Printf(TEXT("[%s]"), *Algo::Accumulate(PluginInstalledFilenames, FString(), [](FString InResult, const FString& InName) { InResult = InResult.IsEmpty() ? InName : InResult + "," + InName; return InResult; }));
711       Вызывает UE_LOGF(LogGameFeatures, Verbose, "Loading GameFeature config modification for %ls", *PluginList)
715   Вызывает UE::DynamicConfig::PerformDynamicConfig("InitializeHierarchicalPluginIniFiles", [&PluginNames](FConfigModificationTracker* ChangeTracker) { // set which sections to track for cvars, with their priority ChangeTracker->CVars.Add(TEXT("PluginCVars_LowPriority")).CVarPriority = (int)ECVF_SetByPluginLowPriority; ChangeTracker->CVars.Add(TEXT("PluginCVars_HighPriority")).CVarPriority = (int)ECVF_SetByPluginHighPriority; #if !UE_BUILD_SHIPPING // track the loaded files so we can log potential filenames below in the ensure ChangeTracker->bTrackLoadedFiles = true; #endif // apply plugin modifications from this plugin to the everything FConfigCacheIni::AddMultiplePluginsToAllBranches(PluginNames, ChangeTracker); #if !UE_BUILD_SHIPPING for (const TPair<FName, TSet<FString>>& Pair : ChangeTracker->ModifiedSectionsPerBranch) { ensureAlwaysMsgf(!Pair.Value.Contains(TEXT("ConsoleVariables")) && !Pair.Value.Contains(TEXT("ConsoleVariables_HighPriority")), TEXT("GameFeaturePlugins .ini files should no longer use [ConsoleVariables] or [ConsoleVariables_HighPriority] sections. Instead, use [PluginCVars_LowPriority] and [PluginCVars_HighPriority]. The old naming is in one or more of: '%s'."), *FString::Join(ChangeTracker->LoadedFiles, TEXT(", "))); } #endif })
739   Вызывает UE::DynamicConfig::PerformDynamicConfig("InitializeHierarchicalPluginIniFiles", [&PluginNames](FConfigModificationTracker* ChangeTracker) { { // Hotfixes still use [ConsoleVariables], not PluginCVars_Low/HighPriority - since these are set at Hotfix priority, // we use the HF style naming ChangeTracker->CVars.Add(TEXT("ConsoleVariables")).CVarPriority = (int)ECVF_SetByHotfix; for (const FName PluginName : PluginNames) { // give hotfix a chance to run at that point #define HOTFIX_BRANCH(Ini) UE::DynamicConfig::HotfixPluginForBranch.Broadcast(PluginName, #Ini, ChangeTracker); ENUMERATE_KNOWN_INI_FILES(HOTFIX_BRANCH); #undef HOTFIX_BRANCH } } })
756 Иначе
758   Перебор — for (const FString& PluginInstalledFilename : PluginInstalledFilenames)
760     Вызывает InitializeHierarchicalPluginIniFiles(PluginInstalledFilename)
```

<a id="sym-610805"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 707 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40802(FString InResult, const FString& InName)
```

Лямбда AST · строки 707–710

```
706 Захват лямбды — []
708 Записывает в InResult значение InResult.IsEmpty() ? InName : InResult + "," + InName
709 Возвращает InResult
```

<a id="sym-610806"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 716 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40902(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 716–737

```
715 Захват лямбды — [&PluginNames]
718 Записывает в ChangeTracker->CVars.Add(TEXT("PluginCVars_LowPriority")).CVarPriority значение (int)ECVF_SetByPluginLowPriority
719 Записывает в ChangeTracker->CVars.Add(TEXT("PluginCVars_HighPriority")).CVarPriority значение (int)ECVF_SetByPluginHighPriority
721 Ветка препроцессора — #if !UE_BUILD_SHIPPING
723   Записывает в ChangeTracker->bTrackLoadedFiles значение true
727 Вызывает FConfigCacheIni::AddMultiplePluginsToAllBranches(PluginNames, ChangeTracker)
729 Ветка препроцессора — #if !UE_BUILD_SHIPPING
730   Перебор — for (const TPair<FName, TSet<FString>>& Pair : ChangeTracker->ModifiedSectionsPerBranch)
732     Вызывает ensureAlwaysMsgf(!Pair.Value.Contains(TEXT("ConsoleVariables")) && !Pair.Value.Contains(TEXT("ConsoleVariables_HighPriority")), TEXT("GameFeaturePlugins .ini files should no longer use [ConsoleVariables] or [ConsoleVariables_HighPriority] sections. Instead, use [PluginCVars_LowPriority] and [PluginCVars_HighPriority]. The old naming is in one or more of: '%s'."), *FString::Join(ChangeTracker->LoadedFiles, TEXT(", ")))
```

<a id="sym-610807"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 740 · function

```
UGameFeatureData::InitializeHierarchicalPluginIniFiles::__anonea3412f40a02(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 740–754

```
739 Захват лямбды — [&PluginNames]
744 Записывает в ChangeTracker->CVars.Add(TEXT("ConsoleVariables")).CVarPriority значение (int)ECVF_SetByHotfix
746 Перебор — for (const FName PluginName : PluginNames)
749   Операция — #define HOTFIX_BRANCH(Ini) UE::DynamicConfig::HotfixPluginForBranch.Broadcast(PluginName, #Ini, ChangeTracker);
750   Вызывает ENUMERATE_KNOWN_INI_FILES(HOTFIX_BRANCH)
751   Операция — #undef HOTFIX_BRANCH
```

<a id="sym-610808"></a>

## UGameFeatureData::ReloadConfigs

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 765 · function

```
void UGameFeatureData::ReloadConfigs(FConfigFile & PluginConfig)
```

AST · строки 765–828

```
768 Перебор — for (const auto& ConfigEntry : AsConst(PluginConfig))
771   Если (ConfigEntry.Value.Num() == 0)
773     Переходит к следующей итерации — continue;
776   Объявляет — const FString& SectionName = ConfigEntry.Key;
782   Объявляет — const int32 PerObjConfigDelimIdx = SectionName.Find(" ");
783   Если (PerObjConfigDelimIdx != INDEX_NONE)
785     Объявляет — const FString ObjectName = SectionName.Left(PerObjConfigDelimIdx);
786     Объявляет — const FString ClassName = SectionName.Mid(PerObjConfigDelimIdx + 1);
789     Объявляет — UClass* ObjClass = UClass::TryFindTypeSlow<UClass>(*ClassName, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous);
790     Если (ObjClass)
794       Объявляет — UObject* PerObjConfigObj = StaticFindFirstObject(ObjClass, *ObjectName, EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("UGameFeatureData::ReloadConfigs"));
795       Если (PerObjConfigObj)
798         Вызывает PerObjConfigObj->LoadConfig(nullptr, nullptr, UE::LCPF_ReloadingConfigData | UE::LCPF_ReadParentSections, nullptr)
801     Иначе
803       Вызывает UE_LOGF(LogGameFeatures, Warning, "Couldn't find PerObjectConfig class %ls for %ls while processing %ls, config changes won't be reloaded.", *ClassName, *ObjectName, *PluginConfig.Name.ToString())
807   Иначе
812     Объявляет — UClass* ObjClass = FindFirstObject<UClass>(*SectionName, EFindFirstObjectOptions::EnsureIfAmbiguous | EFindFirstObjectOptions::NativeFirst);
813     Если (ObjClass)
815       Объявляет — TArray<UObject*> FoundObjects;
816       Вызывает GetObjectsOfClass(ObjClass, FoundObjects, true, RF_NoFlags)
817       Перебор — for (UObject* CurFoundObj : FoundObjects)
819         Если (IsValid(CurFoundObj))
822           Вызывает CurFoundObj->LoadConfig(nullptr, nullptr, UE::LCPF_ReloadingConfigData | UE::LCPF_ReadParentSections, nullptr)
```

<a id="sym-610809"></a>

## UGameFeatureData::GetDisallowedActions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 832 · function

```
TArray<UClass * > UGameFeatureData::GetDisallowedActions() const
```

AST · строки 832–842

```
834 Объявляет — TArray<UClass*> DisallowedClasses;
836 Если (!GetDefault<UEditorExperimentalSettings>()->bEnableWorldPartitionExternalDataLayers)
838   Вызывает DisallowedClasses.Add(UGameFeatureAction_AddWorldPartitionContent::StaticClass())
841 Возвращает DisallowedClasses
```

<a id="sym-610810"></a>

## UGameFeatureData::GetDependencyDirectoriesFromAssetData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 844 · function

```
void UGameFeatureData::GetDependencyDirectoriesFromAssetData(const FAssetData & AssetData,TArray<FString> & OutDependencyDirectories)
```

AST · строки 844–870

```
846 Объявляет — const FString MountPoint = FPackageName::GetPackageMountPoint(AssetData.PackagePath.ToString()).ToString();
848 Объявляет — TArray<FGuid> ContentBundleGuids = ContentBundlePaths::ParseContentBundleGuids(AssetData);
849 Перебор — for (const FGuid& ContentBundleGuid : ContentBundleGuids)
851   Объявляет — FString ContentBundleExternalActorPath;
852   Если (ContentBundlePaths::BuildContentBundleExternalActorPath(MountPoint, ContentBundleGuid, ContentBundleExternalActorPath))
854     Объявляет — const FString ExternalActorPath = ULevel::GetExternalActorsPath(ContentBundleExternalActorPath);
855     Вызывает OutDependencyDirectories.Add(ExternalActorPath)
859 Объявляет — TArray<FExternalDataLayerUID> ExternalDataLayerUIDs;
860 Вызывает FExternalDataLayerHelper::GetExternalDataLayerUIDs(AssetData, ExternalDataLayerUIDs)
861 Перебор — for (const FExternalDataLayerUID& ExternalDataLayerUID : ExternalDataLayerUIDs)
863   Объявляет — FString ExternalDataLayerRootPath;
864   Если (FExternalDataLayerHelper::BuildExternalDataLayerRootPath(MountPoint, ExternalDataLayerUID, ExternalDataLayerRootPath))
866     Объявляет — const FString ExternalActorsPath = ULevel::GetExternalActorsPath(ExternalDataLayerRootPath);
867     Вызывает OutDependencyDirectories.Add(ExternalActorsPath)
```

<a id="sym-610811"></a>

## UGameFeatureData::GetAssetRegistryTags

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 872 · function

```
void UGameFeatureData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 872–900

```
874 Вызывает Super::GetAssetRegistryTags(Context)
876 Объявляет — TArray<FGuid> ContentBundleGuids;
877 Объявляет — TArray<FExternalDataLayerUID> ExternalDataLayerUIDs;
879 Вызывает ForEachObjectWithOuter(this, [&ExternalDataLayerUIDs, &ContentBundleGuids](UObject* Object) { if (UGameFeatureAction_AddWPContent* WPAction = Cast<UGameFeatureAction_AddWPContent>(Object)) { if (const UContentBundleDescriptor* ContentBundleDescriptor = WPAction->GetContentBundleDescriptor()) { ContentBundleGuids.Add(ContentBundleDescriptor->GetGuid()); } } if (UGameFeatureAction_AddWorldPartitionContent* WPAction = Cast<UGameFeatureAction_AddWorldPartitionContent>(Object)) { if (const UExternalDataLayerAsset* ExternalDataLayerAsset = WPAction->GetExternalDataLayerAsset()) { ExternalDataLayerUIDs.Add(ExternalDataLayerAsset->GetUID()); } } })
898 Вызывает ContentBundlePaths::AddRegistryTags(Context, ContentBundleGuids)
899 Вызывает FExternalDataLayerHelper::AddAssetRegistryTags(Context, ExternalDataLayerUIDs)
```

<a id="sym-610812"></a>

## UGameFeatureData::GetAssetRegistryTags::__anonea3412f40b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 880 · function

```
UGameFeatureData::GetAssetRegistryTags::__anonea3412f40b02(UObject* Object)
```

Лямбда AST · строки 880–896

```
879 Захват лямбды — [&ExternalDataLayerUIDs, &ContentBundleGuids]
881 Если (UGameFeatureAction_AddWPContent* WPAction = Cast<UGameFeatureAction_AddWPContent>(Object))
883   Если (const UContentBundleDescriptor* ContentBundleDescriptor = WPAction->GetContentBundleDescriptor())
885     Вызывает ContentBundleGuids.Add(ContentBundleDescriptor->GetGuid())
889 Если (UGameFeatureAction_AddWorldPartitionContent* WPAction = Cast<UGameFeatureAction_AddWorldPartitionContent>(Object))
891   Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = WPAction->GetExternalDataLayerAsset())
893     Вызывает ExternalDataLayerUIDs.Add(ExternalDataLayerAsset->GetUID())
```

<a id="sym-610813"></a>

## UGameFeatureData::GetInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 903 · function

```
FString UGameFeatureData::GetInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist)
```

AST · строки 903–919

```
905 Объявляет — const FString BundleName = FString::Printf(TEXT("GFP_%.*s"), PluginName.Len(), PluginName.GetData());
906 Если (bEvenIfDoesntExist)
908   Возвращает BundleName
911 Если (InstallBundleUtil::HasInstallBundleInConfig(BundleName))
913   Возвращает BundleName
915 Иначе
917   Возвращает TEXT("")
```

<a id="sym-610814"></a>

## UGameFeatureData::GetOptionalInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 921 · function

```
FString UGameFeatureData::GetOptionalInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist)
```

AST · строки 921–937

```
923 Объявляет — const FString OptionalBundleName = FString::Printf(TEXT("GFP_%.*sOptional"), PluginName.Len(), PluginName.GetData());
924 Если (bEvenIfDoesntExist)
926   Возвращает OptionalBundleName
929 Если (InstallBundleUtil::HasInstallBundleInConfig(OptionalBundleName))
931   Возвращает OptionalBundleName
933 Иначе
935   Возвращает TEXT("")
```

<a id="sym-610815"></a>

## UGameFeatureData::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 939 · function

```
void UGameFeatureData::GetPluginName(FString & PluginName) const
```

Передаёт управление UGameFeatureData::GetPluginName с аргументами this, PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 939–942

```
941 Вызывает UGameFeatureData::GetPluginName(this, PluginName)
```

<a id="sym-610816"></a>

## UGameFeatureData::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 944 · function

```
void UGameFeatureData::GetPluginName(const UGameFeatureData * GFD,FString & PluginName)
```

AST · строки 944–968

```
946 Если (GFD)
948   Объявляет — const bool bIsTransient = (GFD->GetFlags() & RF_Transient) != 0;
949   Если (bIsTransient)
951     Записывает в PluginName значение GFD->GetName()
953   Иначе
955     Объявляет — const FString GameFeaturePath = GFD->GetOutermost()->GetName();
956     Если (ensureMsgf(UAssetManager::GetContentRootPathFromPackageName(GameFeaturePath, PluginName), TEXT("Must be a valid package path with a root. GameFeaturePath: %s"), *GameFeaturePath))
959       Записывает в PluginName значение PluginName.LeftChop(1).RightChop(1)
961     Иначе
964       Записывает в PluginName значение GFD->GetName()
```

<a id="sym-610817"></a>

## UGameFeatureData::IsGameFeaturePluginRegistered

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 970 · function

```
bool UGameFeatureData::IsGameFeaturePluginRegistered(bool bCheckForRegistering) const
```

AST · строки 970–980

```
972 Объявляет — FString PluginURL;
973 Объявляет — FString PluginName;
974 Вызывает GetPluginName(PluginName)
975 Если (UGameFeaturesSubsystem::Get().GetPluginURLByName(PluginName, PluginURL))
977   Возвращает UGameFeaturesSubsystem::Get().IsGameFeaturePluginRegistered(PluginURL, bCheckForRegistering)
979 Возвращает false
```

<a id="sym-610818"></a>

## UGameFeatureData::IsGameFeaturePluginActive

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 982 · function

```
bool UGameFeatureData::IsGameFeaturePluginActive(bool bCheckForActivating) const
```

AST · строки 982–992

```
984 Объявляет — FString PluginURL;
985 Объявляет — FString PluginName;
986 Вызывает GetPluginName(PluginName)
987 Если (UGameFeaturesSubsystem::Get().GetPluginURLByName(PluginName, PluginURL))
989   Возвращает UGameFeaturesSubsystem::Get().IsGameFeaturePluginActive(PluginURL, bCheckForActivating)
991 Возвращает false
```

<a id="sym-610819"></a>

## FGameFeatureDataExternalAssetsPathCache::FGameFeatureDataExternalAssetsPathCache

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 995 · function

```
FGameFeatureDataExternalAssetsPathCache::FGameFeatureDataExternalAssetsPathCache()
```

Передаёт управление FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 995–1016

```
1005 Вызывает FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider(this)
```

<a id="sym-610820"></a>

## FGameFeatureDataExternalAssetsPathCache::~FGameFeatureDataExternalAssetsPathCache

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1018 · function

```
FGameFeatureDataExternalAssetsPathCache::~FGameFeatureDataExternalAssetsPathCache()
```

AST · строки 1018–1026

```
1020 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
1022   Вызывает AssetRegistry->OnPathsAdded().Remove(OnPathAddedDelegateHandle)
1025 Вызывает FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider(nullptr)
```

<a id="sym-610821"></a>

## FGameFeatureDataExternalAssetsPathCache::OnPathsAdded

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1028 · function

```
void FGameFeatureDataExternalAssetsPathCache::OnPathsAdded(TConstArrayView<FStringView>)
```

Выполняет присваивание bCacheIsUpToDate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1028–1032

```
1031 Записывает в bCacheIsUpToDate значение false
```

<a id="sym-610822"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1034 · function

```
void FGameFeatureDataExternalAssetsPathCache::UpdateCache(const FUpdateCacheContext & Context)
```

AST · строки 1034–1153

```
1036 Если (bCacheIsUpToDate)
1038   Завершает вызов без значения
1041 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGameFeatureDataExternalAssetsPathCache::UpdateCache)
1043 Если (!OnPathAddedDelegateHandle.IsValid())
1045   Записывает в OnPathAddedDelegateHandle значение IAssetRegistry::Get()->OnPathsAdded().AddRaw(this, &FGameFeatureDataExternalAssetsPathCache::OnPathsAdded)
1048 Записывает в bCacheIsUpToDate значение true
1049 Вызывает PerLevelAssetDirectories.Reset()
1051 Объявляет — auto EnumerateAllAssetsOfTypeRecursive = [&Context](UClass* Class, bool bNativeOnly, auto AssetLambda) { if(bNativeOnly) { TArray<UClass*> DerivedClasses; GetDerivedClasses(Class, DerivedClasses, true); DerivedClasses.Add(Class); for(UClass* DerivedClass : DerivedClasses) { Context.AssetRegistryState.EnumerateAssetsByClassPathName(DerivedClass->GetClassPathName(), [&AssetLambda](const FAssetData* AssetData)->bool { return AssetLambda(*AssetData); }); } } else { FARFilter Filter; Filter.bRecursiveClasses = true; Filter.ClassPaths = { Class->GetClassPathName() }; Context.AssetRegistryState.EnumerateAssets(Context.CompileFilterFunc(Filter), {}, AssetLambda); } };
1078 Вызывает EnumerateAllAssetsOfTypeRecursive(UWorld::StaticClass(), true, [this](const FAssetData& AssetData)->bool { AllLevels.Add(AssetData.PackageName); return true; })
1084 Вызывает EnumerateAllAssetsOfTypeRecursive(UGameFeatureData::StaticClass(), true, [this, &Context](const FAssetData& AssetData)->bool { auto GetLevelSubPaths = [this, &Context](FStringView RootPath, FStringView ParentPath, FName ParentPathName, auto GetLevelSubPathsFn)->void { Context.CachedPathTree.EnumerateSubPaths(ParentPathName, [&RootPath, &ParentPath, &GetLevelSubPathsFn,this, &ParentPathName](FName SubPath) { // Identify folder pattern where we switch from __ExternalActors__/EDL/EDLUID/The/Map/Path/MapName to the sub folders for External Actors // And verify against the Level set we found a real level path (just in case somebody likes really short paths) TStringBuilder<256> SubPathStringBuilder; SubPathStringBuilder << SubPath; FStringView LeafName = FPathViews::GetCleanFilename(FStringView(SubPathStringBuilder)); if (LeafName.Len() == 1) { FStringView LevelString = ParentPath.RightChop(RootPath.Len()); FName LevelPathName (LevelString); // could be a level if (AllLevels.Contains(LevelPathName)) { // keep level PerLevelAssetDirectories.Add(LevelPathName, ParentPathName); // once we've found one, there no point continuing return false; } } GetLevelSubPathsFn(RootPath, SubPathStringBuilder, SubPath, GetLevelSubPathsFn); return true; }, false); }; TArray<FExternalDataLayerUID> EDLUIDs; FExternalDataLayerHelper::GetExternalDataLayerUIDs(AssetData, EDLUIDs); TArray<FGuid> ContentBundleGuids = ContentBundlePaths::ParseContentBundleGuids(AssetData); if (EDLUIDs.Num() || ContentBundleGuids.Num()) { FString& MountPoint = GameFeatureDataAssetsToMountPoint.FindOrAdd(AssetData.PackagePath); if (MountPoint.IsEmpty()) { MountPoint = FPackageName::GetPackageMountPoint(AssetData.PackagePath.ToString()).ToString(); } for (const FExternalDataLayerUID& EDLUID : EDLUIDs) { FString EDLRootPath; if(FExternalDataLayerHelper::BuildExternalDataLayerActorsRootPath(MountPoint, EDLUID, EDLRootPath)) { FName EDLRootPathName(EDLRootPath); GetLevelSubPaths(EDLRootPath, EDLRootPath, EDLRootPathName, GetLevelSubPaths); } } for (const FGuid& ContentBundleGuid : ContentBundleGuids) { FString CBRootPath; if (ContentBundlePaths::BuildContentBundleActorsRootPath(MountPoint, ContentBundleGuid, CBRootPath)) { FName CBRootPathName(CBRootPath); GetLevelSubPaths(CBRootPath, CBRootPath, CBRootPathName, GetLevelSubPaths); } } } return true; })
```

<a id="sym-610823"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1052 · function

```
FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40c02(UClass* Class, bool bNativeOnly, auto AssetLambda)
```

Лямбда AST · строки 1052–1075

```
1051 Захват лямбды — [&Context]
1053 Если (bNativeOnly)
1055   Объявляет — TArray<UClass*> DerivedClasses;
1056   Вызывает GetDerivedClasses(Class, DerivedClasses, true)
1057   Вызывает DerivedClasses.Add(Class)
1059   Перебор — for(UClass* DerivedClass : DerivedClasses)
1061     Вызывает Context.AssetRegistryState.EnumerateAssetsByClassPathName(DerivedClass->GetClassPathName(), [&AssetLambda](const FAssetData* AssetData)->bool { return AssetLambda(*AssetData); })
1067 Иначе
1069   Объявляет — FARFilter Filter;
1070   Записывает в Filter.bRecursiveClasses значение true
1071   Записывает в Filter.ClassPaths значение { Class->GetClassPathName() }
1073   Вызывает Context.AssetRegistryState.EnumerateAssets(Context.CompileFilterFunc(Filter), {}, AssetLambda)
```

<a id="sym-610824"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40c02::__anonea3412f40d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1062 · function

```
bool FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40c02::__anonea3412f40d02(const FAssetData* AssetData)
```

Лямбда AST · строки 1062–1064

```
1061 Захват лямбды — [&AssetLambda]
1063 Возвращает AssetLambda(*AssetData)
```

<a id="sym-610825"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1079 · function

```
bool FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40e02(const FAssetData& AssetData)
```

Лямбда AST · строки 1079–1082

```
1078 Захват лямбды — [this]
1080 Вызывает AllLevels.Add(AssetData.PackageName)
1081 Возвращает true
```

<a id="sym-610826"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1085 · function

```
bool FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40f02(const FAssetData& AssetData)
```

Лямбда AST · строки 1085–1152

```
1084 Захват лямбды — [this, &Context]
1086 Объявляет — auto GetLevelSubPaths = [this, &Context](FStringView RootPath, FStringView ParentPath, FName ParentPathName, auto GetLevelSubPathsFn)->void { Context.CachedPathTree.EnumerateSubPaths(ParentPathName, [&RootPath, &ParentPath, &GetLevelSubPathsFn,this, &ParentPathName](FName SubPath) { // Identify folder pattern where we switch from __ExternalActors__/EDL/EDLUID/The/Map/Path/MapName to the sub folders for External Actors // And verify against the Level set we found a real level path (just in case somebody likes really short paths) TStringBuilder<256> SubPathStringBuilder; SubPathStringBuilder << SubPath; FStringView LeafName = FPathViews::GetCleanFilename(FStringView(SubPathStringBuilder)); if (LeafName.Len() == 1) { FStringView LevelString = ParentPath.RightChop(RootPath.Len()); FName LevelPathName (LevelString); // could be a level if (AllLevels.Contains(LevelPathName)) { // keep level PerLevelAssetDirectories.Add(LevelPathName, ParentPathName); // once we've found one, there no point continuing return false; } } GetLevelSubPathsFn(RootPath, SubPathStringBuilder, SubPath, GetLevelSubPathsFn); return true; }, false); };
1118 Объявляет — TArray<FExternalDataLayerUID> EDLUIDs;
1119 Вызывает FExternalDataLayerHelper::GetExternalDataLayerUIDs(AssetData, EDLUIDs)
1120 Объявляет — TArray<FGuid> ContentBundleGuids = ContentBundlePaths::ParseContentBundleGuids(AssetData);
1122 Если (EDLUIDs.Num() || ContentBundleGuids.Num())
1124   Объявляет — FString& MountPoint = GameFeatureDataAssetsToMountPoint.FindOrAdd(AssetData.PackagePath);
1125   Если (MountPoint.IsEmpty())
1127     Записывает в MountPoint значение FPackageName::GetPackageMountPoint(AssetData.PackagePath.ToString()).ToString()
1130   Перебор — for (const FExternalDataLayerUID& EDLUID : EDLUIDs)
1132     Объявляет — FString EDLRootPath;
1133     Если (FExternalDataLayerHelper::BuildExternalDataLayerActorsRootPath(MountPoint, EDLUID, EDLRootPath))
1135       Объявляет — FName EDLRootPathName(EDLRootPath);
1136       Вызывает GetLevelSubPaths(EDLRootPath, EDLRootPath, EDLRootPathName, GetLevelSubPaths)
1141   Перебор — for (const FGuid& ContentBundleGuid : ContentBundleGuids)
1143     Объявляет — FString CBRootPath;
1144     Если (ContentBundlePaths::BuildContentBundleActorsRootPath(MountPoint, ContentBundleGuid, CBRootPath))
1146       Объявляет — FName CBRootPathName(CBRootPath);
1147       Вызывает GetLevelSubPaths(CBRootPath, CBRootPath, CBRootPathName, GetLevelSubPaths)
1151 Возвращает true
```

<a id="sym-610827"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40f02::__anonea3412f41002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1087 · function

```
void FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40f02::__anonea3412f41002(FStringView RootPath, FStringView ParentPath, FName ParentPathName, auto GetLevelSubPathsFn)
```

Лямбда AST · строки 1087–1116

```
1086 Захват лямбды — [this, &Context]
1088 Вызывает Context.CachedPathTree.EnumerateSubPaths(ParentPathName, [&RootPath, &ParentPath, &GetLevelSubPathsFn,this, &ParentPathName](FName SubPath) { // Identify folder pattern where we switch from __ExternalActors__/EDL/EDLUID/The/Map/Path/MapName to the sub folders for External Actors // And verify against the Level set we found a real level path (just in case somebody likes really short paths) TStringBuilder<256> SubPathStringBuilder; SubPathStringBuilder << SubPath; FStringView LeafName = FPathViews::GetCleanFilename(FStringView(SubPathStringBuilder)); if (LeafName.Len() == 1) { FStringView LevelString = ParentPath.RightChop(RootPath.Len()); FName LevelPathName (LevelString); // could be a level if (AllLevels.Contains(LevelPathName)) { // keep level PerLevelAssetDirectories.Add(LevelPathName, ParentPathName); // once we've found one, there no point continuing return false; } } GetLevelSubPathsFn(RootPath, SubPathStringBuilder, SubPath, GetLevelSubPathsFn); return true; }, false)
```

<a id="sym-610828"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40f02::__anonea3412f41002::__anonea3412f41102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1089 · function

```
FGameFeatureDataExternalAssetsPathCache::UpdateCache::__anonea3412f40f02::__anonea3412f41002::__anonea3412f41102(FName SubPath)
```

Лямбда AST · строки 1089–1115

```
1088 Захват лямбды — [&RootPath, &ParentPath, &GetLevelSubPathsFn,this, &ParentPathName]
1092 Объявляет — TStringBuilder<256> SubPathStringBuilder;
1093 Операция — SubPathStringBuilder << SubPath
1095 Объявляет — FStringView LeafName = FPathViews::GetCleanFilename(FStringView(SubPathStringBuilder));
1096 Если (LeafName.Len() == 1)
1098   Объявляет — FStringView LevelString = ParentPath.RightChop(RootPath.Len());
1099   Объявляет — FName LevelPathName (LevelString);
1102   Если (AllLevels.Contains(LevelPathName))
1105     Вызывает PerLevelAssetDirectories.Add(LevelPathName, ParentPathName)
1108     Возвращает false
1112 Вызывает GetLevelSubPathsFn(RootPath, SubPathStringBuilder, SubPath, GetLevelSubPathsFn)
1114 Возвращает true
```

<a id="sym-610829"></a>

## FGameFeatureDataExternalAssetsPathCache::GetPathsForPackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureData.cpp, строка 1155 · function

```
TArray<FName> FGameFeatureDataExternalAssetsPathCache::GetPathsForPackage(FName LevelPath)
```

AST · строки 1155–1160

```
1157 Объявляет — TArray<FName> Paths;
1158 Вызывает PerLevelAssetDirectories.MultiFind(LevelPath, Paths)
1159 Возвращает Paths
```

<a id="sym-610830"></a>

## REGISTER_ASSETDEPENDENCY_GATHERER

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureDataAssetDependencyGatherer.cpp, строка 12 · prototype

```
REGISTER_ASSETDEPENDENCY_GATHERER(FGameFeatureDataAssetDependencyGatherer,UGameFeatureData)
```

[Одноимённые определения макроса](macros.md#macro-1716)

Комментарий исходника

```
Register FGameFeatureDataAssetDependencyGatherer for UGameFeatureData class
```

<a id="sym-610831"></a>

## FGameFeatureDataAssetDependencyGatherer::GatherDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureDataAssetDependencyGatherer.cpp, строка 14 · function

```
void FGameFeatureDataAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

AST · строки 14–39

```
16 Объявляет — FARFilter Filter;
17 Записывает в Filter.bRecursivePaths значение true
18 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
20 Объявляет — TArray<FString> DependencyDirectories;
21 Вызывает UGameFeatureData::GetDependencyDirectoriesFromAssetData(Context.GetAssetData(), DependencyDirectories)
22 Перебор — for (const FString& DependencyDirectory : DependencyDirectories)
24   Вызывает Context.GetOutDependencyDirectories().Add(DependencyDirectory)
25   Вызывает Filter.PackagePaths.Add(*DependencyDirectory)
28 Если (Filter.PackagePaths.Num() > 0)
30   Объявляет — TArray<FAssetData> FilteredAssets;
31   Вызывает Context.GetAssetRegistryState().GetAssets(Context.CompileFilter(Filter), {}, FilteredAssets, true)
33   Перебор — for (const FAssetData& FilteredAsset : FilteredAssets)
35     Вызывает Context.GetOutDependencies().Emplace(IAssetDependencyGatherer::FGathereredDependency{ FilteredAsset.PackageName, UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build })
```

<a id="sym-610832"></a>

## FGameFeatureDataAssetDependencyGatherer::FGameFeatureDataAssetDependencyGatherer

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureDataAssetDependencyGatherer.h, строка 13 · prototype

```
FGameFeatureDataAssetDependencyGatherer::FGameFeatureDataAssetDependencyGatherer()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-610833"></a>

## FGameFeatureDataAssetDependencyGatherer::~FGameFeatureDataAssetDependencyGatherer

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureDataAssetDependencyGatherer.h, строка 14 · prototype

```
FGameFeatureDataAssetDependencyGatherer::~FGameFeatureDataAssetDependencyGatherer()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-610834"></a>

## FGameFeatureDataAssetDependencyGatherer::GatherDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureDataAssetDependencyGatherer.h, строка 16 · prototype

```
void FGameFeatureDataAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610831)

<a id="sym-610835"></a>

## UGameFeatureOptionalContentInstaller::BeginDestroy

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 35 · function

```
void UGameFeatureOptionalContentInstaller::BeginDestroy()
```

AST · строки 35–39

```
37 Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(CVarSinkHandle)
38 Вызывает Super::BeginDestroy()
```

<a id="sym-610836"></a>

## UGameFeatureOptionalContentInstaller::Init

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 41 · function

```
void UGameFeatureOptionalContentInstaller::Init(TUniqueFunction<TArray<FName> (FString)> InGetOptionalBundlePredicate,TUniqueFunction<TArray<FName> (FString)> InGetOptionalKeepBundlePredicate)
```

AST · строки 41–53

```
45 Записывает в GetOptionalBundlePredicate значение MoveTemp(InGetOptionalBundlePredicate)
46 Записывает в GetOptionalKeepBundlePredicate значение MoveTemp(InGetOptionalKeepBundlePredicate)
47 Записывает в BundleManager значение IInstallBundleManager::GetPlatformInstallBundleManager()
50 Записывает в CVarSinkHandle значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle( FConsoleCommandDelegate::CreateUObject(this, &UGameFeatureOptionalContentInstaller::OnCVarsChanged))
52 Записывает в bEnabledCVar значение GameFeatureOptionalContentInstaller::CVarEnableOptionalContentInstaller.GetValueOnGameThread()
```

<a id="sym-610837"></a>

## UGameFeatureOptionalContentInstaller::Enable

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 55 · function

```
void UGameFeatureOptionalContentInstaller::Enable(bool bInEnable)
```

AST · строки 55–73

```
57 Объявляет — bool bOldEnabled = IsEnabled();
58 Записывает в bEnabled значение bInEnable
59 Записывает в bEnabledCVar значение GameFeatureOptionalContentInstaller::CVarEnableOptionalContentInstaller.GetValueOnGameThread()
60 Объявляет — bool bNewEnabled = IsEnabled();
62 Если (bOldEnabled != bNewEnabled)
64   Если (bNewEnabled)
66     Вызывает OnEnabled()
68   Иначе
70     Вызывает OnDisabled()
```

<a id="sym-610838"></a>

## UGameFeatureOptionalContentInstaller::UninstallContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 75 · function

```
void UGameFeatureOptionalContentInstaller::UninstallContent()
```

AST · строки 75–83

```
77 Перебор — for (const FString& GFP : RelevantGFPs)
79   Вызывает UE_LOGF(LogGameFeatures, Log, "Uninstalling Optional bundles for %ls", *GFP)
80   Вызывает ReleaseContent(GFP, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible)
82 Вызывает RelevantGFPs.Empty()
```

<a id="sym-610839"></a>

## UGameFeatureOptionalContentInstaller::EnableCellularDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 85 · function

```
void UGameFeatureOptionalContentInstaller::EnableCellularDownloading(bool bEnable)
```

AST · строки 85–102

```
87 Если (bAllowCellDownload == bEnable)
89   Завершает вызов без значения
92 Записывает в bAllowCellDownload значение bEnable
93 Вызывает BundleManager->SetCellularPreference(bAllowCellDownload ? 1 : 0)
96 Перебор — for ( TPair<FString, FGFPInstall>& Pair : ActiveGFPInstalls)
98   Вызывает BundleManager->UpdateContentRequestFlags(Pair.Value.BundlesEnqueued, bEnable ? EInstallBundleRequestFlags::None : EInstallBundleRequestFlags::CheckForCellularDataUsage, bEnable ? EInstallBundleRequestFlags::CheckForCellularDataUsage : EInstallBundleRequestFlags::None)
```

<a id="sym-610840"></a>

## UGameFeatureOptionalContentInstaller::HasOngoingInstalls

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 104 · function

```
bool UGameFeatureOptionalContentInstaller::HasOngoingInstalls() const
```

AST · строки 104–107

```
106 Возвращает ActiveGFPInstalls.Num() > 0
```

<a id="sym-610841"></a>

## UGameFeatureOptionalContentInstaller::GetAllInstallsProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 109 · function

```
float UGameFeatureOptionalContentInstaller::GetAllInstallsProgress()
```

AST · строки 109–125

```
111 Если (TotalProgressTracker.IsSet())
113   Вызывает TotalProgressTracker->ForceTick()
114   Возвращает TotalProgressTracker->GetCurrentCombinedProgress().ProgressPercent
117 Если (ActiveGFPInstalls.Num() > 0 && RelevantGFPs.Num() > 0)
120   Вызывает StartTotalProgressTracker()
124 Возвращает ActiveGFPInstalls.Num() == 0 && RelevantGFPs.Num() > 0 ? 1.f : 0.f
```

<a id="sym-610842"></a>

## UGameFeatureOptionalContentInstaller::UpdateContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 127 · function

```
bool UGameFeatureOptionalContentInstaller::UpdateContent(const FString & PluginName,bool bIsPredownload)
```

AST · строки 127–225

```
129 Объявляет — TArray<FName> Bundles = GetOptionalBundlePredicate(PluginName);
131 Объявляет — bool bIsAvailable = false;
132 Если (!Bundles.IsEmpty())
134   Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> MaybeInstallState = BundleManager->GetInstallStateSynchronous(Bundles, true);
135   Если (MaybeInstallState.HasValue())
137     Объявляет — const FInstallBundleCombinedInstallState& InstallState = MaybeInstallState.GetValue();
138     Записывает в bIsAvailable значение ensureMsgf(InstallState.IndividualBundleStates.Num() <= Bundles.Num(), TEXT("UGameFeatureOptionalContentInstaller does not support dependencies tracking. Check optional install bundle dependencies for plugin %s."), *PluginName)
142     Если (GameFeatureOptionalContentInstaller::bSkipRequestsForUnknownBundles && bIsAvailable)
144       Вызывает Bundles.Reset()
145       Вызывает InstallState.IndividualBundleStates.GetKeys(Bundles)
147     Иначе
149       Обновляет bIsAvailable операцией &= с Algo::AllOf(Bundles, [&InstallState](FName BundleName) { return InstallState.IndividualBundleStates.Contains(BundleName); })
154 Если (!bIsAvailable)
156   Возвращает false
159 Перебор — for (const FName& Bundle : Bundles)
161   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Requesting update for %ls", *Bundle.ToString())
163 Объявляет — EInstallBundleRequestFlags InstallFlags = EInstallBundleRequestFlags::AsyncMount | EInstallBundleRequestFlags::ExplicitUpdateList;
164 Если (bIsPredownload)
166   Обновляет InstallFlags операцией |= с EInstallBundleRequestFlags::SkipMount
168 Если (!bAllowCellDownload)
170   Обновляет InstallFlags операцией |= с EInstallBundleRequestFlags::CheckForCellularDataUsage
173 Объявляет — TValueOrError<FInstallBundleRequestInfo, EInstallBundleResult> MaybeRequest = BundleManager->RequestUpdateContent( Bundles, InstallFlags, GameFeatureOptionalContentInstaller::InstallBundleManagerVerbosityOverride);
178 Если (MaybeRequest.HasError())
180   Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to request optional content for GFP {GFP}, Error: {Error}", ("GFP", PluginName), ("Error", LexToString(MaybeRequest.GetError())))
184   Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), GameFeatureOptionalContentInstaller::ErrorNamespace.Len(), GameFeatureOptionalContentInstaller::ErrorNamespace.GetData(), LexToString(MaybeRequest.GetError())));
187   Вызывает OnOptionalContentInstalled.Broadcast(PluginName, ErrorResult)
189   Возвращает false
192 Объявляет — FInstallBundleRequestInfo& Request = MaybeRequest.GetValue();
193 Если (!Request.BundlesEnqueued.IsEmpty())
195   Объявляет — const bool bIsOptionalContentInstallStart = ActiveGFPInstalls.Num() == 0;
197   Объявляет — FGFPInstall& Pending = ActiveGFPInstalls.FindOrAdd(PluginName);
199   Если (bIsOptionalContentInstallStart)
204     Вызывает OnOptionalContentInstallStarted.Broadcast()
207   Если (!Pending.CallbackHandle.IsValid())
209     Записывает в Pending.CallbackHandle значение IInstallBundleManager::InstallBundleCompleteDelegate.AddUObject(this, &UGameFeatureOptionalContentInstaller::OnContentInstalled, PluginName)
214   Записывает в Pending.BundlesEnqueued значение MoveTemp(Request.BundlesEnqueued)
215   Записывает в Pending.bIsPredownload значение bIsPredownload
217 Объявляет — const FName PluginFName(PluginName);
218 Перебор — for (const FName& Bundle : Bundles)
220   Объявляет — TSet<FName>& PluginsUsingBundle = BundleToPlugins.FindOrAdd(Bundle);
221   Вызывает PluginsUsingBundle.Add(PluginFName)
224 Возвращает true
```

<a id="sym-610843"></a>

## UGameFeatureOptionalContentInstaller::UpdateContent::__anonab5763890102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 149 · function

```
UGameFeatureOptionalContentInstaller::UpdateContent::__anonab5763890102(FName BundleName)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&InstallState]
149 Возвращает InstallState.IndividualBundleStates.Contains(BundleName)
```

<a id="sym-610844"></a>

## UGameFeatureOptionalContentInstaller::OnContentInstalled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 227 · function

```
void UGameFeatureOptionalContentInstaller::OnContentInstalled(FInstallBundleRequestResultInfo InResult,FString PluginName)
```

AST · строки 227–314

```
229 Объявляет — FGFPInstall* MaybeInstall = ActiveGFPInstalls.Find(PluginName);
230 Если (!MaybeInstall)
232   Завершает вызов без значения
235 Объявляет — FGFPInstall& GFPInstall = *MaybeInstall;
236 Если (!GFPInstall.BundlesEnqueued.Contains(InResult.BundleName))
238   Завершает вызов без значения
241 Вызывает GFPInstall.BundlesEnqueued.Remove(InResult.BundleName)
243 Вызывает UE_LOGF(LogGameFeatures, Verbose, "Finished install for %ls", *InResult.BundleName.ToString())
244 Если (InResult.Result != EInstallBundleResult::OK)
246   Если (InResult.OptionalErrorCode.IsEmpty())
248     Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to install optional bundle {Bundle} for GFP {GFP}, Error: {Error}", ("Bundle", InResult.BundleName), ("GFP", PluginName), ("Error", LexToString(InResult.Result)))
253   Иначе
255     Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to install optional bundle {Bundle} for GFP {GFP}, Error: {Error}", ("Bundle", InResult.BundleName), ("GFP", PluginName), ("Error", InResult.OptionalErrorCode))
262   Объявляет — const FString ErrorCodeEnding = (InResult.OptionalErrorCode.IsEmpty()) ? LexToString(InResult.Result) : InResult.OptionalErrorCode;
263   Объявляет — FText ErrorText = InResult.OptionalErrorCode.IsEmpty() ? UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult(InResult.Result) : InResult.OptionalErrorText;
264   Объявляет — UE::GameFeatures::FResult ErrorResult = UE::GameFeatures::FResult( MakeError(FString::Printf(TEXT("%.*s%s"), GameFeatureOptionalContentInstaller::ErrorNamespace.Len(), GameFeatureOptionalContentInstaller::ErrorNamespace.GetData(), *ErrorCodeEnding)), MoveTemp(ErrorText) );
268   Вызывает OnOptionalContentInstalled.Broadcast(PluginName, ErrorResult)
271   Вызывает BundleManager->CancelUpdateContent(GFPInstall.BundlesEnqueued)
274 Если (GFPInstall.BundlesEnqueued.IsEmpty())
276   Если (GFPInstall.bIsPredownload)
281     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this, PluginName, bInstalled = InResult.bContentWasInstalled](float) { // A machine is active, don't release if (!RelevantGFPs.Contains(PluginName)) { ReleaseContent(PluginName); } if (bInstalled) { OnOptionalContentInstalled.Broadcast(PluginName, MakeValue()); } return false; }))
298   Иначе
298     Если (InResult.bContentWasInstalled)
300       Вызывает OnOptionalContentInstalled.Broadcast(PluginName, MakeValue())
304   Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.Remove(GFPInstall.CallbackHandle)
305   Вызывает ActiveGFPInstalls.Remove(PluginName)
307   Если (ActiveGFPInstalls.Num() == 0)
309     Объявляет — const bool bInstallSuccessful = RelevantGFPs.Num() > 0;
310     Вызывает OnOptionalContentInstallFinished.Broadcast(bInstallSuccessful)
311     Вызывает TotalProgressTracker.Reset()
```

<a id="sym-610845"></a>

## UGameFeatureOptionalContentInstaller::OnContentInstalled::__anonab5763890202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 283 · function

```
UGameFeatureOptionalContentInstaller::OnContentInstalled::__anonab5763890202(float)
```

Лямбда AST · строки 283–296

```
282 Захват лямбды — [this, PluginName, bInstalled = InResult.bContentWasInstalled]
285 Если (!RelevantGFPs.Contains(PluginName))
287   Вызывает ReleaseContent(PluginName)
290 Если (bInstalled)
292   Вызывает OnOptionalContentInstalled.Broadcast(PluginName, MakeValue())
295 Возвращает false
```

<a id="sym-610846"></a>

## UGameFeatureOptionalContentInstaller::ReleaseContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 316 · function

```
void UGameFeatureOptionalContentInstaller::ReleaseContent(const FString & PluginName,EInstallBundleReleaseRequestFlags Flags)
```

AST · строки 316–353

```
318 Объявляет — TArray<FName> Bundles = GetOptionalBundlePredicate(PluginName);
319 Если (Bundles.IsEmpty())
321   Завершает вызов без значения
323 Объявляет — TArray<FName> KeepBundles = GetOptionalKeepBundlePredicate(PluginName);
325 Объявляет — TArray<FName> BundlesWithNoInUsePlugin;
326 Объявляет — const FName PluginFName(PluginName);
327 Перебор — for (const FName& Bundle : Bundles)
329   Объявляет — TSet<FName>& PluginsUsingBundle = BundleToPlugins.FindOrAdd(Bundle);
330   Вызывает PluginsUsingBundle.Remove(PluginFName)
331   Если (PluginsUsingBundle.Num() == 0)
333     Вызывает BundlesWithNoInUsePlugin.Add(Bundle)
334     Вызывает BundleToPlugins.Remove(Bundle)
337 Если (BundlesWithNoInUsePlugin.IsEmpty())
339   Завершает вызов без значения
342 Перебор — for (const FName& Bundle : BundlesWithNoInUsePlugin)
344   Вызывает UE_LOGF(LogGameFeatures, Log, "Requesting Release for %ls. No plugin is actively using it.", *Bundle.ToString())
346 Обновляет Flags операцией |= с EInstallBundleReleaseRequestFlags::ExplicitRemoveList
348 Вызывает BundleManager->RequestReleaseContent( BundlesWithNoInUsePlugin, Flags, KeepBundles, GameFeatureOptionalContentInstaller::InstallBundleManagerVerbosityOverride)
```

<a id="sym-610847"></a>

## UGameFeatureOptionalContentInstaller::OnEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 355 · function

```
void UGameFeatureOptionalContentInstaller::OnEnabled()
```

AST · строки 355–391

```
357 Вызывает ensure(RelevantGFPs.IsEmpty())
358 Вызывает RelevantGFPs.Empty()
362 Вызывает BundleToPlugins.Reset()
363 Объявляет — const FName CoreInUseBundle(TEXT("#@#Core_Already_Mounted#@#"));
365 Объявляет — TArray<FName> AllBundles;
366 Объявляет — EInstallBundleResult InstallStateResult = BundleManager->GetAllMountedBundles(AllBundles);
367 Если (InstallStateResult == EInstallBundleResult::OK)
369   Перебор — for (const FName& MountedBundle : AllBundles)
371     Объявляет — TSet<FName>& PluginsUsingBundle = BundleToPlugins.FindOrAdd(MountedBundle);
372     Вызывает PluginsUsingBundle.Add(CoreInUseBundle)
375 Иначе
377   Вызывает UE_LOGF(LogGameFeatures, Error, "Failed to get all mounted bundles. Optional content installer enabled before budnle manager was initialized.")
381 Вызывает UGameFeaturesSubsystem::Get().ForEachGameFeature([this](FGameFeatureInfo&& Info) -> void { if (Info.CurrentState >= EGameFeaturePluginState::Downloading) { if (UpdateContent(Info.Name, false)) { RelevantGFPs.Add(Info.Name); } } })
```

<a id="sym-610848"></a>

## UGameFeatureOptionalContentInstaller::OnEnabled::__anonab5763890302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 382 · function

```
void UGameFeatureOptionalContentInstaller::OnEnabled::__anonab5763890302(FGameFeatureInfo&& Info)
```

Лямбда AST · строки 382–390

```
381 Захват лямбды — [this]
383 Если (Info.CurrentState >= EGameFeaturePluginState::Downloading)
385   Если (UpdateContent(Info.Name, false))
387     Вызывает RelevantGFPs.Add(Info.Name)
```

<a id="sym-610849"></a>

## UGameFeatureOptionalContentInstaller::OnDisabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 393 · function

```
void UGameFeatureOptionalContentInstaller::OnDisabled()
```

AST · строки 393–403

```
395 Перебор — for (const FString& GFP : RelevantGFPs)
397   Вызывает ReleaseContent(GFP)
400 Вызывает RelevantGFPs.Empty()
401 Вызывает TotalProgressTracker.Reset()
402 Вызывает BundleToPlugins.Reset()
```

<a id="sym-610850"></a>

## UGameFeatureOptionalContentInstaller::IsEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 405 · function

```
bool UGameFeatureOptionalContentInstaller::IsEnabled() const
```

AST · строки 405–408

```
407 Возвращает bEnabled && bEnabledCVar
```

<a id="sym-610851"></a>

## UGameFeatureOptionalContentInstaller::OnCVarsChanged

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 410 · function

```
void UGameFeatureOptionalContentInstaller::OnCVarsChanged()
```

Передаёт управление Enable с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает Enable(bEnabled)
```

<a id="sym-610852"></a>

## UGameFeatureOptionalContentInstaller::StartTotalProgressTracker

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 415 · function

```
void UGameFeatureOptionalContentInstaller::StartTotalProgressTracker()
```

AST · строки 415–453

```
417 Вызывает TotalProgressTracker.Reset()
418 Вызывает BundleManager->CancelAllGetContentStateRequestsForTag(GFOContentRequestName)
420 Объявляет — TArray<FName> AllActiveBundleInstalls;
421 Перебор — for (const TTuple<FString, FGFPInstall>& ActiveInstall : ActiveGFPInstalls)
423   Перебор — for (const FName& BundleEnqueued : ActiveInstall.Value.BundlesEnqueued)
425     Вызывает AllActiveBundleInstalls.AddUnique(BundleEnqueued)
429 Если (AllActiveBundleInstalls.Num() > 0 && RelevantGFPs.Num() > 0)
432   Вызывает TotalProgressTracker.Emplace(false)
434   Объявляет — TWeakObjectPtr This_WeakPtr = this;
435   Вызывает BundleManager->GetContentState(AllActiveBundleInstalls, EInstallBundleGetContentStateFlags::None, false, FInstallBundleGetContentStateDelegate::CreateLambda([This_WeakPtr](FInstallBundleCombinedContentState BundleContentState) { if (This_WeakPtr.IsValid()) { const TStrongObjectPtr<UGameFeatureOptionalContentInstaller> This_StrongPtr = This_WeakPtr.Pin(); if (This_StrongPtr->TotalProgressTracker.IsSet()) { TArray<FName> RequiredBundlesForTracking; for (const TPair<FName, FInstallBundleContentState>& BundleState : BundleContentState.IndividualBundleStates) { RequiredBundlesForTracking.Add(BundleState.Key); } This_StrongPtr->TotalProgressTracker->SetBundlesToTrackFromContentState(BundleContentState, MoveTemp(RequiredBundlesForTracking)); } } }), GFOContentRequestName)
```

<a id="sym-610853"></a>

## UGameFeatureOptionalContentInstaller::StartTotalProgressTracker::__anonab5763890402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 437 · function

```
UGameFeatureOptionalContentInstaller::StartTotalProgressTracker::__anonab5763890402(FInstallBundleCombinedContentState BundleContentState)
```

Лямбда AST · строки 437–451

```
436 Захват лямбды — [This_WeakPtr]
438 Если (This_WeakPtr.IsValid())
440   Объявляет — const TStrongObjectPtr<UGameFeatureOptionalContentInstaller> This_StrongPtr = This_WeakPtr.Pin();
441   Если (This_StrongPtr->TotalProgressTracker.IsSet())
443     Объявляет — TArray<FName> RequiredBundlesForTracking;
444     Перебор — for (const TPair<FName, FInstallBundleContentState>& BundleState : BundleContentState.IndividualBundleStates)
446       Вызывает RequiredBundlesForTracking.Add(BundleState.Key)
448     Вызывает This_StrongPtr->TotalProgressTracker->SetBundlesToTrackFromContentState(BundleContentState, MoveTemp(RequiredBundlesForTracking))
```

<a id="sym-610854"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeaturePredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 455 · function

```
void UGameFeatureOptionalContentInstaller::OnGameFeaturePredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 455–464

```
457 Если (!IsEnabled())
459   Завершает вызов без значения
462 Вызывает UpdateContent(PluginName, true)
```

<a id="sym-610855"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeatureDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 466 · function

```
void UGameFeatureOptionalContentInstaller::OnGameFeatureDownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 466–477

```
468 Если (!IsEnabled())
470   Завершает вызов без значения
473 Если (UpdateContent(PluginName, false))
475   Вызывает RelevantGFPs.Add(PluginName)
```

<a id="sym-610856"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 479 · function

```
void UGameFeatureOptionalContentInstaller::OnGameFeatureRegistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FString & PluginURL)
```

AST · строки 479–491

```
482 Если (!IsEnabled() || RelevantGFPs.Contains(PluginName))
484   Завершает вызов без значения
487 Если (UpdateContent(PluginName, false))
489   Вызывает RelevantGFPs.Add(PluginName)
```

<a id="sym-610857"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeatureReleasing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureOptionalContentInstaller.cpp, строка 493 · function

```
void UGameFeatureOptionalContentInstaller::OnGameFeatureReleasing(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 493–503

```
495 Если (!IsEnabled())
497   Завершает вызов без значения
500 Вызывает ReleaseContent(PluginName)
502 Вызывает RelevantGFPs.Remove(PluginName)
```

<a id="sym-610858"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 11 · function

```
UE::GameFeatures::FResult::FResult(FErrorCodeType ErrorCodeIn)
```

AST · строки 11–15

```
12 Инициализирует — : ErrorCode(MoveTemp(ErrorCodeIn)) , OptionalErrorText()
14 Пустое тело функции.
```

<a id="sym-610859"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 17 · function

```
UE::GameFeatures::FResult::FResult(FErrorCodeType ErrorCodeIn,FText ErrorTextIn)
```

AST · строки 17–21

```
18 Инициализирует — : ErrorCode(MoveTemp(ErrorCodeIn)) , OptionalErrorText(MoveTemp(ErrorTextIn))
20 Пустое тело функции.
```

<a id="sym-610860"></a>

## UE::GameFeatures::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 23 · function

```
FString UE::GameFeatures::ToString(const FResult & Result)
```

AST · строки 23–39

```
25 Объявляет — TStringBuilder<512> Out;
26 Если (Result.HasValue())
28   Операция — Out << TEXT("Success")
30 Иначе
32   Операция — Out << TEXT("ErrorCode=") << Result.GetError()
33   Если (!Result.OptionalErrorText.IsEmpty())
35     Операция — Out << TEXT(", ErrorText=") << Result.OptionalErrorText.ToString()
38 Возвращает Out.ToString()
```

<a id="sym-610861"></a>

## UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 55 · function

```
const FText & UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult(EInstallBundleResult ErrorResult)
```

Границы Ctags · строки 55–107

```
57 Выбор ветви — switch (ErrorResult)
60   Ветка EInstallBundleResult::FailedPrereqRequiresLatestClient
61   Ветка EInstallBundleResult::FailedPrereqRequiresLatestContent
63     Возвращает BundleResult_NeedsUpdate
68   Ветка EInstallBundleResult::InitializationError
69   Ветка EInstallBundleResult::MetadataError
71     Возвращает Generic_FatalError
75   Ветка EInstallBundleResult::FailedCacheReserve
77     Возвращает BundleResult_NeedsCacheSpace
81   Ветка EInstallBundleResult::InstallerOutOfDiskSpaceError
82   Ветка EInstallBundleResult::ManifestArchiveError
84     Возвращает BundleResult_NeedsDiskSpace
87   Ветка EInstallBundleResult::UserCancelledError
89     Возвращает BundleResult_DownloadCancelled
93   Ветка EInstallBundleResult::InstallError
94   Ветка EInstallBundleResult::ConnectivityError
95   Ветка EInstallBundleResult::InitializationPending
97     Возвращает Generic_ConnectionError
101   Ветка default
103     Вызывает UE_LOGF(LogGameFeatures, Error, "Missing error text for EInstallBundleResult %ls", LexToString(ErrorResult))
104     Возвращает Generic_ConnectionError
```

<a id="sym-610862"></a>

## UE::GameFeatures::CommonErrorCodes::GetErrorTextForReleaseResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 109 · function

```
const FText & UE::GameFeatures::CommonErrorCodes::GetErrorTextForReleaseResult(EInstallBundleReleaseResult ErrorResult)
```

Границы Ctags · строки 109–131

```
111 Выбор ветви — switch (ErrorResult)
113   Ветка EInstallBundleReleaseResult::UserCancelledError
115     Возвращает ReleaseResult_Cancelled
118   Ветка EInstallBundleReleaseResult::ManifestArchiveError
119   Ветка EInstallBundleReleaseResult::MetadataError
121     Возвращает ReleaseResult_Generic
124   Ветка default
127     Вызывает UE_LOGF(LogGameFeatures, Error, "Missing error text for EInstallBundleReleaseResult %ls", LexToString(ErrorResult))
128     Возвращает ReleaseResult_Generic
```

<a id="sym-610863"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericFatalError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 132 · function

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericFatalError()
```

Границы Ctags · строки 132–135

```
134 Возвращает Generic_FatalError
```

<a id="sym-610864"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericConnectionError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 136 · function

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericConnectionError()
```

Границы Ctags · строки 136–139

```
138 Возвращает Generic_ConnectionError
```

<a id="sym-610865"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericMountError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 140 · function

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericMountError()
```

Границы Ctags · строки 140–143

```
142 Возвращает Generic_MountError
```

<a id="sym-610866"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericReleaseResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginOperationResult.cpp, строка 144 · function

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericReleaseResult()
```

Границы Ctags · строки 144–147

```
146 Возвращает ReleaseResult_Generic
```

<a id="sym-610867"></a>

## UE::GameFeatures::ShouldDebugGFP

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 173 · function

```
bool UE::GameFeatures::ShouldDebugGFP(const FString & GFPName)
```

AST · строки 173–199

```
175 Объявляет — static FString CachedDebugName;
176 Объявляет — static TUniquePtr<FRegexPattern> Pattern;
177 Если (CachedDebugName != DebugGFPNameMatch)
179   Записывает в CachedDebugName значение DebugGFPNameMatch
180   Если (DebugGFPNameMatch.IsEmpty())
182     Записывает в Pattern значение nullptr
184   Иначе
186     Вызывает Pattern.Reset(new FRegexPattern(DebugGFPNameMatch))
190 Если (Pattern.IsValid())
192   Объявляет — FRegexMatcher Matcher(*Pattern, GFPName);
193   Если (Matcher.FindNext())
195     Возвращает true
198 Возвращает false
```

<a id="sym-610868"></a>

## UE::GameFeatures::ShouldDebugGFP

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 201 · function

```
bool UE::GameFeatures::ShouldDebugGFP(const FString & GFPName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–204

```
203 Возвращает false
```

<a id="sym-610869"></a>

## UE::GameFeatures::ShouldDeferLocalizationDataLoad

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 206 · function

```
bool UE::GameFeatures::ShouldDeferLocalizationDataLoad()
```

AST · строки 206–210

```
209 Возвращает !GIsEditor && bDeferLocalizationDataLoad
```

<a id="sym-610870"></a>

## UE::GameFeatures::MountLocalizationData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 212 · function

```
void UE::GameFeatures::MountLocalizationData(UGameFeaturePluginStateMachine * CurrentMachine,FGameFeaturePluginStateMachineProperties & StateProperties)
```

AST · строки 212–241

```
214 Вызывает check(IsInGameThread())
215 Вызывает check(CurrentMachine && &CurrentMachine->StateProperties == &StateProperties)
217 Записывает в StateProperties.bIsLoadingLocalizationData значение true
218 Вызывает IPluginManager::Get().MountExplicitlyLoadedPluginLocalizationData(StateProperties.PluginName, [WeakMachine = TWeakObjectPtr<UGameFeaturePluginStateMachine>(CurrentMachine), &StateProperties, bAllowAsyncLoading = StateProperties.AllowAsyncLoading()](bool bLoadedLocalization, const FString& PluginName) { if (UGameFeaturePluginStateMachine* StateMachine = WeakMachine.Get(); StateMachine && ensureAlways(&StateMachine->StateProperties == &StateProperties)) { if (IsInGameThread()) { StateProperties.bIsLoadingLocalizationData = false; } else if (bAllowAsyncLoading) { ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakMachine, &StateProperties]() { if (UGameFeaturePluginStateMachine* StateMachine = WeakMachine.Get(); StateMachine && ensureAlways(&StateMachine->StateProperties == &StateProperties)) { StateProperties.bIsLoadingLocalizationData = false; StateProperties.UpdateStateMachineImmediate(); } }); } } })
```

<a id="sym-610871"></a>

## UE::GameFeatures::MountLocalizationData::__anon821baa5f0102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 219 · function

```
UE::GameFeatures::MountLocalizationData::__anon821baa5f0102(bool bLoadedLocalization, const FString& PluginName)
```

Лямбда AST · строки 219–240

```
218 Захват лямбды — [WeakMachine = TWeakObjectPtr<UGameFeaturePluginStateMachine>(CurrentMachine), &StateProperties, bAllowAsyncLoading = StateProperties.AllowAsyncLoading()]
220 Если (UGameFeaturePluginStateMachine* StateMachine = WeakMachine.Get(); StateMachine && ensureAlways(&StateMachine->StateProperties == &StateProperties))
223   Если (IsInGameThread())
225     Записывает в StateProperties.bIsLoadingLocalizationData значение false
227   Иначе
227     Если (bAllowAsyncLoading)
229       Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakMachine, &StateProperties]() { if (UGameFeaturePluginStateMachine* StateMachine = WeakMachine.Get(); StateMachine && ensureAlways(&StateMachine->StateProperties == &StateProperties)) { StateProperties.bIsLoadingLocalizationData = false; StateProperties.UpdateStateMachineImmediate(); } })
```

<a id="sym-610872"></a>

## UE::GameFeatures::MountLocalizationData::__anon821baa5f0102::__anon821baa5f0202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 230 · function

```
UE::GameFeatures::MountLocalizationData::__anon821baa5f0102::__anon821baa5f0202()
```

Лямбда AST · строки 230–237

```
229 Захват лямбды — [WeakMachine, &StateProperties]
231 Если (UGameFeaturePluginStateMachine* StateMachine = WeakMachine.Get(); StateMachine && ensureAlways(&StateMachine->StateProperties == &StateProperties))
234   Записывает в StateProperties.bIsLoadingLocalizationData значение false
235   Вызывает StateProperties.UpdateStateMachineImmediate()
```

<a id="sym-610873"></a>

## UE::GameFeatures::ShouldSkipVerify

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 243 · function

```
bool UE::GameFeatures::ShouldSkipVerify(const FString & PluginName)
```

AST · строки 243–263

```
245 Объявляет — static const FAsciiSet Wildcards("*?");
246 Объявляет — bool bSkip = false;
247 Вызывает UE::String::ParseTokens(MakeStringView(GVerifyPluginSkipList), TEXTVIEW(","), [&PluginName, &bSkip](FStringView Item) { if (bSkip) { return; } if (Item.Equals(PluginName, ESearchCase::IgnoreCase)) { bSkip = true; } else if (FAsciiSet::HasAny(Item, Wildcards)) { FString Pattern = FString(Item); // Need to copy to null terminate if (FWildcardString::IsMatchSubstring(*Pattern, *PluginName, *PluginName + PluginName.Len(), ESearchCase::IgnoreCase)) { bSkip = true; } } })
262 Возвращает bSkip
```

<a id="sym-610874"></a>

## UE::GameFeatures::ShouldSkipVerify::__anon821baa5f0302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 247 · function

```
UE::GameFeatures::ShouldSkipVerify::__anon821baa5f0302(FStringView Item)
```

Лямбда AST · строки 247–261

```
247 Захват лямбды — [&PluginName, &bSkip]
248 Если (bSkip)
248   Завершает вызов без значения
249 Если (Item.Equals(PluginName, ESearchCase::IgnoreCase))
251   Записывает в bSkip значение true
253 Иначе
253   Если (FAsciiSet::HasAny(Item, Wildcards))
255     Объявляет — FString Pattern = FString(Item);
256     Если (FWildcardString::IsMatchSubstring(*Pattern, *PluginName, *PluginName + PluginName.Len(), ESearchCase::IgnoreCase))
258       Записывает в bSkip значение true
```

<a id="sym-610875"></a>

## UE::GameFeatures::GetPackageLeakReportingPriority

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 266 · function

```
int32 UE::GameFeatures::GetPackageLeakReportingPriority(UPackage * Package)
```

AST · строки 266–284

```
268 Объявляет — int32 Priority = 0;
269 Вызывает ForEachObjectWithPackage(Package, [&Priority](UObject* Object) { if (UWorld* World = Cast<UWorld>(Object)) { Priority = 100; return true; } else if (Cast<UMaterialInterface>(Object)) { Priority = FMath::Max(Priority, 50); // keep iterating in case we find a world } return true; }, EGetObjectsFlags::None)
283 Возвращает Priority
```

<a id="sym-610876"></a>

## UE::GameFeatures::GetPackageLeakReportingPriority::__anon821baa5f0402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 270 · function

```
UE::GameFeatures::GetPackageLeakReportingPriority::__anon821baa5f0402(UObject* Object)
```

Лямбда AST · строки 270–282

```
269 Захват лямбды — [&Priority]
271 Если (UWorld* World = Cast<UWorld>(Object))
273   Записывает в Priority значение 100
274   Возвращает true
276 Иначе
276   Если (Cast<UMaterialInterface>(Object))
278     Записывает в Priority значение FMath::Max(Priority, 50)
281 Возвращает true
```

<a id="sym-610877"></a>

## UE::GameFeatures::FRealtimeMode::~FRealtimeMode

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 293 · function

```
UE::GameFeatures::FRealtimeMode::~FRealtimeMode()
```

AST · строки 293–306

```
295 Если (TickHandle.IsValid())
297   Вызывает FTSTicker::RemoveTicker(MoveTemp(TickHandle))
300 Объявляет — int64 UpdateRequest = 0;
301 Объявляет — UGameFeaturesSubsystem& Subsystem = UGameFeaturesSubsystem::Get();
302 Цикл с условием — while (UpdateRequests.Dequeue(UpdateRequest))
304   Вызывает Subsystem.TryUpdateStateMachineImmediate(UpdateRequest)
```

<a id="sym-610878"></a>

## UE::GameFeatures::FRealtimeMode::AddUpdateRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 308 · function

```
void UE::GameFeatures::FRealtimeMode::AddUpdateRequest(FGameFeaturePluginStateMachineProperties StateProperties)
```

AST · строки 308–312

```
310 Вызывает UpdateRequests.Enqueue(StateProperties.Id)
311 Вызывает EnableTick()
```

<a id="sym-610879"></a>

## UE::GameFeatures::FRealtimeMode::EnableTick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 315 · function

```
void UE::GameFeatures::FRealtimeMode::EnableTick()
```

AST · строки 315–321

```
317 Если (!TickHandle.IsValid())
319   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FRealtimeMode::Tick))
```

<a id="sym-610880"></a>

## UE::GameFeatures::FRealtimeMode::Tick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 323 · function

```
bool UE::GameFeatures::FRealtimeMode::Tick(float DeltaTime)
```

AST · строки 323–354

```
326 Объявляет — TSharedRef<FRealtimeMode> SelfRef = AsShared();
329 Объявляет — const double StartTime = FPlatformTime::Seconds();
331 Объявляет — UGameFeaturesSubsystem& Subsystem = UGameFeaturesSubsystem::Get();
332 Объявляет — int64 UpdateRequest = 0;
333 Цикл с условием — while (UpdateRequests.Dequeue(UpdateRequest))
335   Вызывает Subsystem.TryUpdateStateMachineImmediate(UpdateRequest)
337   Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
338   Если ((ElapsedTime > RealtimeAllottedTime) || ((DeltaTime + ElapsedTime) > RealtimeMaxFrameTime))
340     Выходит из ближайшего цикла или switch — break;
345 Если (UpdateRequests.IsEmpty())
347   Вызывает TickHandle.Reset()
348   Возвращает false
350 Иначе
352   Возвращает true
```

<a id="sym-610881"></a>

## UE::GameFeatures::__anon821baa5f0502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 368 · function

```
UE::GameFeatures::__anon821baa5f0502(IConsoleVariable* Var)
```

Лямбда AST · строки 368–386

```
367 Захват лямбды — []
369 Если (bUseNewExecutor)
372   Завершает вызов без значения
374 Если (Var->GetBool())
376   Если (!RealtimeMode)
378     Записывает в RealtimeMode значение MakeShared<FRealtimeMode>()
381 Иначе
383   Объявляет — TSharedPtr<FRealtimeMode> Rm = MoveTemp(RealtimeMode);
384   Вызывает Rm.Reset()
```

<a id="sym-610882"></a>

## UE::GameFeatures::TickUnloadPluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 393 · function

```
bool UE::GameFeatures::TickUnloadPluginAssets(float)
```

AST · строки 393–419

```
395 Вызывает UnloadPluginAssetsHandle.Reset()
397 Объявляет — TArray<FString> PluginNames;
398 Объявляет — TArray<int64> UpdateStateMachineIds;
400 Вызывает PluginNames.Reserve(PluginsToUnloadAssets.Num())
401 Вызывает UpdateStateMachineIds.Reserve(PluginsToUnloadAssets.Num())
402 Перебор — for (TPair<FString, int64>& PluginsToUnloadAsset : PluginsToUnloadAssets)
404   Вызывает PluginNames.Add(PluginsToUnloadAsset.Key)
405   Вызывает UpdateStateMachineIds.Add(PluginsToUnloadAsset.Value)
407 Вызывает PluginsToUnloadAssets.Empty()
410 Вызывает verify(FPluginUtils::UnloadPluginsAssets(PluginNames))
412 Объявляет — UGameFeaturesSubsystem& Subsystem = UGameFeaturesSubsystem::Get();
413 Перебор — for (int64 Id : UpdateStateMachineIds)
415   Вызывает Subsystem.TryUpdateStateMachineImmediate(Id)
418 Возвращает false
```

<a id="sym-610883"></a>

## UE::GameFeatures::ScheduleUnloadPluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 421 · function

```
void UE::GameFeatures::ScheduleUnloadPluginAssets(const FString & PluginName,const FGameFeaturePluginStateMachineProperties & StateProperties)
```

AST · строки 421–430

```
423 Вызывает check(IsInGameThread())
424 Вызывает ensure(!PluginsToUnloadAssets.Contains(PluginName))
425 Вызывает PluginsToUnloadAssets.Add(PluginName, StateProperties.Id)
426 Если (!UnloadPluginAssetsHandle.IsValid())
428   Записывает в UnloadPluginAssetsHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&TickUnloadPluginAssets))
```

<a id="sym-610884"></a>

## UE::GameFeatures::FGFPSharedInstallTracker::AddBundleRefs

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 459 · function

```
void UE::GameFeatures::FGFPSharedInstallTracker::AddBundleRefs(const FStringView PluginName,const EGFPInstallLevel Level,const TConstArrayView<FName> Bundles)
```

AST · строки 459–466

```
461 Перебор — for (const FName BundleName : Bundles)
463   Объявляет — FPluginInstallBundleReferencers& PluginRefs = InstallBundleToGFPRefs.FindOrAdd(BundleName);
464   Вызывает PluginRefs.GFPs.Emplace(PluginName, Level)
```

<a id="sym-610885"></a>

## UE::GameFeatures::FGFPSharedInstallTracker::AddOnDemandContentHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 469 · function

```
UE::IoStore::FOnDemandContentHandle UE::GameFeatures::FGFPSharedInstallTracker::AddOnDemandContentHandle(const FName Bundle,const EGFPInstallLevel Level)
```

AST · строки 469–494

```
471 Выбор ветви — switch(Level)
473   Ветка EGFPInstallLevel::Download
475     Объявляет — FPluginIoStoreOnDemandHandles& Handles = InstallBundleToOnDemandHandles.FindOrAdd(Bundle);
476     Если (!Handles.DownloadHandle.IsValid())
478       Записывает в Handles.DownloadHandle значение UE::IoStore::FOnDemandContentHandle::Create(Bundle.ToString())
480     Возвращает Handles.DownloadHandle
482   Ветка EGFPInstallLevel::AssetStream
484     Объявляет — FPluginIoStoreOnDemandHandles& Handles = InstallBundleToOnDemandHandles.FindOrAdd(Bundle);
485     Если (!Handles.StreamInHandle.IsValid())
487       Записывает в Handles.StreamInHandle значение UE::IoStore::FOnDemandContentHandle::Create(Bundle.ToString() + TEXTVIEW("/deps"))
489     Возвращает Handles.StreamInHandle
491 Операция — ;
493 Возвращает {}
```

<a id="sym-610886"></a>

## UE::GameFeatures::FGFPSharedInstallTracker::Release

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 497 · function

```
TArray<FName> UE::GameFeatures::FGFPSharedInstallTracker::Release(const FStringView PluginName,const EGFPInstallLevel InLevel,const TConstArrayView<FName> Bundles)
```

AST · строки 497–568

```
500 Объявляет — uint32 PluginNameHash = GetTypeHash(PluginName);
501 Объявляет — TArray<FName> BundlesToRelease;
502 Перебор — for (const FName Bundle : Bundles)
504   Объявляет — bool bRelease = true;
506   Объявляет — FPluginInstallBundleReferencers* PluginRefs = InstallBundleToGFPRefs.Find(Bundle);
507   Если (PluginRefs)
509     Объявляет — EGFPInstallLevel* Level = PluginRefs->GFPs.FindByHash(PluginNameHash, PluginName);
510     Если (Level && *Level >= InLevel)
512       Выбор ветви — switch(*Level)
514         Ветка EGFPInstallLevel::Download
515           Вызывает PluginRefs->GFPs.RemoveByHash(PluginNameHash, PluginName)
516           Выходит из ближайшего цикла или switch — break;
517         Ветка EGFPInstallLevel::Mount
518           Записывает в (*Level) значение EGFPInstallLevel::Download
519           Выходит из ближайшего цикла или switch — break;
520         Ветка EGFPInstallLevel::AssetStream
521           Записывает в (*Level) значение EGFPInstallLevel::Mount
522           Выходит из ближайшего цикла или switch — break;
526     Перебор — for (TPair<FString, EGFPInstallLevel>& GFPRef : PluginRefs->GFPs)
528       Если (GFPRef.Value >= InLevel)
530         Записывает в bRelease значение false
531         Выходит из ближайшего цикла или switch — break;
535     Если (PluginRefs->GFPs.IsEmpty())
537       Вызывает InstallBundleToGFPRefs.Remove(Bundle)
541   Если (bRelease)
543     Вызывает BundlesToRelease.Add(Bundle)
547 Выбор ветви — switch(InLevel)
549   Ветка EGFPInstallLevel::Download
550     Перебор — for (const FName Bundle : BundlesToRelease)
552       Вызывает InstallBundleToOnDemandHandles.Remove(Bundle)
554     Выходит из ближайшего цикла или switch — break;
555   Ветка EGFPInstallLevel::AssetStream
556     Перебор — for (const FName& Bundle : BundlesToRelease)
558       Объявляет — FPluginIoStoreOnDemandHandles* Handles = InstallBundleToOnDemandHandles.Find(Bundle);
559       Если (Handles)
561         Вызывает Handles->StreamInHandle.Reset()
564     Выходит из ближайшего цикла или switch — break;
567 Возвращает BundlesToRelease
```

<a id="sym-610887"></a>

## UE::GameFeatures::TBroadcastingCallback::TBroadcastingCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 594 · function

```
UE::GameFeatures::TBroadcastingCallback::TBroadcastingCallback(TCallbackMultiDelegate && InCallbackDelegate)
```

AST · строки 594–599

```
595 Инициализирует — : CallbackDelegate(MoveTemp(InCallbackDelegate)) , Next(Head)
598 Записывает в Head значение this
```

<a id="sym-610888"></a>

## UE::GameFeatures::TBroadcastingCallback::~TBroadcastingCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 601 · function

```
UE::GameFeatures::TBroadcastingCallback::~TBroadcastingCallback()
```

Выполняет присваивание Head из Next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 601–604

```
603 Записывает в Head значение Next
```

<a id="sym-610889"></a>

## UE::GameFeatures::TBroadcastingCallback::RemovePendingCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 606 · function

```
void UE::GameFeatures::TBroadcastingCallback::RemovePendingCallback(FDelegateHandle InHandle)
```

AST · строки 606–614

```
608 Объявляет — TBroadcastingCallback<TCallbackMultiDelegate>* Current = Head;
609 Цикл с условием — while (Current)
611   Вызывает Current->CallbackDelegate.Remove(InHandle)
612   Записывает в Current значение Current->Next
```

<a id="sym-610890"></a>

## UE::GameFeatures::TBroadcastingCallback::RemovePendingCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 616 · function

```
void UE::GameFeatures::TBroadcastingCallback::RemovePendingCallback(FDelegateUserObject InObject)
```

AST · строки 616–624

```
618 Объявляет — TBroadcastingCallback<TCallbackMultiDelegate>* Current = Head;
619 Цикл с условием — while (Current)
621   Вызывает Current->CallbackDelegate.RemoveAll(InObject)
622   Записывает в Current значение Current->Next
```

<a id="sym-610891"></a>

## UE::GameFeatures::GetStateName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 630 · function

```
FName UE::GameFeatures::GetStateName(EGameFeaturePluginState State)
```

AST с фрагментами · строки 630–647

```
632 Выбор ветви — switch (State)
634   Операция — #define X(inEnum, inText) \ case EGameFeaturePluginState::inEnum: \ { \ static const FName Name_##inEnum = FName(TEXT("GFP_") #inEnum); \ return Name_##inEnum; \ }
641   Вызывает GAME_FEATURE_PLUGIN_STATE_LIST(X)
643   Операция — #undef X
646 Возвращает FName(TEXT("Unknown"))
```

<a id="sym-610892"></a>

## SerializeForLog

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 814 · function

```
void SerializeForLog(FCbWriter & Writer,FGameFeaturePluginStateRange InRange)
```

AST · строки 814–822

```
816 Вызывает Writer.BeginObject()
817 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("GameFeaturePluginStateRange"))
818 Вызывает Writer.AddString(ANSITEXTVIEW("$format"), ANSITEXTVIEW("({MinState}, {MaxState})"))
819 Операция — Writer << ANSITEXTVIEW("MinState") << InRange.MinState
820 Операция — Writer << ANSITEXTVIEW("MaxState") << InRange.MaxState
821 Вызывает Writer.EndObject()
```

<a id="sym-610893"></a>

## FGameFeaturePluginStateStatus::SetTransition

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 824 · function

```
void FGameFeaturePluginStateStatus::SetTransition(EGameFeaturePluginState InTransitionToState)
```

AST · строки 824–829

```
826 Записывает в TransitionToState значение InTransitionToState
827 Записывает в TransitionResult.ErrorCode значение MakeValue()
828 Записывает в TransitionResult.OptionalErrorText значение FText()
```

<a id="sym-610894"></a>

## FGameFeaturePluginStateStatus::SetTransitionError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 831 · function

```
void FGameFeaturePluginStateStatus::SetTransitionError(EGameFeaturePluginState TransitionToErrorState,UE::GameFeatures::FResult TransitionResultIn,bool bInSuppressErrorLog)
```

AST · строки 831–845

```
833 Если (ensureAlwaysMsgf(TransitionResultIn.HasError(), TEXT("Invalid call to SetTransitionError with an FResult that isn't an error! TransitionToErrorState: %s"), *UE::GameFeatures::ToString(TransitionToErrorState)))
835   Записывает в TransitionResult значение MoveTemp(TransitionResultIn)
837 Иначе
840   Записывает в TransitionResult значение MakeError(TEXT("Invalid_Transition_Error"))
843 Записывает в TransitionToState значение TransitionToErrorState
844 Записывает в bSuppressErrorLog значение bInSuppressErrorLog
```

<a id="sym-610895"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 847 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorCode,const FText OptionalErrorText) const
```

AST · строки 847–850

```
849 Возвращает GetErrorResult(TEXT(""), ErrorCode, OptionalErrorText)
```

<a id="sym-610896"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 852 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorNamespaceAddition,const FString & ErrorCode,const FText OptionalErrorText) const
```

AST · строки 852–858

```
854 Объявляет — const FString StateName = UE::GameFeatures::ToString(UGameFeaturesSubsystem::Get().GetPluginState(StateProperties.PluginIdentifier));
855 Объявляет — const FString ErrorCodeEnding = ErrorNamespaceAddition.IsEmpty() ? ErrorCode : ErrorNamespaceAddition + ErrorCode;
856 Объявляет — const FString CompleteErrorCode = FString::Printf(TEXT("%s%s.%s"), *UE::GameFeatures::StateMachineErrorNamespace, *StateName, *ErrorCodeEnding);
857 Возвращает UE::GameFeatures::FResult(MakeError(CompleteErrorCode), OptionalErrorText)
```

<a id="sym-610897"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 860 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorNamespaceAddition,const EInstallBundleResult ErrorResult) const
```

AST · строки 860–865

```
862 Объявляет — UE::GameFeatures::FResult BaseResult = GetErrorResult(ErrorNamespaceAddition, LexToString(ErrorResult));
863 Записывает в BaseResult.OptionalErrorText значение UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult(ErrorResult)
864 Возвращает MoveTemp(BaseResult)
```

<a id="sym-610898"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 867 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorNamespaceAddition,const EInstallBundleReleaseResult ErrorResult) const
```

AST · строки 867–872

```
869 Объявляет — UE::GameFeatures::FResult BaseResult = GetErrorResult(ErrorNamespaceAddition, LexToString(ErrorResult));
870 Записывает в BaseResult.OptionalErrorText значение UE::GameFeatures::CommonErrorCodes::GetErrorTextForReleaseResult(ErrorResult)
871 Возвращает MoveTemp(BaseResult)
```

<a id="sym-610899"></a>

## SerializeForLog

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 874 · function

```
void SerializeForLog(FCbWriter & Writer,EGameFeaturePluginState State)
```

AST с фрагментами · строки 874–883

```
876 Операция — #define STATE_TO_STRING(NAME, LOCNAME) case EGameFeaturePluginState::NAME: Writer.AddString(TEXT(#NAME)); break;
877 Выбор ветви — switch (State)
879   Вызывает GAME_FEATURE_PLUGIN_STATE_LIST(STATE_TO_STRING)
881 Операция — #undef STATE_TO_STRING
```

<a id="sym-610900"></a>

## FGameFeaturePluginState::~FGameFeaturePluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 885 · function

```
FGameFeaturePluginState::~FGameFeaturePluginState()
```

Передаёт управление CleanupDeferredUpdateCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 885–888

```
887 Вызывает CleanupDeferredUpdateCallbacks()
```

<a id="sym-610901"></a>

## FGameFeaturePluginState::TryUpdateProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 890 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState::TryUpdateProtocolOptions(const FGameFeatureProtocolOptions & NewOptions)
```

AST · строки 890–899

```
892 Объявляет — UE::GameFeatures::FResult Result = StateProperties.ValidateProtocolOptionsUpdate(NewOptions);
894 Если (!Result.HasError())
896   Записывает в StateProperties.ProtocolOptions значение NewOptions
898 Возвращает Result
```

<a id="sym-610902"></a>

## FGameFeaturePluginState::AsDestinationState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 901 · function

```
FDestinationGameFeaturePluginState * FGameFeaturePluginState::AsDestinationState()
```

AST · строки 901–912

```
903 Объявляет — FDestinationGameFeaturePluginState* Ret = nullptr;
905 Объявляет — EGameFeaturePluginStateType Type = GetStateType();
906 Если (Type == EGameFeaturePluginStateType::Destination || Type == EGameFeaturePluginStateType::Error)
908   Записывает в Ret значение static_cast<FDestinationGameFeaturePluginState*>(this)
911 Возвращает Ret
```

<a id="sym-610903"></a>

## FGameFeaturePluginState::AsErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 914 · function

```
FErrorGameFeaturePluginState * FGameFeaturePluginState::AsErrorState()
```

AST · строки 914–924

```
916 Объявляет — FErrorGameFeaturePluginState* Ret = nullptr;
918 Если (GetStateType() == EGameFeaturePluginStateType::Error)
920   Записывает в Ret значение static_cast<FErrorGameFeaturePluginState*>(this)
923 Возвращает Ret
```

<a id="sym-610904"></a>

## FGameFeaturePluginState::UpdateStateMachineDeferred

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 926 · function

```
void FGameFeaturePluginState::UpdateStateMachineDeferred(float Delay) const
```

AST · строки 926–943

```
929 Если (StateProperties.UpdateStateMachineDeferred(Delay))
931   Завершает вызов без значения
933 Вызывает CleanupDeferredUpdateCallbacks()
935 Вызывает GFP_STATE_LOG(VeryVerbose, "queueing deferred update")
936 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float dts) mutable { // @note Release FGameFeaturePluginState::TickHandle first in case the termination callback triggers a GC and destroys the state machine TickHandle.Reset(); StateProperties.UpdateStateMachineImmediate(); return false; }), Delay)
```

<a id="sym-610905"></a>

## FGameFeaturePluginState::UpdateStateMachineDeferred::__anon821baa5f0602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 937 · function

```
FGameFeaturePluginState::UpdateStateMachineDeferred::__anon821baa5f0602(float dts)
```

Лямбда AST · строки 937–942

```
936 Захват лямбды — [this]
939 Вызывает TickHandle.Reset()
940 Вызывает StateProperties.UpdateStateMachineImmediate()
941 Возвращает false
```

<a id="sym-610906"></a>

## FGameFeaturePluginState::UpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 945 · function

```
void FGameFeaturePluginState::UpdateStateMachineImmediate() const
```

Передаёт управление StateProperties.UpdateStateMachineImmediate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 945–948

```
947 Вызывает StateProperties.UpdateStateMachineImmediate()
```

<a id="sym-610907"></a>

## FGameFeaturePluginState::UpdateProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 950 · function

```
void FGameFeaturePluginState::UpdateProgress(float Progress) const
```

Выполняет присваивание StateProperties.StateProgress из Progress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 950–953

```
952 Записывает в StateProperties.StateProgress значение Progress
```

<a id="sym-610908"></a>

## FGameFeaturePluginState::CanBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 955 · function

```
bool FGameFeaturePluginState::CanBatchProcess() const
```

Возвращает результат UseAsyncLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–960

```
959 Возвращает UseAsyncLoading()
```

<a id="sym-610909"></a>

## FGameFeaturePluginState::IsWaitingForBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 962 · function

```
bool FGameFeaturePluginState::IsWaitingForBatchProcessing() const
```

Возвращает результат StateProperties.IsWaitingForBatchProcessing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает StateProperties.IsWaitingForBatchProcessing()
```

<a id="sym-610910"></a>

## FGameFeaturePluginState::WasBatchProcessed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 967 · function

```
bool FGameFeaturePluginState::WasBatchProcessed() const
```

Возвращает результат StateProperties.WasBatchProcessed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–970

```
969 Возвращает StateProperties.WasBatchProcessed()
```

<a id="sym-610911"></a>

## FGameFeaturePluginState::CleanupDeferredUpdateCallbacks

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 972 · function

```
void FGameFeaturePluginState::CleanupDeferredUpdateCallbacks() const
```

AST · строки 972–979

```
974 Если (TickHandle.IsValid())
976   Вызывает FTSTicker::RemoveTicker(TickHandle)
977   Вызывает TickHandle.Reset()
```

<a id="sym-610912"></a>

## FGameFeaturePluginState::ShouldVisitUninstallStateBeforeTerminal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 981 · function

```
bool FGameFeaturePluginState::ShouldVisitUninstallStateBeforeTerminal() const
```

AST · строки 981–997

```
983 Выбор ветви — switch (StateProperties.GetPluginProtocol())
985   Ветка (EGameFeaturePluginProtocol::InstallBundle)
988     Возвращает StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>().bUninstallBeforeTerminate
992   Ветка default
994     Возвращает false
```

<a id="sym-610913"></a>

## FGameFeaturePluginState::AllowIniLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 999 · function

```
bool FGameFeaturePluginState::AllowIniLoading() const
```

AST · строки 999–1016

```
1001 Выбор ветви — switch (StateProperties.GetPluginProtocol())
1003   Ветка (EGameFeaturePluginProtocol::InstallBundle)
1007     Возвращает StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>().bAllowIniLoading
1011   Ветка default
1013     Возвращает true
```

<a id="sym-610914"></a>

## FGameFeaturePluginState::AllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1018 · function

```
bool FGameFeaturePluginState::AllowAsyncLoading() const
```

Возвращает результат StateProperties.AllowAsyncLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает StateProperties.AllowAsyncLoading()
```

<a id="sym-610915"></a>

## FGameFeaturePluginState::UseAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1023 · function

```
bool FGameFeaturePluginState::UseAsyncLoading() const
```

AST · строки 1023–1026

```
1025 Возвращает AllowAsyncLoading() && UE::GameFeatures::CVarAsyncLoad.GetValueOnGameThread()
```

<a id="sym-610916"></a>

## FDestinationGameFeaturePluginState::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1028 · function

```
void FDestinationGameFeaturePluginState::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 1028–1038

```
1030 Если (StateProperties.Destination < StateProperties.CurrentState)
1032   Вызывает StateStatus.SetTransition(UE::GameFeatures::NextStateTowardsTerminal[StateProperties.CurrentState])
1034 Иначе
1034   Если (StateProperties.Destination > StateProperties.CurrentState)
1036     Вызывает StateStatus.SetTransition(UE::GameFeatures::NextStateTowardsActive[StateProperties.CurrentState])
```

<a id="sym-610917"></a>

## FDestinationGameFeaturePluginState::TryCancelState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1040 · function

```
void FDestinationGameFeaturePluginState::TryCancelState()
```

AST · строки 1040–1042

```
1041 Пустое тело функции.
```

<a id="sym-610918"></a>

## FDestinationGameFeaturePluginState::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1044 · function

```
void FDestinationGameFeaturePluginState::EndState()
```

AST · строки 1044–1046

```
1045 Пустое тело функции.
```

<a id="sym-610919"></a>

## FTransitionDependenciesGameFeaturePluginState::~FTransitionDependenciesGameFeaturePluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1059 · function

```
FTransitionDependenciesGameFeaturePluginState::~FTransitionDependenciesGameFeaturePluginState()
```

Передаёт управление ClearDependencies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1059–1062

```
1061 Вызывает ClearDependencies()
```

<a id="sym-610920"></a>

## FTransitionDependenciesGameFeaturePluginState::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1064 · function

```
void FTransitionDependenciesGameFeaturePluginState::BeginState()
```

AST · строки 1064–1068

```
1066 Вызывает ClearDependencies()
1067 Записывает в bCheckedRealtimeMode значение false
```

<a id="sym-610921"></a>

## FTransitionDependenciesGameFeaturePluginState::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1070 · function

```
void FTransitionDependenciesGameFeaturePluginState::EndState()
```

Передаёт управление ClearDependencies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1073

```
1072 Вызывает ClearDependencies()
```

<a id="sym-610922"></a>

## FTransitionDependenciesGameFeaturePluginState::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1075 · function

```
void FTransitionDependenciesGameFeaturePluginState::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 1075–1189

```
1077 Если (!bCheckedRealtimeMode)
1079   Записывает в bCheckedRealtimeMode значение true
1080   Если (UE::GameFeatures::RealtimeMode)
1082     Вызывает UE::GameFeatures::RealtimeMode->AddUpdateRequest(StateProperties)
1083     Завершает вызов без значения
1087 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_TransitionDependencies)
1088 Вызывает checkf(!StateProperties.PluginInstalledFilename.IsEmpty(), TEXT("PluginInstalledFilename must be set by the loading dependencies phase. PluginURL: %s"), *StateProperties.PluginIdentifier.GetFullPluginURL())
1089 Вызывает checkf(FPaths::GetExtension(StateProperties.PluginInstalledFilename) == TEXT("uplugin"), TEXT("PluginInstalledFilename must have a uplugin extension. PluginURL: %s"), *StateProperties.PluginIdentifier.GetFullPluginURL())
1091 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
1092 Если (!bRequestedDependencies)
1094   Объявляет — TArray<UGameFeaturePluginStateMachine*> Dependencies;
1095   Если (!TransitionPolicy::GetPluginDependencyStateMachines(StateProperties, Dependencies))
1098     Вызывает StateStatus.SetTransitionError(TransitionPolicy::GetErrorState(), GetErrorResult(TEXT("Failed_Dependency_Query")))
1099     Завершает вызов без значения
1102   Записывает в bRequestedDependencies значение true
1104   Вызывает UE_CLOGFMT(Dependencies.Num() > 0, LogGameFeatures, Verbose, "Found {Count} dependencies for {PluginName} : {Dependencies}", Dependencies.Num(), StateProperties.PluginName, [&](){ TArray<FString> DependencyNames; for (UGameFeaturePluginStateMachine* SM : Dependencies) { DependencyNames.Add(SM->StateProperties.PluginName); } return DependencyNames; }())
1115   Объявляет — const bool bAllowAsyncLoading = AllowAsyncLoading();
1116   Вызывает RemainingDependencies.Reserve(Dependencies.Num())
1117   Перебор — for (UGameFeaturePluginStateMachine* Dependency : Dependencies)
1119     Вызывает ensureMsgf(bAllowAsyncLoading || !GameFeaturesSubsystem.AllowAsyncLoading(Dependency), TEXT("FGameFeaturePluginState::AllowAsyncLoading is false for %s but true for dependency being waited on %s"), *StateProperties.PluginName, *GameFeaturesSubsystem.GetPluginURL(Dependency))
1123     Если (TransitionPolicy::ShouldWaitForDependencies() && GameFeaturesSubsystem.IsInErrorState(Dependency) && GameFeaturesSubsystem.IsErrorStateUnrecoverable(Dependency))
1127       Объявляет — const EGameFeaturePluginState DependencyState = GameFeaturesSubsystem.GetCurrentState(Dependency);
1128       Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
1129       Объявляет — const FStringView DepShortUrl = GameFeaturesSubsystem.GetPluginIdentifier(Dependency).GetIdentifyingString();
1130       Вызывает UE_LOGF(LogGameFeatures, Error, "Plugin (%.*ls) dependency (%.*ls) failed and is in state %ls", ShortUrl.Len(), ShortUrl.GetData(), DepShortUrl.Len(), DepShortUrl.GetData(), *UE::GameFeatures::ToString(DependencyState))
1134       Вызывает StateStatus.SetTransitionError(TransitionPolicy::GetErrorState(), GetErrorResult(TEXT("Failed_Dependency_Transition")))
1135       Если (UGameFeaturePluginStateMachine* CurrentMachine = GameFeaturesSubsystem.FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier))
1137         Вызывает UE_LOGF(LogGameFeatures, Error, "Setting plugin (%.*ls) to be in unrecoverable error because dependency (%.*ls) is in unrecoverable error", ShortUrl.Len(), ShortUrl.GetData(), DepShortUrl.Len(), DepShortUrl.GetData())
1140         Вызывает GameFeaturesSubsystem.SetUnrecoverableError(CurrentMachine)
1142       Завершает вызов без значения
1144     Иначе
1146       Вызывает RemainingDependencies.Emplace(Dependency, MakeValue())
1147       Вызывает TransitionDependency(Dependency)
1152 Перебор — for (FDepResultPair& Pair : RemainingDependencies)
1154   Объявляет — UGameFeaturePluginStateMachine* RemainingDependency = Pair.Key.Get();
1155   Если (!RemainingDependency)
1158     Вызывает StateStatus.SetTransitionError(TransitionPolicy::GetErrorState(), GetErrorResult(TEXT("Dependency_Destroyed_Before_Finish")))
1159     Завершает вызов без значения
1162   Если (Pair.Value.HasError())
1164     Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
1165     Объявляет — const FStringView DepShortUrl = GameFeaturesSubsystem.GetPluginIdentifier(RemainingDependency).GetIdentifyingString();
1166     Вызывает UE_LOGF(LogGameFeatures, Error, "Plugin (%.*ls) dependency (%.*ls) failed to transition with error %ls", ShortUrl.Len(), ShortUrl.GetData(), DepShortUrl.Len(), DepShortUrl.GetData(), *Pair.Value.GetError())
1170     Вызывает StateStatus.SetTransitionError(TransitionPolicy::GetErrorState(), GetErrorResult(TEXT("Failed_Dependency_Transition")))
1171     Если (GameFeaturesSubsystem.IsErrorStateUnrecoverable(RemainingDependency))
1173       Если (UGameFeaturePluginStateMachine* CurrentMachine = GameFeaturesSubsystem.FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier))
1175         Вызывает UE_LOGF(LogGameFeatures, Error, "Setting plugin (%.*ls) to be in unrecoverable error because dependency (%.*ls) is in unrecoverable error", ShortUrl.Len(), ShortUrl.GetData(), DepShortUrl.Len(), DepShortUrl.GetData())
1178         Вызывает GameFeaturesSubsystem.SetUnrecoverableError(CurrentMachine)
1181     Завершает вызов без значения
1185 Если (RemainingDependencies.Num() == 0)
1187   Вызывает StateStatus.SetTransition(TransitionPolicy::GetTransitionState())
```

<a id="sym-610923"></a>

## FTransitionDependenciesGameFeaturePluginState::UpdateState::__anon821baa5f0702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1106 · function

```
FTransitionDependenciesGameFeaturePluginState::UpdateState::__anon821baa5f0702()
```

Лямбда AST · строки 1106–1113

```
1106 Захват лямбды — [&]
1107 Объявляет — TArray<FString> DependencyNames;
1108 Перебор — for (UGameFeaturePluginStateMachine* SM : Dependencies)
1110   Вызывает DependencyNames.Add(SM->StateProperties.PluginName)
1112 Возвращает DependencyNames
```

<a id="sym-610924"></a>

## FTransitionDependenciesGameFeaturePluginState::TransitionDependency

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1191 · function

```
void FTransitionDependenciesGameFeaturePluginState::TransitionDependency(UGameFeaturePluginStateMachine * Dependency)
```

AST · строки 1191–1225

```
1193 Объявляет — bool bSetDestination = false;
1195 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
1196 Если (TransitionPolicy::ExcludeDepedenciesFromBatchProcessing())
1198   Вызывает GameFeaturesSubsystem.ExcludeFromBatchProcessing(Dependency)
1201 Если (TransitionPolicy::ShouldWaitForDependencies())
1203   Записывает в bSetDestination значение GameFeaturesSubsystem.SetDestination(Dependency, TransitionPolicy::GetDependencyStateRange(), FGameFeatureStateTransitionComplete::CreateRaw(this, &FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionComplete))
1206 Иначе
1208   Записывает в bSetDestination значение GameFeaturesSubsystem.SetDestination(Dependency, TransitionPolicy::GetDependencyStateRange(), FGameFeatureStateTransitionComplete::CreateStatic(&FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCompleteNoWait))
1210   Если (bSetDestination)
1212     Вызывает OnDependencyTransitionComplete(Dependency, MakeValue())
1216 Если (!bSetDestination)
1218   Объявляет — const bool bCancelPending = GameFeaturesSubsystem.TryCancel(Dependency, FGameFeatureStateTransitionCanceled::CreateRaw(this, &FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCanceled));
1220   Если (!ensure(bCancelPending))
1222     Вызывает OnDependencyTransitionComplete(Dependency, GetErrorResult(TEXT("Failed_Dependency_Transition")))
```

<a id="sym-610925"></a>

## FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCanceled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1227 · function

```
void FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCanceled(UGameFeaturePluginStateMachine * Dependency)
```

AST · строки 1227–1280

```
1229 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
1231 Если (GameFeaturesSubsystem.GetCurrentState(Dependency) == EGameFeaturePluginState::Terminal)
1234   Объявляет — FGameFeatureProtocolOptions DepProtocolOptions;
1235   Объявляет — EGameFeaturePluginProtocol DepProtocol = GameFeaturesSubsystem.GetPluginIdentifier(Dependency).GetPluginProtocol();
1236   Если (DepProtocol == EGameFeaturePluginProtocol::InstallBundle && StateProperties.ProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>())
1238     Записывает в DepProtocolOptions значение StateProperties.RecycleProtocolOptions()
1241   Объявляет — UGameFeaturePluginStateMachine* NewMachine = UGameFeaturesSubsystem::Get().FindOrCreateGameFeaturePluginStateMachine(GameFeaturesSubsystem.GetPluginURL(Dependency), DepProtocolOptions);
1242   Вызывает checkf(NewMachine != Dependency, TEXT("Game Feature Plugin %s should have already been removed from subsystem!"), *GameFeaturesSubsystem.GetPluginURL(Dependency))
1244   Объявляет — const int32 Index = RemainingDependencies.IndexOfByPredicate([Dependency](const FDepResultPair& Pair) { return Pair.Key == Dependency; });
1249   Вызывает check(Index != INDEX_NONE)
1250   Объявляет — FDepResultPair& FoundDep = RemainingDependencies[Index];
1251   Записывает в FoundDep.Key значение NewMachine
1253   Вызывает GameFeaturesSubsystem.RemovePendingTransitionCallback(Dependency, this)
1254   Вызывает GameFeaturesSubsystem.RemovePendingCancelCallback(Dependency, this)
1256   Записывает в Dependency значение NewMachine
1260 Объявляет — bool bSetDestination = false;
1261 Если (TransitionPolicy::ShouldWaitForDependencies())
1263   Записывает в bSetDestination значение GameFeaturesSubsystem.SetDestination(Dependency, TransitionPolicy::GetDependencyStateRange(), FGameFeatureStateTransitionComplete::CreateRaw(this, &FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionComplete))
1266 Иначе
1268   Записывает в bSetDestination значение GameFeaturesSubsystem.SetDestination(Dependency, TransitionPolicy::GetDependencyStateRange(), FGameFeatureStateTransitionComplete::CreateStatic(&FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCompleteNoWait))
1270   Если (bSetDestination)
1272     Вызывает OnDependencyTransitionComplete(Dependency, MakeValue())
1276 Если (!ensure(bSetDestination))
1278   Вызывает OnDependencyTransitionComplete(Dependency, GetErrorResult(TEXT("Failed_Dependency_Transition")))
```

<a id="sym-610926"></a>

## FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCanceled::__anon821baa5f0802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1245 · function

```
FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCanceled::__anon821baa5f0802(const FDepResultPair& Pair)
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [Dependency]
1246 Возвращает Pair.Key == Dependency
```

<a id="sym-610927"></a>

## FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1282 · function

```
void FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionComplete(UGameFeaturePluginStateMachine * Dependency,const UE::GameFeatures::FResult & Result)
```

AST · строки 1282–1304

```
1284 Объявляет — const int32 Index = RemainingDependencies.IndexOfByPredicate([Dependency](const FDepResultPair& Pair) { return Pair.Key == Dependency; });
1289 Если (ensure(Index != INDEX_NONE))
1291   Объявляет — FDepResultPair& FoundDep = RemainingDependencies[Index];
1293   Если (Result.HasError())
1295     Записывает в FoundDep.Value значение Result
1297   Иначе
1299     Вызывает RemainingDependencies.RemoveAtSwap(Index, EAllowShrinking::No)
1302   Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610928"></a>

## FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionComplete::__anon821baa5f0902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1285 · function

```
FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionComplete::__anon821baa5f0902(const FDepResultPair& Pair)
```

Лямбда AST · строки 1285–1287

```
1284 Захват лямбды — [Dependency]
1286 Возвращает Pair.Key == Dependency
```

<a id="sym-610929"></a>

## FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCompleteNoWait

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1306 · function

```
void FTransitionDependenciesGameFeaturePluginState::OnDependencyTransitionCompleteNoWait(UGameFeaturePluginStateMachine * Dependency,const UE::GameFeatures::FResult & Result)
```

AST · строки 1306–1325

```
1308 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
1309 Если (Result.HasError())
1311   Если (Result.GetError() == UE::GameFeatures::CanceledResult.GetError())
1313     Вызывает UE_LOGFMT(LogGameFeatures, Warning, "Dependency {Dep} failed to transition because it was cancelled by another request {Error}", ("Dep", GameFeaturesSubsystem.GetPluginIdentifier(Dependency).GetIdentifyingString()), ("Error", Result.GetError()))
1317   Иначе
1320     Вызывает UE_LOGFMT(LogGameFeatures, Error, "Dependency {Dep} failed to transition with error {Error}", ("Dep", GameFeaturesSubsystem.GetPluginIdentifier(Dependency).GetIdentifyingString()), ("Error", Result.GetError()))
```

<a id="sym-610930"></a>

## FTransitionDependenciesGameFeaturePluginState::ClearDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1327 · function

```
void FTransitionDependenciesGameFeaturePluginState::ClearDependencies()
```

AST · строки 1327–1350

```
1329 Если (RemainingDependencies.Num() > 0)
1331   Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
1332   Перебор — for (FDepResultPair& Pair : RemainingDependencies)
1334     Объявляет — UGameFeaturePluginStateMachine* RemainingDependency = Pair.Key.Get();
1335     Если (RemainingDependency)
1337       Вызывает GameFeaturesSubsystem.RemovePendingTransitionCallback(RemainingDependency, this)
1338       Вызывает GameFeaturesSubsystem.RemovePendingCancelCallback(RemainingDependency, this)
1343   Вызывает UE::GameFeatures::FBroadcastingOnDestinationStateReached::RemovePendingCallback(this)
1344   Вызывает UE::GameFeatures::FBroadcastingOnTransitionCanceled::RemovePendingCallback(this)
1346   Вызывает RemainingDependencies.Empty()
1349 Записывает в bRequestedDependencies значение false
```

<a id="sym-610931"></a>

## FGameFeaturePluginState_Uninitialized::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1362 · function

```
void FGameFeaturePluginState_Uninitialized::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 1362–1365

```
1364 Вызывает checkf(false, TEXT("UpdateState can not be called while uninitialized"))
```

<a id="sym-610932"></a>

## FGameFeaturePluginState_Terminal::TryUpdateProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1373 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState_Terminal::TryUpdateProtocolOptions(const FGameFeatureProtocolOptions & NewOptions)
```

AST · строки 1373–1377

```
1376 Возвращает GetErrorResult(TEXT("ProtocolOptions."), TEXT("Terminal"))
```

<a id="sym-610933"></a>

## FGameFeaturePluginState_Terminal::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1379 · function

```
void FGameFeaturePluginState_Terminal::BeginState()
```

AST · строки 1379–1385

```
1381 Вызывает checkf(!bEnteredTerminalState, TEXT("Plugin entered terminal state more than once! %s"), *StateProperties.PluginIdentifier.GetFullPluginURL())
1382 Записывает в bEnteredTerminalState значение true
1384 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureTerminating(StateProperties.PluginName, StateProperties.PluginIdentifier)
```

<a id="sym-610934"></a>

## FGameFeaturePluginState_CheckingStatus::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1403 · function

```
void FGameFeaturePluginState_CheckingStatus::BeginState()
```

AST · строки 1403–1409

```
1405 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureCheckingStatus(StateProperties.PluginIdentifier)
1407 Записывает в bParsedURL значение false
1408 Записывает в bIsAvailable значение false
```

<a id="sym-610935"></a>

## FGameFeaturePluginState_CheckingStatus::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1411 · function

```
void FGameFeaturePluginState_CheckingStatus::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 1411–1488

```
1413 Если (!bParsedURL)
1415   Объявляет — TValueOrError<void, FString> ParseUrlResult = StateProperties.ParseURL();
1416   Записывает в bParsedURL значение !ParseUrlResult.HasError()
1417   Если (!bParsedURL)
1419     Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorCheckingStatus, GetErrorResult(ParseUrlResult.GetError()))
1420     Завершает вызов без значения
1424 Если (StateProperties.GetPluginProtocol() == EGameFeaturePluginProtocol::File)
1426   Записывает в bIsAvailable значение FPaths::FileExists(StateProperties.PluginInstalledFilename)
1428 Иначе
1428   Если (StateProperties.GetPluginProtocol() == EGameFeaturePluginProtocol::InstallBundle)
1430     Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
1431     Если (BundleManager == nullptr)
1433       Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorCheckingStatus, GetErrorResult(TEXT("BundleManager_Null")))
1434       Завершает вызов без значения
1437     Если (BundleManager->GetInitState() == EInstallBundleManagerInitState::Failed)
1439       Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorCheckingStatus, GetErrorResult(TEXT("BundleManager_Failed_Init")))
1440       Завершает вызов без значения
1443     Если (BundleManager->GetInitState() == EInstallBundleManagerInitState::NotInitialized)
1446       Вызывает UpdateStateMachineDeferred(1.0f)
1447       Завершает вызов без значения
1450     Объявляет — FInstallBundlePluginProtocolMetaData& ProtocolMetadata = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
1452     Объявляет — const bool bAddDependencies = true;
1453     Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> MaybeInstallState = BundleManager->GetInstallStateSynchronous( ProtocolMetadata.InstallBundles, bAddDependencies);
1455     Если (MaybeInstallState.HasError())
1457       Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorCheckingStatus, GetErrorResult(TEXT("BundleManager_Failed_GetInstallState")))
1458       Завершает вызов без значения
1461     Объявляет — const FInstallBundleCombinedInstallState& InstallState = MaybeInstallState.GetValue();
1462     Записывает в bIsAvailable значение Algo::AllOf(ProtocolMetadata.InstallBundles, [&InstallState](FName BundleName) { return InstallState.IndividualBundleStates.Contains(BundleName); })
1465     Если (bIsAvailable)
1469       Вызывает ProtocolMetadata.InstallBundles.Empty(InstallState.IndividualBundleStates.Num())
1470       Вызывает InstallState.IndividualBundleStates.GetKeys(ProtocolMetadata.InstallBundles)
1471       Записывает в ProtocolMetadata.InstallBundlesWithAssetDependencies значение InstallState.BundlesWithIoStoreOnDemand.Array()
1474   Иначе
1476     Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorCheckingStatus, GetErrorResult(TEXT("Unknown_Protocol")))
1477     Завершает вызов без значения
1480 Если (!bIsAvailable)
1482   Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorUnavailable, GetErrorResult(TEXT("Plugin_Unavailable")))
1483   Завершает вызов без значения
1486 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureStatusKnown(StateProperties.PluginName, StateProperties.PluginIdentifier)
1487 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::StatusKnown)
```

<a id="sym-610936"></a>

## FGameFeaturePluginState_CheckingStatus::UpdateState::__anon821baa5f0a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1463 · function

```
FGameFeaturePluginState_CheckingStatus::UpdateState::__anon821baa5f0a02(FName BundleName)
```

Лямбда AST · строки 1463–1463

```
1463 Захват лямбды — [&InstallState]
1463 Возвращает InstallState.IndividualBundleStates.Contains(BundleName)
```

<a id="sym-610937"></a>

## FBaseDataReleaseGameFeaturePluginState::~FBaseDataReleaseGameFeaturePluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1535 · function

```
FBaseDataReleaseGameFeaturePluginState::~FBaseDataReleaseGameFeaturePluginState()
```

AST · строки 1535–1536

```
1536 Пустое тело функции.
```

<a id="sym-610938"></a>

## FBaseDataReleaseGameFeaturePluginState::CleanUp

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1542 · function

```
void FBaseDataReleaseGameFeaturePluginState::CleanUp()
```

AST · строки 1542–1546

```
1544 Вызывает PendingBundles.Empty()
1545 Вызывает IInstallBundleManager::ReleasedDelegate.RemoveAll(this)
```

<a id="sym-610939"></a>

## FBaseDataReleaseGameFeaturePluginState::OnContentRemoved

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1548 · function

```
void FBaseDataReleaseGameFeaturePluginState::OnContentRemoved(FInstallBundleReleaseRequestResultInfo BundleResult)
```

AST · строки 1548–1573

```
1550 Если (!PendingBundles.Contains(BundleResult.BundleName))
1552   Завершает вызов без значения
1555 Вызывает PendingBundles.Remove(BundleResult.BundleName)
1557 Если (!Result.HasError() && BundleResult.Result != EInstallBundleReleaseResult::OK)
1559   Записывает в Result значение GetErrorResult(TEXT("BundleManager.OnRemove_Failed."), BundleResult.Result)
1562 Если (PendingBundles.Num() > 0)
1564   Завершает вызов без значения
1567 Если (Result.HasValue())
1569   Записывает в bWasDeleted значение true
1572 Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610940"></a>

## FBaseDataReleaseGameFeaturePluginState::BeginRemoveRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1575 · function

```
void FBaseDataReleaseGameFeaturePluginState::BeginRemoveRequest()
```

AST · строки 1575–1628

```
1577 Вызывает CleanUp()
1579 Записывает в Result значение MakeValue()
1580 Записывает в bWasDeleted значение false
1582 Если (!ShouldReleaseContent())
1584   Записывает в bWasDeleted значение true
1585   Завершает вызов без значения
1588 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
1589 Вызывает check(BundleManager.IsValid())
1591 Объявляет — TArray<FName> InstallBundlesToRelease = UE::GameFeatures::GFPSharedInstallTracker.Release( StateProperties.PluginName, UE::GameFeatures::EGFPInstallLevel::Download, GetInstallBundles());
1595 Объявляет — EInstallBundleReleaseRequestFlags ReleaseFlags = GetReleaseRequestFlags() | EInstallBundleReleaseRequestFlags::ExplicitRemoveList;
1596 Объявляет — TValueOrError<FInstallBundleReleaseRequestInfo, EInstallBundleResult> MaybeRequestInfo = BundleManager->RequestReleaseContent( InstallBundlesToRelease, ReleaseFlags, TArrayView<const FName>(), ELogVerbosity::Verbose);
1599 Если (MaybeRequestInfo.HasError())
1601   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
1602   Вызывает ensureMsgf(false, TEXT("Unable to enqueue uninstall for the PluginURL(%.*s) because %s"), ShortUrl.Len(), ShortUrl.GetData(), LexToString(MaybeRequestInfo.GetError()))
1603   Записывает в Result значение GetErrorResult(TEXT("BundleManager.Begin."), MaybeRequestInfo.GetError())
1605   Завершает вызов без значения
1608 Объявляет — FInstallBundleReleaseRequestInfo RequestInfo = MaybeRequestInfo.StealValue();
1610 Если (EnumHasAnyFlags(RequestInfo.InfoFlags, EInstallBundleRequestInfoFlags::SkippedUnknownBundles))
1612   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
1613   Вызывает ensureMsgf(false, TEXT("Unable to enqueue uninstall for the PluginURL(%.*s) because failed to resolve install bundles!"), ShortUrl.Len(), ShortUrl.GetData())
1614   Записывает в Result значение GetErrorResult(TEXT("BundleManager.Begin."), TEXT("Resolve_Failed"), UE::GameFeatures::CommonErrorCodes::GetGenericReleaseResult())
1616   Завершает вызов без значения
1619 Если (RequestInfo.BundlesEnqueued.Num() == 0)
1621   Записывает в bWasDeleted значение true
1623 Иначе
1625   Записывает в PendingBundles значение MoveTemp(RequestInfo.BundlesEnqueued)
1626   Вызывает IInstallBundleManager::ReleasedDelegate.AddRaw(this, &FBaseDataReleaseGameFeaturePluginState::OnContentRemoved)
```

<a id="sym-610941"></a>

## FBaseDataReleaseGameFeaturePluginState::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1630 · function

```
void FBaseDataReleaseGameFeaturePluginState::BeginState()
```

Передаёт управление BeginRemoveRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1630–1633

```
1632 Вызывает BeginRemoveRequest()
```

<a id="sym-610942"></a>

## FBaseDataReleaseGameFeaturePluginState::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1635 · function

```
void FBaseDataReleaseGameFeaturePluginState::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 1635–1649

```
1637 Если (!Result.HasValue())
1639   Вызывает StateStatus.SetTransitionError(GetFailureTransitionState(), Result)
1640   Завершает вызов без значения
1643 Если (!bWasDeleted)
1645   Завершает вызов без значения
1648 Вызывает StateStatus.SetTransition(GetSuccessTransitionState())
```

<a id="sym-610943"></a>

## FBaseDataReleaseGameFeaturePluginState::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1651 · function

```
void FBaseDataReleaseGameFeaturePluginState::EndState()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1651–1654

```
1653 Вызывает CleanUp()
```

<a id="sym-610944"></a>

## FBaseDataReleaseGameFeaturePluginState::ShouldReleaseContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1657 · function

```
bool FBaseDataReleaseGameFeaturePluginState::ShouldReleaseContent() const
```

AST · строки 1657–1671

```
1659 Выбор ветви — switch (StateProperties.GetPluginProtocol())
1661   Ветка (EGameFeaturePluginProtocol::InstallBundle)
1663     Возвращает true
1666   Ветка default
1668     Возвращает false
```

<a id="sym-610945"></a>

## FBaseDataReleaseGameFeaturePluginState::GetInstallBundles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1673 · function

```
TConstArrayView<FName> FBaseDataReleaseGameFeaturePluginState::GetInstallBundles()
```

AST · строки 1673–1681

```
1675 Объявляет — TConstArrayView<FName> Ret;
1676 Если (ShouldReleaseContent())
1678   Записывает в Ret значение StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>().InstallBundles
1680 Возвращает Ret
```

<a id="sym-610946"></a>

## FBaseDataReleaseGameFeaturePluginState::GetReleaseRequestFlags

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1684 · function

```
EInstallBundleReleaseRequestFlags FBaseDataReleaseGameFeaturePluginState::GetReleaseRequestFlags() const
```

AST · строки 1684–1689

```
1687 Объявляет — EInstallBundleReleaseRequestFlags ReleaseFlags = EInstallBundleReleaseRequestFlags::ExplicitRemoveList;
1688 Возвращает ReleaseFlags
```

<a id="sym-610947"></a>

## FBaseDataReleaseGameFeaturePluginState::GetSuccessTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1692 · prototype

```
EGameFeaturePluginState FBaseDataReleaseGameFeaturePluginState::GetSuccessTransitionState() const
```

Явное объявление · строки 1692–1692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-610948"></a>

## FBaseDataReleaseGameFeaturePluginState::GetFailureTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1693 · prototype

```
EGameFeaturePluginState FBaseDataReleaseGameFeaturePluginState::GetFailureTransitionState() const
```

Явное объявление · строки 1693–1693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-610949"></a>

## FGameFeaturePluginState_Uninstalling::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1708 · function

```
void FGameFeaturePluginState_Uninstalling::BeginState()
```

AST · строки 1708–1719

```
1710 Если (ShouldVisitUninstallStateBeforeTerminal())
1712   Вызывает FBaseDataReleaseGameFeaturePluginState::BeginState()
1714 Иначе
1716   Записывает в Result значение MakeValue()
1717   Записывает в bWasDeleted значение true
```

<a id="sym-610950"></a>

## FGameFeaturePluginState_Uninstalling::GetSuccessTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1721 · function

```
EGameFeaturePluginState FGameFeaturePluginState_Uninstalling::GetSuccessTransitionState() const
```

AST · строки 1721–1724

```
1723 Возвращает EGameFeaturePluginState::Uninstalled
```

<a id="sym-610951"></a>

## FGameFeaturePluginState_Uninstalling::GetFailureTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1726 · function

```
EGameFeaturePluginState FGameFeaturePluginState_Uninstalling::GetFailureTransitionState() const
```

AST · строки 1726–1729

```
1728 Возвращает EGameFeaturePluginState::ErrorUninstalling
```

<a id="sym-610952"></a>

## FGameFeaturePluginState_Uninstalling::GetReleaseRequestFlags

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1732 · function

```
EInstallBundleReleaseRequestFlags FGameFeaturePluginState_Uninstalling::GetReleaseRequestFlags() const
```

AST · строки 1732–1736

```
1734 Объявляет — const EInstallBundleReleaseRequestFlags BaseFlags = FBaseDataReleaseGameFeaturePluginState::GetReleaseRequestFlags();
1735 Возвращает (BaseFlags | EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible)
```

<a id="sym-610953"></a>

## FGameFeaturePluginState_Uninstalling::TryUpdateProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1738 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState_Uninstalling::TryUpdateProtocolOptions(const FGameFeatureProtocolOptions & NewOptions)
```

AST · строки 1738–1764

```
1741 Объявляет — UE::GameFeatures::FResult LocalResult = FGameFeaturePluginState::TryUpdateProtocolOptions(NewOptions);
1743 Если (LocalResult.HasError())
1745   Возвращает LocalResult
1749 Если (!ShouldVisitUninstallStateBeforeTerminal())
1751   Вызывает FBaseDataReleaseGameFeaturePluginState::CleanUp()
1753   Записывает в Result значение MakeValue()
1754   Записывает в bWasDeleted значение true
1755   Вызывает UpdateStateMachineImmediate()
1757   Возвращает LocalResult
1761 Вызывает BeginRemoveRequest()
1763 Возвращает LocalResult
```

<a id="sym-610954"></a>

## FGameFeaturePluginState_Releasing::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1771 · function

```
void FGameFeaturePluginState_Releasing::BeginState()
```

AST · строки 1771–1779

```
1773 Если (ShouldReleaseContent())
1775   Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureReleasing(StateProperties.PluginName, StateProperties.PluginIdentifier)
1778 Вызывает FBaseDataReleaseGameFeaturePluginState::BeginState()
```

<a id="sym-610955"></a>

## FGameFeaturePluginState_Releasing::GetSuccessTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1781 · function

```
EGameFeaturePluginState FGameFeaturePluginState_Releasing::GetSuccessTransitionState() const
```

AST · строки 1781–1784

```
1783 Возвращает EGameFeaturePluginState::StatusKnown
```

<a id="sym-610956"></a>

## FGameFeaturePluginState_Releasing::GetFailureTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1786 · function

```
EGameFeaturePluginState FGameFeaturePluginState_Releasing::GetFailureTransitionState() const
```

AST · строки 1786–1789

```
1788 Возвращает EGameFeaturePluginState::ErrorManagingData
```

<a id="sym-610957"></a>

## FGameFeaturePluginState_Downloading::~FGameFeaturePluginState_Downloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1796 · function

```
FGameFeaturePluginState_Downloading::~FGameFeaturePluginState_Downloading()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1796–1799

```
1798 Вызывает Cleanup()
```

<a id="sym-610958"></a>

## FGameFeaturePluginState_Downloading::FIoStoreOnDemandContext::Cancel

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1817 · function

```
void FGameFeaturePluginState_Downloading::FIoStoreOnDemandContext::Cancel()
```

AST · строки 1817–1823

```
1819 Перебор — for (UE::IoStore::FOnDemandInstallRequest& Request : InstallRequests)
1821   Вызывает Request.Cancel()
```

<a id="sym-610959"></a>

## FGameFeaturePluginState_Downloading::EnsureAllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1827 · function

```
void FGameFeaturePluginState_Downloading::EnsureAllowAsyncLoading() const
```

AST · строки 1827–1830

```
1829 Вызывает ensureMsgf(AllowAsyncLoading(), TEXT("FGameFeaturePluginState::AllowAsyncLoading is false while attempting to download GFP data for %s"), *StateProperties.PluginName)
```

<a id="sym-610960"></a>

## FGameFeaturePluginState_Downloading::Cleanup

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1832 · function

```
void FGameFeaturePluginState_Downloading::Cleanup()
```

AST · строки 1832–1865

```
1834 Если (ProgressUpdateHandle.IsValid())
1836   Вызывает FTSTicker::RemoveTicker(ProgressUpdateHandle)
1837   Вызывает ProgressUpdateHandle.Reset()
1840 Если (GotContentStateHandle.IsValid())
1842   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
1843   Если (BundleManager)
1845     Вызывает BundleManager->CancelAllGetContentStateRequests(GotContentStateHandle)
1847   Вызывает GotContentStateHandle.Reset()
1850 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(this)
1851 Вызывает IInstallBundleManager::PausedBundleDelegate.RemoveAll(this)
1853 Записывает в Result значение MakeValue()
1854 Записывает в bSuppressResultErrorLog значение false
1855 Записывает в bPluginDownloaded значение false
1856 Вызывает PendingBundleDownloads.Empty()
1857 Записывает в ProgressTracker значение nullptr
1859 Если (IoStoreOnDemandContext)
1861   Вызывает IoStoreOnDemandContext->Cancel()
1862   Записывает в IoStoreOnDemandContext->bStateValid значение false
1863   Записывает в IoStoreOnDemandContext значение nullptr
```

<a id="sym-610961"></a>

## FGameFeaturePluginState_Downloading::OnGotContentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1867 · function

```
void FGameFeaturePluginState_Downloading::OnGotContentState(FInstallBundleCombinedContentState BundleContentState)
```

AST · строки 1867–1935

```
1869 Вызывает GotContentStateHandle.Reset()
1871 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
1873 Если (StateProperties.bTryCancel)
1875   Записывает в Result значение UE::GameFeatures::CanceledResult
1876   Вызывает UpdateStateMachineImmediate()
1877   Завершает вызов без значения
1880 Объявляет — const FInstallBundlePluginProtocolMetaData& MetaData = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
1882 Вызывает UE::GameFeatures::GFPSharedInstallTracker.AddBundleRefs(StateProperties.PluginName, UE::GameFeatures::EGFPInstallLevel::Download, MetaData.InstallBundles)
1884 Объявляет — const TConstArrayView<FName> InstallBundles = GetInstallBundles();
1885 Объявляет — const EInstallBundleRequestFlags InstallFlags = GetRequestFlags();
1886 Объявляет — TValueOrError<FInstallBundleRequestInfo, EInstallBundleResult> MaybeRequestInfo = BundleManager->RequestUpdateContent(InstallBundles, InstallFlags);
1888 Если (MaybeRequestInfo.HasError())
1890   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
1891   Вызывает ensureMsgf(false, TEXT("Unable to enqueue download for the PluginURL(%.*s) because %s"), ShortUrl.Len(), ShortUrl.GetData(), LexToString(MaybeRequestInfo.GetError()))
1892   Записывает в Result значение GetErrorResult(TEXT("BundleManager.GotState."), LexToString(MaybeRequestInfo.GetError()))
1893   Вызывает UpdateStateMachineImmediate()
1894   Завершает вызов без значения
1897 Объявляет — FInstallBundleRequestInfo RequestInfo = MaybeRequestInfo.StealValue();
1899 Если (EnumHasAnyFlags(RequestInfo.InfoFlags, EInstallBundleRequestInfoFlags::SkippedUnknownBundles))
1901   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
1902   Вызывает ensureMsgf(false, TEXT("Unable to enqueue download for the PluginURL(%.*s) because failed to resolve install bundles!"), ShortUrl.Len(), ShortUrl.GetData())
1903   Записывает в Result значение GetErrorResult(TEXT("BundleManager.GotState."), TEXT("Resolve_Failed"), UE::GameFeatures::CommonErrorCodes::GetGenericConnectionError())
1905   Вызывает UpdateStateMachineImmediate()
1906   Завершает вызов без значения
1909 Если (RequestInfo.BundlesEnqueued.Num() == 0)
1911   Вызывает UpdateProgress(1.0f)
1912   Вызывает InstallIoStoreOnDemandContent()
1914 Иначе
1916   Вызывает EnsureAllowAsyncLoading()
1917   Записывает в PendingBundleDownloads значение MoveTemp(RequestInfo.BundlesEnqueued)
1918   Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.AddRaw(this, &FGameFeaturePluginState_Downloading::OnInstallBundleCompleted)
1919   Вызывает IInstallBundleManager::PausedBundleDelegate.AddRaw(this, &FGameFeaturePluginState_Downloading::OnInstallBundlePaused)
1921   Записывает в ProgressTracker значение MakeUnique<FInstallBundleCombinedProgressTracker>(false)
1922   Вызывает ProgressTracker->SetBundlesToTrackFromContentState(BundleContentState, PendingBundleDownloads)
1924   Записывает в ProgressUpdateHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateRaw(this, &FGameFeaturePluginState_Downloading::OnUpdateProgress)/*, 0.1f*/)
1929   Объявляет — const FInstallBundlePluginProtocolOptions& Options = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
1930   Если (Options.bUserPauseDownload)
1932     Вызывает ChangePauseState(true)
```

<a id="sym-610962"></a>

## FGameFeaturePluginState_Downloading::OnInstallBundleCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1937 · function

```
void FGameFeaturePluginState_Downloading::OnInstallBundleCompleted(FInstallBundleRequestResultInfo BundleResult)
```

AST · строки 1937–1974

```
1939 Если (!PendingBundleDownloads.Contains(BundleResult.BundleName))
1941   Завершает вызов без значения
1944 Вызывает PendingBundleDownloads.Remove(BundleResult.BundleName)
1946 Если (!Result.HasError() && BundleResult.Result != EInstallBundleResult::OK)
1949   Объявляет — const FString ErrorCodeEnding = (BundleResult.OptionalErrorCode.IsEmpty()) ? LexToString(BundleResult.Result) : BundleResult.OptionalErrorCode;
1950   Объявляет — const FText ErrorText = BundleResult.OptionalErrorCode.IsEmpty() ? UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult(BundleResult.Result) : BundleResult.OptionalErrorText;
1952   Записывает в Result значение GetErrorResult(TEXT("BundleManager.OnComplete."), ErrorCodeEnding, ErrorText)
1954   Если (BundleResult.Result != EInstallBundleResult::UserCancelledError)
1956     Вызывает TryCancelState()
1960 Если (PendingBundleDownloads.Num() > 0)
1962   Завершает вызов без значения
1965 Вызывает OnUpdateProgress(0.0f)
1967 Если (Result.HasError())
1969   Вызывает UpdateStateMachineImmediate()
1970   Завершает вызов без значения
1973 Вызывает InstallIoStoreOnDemandContent()
```

<a id="sym-610963"></a>

## FGameFeaturePluginState_Downloading::InstallIoStoreOnDemandContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 1976 · function

```
void FGameFeaturePluginState_Downloading::InstallIoStoreOnDemandContent()
```

AST · строки 1976–2053

```
1978 Объявляет — const FInstallBundlePluginProtocolMetaData& MetaData = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
1979 Если (MetaData.InstallBundlesWithAssetDependencies.IsEmpty())
1981   Записывает в bPluginDownloaded значение Result.HasValue()
1982   Вызывает UpdateStateMachineImmediate()
1983   Завершает вызов без значения
1986 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
1987 Если (!IoStore && !Result.HasError())
1989   Записывает в Result значение GetErrorResult(TEXT("IoStoreOnDemand.ModuleNotFound"))
1990   Вызывает UpdateStateMachineImmediate()
1991   Завершает вызов без значения
1994 Объявляет — const FInstallBundlePluginProtocolOptions& Options = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
1996 Записывает в IoStoreOnDemandContext значение MakeShared<FIoStoreOnDemandContext>()
1997 Записывает в IoStoreOnDemandContext->PendingInstalls значение MetaData.InstallBundlesWithAssetDependencies.Num()
1999 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2000   Объявляет — static bool bBreakOnInstallBundlesWithAssetDependencies = true;
2001   Если (bBreakOnInstallBundlesWithAssetDependencies && MetaData.InstallBundlesWithAssetDependencies.IsEmpty())
2003     Объявляет — static int i = 0;
2004     Операция — ++i
2007 Перебор — for (const FName InstallBundle : MetaData.InstallBundlesWithAssetDependencies)
2009   Объявляет — UE::IoStore::FOnDemandInstallArgs InstallArgs;
2010   Записывает в InstallArgs.MountId значение InstallBundle.ToString()
2011   Вызывает InstallArgs.TagSets.Emplace(TEXTVIEW("mount"))
2012   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::InstallSoftReferences
2013   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::CallbackOnGameThread
2014   Если (Options.bDoNotDownload && !UE::GameFeatures::CVarForceGFPIADDownload.GetValueOnGameThread())
2016     Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::DoNotDownload
2019   Записывает в InstallArgs.ContentHandle значение UE::GameFeatures::GFPSharedInstallTracker.AddOnDemandContentHandle( InstallBundle, UE::GameFeatures::EGFPInstallLevel::Download)
2021   Записывает в InstallArgs.DebugName значение StateProperties.PluginName
2022   Вызывает check(InstallArgs.ContentHandle.IsValid())
2025   Вызывает IoStoreOnDemandContext->InstallRequests.Add( IoStore->Install(MoveTemp(InstallArgs), [this, LambdaOnDemandContext = IoStoreOnDemandContext](UE::IoStore::FOnDemandInstallResult&& OnDemandInstallResult) { if (!LambdaOnDemandContext->bStateValid) { // Owning state got cleaned up, bail return; } if (!OnDemandInstallResult.IsOk() && !Result.HasError()) { const FText ErrorMessage = OnDemandInstallResult.Error.GetValue().GetErrorMessage(); FString ErrorCode = FString(OnDemandInstallResult.Error.GetValue().GetModuleIdAndErrorCodeString()); ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive); Result = GetErrorResult(TEXT("IoStoreOnDemand.OnComplete."), ErrorCode, FText::AsCultureInvariant(ErrorMessage)); TryCancelState(); } --IoStoreOnDemandContext->PendingInstalls; if (IoStoreOnDemandContext->PendingInstalls == 0) { bPluginDownloaded = Result.HasValue(); UpdateStateMachineImmediate(); } }))
```

<a id="sym-610964"></a>

## FGameFeaturePluginState_Downloading::InstallIoStoreOnDemandContent::__anon821baa5f0b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2028 · function

```
FGameFeaturePluginState_Downloading::InstallIoStoreOnDemandContent::__anon821baa5f0b02(UE::IoStore::FOnDemandInstallResult&& OnDemandInstallResult)
```

Лямбда AST · строки 2028–2051

```
2027 Захват лямбды — [this, LambdaOnDemandContext = IoStoreOnDemandContext]
2029 Если (!LambdaOnDemandContext->bStateValid)
2032   Завершает вызов без значения
2035 Если (!OnDemandInstallResult.IsOk() && !Result.HasError())
2037   Объявляет — const FText ErrorMessage = OnDemandInstallResult.Error.GetValue().GetErrorMessage();
2038   Объявляет — FString ErrorCode = FString(OnDemandInstallResult.Error.GetValue().GetModuleIdAndErrorCodeString());
2040   Вызывает ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive)
2041   Записывает в Result значение GetErrorResult(TEXT("IoStoreOnDemand.OnComplete."), ErrorCode, FText::AsCultureInvariant(ErrorMessage))
2042   Вызывает TryCancelState()
2045 Операция — --IoStoreOnDemandContext->PendingInstalls
2046 Если (IoStoreOnDemandContext->PendingInstalls == 0)
2048   Записывает в bPluginDownloaded значение Result.HasValue()
2049   Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610965"></a>

## FGameFeaturePluginState_Downloading::OnUpdateProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2055 · function

```
bool FGameFeaturePluginState_Downloading::OnUpdateProgress(float dts)
```

AST · строки 2055–2069

```
2057 Если (ProgressTracker)
2059   Вызывает ProgressTracker->ForceTick()
2061   Объявляет — float Progress = ProgressTracker->GetCurrentCombinedProgress().ProgressPercent;
2062   Вызывает UpdateProgress(Progress)
2064   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2065   Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Download Progress: %f for PluginURL(%.*ls)", Progress, ShortUrl.Len(), ShortUrl.GetData())
2068 Возвращает true
```

<a id="sym-610966"></a>

## FGameFeaturePluginState_Downloading::ChangePauseState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2071 · function

```
void FGameFeaturePluginState_Downloading::ChangePauseState(bool bPause)
```

AST · строки 2071–2092

```
2073 Если (PendingBundleDownloads.Num() > 0)
2075   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2077   Если (bPause)
2079     Вызывает BundleManager->PauseUpdateContent(PendingBundleDownloads)
2081   Иначе
2083     Вызывает BundleManager->ResumeUpdateContent(PendingBundleDownloads)
2085   Вызывает BundleManager->RequestPausedBundleCallback()
2088   Объявляет — const TCHAR* PauseReason = InstallBundleUtil::GetInstallBundlePauseReason(EInstallBundlePauseFlags::UserPaused);
2090   Вызывает NotifyPauseChange(bPause, PauseReason)
```

<a id="sym-610967"></a>

## FGameFeaturePluginState_Downloading::OnInstallBundlePaused

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2094 · function

```
void FGameFeaturePluginState_Downloading::OnInstallBundlePaused(FInstallBundlePauseInfo InPauseBundleInfo)
```

AST · строки 2094–2103

```
2096 Если (PendingBundleDownloads.Contains(InPauseBundleInfo.BundleName))
2098   Объявляет — const bool bIsPaused = (InPauseBundleInfo.PauseFlags != EInstallBundlePauseFlags::None);
2099   Объявляет — const TCHAR* PauseReason = InstallBundleUtil::GetInstallBundlePauseReason(InPauseBundleInfo.PauseFlags);
2101   Вызывает NotifyPauseChange(bIsPaused, PauseReason)
```

<a id="sym-610968"></a>

## FGameFeaturePluginState_Downloading::NotifyPauseChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2105 · function

```
void FGameFeaturePluginState_Downloading::NotifyPauseChange(bool bIsPaused,FString PauseReason)
```

AST · строки 2105–2109

```
2107 Объявляет — FGameFeaturePauseStateChangeContext Context(UE::GameFeatures::ToString(EGameFeaturePluginState::Downloading), PauseReason, bIsPaused);
2108 Вызывает UGameFeaturesSubsystem::Get().OnGameFeaturePauseChange(StateProperties.PluginIdentifier, StateProperties.PluginName, Context)
```

<a id="sym-610969"></a>

## FGameFeaturePluginState_Downloading::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2111 · function

```
void FGameFeaturePluginState_Downloading::BeginState()
```

AST · строки 2111–2171

```
2113 Вызывает Cleanup()
2115 Если ((StateProperties.GetPluginProtocol() == EGameFeaturePluginProtocol::File) || !ensure(ShouldDownloadContent()))
2118   Записывает в bPluginDownloaded значение true
2119   Вызывает UpdateProgress(1.0f)
2120   Завершает вызов без значения
2123 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2124 Объявляет — const TConstArrayView<FName> InstallBundles = GetInstallBundles();
2126 Объявляет — const FInstallBundlePluginProtocolOptions& Options = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
2128 Объявляет — const bool bAddDependencies = false;
2130 Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> MaybeInstallState = BundleManager->GetInstallStateSynchronous(InstallBundles, bAddDependencies);
2132 Вызывает check(MaybeInstallState.HasValue())
2133 Объявляет — FInstallBundleCombinedInstallState& InstallState = MaybeInstallState.GetValue();
2135 Объявляет — const bool bAllUpToDate = InstallState.GetAllBundlesHaveState(EInstallBundleInstallState::UpToDate);
2139 Если ((Options.bDoNotDownload && !UE::GameFeatures::CVarForceGFPIADDownload.GetValueOnGameThread()) && !bAllUpToDate)
2141   Записывает в Result значение GetErrorResult(TEXT("GFPStateMachine.DownloadNotAllowed"))
2142   Записывает в bSuppressResultErrorLog значение true
2143   Вызывает UpdateStateMachineImmediate()
2144   Завершает вызов без значения
2147 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureDownloading(StateProperties.PluginName, StateProperties.PluginIdentifier)
2149 Если (!bAllUpToDate && InstallBundles.Num() > 1)
2151   Вызывает EnsureAllowAsyncLoading()
2152   Записывает в GotContentStateHandle значение BundleManager->GetContentState(InstallBundles, EInstallBundleGetContentStateFlags::None, bAddDependencies, FInstallBundleGetContentStateDelegate::CreateRaw(this, &FGameFeaturePluginState_Downloading::OnGotContentState))
2155 Иначе
2160   Объявляет — FInstallBundleCombinedContentState HackContentState;
2161   Вызывает HackContentState.IndividualBundleStates.Reserve(InstallState.IndividualBundleStates.Num())
2162   Перебор — for (const TPair<FName, EInstallBundleInstallState>& Pair : InstallState.IndividualBundleStates)
2164     Объявляет — FInstallBundleContentState& BundleContentState = HackContentState.IndividualBundleStates.Emplace(Pair.Key);
2165     Записывает в BundleContentState.State значение Pair.Value
2166     Записывает в BundleContentState.Weight значение 1.0f
2168   Записывает в HackContentState.BundlesWithIoStoreOnDemand значение MoveTemp(InstallState.BundlesWithIoStoreOnDemand)
2169   Вызывает OnGotContentState(MoveTemp(HackContentState))
```

<a id="sym-610970"></a>

## FGameFeaturePluginState_Downloading::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2173 · function

```
void FGameFeaturePluginState_Downloading::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 2173–2189

```
2175 Если (!Result.HasValue())
2177   Объявляет — const EGameFeaturePluginState FailState = GetFailureTransitionState();
2178   Вызывает StateStatus.SetTransitionError(FailState, Result, bSuppressResultErrorLog)
2179   Завершает вызов без значения
2182 Если (!bPluginDownloaded)
2184   Завершает вызов без значения
2187 Объявляет — const EGameFeaturePluginState SuccessState = GetSuccessTransitionState();
2188 Вызывает StateStatus.SetTransition(SuccessState)
```

<a id="sym-610971"></a>

## FGameFeaturePluginState_Downloading::TryCancelState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2191 · function

```
void FGameFeaturePluginState_Downloading::TryCancelState()
```

AST · строки 2191–2202

```
2193 Если (PendingBundleDownloads.Num() > 0)
2195   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2196   Вызывает BundleManager->CancelUpdateContent(PendingBundleDownloads)
2197   Если (IoStoreOnDemandContext)
2199     Вызывает IoStoreOnDemandContext->Cancel()
```

<a id="sym-610972"></a>

## FGameFeaturePluginState_Downloading::TryUpdateProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2204 · function

```
UE::GameFeatures::FResult FGameFeaturePluginState_Downloading::TryUpdateProtocolOptions(const FGameFeatureProtocolOptions & NewOptions)
```

AST · строки 2204–2252

```
2207 Объявляет — EInstallBundleRequestFlags OldRequestFlags;
2208 Объявляет — bool OldUserPausedFlag;
2210 Объявляет — const FInstallBundlePluginProtocolOptions& OldOptions = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
2211 Записывает в OldRequestFlags значение OldOptions.InstallBundleFlags
2212 Записывает в OldUserPausedFlag значение OldOptions.bUserPauseDownload
2215 Объявляет — UE::GameFeatures::FResult OptionsResult = FGameFeaturePluginState::TryUpdateProtocolOptions(NewOptions);
2216 Если (OptionsResult.HasError())
2218   Возвращает OptionsResult
2222 Если (PendingBundleDownloads.Num() == 0)
2224   Возвращает OptionsResult
2227 Объявляет — const FInstallBundlePluginProtocolOptions& Options = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
2231 Объявляет — EInstallBundleRequestFlags UpdatedRequestFlags = Options.InstallBundleFlags;
2233 Объявляет — EInstallBundleRequestFlags AddFlags = (UpdatedRequestFlags & (~OldRequestFlags));
2234 Объявляет — EInstallBundleRequestFlags RemoveFlags = ((~UpdatedRequestFlags) & OldRequestFlags);
2236 Если ((AddFlags != EInstallBundleRequestFlags::None) || (RemoveFlags != EInstallBundleRequestFlags::None))
2238   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2239   Вызывает BundleManager->UpdateContentRequestFlags(PendingBundleDownloads, AddFlags, RemoveFlags)
2245 Если (Options.bUserPauseDownload != OldUserPausedFlag)
2247   Вызывает ChangePauseState(Options.bUserPauseDownload)
2251 Возвращает OptionsResult
```

<a id="sym-610973"></a>

## FGameFeaturePluginState_Downloading::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2254 · function

```
void FGameFeaturePluginState_Downloading::EndState()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2254–2257

```
2256 Вызывает Cleanup()
```

<a id="sym-610974"></a>

## FGameFeaturePluginState_Downloading::ShouldDownloadContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2260 · function

```
bool FGameFeaturePluginState_Downloading::ShouldDownloadContent() const
```

AST · строки 2260–2269

```
2262 Выбор ветви — switch (StateProperties.GetPluginProtocol())
2264   Ветка (EGameFeaturePluginProtocol::InstallBundle)
2265     Возвращает true
2266   Ветка default
2267     Возвращает false
```

<a id="sym-610975"></a>

## FGameFeaturePluginState_Downloading::GetInstallBundles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2271 · function

```
TConstArrayView<FName> FGameFeaturePluginState_Downloading::GetInstallBundles()
```

AST · строки 2271–2279

```
2273 Объявляет — TConstArrayView<FName> Ret;
2274 Если (ShouldDownloadContent())
2276   Записывает в Ret значение StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>().InstallBundles
2278 Возвращает Ret
```

<a id="sym-610976"></a>

## FGameFeaturePluginState_Downloading::GetRequestFlags

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2282 · function

```
EInstallBundleRequestFlags FGameFeaturePluginState_Downloading::GetRequestFlags() const
```

AST · строки 2282–2290

```
2286 Объявляет — EInstallBundleRequestFlags InstallFlags = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>().InstallBundleFlags;
2287 Обновляет InstallFlags операцией |= с EInstallBundleRequestFlags::SkipMount
2288 Обновляет InstallFlags операцией |= с EInstallBundleRequestFlags::ExplicitUpdateList
2289 Возвращает InstallFlags
```

<a id="sym-610977"></a>

## FGameFeaturePluginState_Downloading::GetSuccessTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2293 · function

```
EGameFeaturePluginState FGameFeaturePluginState_Downloading::GetSuccessTransitionState() const
```

AST · строки 2293–2296

```
2295 Возвращает EGameFeaturePluginState::Installed
```

<a id="sym-610978"></a>

## FGameFeaturePluginState_Downloading::GetFailureTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2298 · function

```
EGameFeaturePluginState FGameFeaturePluginState_Downloading::GetFailureTransitionState() const
```

AST · строки 2298–2301

```
2300 Возвращает EGameFeaturePluginState::ErrorManagingData
```

<a id="sym-610979"></a>

## FGameFeaturePluginState_Unmounting::Unmount

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2347 · function

```
void FGameFeaturePluginState_Unmounting::Unmount()
```

AST · строки 2347–2434

```
2349 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(StateProperties.PluginName); Plugin && Plugin->GetDescriptor().bExplicitlyLoaded)
2352   Если (!UE::GameFeatures::ShouldDeferLocalizationDataLoad())
2354     Вызывает IPluginManager::Get().UnmountExplicitlyLoadedPluginLocalizationData(StateProperties.PluginName)
2357   Ветка препроцессора — #if UE_MERGED_MODULES
2362     Объявляет — static constexpr bool bAllowUnloadCode = true;
2363     Ветка препроцессора — #else
2364       Объявляет — static constexpr bool bAllowUnloadCode = false;
2371   Объявляет — FText FailureReason;
2372   Если (!IPluginManager::Get().UnmountExplicitlyLoadedPlugin(StateProperties.PluginName, &FailureReason, bAllowUnloadCode))
2374     Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2375     Вызывает ensureMsgf(false, TEXT("Failed to explicitly unmount the PluginURL(%.*s) because %s"), ShortUrl.Len(), ShortUrl.GetData(), *FailureReason.ToString())
2376     Записывает в Result значение GetErrorResult(TEXT("Plugin_Cannot_Explicitly_Unmount"))
2377     Завершает вызов без значения
2381 Если (StateProperties.bAddedPluginToManager)
2383   Вызывает verify(IPluginManager::Get().RemoveFromPluginsList(StateProperties.PluginInstalledFilename))
2384   Записывает в StateProperties.bAddedPluginToManager значение false
2387 Если (StateProperties.GetPluginProtocol() != EGameFeaturePluginProtocol::InstallBundle)
2389   Записывает в bUnmounted значение true
2390   Завершает вызов без значения
2393 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2394 Вызывает check(BundleManager.IsValid())
2396 Объявляет — const TArray<FName>& InstallBundles = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>().InstallBundles;
2398 Объявляет — TArray<FName> InstallBundlesToRelease = UE::GameFeatures::GFPSharedInstallTracker.Release( StateProperties.PluginName, UE::GameFeatures::EGFPInstallLevel::Mount, InstallBundles);
2401 Объявляет — EInstallBundleReleaseRequestFlags ReleaseFlags = EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly | EInstallBundleReleaseRequestFlags::ExplicitRemoveList;
2404 Объявляет — TValueOrError<FInstallBundleReleaseRequestInfo, EInstallBundleResult> MaybeRequestInfo = BundleManager->RequestReleaseContent( InstallBundlesToRelease, ReleaseFlags, TArrayView<const FName>(), ELogVerbosity::Verbose);
2407 Если (MaybeRequestInfo.HasError())
2409   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2410   Вызывает ensureMsgf(false, TEXT("Unable to enqueue unmount for the PluginURL(%.*s) because %s"), ShortUrl.Len(), ShortUrl.GetData(), LexToString(MaybeRequestInfo.GetError()))
2411   Записывает в Result значение GetErrorResult(TEXT("BundleManager.Begin."), MaybeRequestInfo.GetError())
2412   Завершает вызов без значения
2415 Объявляет — FInstallBundleReleaseRequestInfo RequestInfo = MaybeRequestInfo.StealValue();
2417 Если (EnumHasAnyFlags(RequestInfo.InfoFlags, EInstallBundleRequestInfoFlags::SkippedUnknownBundles))
2419   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2420   Вызывает ensureMsgf(false, TEXT("Unable to enqueue unmount for the PluginURL(%.*s) because failed to resolve install bundles!"), ShortUrl.Len(), ShortUrl.GetData())
2421   Записывает в Result значение GetErrorResult(TEXT("BundleManager.Begin."), TEXT("Cannot_Resolve"), UE::GameFeatures::CommonErrorCodes::GetGenericConnectionError())
2422   Завершает вызов без значения
2425 Если (RequestInfo.BundlesEnqueued.Num() == 0)
2427   Записывает в bUnmounted значение true
2429 Иначе
2431   Записывает в PendingBundles значение MoveTemp(RequestInfo.BundlesEnqueued)
2432   Вызывает IInstallBundleManager::ReleasedDelegate.AddRaw(this, &FGameFeaturePluginState_Unmounting::OnContentReleased)
```

<a id="sym-610980"></a>

## FGameFeaturePluginState_Unmounting::OnContentReleased

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2436 · function

```
void FGameFeaturePluginState_Unmounting::OnContentReleased(FInstallBundleReleaseRequestResultInfo BundleResult)
```

AST · строки 2436–2461

```
2438 Если (!PendingBundles.Contains(BundleResult.BundleName))
2440   Завершает вызов без значения
2443 Вызывает PendingBundles.Remove(BundleResult.BundleName)
2445 Если (!Result.HasError() && BundleResult.Result != EInstallBundleReleaseResult::OK)
2447   Записывает в Result значение GetErrorResult(TEXT("BundleManager.OnReleased."), BundleResult.Result)
2450 Если (PendingBundles.Num() > 0)
2452   Завершает вызов без значения
2455 Если (Result.HasValue())
2457   Записывает в bUnmounted значение true
2460 Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610981"></a>

## FGameFeaturePluginState_Unmounting::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2463 · function

```
void FGameFeaturePluginState_Unmounting::BeginState()
```

AST · строки 2463–2470

```
2465 Записывает в Result значение MakeValue()
2466 Вызывает PendingBundles.Empty()
2467 Записывает в bUnmounting значение false
2468 Записывает в bUnmounted значение false
2469 Записывает в bCheckedRealtimeMode значение false
```

<a id="sym-610982"></a>

## FGameFeaturePluginState_Unmounting::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2472 · function

```
void FGameFeaturePluginState_Unmounting::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 2472–2504

```
2474 Если (!bCheckedRealtimeMode)
2476   Записывает в bCheckedRealtimeMode значение true
2477   Если (UE::GameFeatures::RealtimeMode)
2479     Вызывает UE::GameFeatures::RealtimeMode->AddUpdateRequest(StateProperties)
2480     Завершает вызов без значения
2484 Если (!bUnmounting)
2486   Записывает в bUnmounting значение true
2487   Вызывает Unmount()
2490 Если (!Result.HasValue())
2492   Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorMounting, Result)
2493   Завершает вызов без значения
2496 Если (!bUnmounted)
2498   Завершает вызов без значения
2501 Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Unmounting] == EGameFeaturePluginState::Installed);
2502 Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Unmounting] == EGameFeaturePluginState::Installed);
2503 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Installed)
```

<a id="sym-610983"></a>

## FGameFeaturePluginState_Unmounting::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2506 · function

```
void FGameFeaturePluginState_Unmounting::EndState()
```

Передаёт управление IInstallBundleManager::ReleasedDelegate.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 2506–2509

```
2508 Вызывает IInstallBundleManager::ReleasedDelegate.RemoveAll(this)
```

<a id="sym-610984"></a>

## FGameFeaturePluginState_Mounting::FRIEND_ENUM_CLASS_FLAGS

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2522 · prototype

```
FGameFeaturePluginState_Mounting::FRIEND_ENUM_CLASS_FLAGS(ESubState)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-610985"></a>

## FGameFeaturePluginState_Mounting::OnInstallBundleCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2535 · function

```
void FGameFeaturePluginState_Mounting::OnInstallBundleCompleted(FInstallBundleRequestResultInfo BundleResult)
```

AST · строки 2535–2567

```
2537 Если (!PendingBundles.Contains(BundleResult.BundleName))
2539   Завершает вызов без значения
2542 Вызывает PendingBundles.Remove(BundleResult.BundleName)
2544 Если (!Result.HasError() && BundleResult.Result != EInstallBundleResult::OK)
2546   Если (BundleResult.OptionalErrorCode.IsEmpty())
2548     Записывает в Result значение GetErrorResult(TEXT("BundleManager.OnComplete."), BundleResult.Result)
2550   Иначе
2552     Записывает в Result значение GetErrorResult(TEXT("BundleManager.OnComplete."), BundleResult.OptionalErrorCode, BundleResult.OptionalErrorText)
2556 Если (PendingBundles.IsEmpty())
2558   Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(this)
2559   Если (PakFileMountedDelegateHandle.IsValid())
2561     Вызывает FCoreDelegates::GetOnPakFileMounted2().Remove(PakFileMountedDelegateHandle)
2562     Вызывает PakFileMountedDelegateHandle.Reset()
2565   Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610986"></a>

## FGameFeaturePluginState_Mounting::OnPakFileMounted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2569 · function

```
void FGameFeaturePluginState_Mounting::OnPakFileMounted(const IPakFile & PakFile)
```

AST · строки 2569–2582

```
2571 Если (FPakFile* Pak = (FPakFile*)(&PakFile))
2573   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2574   Вызывает UE_LOGF(LogGameFeatures, Display, "Mounted Pak File for (%.*ls) with following files:", ShortUrl.Len(), ShortUrl.GetData())
2575   Объявляет — TArray<FString> OutFileList;
2576   Вызывает Pak->GetPrunedFilenames(OutFileList)
2577   Перебор — for (const FString& FileName : OutFileList)
2579     Вызывает UE_LOGF(LogGameFeatures, Display, "(%ls)", *FileName)
```

<a id="sym-610987"></a>

## FGameFeaturePluginState_Mounting::OnPostMountPauserCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2584 · function

```
void FGameFeaturePluginState_Mounting::OnPostMountPauserCompleted(FStringView InPauserTag)
```

AST · строки 2584–2596

```
2586 Вызывает check(IsInGameThread())
2587 Вызывает ensure(NumExpectedPostMountPausers != INDEX_NONE)
2588 Операция — ++NumObservedPostMountPausers
2590 Вызывает UE_LOGF(LogGameFeatures, Display, "Post-mount of %ls resumed by %.*ls", *StateProperties.PluginName, InPauserTag.Len(), InPauserTag.GetData())
2592 Если (NumObservedPostMountPausers == NumExpectedPostMountPausers)
2594   Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610988"></a>

## FGameFeaturePluginState_Mounting::UseAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2598 · function

```
bool FGameFeaturePluginState_Mounting::UseAsyncLoading() const
```

AST · строки 2598–2609

```
2600 Если (UE::GameFeatures::CVarForceSyncRegisterStartupPlugins.GetValueOnGameThread())
2602   Если (UGameFeaturesSubsystem::Get().GetPolicy().IsLoadingStartupPlugins())
2604     Возвращает false
2608 Возвращает FGameFeaturePluginState::UseAsyncLoading()
```

<a id="sym-610989"></a>

## FGameFeaturePluginState_Mounting::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2611 · function

```
void FGameFeaturePluginState_Mounting::BeginState()
```

AST · строки 2611–2672

```
2613 Записывает в NumObservedPostMountPausers значение 0
2614 Записывает в NumExpectedPostMountPausers значение 0
2615 Вызывает PendingBundles.Empty()
2616 Вызывает PakFileMountedDelegateHandle.Reset()
2617 Записывает в Result значение MakeValue()
2618 Записывает в StartedSubStates значение ESubState::None
2619 Записывает в CompletedSubStates значение ESubState::None
2620 Записывает в bCheckedRealtimeMode значение false
2622 Если (StateProperties.GetPluginProtocol() != EGameFeaturePluginProtocol::InstallBundle)
2624   Завершает вызов без значения
2627 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2629 Объявляет — const FInstallBundlePluginProtocolMetaData& MetaData = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
2630 Объявляет — const TArray<FName>& InstallBundles = MetaData.InstallBundles;
2632 Вызывает UE::GameFeatures::GFPSharedInstallTracker.AddBundleRefs(StateProperties.PluginName, UE::GameFeatures::EGFPInstallLevel::Mount, InstallBundles)
2634 Объявляет — const FInstallBundlePluginProtocolOptions& Options = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
2635 Объявляет — EInstallBundleRequestFlags InstallFlags = UseAsyncLoading() ? (Options.InstallBundleFlags | EInstallBundleRequestFlags::AsyncMount) : Options.InstallBundleFlags;
2637 Обновляет InstallFlags операцией |= с EInstallBundleRequestFlags::ExplicitUpdateList
2641 Объявляет — const ELogVerbosity::Type InstallBundleManagerVerbosityOverride = ELogVerbosity::Verbose;
2642 Объявляет — TValueOrError<FInstallBundleRequestInfo, EInstallBundleResult> MaybeRequestInfo = BundleManager->RequestUpdateContent(InstallBundles, InstallFlags, InstallBundleManagerVerbosityOverride);
2644 Если (MaybeRequestInfo.HasError())
2646   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2647   Вызывает ensureMsgf(false, TEXT("Unable to enqueue mount for the PluginURL(%.*s) because %s"), ShortUrl.Len(), ShortUrl.GetData(), LexToString(MaybeRequestInfo.GetError()))
2648   Записывает в Result значение GetErrorResult(TEXT("BundleManager.Begin.CannotStart."), MaybeRequestInfo.GetError())
2649   Завершает вызов без значения
2652 Объявляет — FInstallBundleRequestInfo RequestInfo = MaybeRequestInfo.StealValue();
2654 Если (EnumHasAnyFlags(RequestInfo.InfoFlags, EInstallBundleRequestInfoFlags::SkippedUnknownBundles))
2656   Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
2657   Вызывает ensureMsgf(false, TEXT("Unable to enqueue mount for the PluginURL(%.*s) because failed to resolve install bundles!"), ShortUrl.Len(), ShortUrl.GetData())
2658   Записывает в Result значение GetErrorResult(TEXT("BundleManager.Begin."), TEXT("Resolve_Failed"))
2659   Завершает вызов без значения
2662 Если (RequestInfo.BundlesEnqueued.Num() > 0)
2664   Записывает в PendingBundles значение MoveTemp(RequestInfo.BundlesEnqueued)
2665   Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.AddRaw(this, &FGameFeaturePluginState_Mounting::OnInstallBundleCompleted)
2666   Если (UE::GameFeatures::ShouldLogMountedFiles)
2669     Записывает в PakFileMountedDelegateHandle значение FCoreDelegates::GetOnPakFileMounted2().AddRaw(this, &FGameFeaturePluginState_Mounting::OnPakFileMounted)
```

<a id="sym-610990"></a>

## FGameFeaturePluginState_Mounting::UpdateState_MountPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2674 · function

```
void FGameFeaturePluginState_Mounting::UpdateState_MountPlugin(bool bLoadPluginIniHierarchy)
```

AST · строки 2674–2791

```
2676 Если (EnumHasAnyFlags(StartedSubStates, ESubState::MountPlugin))
2678   Завершает вызов без значения
2681 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_Plugin)
2683 Обновляет StartedSubStates операцией |= с ESubState::MountPlugin
2685 Если (Result.HasError())
2687   Обновляет CompletedSubStates операцией |= с ESubState::MountPlugin
2688   Завершает вызов без значения
2693 Объявляет — bool bManuallyOpenPluginShaderLibrary = true;
2695 Объявляет — FGameFeaturePreMountingContext Context;
2696 Вызывает UGameFeaturesSubsystem::Get().OnGameFeaturePreMounting(StateProperties.PluginName, StateProperties.PluginIdentifier, Context)
2697 Записывает в bManuallyOpenPluginShaderLibrary значение Context.bOpenPluginShaderLibrary
2700 Вызывает checkf(!StateProperties.PluginInstalledFilename.IsEmpty(), TEXT("PluginInstalledFilename must be set by the Mounting. PluginURL: %s"), *StateProperties.PluginIdentifier.GetFullPluginURL())
2701 Вызывает checkf(FPaths::GetExtension(StateProperties.PluginInstalledFilename) == TEXT("uplugin"), TEXT("PluginInstalledFilename must have a uplugin extension. PluginURL: %s"), *StateProperties.PluginIdentifier.GetFullPluginURL())
2704 Объявляет — const TSharedPtr<IPlugin> MaybePlugin = IPluginManager::Get().FindPlugin(StateProperties.PluginName);
2705 Объявляет — const bool bNeedsPluginMount = (MaybePlugin == nullptr || MaybePlugin->GetDescriptor().bExplicitlyLoaded);
2707 Если (MaybePlugin)
2709   Если (!FPaths::IsSamePath(MaybePlugin->GetDescriptorFileName(), StateProperties.PluginInstalledFilename))
2711     Записывает в Result значение GetErrorResult(TEXT("Plugin_Name_Already_In_Use"))
2714 Иначе
2716   Объявляет — const bool bAddedPlugin = IPluginManager::Get().AddToPluginsList(StateProperties.PluginInstalledFilename);
2717   Если (bAddedPlugin)
2719     Записывает в StateProperties.bAddedPluginToManager значение true
2721   Иначе
2723     Записывает в Result значение GetErrorResult(TEXT("Failed_To_Register_Plugin"))
2728 Если (bLoadPluginIniHierarchy)
2730   Вызывает UGameFeatureData::InitializeBasePluginIniFile(StateProperties.PluginInstalledFilename)
2734 Если (Result.HasError() || !bNeedsPluginMount)
2736   Обновляет CompletedSubStates операцией |= с ESubState::MountPlugin
2737   Завершает вызов без значения
2740 Если (bManuallyOpenPluginShaderLibrary)
2743   Вызывает FShaderCodeLibrary::DontOpenPluginShaderLibraryOnMount(StateProperties.PluginName)
2746 Если (!UseAsyncLoading() || UE::GameFeatures::CVarForceSyncLoadShaderLibrary.GetValueOnGameThread())
2748   Вызывает verify(IPluginManager::Get().MountExplicitlyLoadedPlugin(StateProperties.PluginName))
2749   Если (!UE::GameFeatures::ShouldDeferLocalizationDataLoad())
2751     Объявляет — UGameFeaturePluginStateMachine* CurrentMachine = UGameFeaturesSubsystem::Get().FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier);
2752     Вызывает UE::GameFeatures::MountLocalizationData(CurrentMachine, StateProperties)
2754   Если (bManuallyOpenPluginShaderLibrary)
2756     Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(StateProperties.PluginName);
2757     Вызывает FShaderCodeLibrary::OpenPluginShaderLibrary(*Plugin)
2759   Обновляет CompletedSubStates операцией |= с ESubState::MountPlugin
2760   Завершает вызов без значения
2763 Вызывает verify(IPluginManager::Get().MountExplicitlyLoadedPlugin(StateProperties.PluginName))
2764 Если (!UE::GameFeatures::ShouldDeferLocalizationDataLoad())
2766   Объявляет — UGameFeaturePluginStateMachine* CurrentMachine = UGameFeaturesSubsystem::Get().FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier);
2767   Вызывает UE::GameFeatures::MountLocalizationData(CurrentMachine, StateProperties)
2771 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(StateProperties.PluginName);
2772 Если (bManuallyOpenPluginShaderLibrary && Plugin->CanContainContent() && Plugin->IsEnabled())
2775   Вызывает ShaderlibPipe.Launch(UE_SOURCE_LOCATION, [this, Plugin] { FShaderCodeLibrary::OpenPluginShaderLibrary(*Plugin); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { CompletedSubStates |= ESubState::MountPlugin; UpdateStateMachineImmediate(); }); }, UE::Tasks::ETaskPriority::BackgroundHigh)
2787   Завершает вызов без значения
2790 Обновляет CompletedSubStates операцией |= с ESubState::MountPlugin
```

<a id="sym-610991"></a>

## FGameFeaturePluginState_Mounting::UpdateState_MountPlugin::__anon821baa5f0c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2776 · function

```
FGameFeaturePluginState_Mounting::UpdateState_MountPlugin::__anon821baa5f0c02
```

Лямбда AST · строки 2776–2785

```
2775 Захват лямбды — [this, Plugin]
2777 Вызывает FShaderCodeLibrary::OpenPluginShaderLibrary(*Plugin)
2779 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { CompletedSubStates |= ESubState::MountPlugin; UpdateStateMachineImmediate(); })
```

<a id="sym-610992"></a>

## FGameFeaturePluginState_Mounting::UpdateState_MountPlugin::__anon821baa5f0c02::__anon821baa5f0d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2780 · function

```
FGameFeaturePluginState_Mounting::UpdateState_MountPlugin::__anon821baa5f0c02::__anon821baa5f0d02
```

Лямбда AST · строки 2780–2783

```
2779 Захват лямбды — [this]
2781 Обновляет CompletedSubStates операцией |= с ESubState::MountPlugin
2782 Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610993"></a>

## FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2793 · function

```
void FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry()
```

AST · строки 2793–2925

```
2795 Если (EnumHasAnyFlags(StartedSubStates, ESubState::LoadAssetRegistry))
2797   Завершает вызов без значения
2800 Обновляет StartedSubStates операцией |= с ESubState::LoadAssetRegistry
2802 Если (Result.HasError())
2804   Обновляет CompletedSubStates операцией |= с ESubState::LoadAssetRegistry
2805   Завершает вызов без значения
2808 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_AR)
2811 Объявляет — TSharedPtr<IPlugin> NewlyMountedPlugin = IPluginManager::Get().FindPlugin(StateProperties.PluginName);
2812 Если (!NewlyMountedPlugin || !NewlyMountedPlugin->CanContainContent())
2814   Обновляет CompletedSubStates операцией |= с ESubState::LoadAssetRegistry
2815   Завершает вызов без значения
2818 Объявляет — FString PluginAssetRegistry;
2820 Объявляет — const FString PluginFolder = FPaths::GetPath(StateProperties.PluginInstalledFilename);
2821 Объявляет — TArray<FString> PluginAssetRegistrySearchPaths;
2822 Объявляет — FPakPlatformFile* PakPlatformFile = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
2824 Вызывает PluginAssetRegistrySearchPaths.Add(PluginFolder / TEXT("AssetRegistry.bin"))
2826 Вызывает PluginAssetRegistrySearchPaths.Add(FPaths::ProjectDir() / FString::Printf(TEXT("AssetRegistry_GFP_%s.bin"), *StateProperties.PluginName))
2827 Перебор — for (FString& Path : PluginAssetRegistrySearchPaths)
2830   Объявляет — bool bFileExists = PakPlatformFile != nullptr ? PakPlatformFile->FindFileInPakFiles(*Path) : IFileManager::Get().FileExists(*Path);
2831   Если (bFileExists)
2833     Записывает в PluginAssetRegistry значение MoveTemp(Path)
2834     Выходит из ближайшего цикла или switch — break;
2838 Если (PluginAssetRegistry.IsEmpty())
2840   Обновляет CompletedSubStates операцией |= с ESubState::LoadAssetRegistry
2841   Завершает вызов без значения
2845 Объявляет — auto RefreshPackageLocalizationCacheForPlugin = [NewlyMountedPlugin]() { // We need to refresh the package localization cache for a GFP if it loaded cooked asset registry state, // as we need the asset registry data to correctly build the package localization cache for the GFP if (NewlyMountedPlugin && NewlyMountedPlugin->CanContainContent()) { FPackageLocalizationManager::Get().InvalidateRootSourcePath(NewlyMountedPlugin->GetMountedAssetPath()); } };
2855 Если (!UseAsyncLoading())
2857   Объявляет — IAssetRegistry& AssetRegistry = UAssetManager::Get().GetAssetRegistry();
2858   Если (AssetRegistry.ActiveMountsRegisterAndLoadFilePathSynchronous(PluginAssetRegistry))
2860     Вызывает RefreshPackageLocalizationCacheForPlugin()
2862   Иначе
2864     Записывает в Result значение GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry"))
2867   Обновляет CompletedSubStates операцией |= с ESubState::LoadAssetRegistry
2868   Завершает вызов без значения
2871 Объявляет — const bool bForceSyncAssetRegistryAppend = UE::GameFeatures::CVarForceSyncAssetRegistryAppend.GetValueOnGameThread();
2872 Если (bForceSyncAssetRegistryAppend)
2876   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, PluginAssetRegistry=MoveTemp(PluginAssetRegistry), RefreshPackageLocalizationCacheForPlugin] { TSharedPtr<FAssetRegistryState> PluginAssetRegistryState = MakeShared<FAssetRegistryState>(); bool bSuccess = FAssetRegistryState::LoadFromDisk(*PluginAssetRegistry, FAssetRegistryLoadOptions(), *PluginAssetRegistryState); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, PluginAssetRegistryState, bSuccess, RefreshPackageLocalizationCacheForPlugin] { TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_ARComplete); if (!bSuccess) { Result = GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry")); } else { IAssetRegistry& AssetRegistry = UAssetManager::Get().GetAssetRegistry(); AssetRegistry.AppendState(*PluginAssetRegistryState); RefreshPackageLocalizationCacheForPlugin(); } CompletedSubStates |= ESubState::LoadAssetRegistry; UpdateStateMachineImmediate(); }); }, UE::Tasks::ETaskPriority::BackgroundHigh)
2903 Иначе
2905   Объявляет — IAssetRegistry& AssetRegistry = UAssetManager::Get().GetAssetRegistry();
2906   Вызывает AssetRegistry.ActiveMountsRegisterAndLoadFilePathAsync(PluginAssetRegistry, [this, RefreshPackageLocalizationCacheForPlugin](bool bSuccess) { if (bSuccess) { RefreshPackageLocalizationCacheForPlugin(); } ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, bSuccess] { TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_ARComplete); if (!bSuccess) { Result = GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry")); } CompletedSubStates |= ESubState::LoadAssetRegistry; UpdateStateMachineImmediate(); }); }, UE::Tasks::ETaskPriority::BackgroundHigh)
```

<a id="sym-610994"></a>

## FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f0e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2846 · function

```
FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f0e02()
```

Лямбда AST · строки 2846–2853

```
2845 Захват лямбды — [NewlyMountedPlugin]
2849 Если (NewlyMountedPlugin && NewlyMountedPlugin->CanContainContent())
2851   Вызывает FPackageLocalizationManager::Get().InvalidateRootSourcePath(NewlyMountedPlugin->GetMountedAssetPath())
```

<a id="sym-610995"></a>

## FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f0f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2877 · function

```
FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f0f02
```

Лямбда AST · строки 2877–2901

```
2876 Захват лямбды — [this, PluginAssetRegistry=MoveTemp(PluginAssetRegistry), RefreshPackageLocalizationCacheForPlugin]
2878 Объявляет — TSharedPtr<FAssetRegistryState> PluginAssetRegistryState = MakeShared<FAssetRegistryState>();
2879 Объявляет — bool bSuccess = FAssetRegistryState::LoadFromDisk(*PluginAssetRegistry, FAssetRegistryLoadOptions(), *PluginAssetRegistryState);
2882 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, PluginAssetRegistryState, bSuccess, RefreshPackageLocalizationCacheForPlugin] { TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_ARComplete); if (!bSuccess) { Result = GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry")); } else { IAssetRegistry& AssetRegistry = UAssetManager::Get().GetAssetRegistry(); AssetRegistry.AppendState(*PluginAssetRegistryState); RefreshPackageLocalizationCacheForPlugin(); } CompletedSubStates |= ESubState::LoadAssetRegistry; UpdateStateMachineImmediate(); })
```

<a id="sym-610996"></a>

## FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f0f02::__anon821baa5f1002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2883 · function

```
FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f0f02::__anon821baa5f1002
```

Лямбда AST · строки 2883–2899

```
2882 Захват лямбды — [this, PluginAssetRegistryState, bSuccess, RefreshPackageLocalizationCacheForPlugin]
2884 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_ARComplete)
2886 Если (!bSuccess)
2888   Записывает в Result значение GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry"))
2890 Иначе
2892   Объявляет — IAssetRegistry& AssetRegistry = UAssetManager::Get().GetAssetRegistry();
2893   Вызывает AssetRegistry.AppendState(*PluginAssetRegistryState)
2894   Вызывает RefreshPackageLocalizationCacheForPlugin()
2897 Обновляет CompletedSubStates операцией |= с ESubState::LoadAssetRegistry
2898 Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610997"></a>

## FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f1102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2908 · function

```
FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f1102(bool bSuccess)
```

Лямбда AST · строки 2908–2923

```
2907 Захват лямбды — [this, RefreshPackageLocalizationCacheForPlugin]
2909 Если (bSuccess)
2911   Вызывает RefreshPackageLocalizationCacheForPlugin()
2913 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, bSuccess] { TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_ARComplete); if (!bSuccess) { Result = GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry")); } CompletedSubStates |= ESubState::LoadAssetRegistry; UpdateStateMachineImmediate(); })
```

<a id="sym-610998"></a>

## FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f1102::__anon821baa5f1202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2914 · function

```
FGameFeaturePluginState_Mounting::UpdateState_LoadAssetRegistry::__anon821baa5f1102::__anon821baa5f1202
```

Лямбда AST · строки 2914–2922

```
2913 Захват лямбды — [this, bSuccess]
2915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_ARComplete)
2916 Если (!bSuccess)
2918   Записывает в Result значение GetErrorResult(TEXT("Failed_To_Load_Plugin_AssetRegistry"))
2920 Обновляет CompletedSubStates операцией |= с ESubState::LoadAssetRegistry
2921 Вызывает UpdateStateMachineImmediate()
```

<a id="sym-610999"></a>

## FGameFeaturePluginState_Mounting::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2927 · function

```
void FGameFeaturePluginState_Mounting::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 2927–2978

```
2930 Если (PendingBundles.Num() > 0)
2932   Завершает вызов без значения
2936 Если (NumExpectedPostMountPausers > 0)
2939   Если (NumExpectedPostMountPausers == NumObservedPostMountPausers)
2941     Записывает в NumExpectedPostMountPausers значение INDEX_NONE
2942     Вызывает TransitionOut(StateStatus)
2944   Завершает вызов без значения
2947 Если (!bCheckedRealtimeMode)
2949   Записывает в bCheckedRealtimeMode значение true
2950   Если (UE::GameFeatures::RealtimeMode)
2952     Вызывает UE::GameFeatures::RealtimeMode->AddUpdateRequest(StateProperties)
2953     Завершает вызов без значения
2957 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting)
2959 Вызывает UpdateState_MountPlugin(AllowIniLoading())
2960 Вызывает UpdateState_LoadAssetRegistry()
2962 Объявляет — const bool bComplete = EnumHasAllFlags(CompletedSubStates, ESubState::MountPlugin | ESubState::LoadAssetRegistry);
2965 Если (bComplete)
2967   Объявляет — FGameFeaturePostMountingContext Context(StateProperties.PluginName, [this](FStringView InPauserTag) { OnPostMountPauserCompleted(InPauserTag); });
2968   Записывает в NumExpectedPostMountPausers значение INDEX_NONE
2969   Вызывает UGameFeaturesSubsystem::Get().OnGameFeaturePostMounting(StateProperties.PluginName, StateProperties.PluginIdentifier, Context)
2970   Записывает в NumExpectedPostMountPausers значение Context.NumPausers
2973   Если (NumExpectedPostMountPausers <= 0)
2975     Вызывает TransitionOut(StateStatus)
```

<a id="sym-611000"></a>

## FGameFeaturePluginState_Mounting::UpdateState::__anon821baa5f1302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2967 · function

```
FGameFeaturePluginState_Mounting::UpdateState::__anon821baa5f1302(FStringView InPauserTag)
```

Лямбда AST · строки 2967–2967

```
2967 Захват лямбды — [this]
2967 Вызывает OnPostMountPauserCompleted(InPauserTag)
```

