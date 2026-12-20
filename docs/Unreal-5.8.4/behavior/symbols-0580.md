# Записи 579001–580000

[По модулям](README.md) · [Предыдущий том](symbols-0579.md) · [Следующий том](symbols-0581.md)

<a id="sym-579001"></a>

## IPCGAttributeAccessorKeys::GetKey

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 118 · function

```
bool IPCGAttributeAccessorKeys::GetKey(int32 InStart,ObjectType * & OutObject)
```

AST · строки 118–121

```
120 Возвращает GetKeys(InStart, TArrayView<ObjectType*>(&OutObject, 1))
```

<a id="sym-579002"></a>

## IPCGAttributeAccessorKeys::GetKey

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 125 · function

```
bool IPCGAttributeAccessorKeys::GetKey(int32 InStart,ObjectType const * & OutObject) const
```

AST · строки 125–128

```
127 Возвращает GetKeys(InStart, TArrayView<const ObjectType*>(&OutObject, 1))
```

<a id="sym-579003"></a>

## IPCGAttributeAccessorKeys::GetKey

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 137 · function

```
bool IPCGAttributeAccessorKeys::GetKey(ObjectType * & OutObject)
```

AST · строки 137–140

```
139 Возвращает GetKeys(/*InStart=*/ 0, TArrayView<ObjectType*>(&OutObject, 1))
```

<a id="sym-579004"></a>

## IPCGAttributeAccessorKeys::GetKey

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 144 · function

```
bool IPCGAttributeAccessorKeys::GetKey(ObjectType const * & OutObject) const
```

AST · строки 144–147

```
146 Возвращает GetKeys(/*InStart=*/ 0, TArrayView<const ObjectType*>(&OutObject, 1))
```

<a id="sym-579005"></a>

## IPCGAttributeAccessorKeys::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 152 · prototype

```
int32 IPCGAttributeAccessorKeys::GetNum() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-579006"></a>

## IPCGAttributeAccessorKeys::IsReadOnly

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 154 · function

```
bool IPCGAttributeAccessorKeys::IsReadOnly() const
```

AST · строки 154–154

```
154 Возвращает bIsReadOnly
```

<a id="sym-579007"></a>

## IPCGAttributeAccessorKeys::IsClassSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 157 · function

```
bool IPCGAttributeAccessorKeys::IsClassSupported(const UStruct * InClass) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-579008"></a>

## IPCGAttributeAccessorKeys::GetPointKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 160 · function

```
bool IPCGAttributeAccessorKeys::GetPointKeys(int32 InStart,TArrayView<FPCGPoint * > OutPoints)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-579009"></a>

## IPCGAttributeAccessorKeys::GetPointKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 161 · function

```
bool IPCGAttributeAccessorKeys::GetPointKeys(int32 InStart,TArrayView<const FPCGPoint * > OutPoints) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-579010"></a>

## IPCGAttributeAccessorKeys::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 163 · function

```
bool IPCGAttributeAccessorKeys::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-579011"></a>

## IPCGAttributeAccessorKeys::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 164 · function

```
bool IPCGAttributeAccessorKeys::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–164

```
164 Возвращает false
```

<a id="sym-579012"></a>

## IPCGAttributeAccessorKeys::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 166 · function

```
bool IPCGAttributeAccessorKeys::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-579013"></a>

## IPCGAttributeAccessorKeys::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 167 · function

```
bool IPCGAttributeAccessorKeys::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-579014"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 181 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const FPCGMetadataAttributeBase * Attribute)
```

[Разбор связанной реализации](symbols-0570.md#sym-569506)

<a id="sym-579015"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 183 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(PCGMetadataEntryKey EntryKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569507)

<a id="sym-579016"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 184 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const TArrayView<PCGMetadataEntryKey> & InEntries)
```

[Разбор связанной реализации](symbols-0570.md#sym-569512)

<a id="sym-579017"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 185 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const TArrayView<const PCGMetadataEntryKey> & InEntries)
```

[Разбор связанной реализации](symbols-0570.md#sym-569513)

<a id="sym-579018"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 188 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const UPCGMetadata * Metadata,bool bAddDefaultValueIfEmpty=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569508)

Комментарий исходника

```
Iterates on all the entries in the metadata. By default, const keys don't have the default value if empty, non-const have it if empty.
```

<a id="sym-579019"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 189 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(UPCGMetadata * Metadata,bool bAddDefaultValueIfEmpty=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569509)

<a id="sym-579020"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 191 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const FPCGMetadataDomain * Metadata,bool bAddDefaultValueIfEmpty=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569510)

<a id="sym-579021"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 192 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(FPCGMetadataDomain * Metadata,bool bAddDefaultValueIfEmpty=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569511)

<a id="sym-579022"></a>

## FPCGAttributeAccessorKeysEntries::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 194 · function

```
int32 FPCGAttributeAccessorKeysEntries::GetNum() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает Entries.Num()
```

<a id="sym-579023"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 198 · prototype

```
UE_API FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries()
```

[Разбор связанной реализации](symbols-0570.md#sym-569515)

Комментарий исходника

```
For subclasses that have their own initialization logic, but protected to not make it default constructible.
```

<a id="sym-579024"></a>

## FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 200 · prototype

```
UE_API bool FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569516)

<a id="sym-579025"></a>

## FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 201 · prototype

```
UE_API bool FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569518)

<a id="sym-579026"></a>

## FPCGAttributeAccessorKeysEntries::InitializeFromMetadata

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 203 · prototype

```
UE_API void FPCGAttributeAccessorKeysEntries::InitializeFromMetadata(const FPCGMetadataDomain * Metadata,bool bAddDefaultValueIfEmpty)
```

[Разбор связанной реализации](symbols-0570.md#sym-569514)

<a id="sym-579027"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 217 · prototype

```
UE_API FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(const TArrayView<FPCGPoint> & InPoints)
```

[Разбор связанной реализации](symbols-0570.md#sym-569520)

<a id="sym-579028"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 218 · prototype

```
UE_API FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(const TArrayView<const FPCGPoint> & InPoints)
```

[Разбор связанной реализации](symbols-0570.md#sym-569521)

<a id="sym-579029"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 220 · prototype

```
UE_API FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0570.md#sym-569522)

<a id="sym-579030"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 221 · prototype

```
UE_API FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(const FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0570.md#sym-569523)

<a id="sym-579031"></a>

## FPCGAttributeAccessorKeysPoints::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 223 · function

```
int32 FPCGAttributeAccessorKeysPoints::GetNum() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает Points.Num()
```

<a id="sym-579032"></a>

## FPCGAttributeAccessorKeysPoints::IsClassSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 225 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::IsClassSupported(const UStruct * InClass) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569524)

<a id="sym-579033"></a>

## FPCGAttributeAccessorKeysPoints::GetKeyIndices

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 228 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetKeyIndices(int32 InStart,int32 InCount,TArray<int32> & OutKeyIndices,bool & bOutContiguous) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569525)

<a id="sym-579034"></a>

## FPCGAttributeAccessorKeysPoints::GetPointKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 230 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetPointKeys(int32 InStart,TArrayView<FPCGPoint * > OutPoints)
```

[Разбор связанной реализации](symbols-0570.md#sym-569526)

<a id="sym-579035"></a>

## FPCGAttributeAccessorKeysPoints::GetPointKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 231 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetPointKeys(int32 InStart,TArrayView<const FPCGPoint * > OutPoints) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569528)

<a id="sym-579036"></a>

## FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 233 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

[Разбор связанной реализации](symbols-0570.md#sym-569530)

<a id="sym-579037"></a>

## FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 234 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569532)

<a id="sym-579038"></a>

## FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 236 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569534)

<a id="sym-579039"></a>

## FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 237 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569536)

<a id="sym-579040"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 250 · prototype

```
UE_API FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(const TArrayView<FPCGPoint> & InPoints,const TArrayView<const int32> & InPointIndices)
```

[Разбор связанной реализации](symbols-0570.md#sym-569538)

<a id="sym-579041"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 251 · prototype

```
UE_API FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(const TArrayView<const FPCGPoint> & InPoints,const TArrayView<const int32> & InPointIndices)
```

[Разбор связанной реализации](symbols-0570.md#sym-569540)

<a id="sym-579042"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 253 · prototype

```
UE_API FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(TArray<FPCGPoint * > InPointPtrs)
```

[Разбор связанной реализации](symbols-0570.md#sym-569542)

<a id="sym-579043"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 254 · prototype

```
UE_API FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(TArray<const FPCGPoint * > InPointPtrs)
```

[Разбор связанной реализации](symbols-0570.md#sym-569543)

<a id="sym-579044"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 256 · prototype

```
UE_API FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(const UPCGBasePointData * InPointData,const TArrayView<const int32> & InPointIndices)
```

[Разбор связанной реализации](symbols-0570.md#sym-569544)

<a id="sym-579045"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 257 · prototype

```
UE_API FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(UPCGBasePointData * InPointData,const TArrayView<const int32> & InPointIndices)
```

[Разбор связанной реализации](symbols-0570.md#sym-569545)

<a id="sym-579046"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 259 · function

```
int32 FPCGAttributeAccessorKeysPointsSubset::GetNum() const
```

AST · строки 259–259

```
259 Возвращает Points.Num() > 0 ? Points.Num() : PointIndices.Num()
```

<a id="sym-579047"></a>

## FPCGAttributeAccessorKeysPointsSubset::IsClassSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 261 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::IsClassSupported(const UStruct * InClass) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569546)

<a id="sym-579048"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetKeyIndices

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 264 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetKeyIndices(int32 InStart,int32 InCount,TArray<int32> & OutKeyIndices,bool & bOutContiguous) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569547)

<a id="sym-579049"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 266 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetPointKeys(int32 InStart,TArrayView<FPCGPoint * > OutPoints)
```

[Разбор связанной реализации](symbols-0570.md#sym-569548)

<a id="sym-579050"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 267 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetPointKeys(int32 InStart,TArrayView<const FPCGPoint * > OutPoints) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569551)

<a id="sym-579051"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 269 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

[Разбор связанной реализации](symbols-0570.md#sym-569554)

<a id="sym-579052"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 270 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569557)

<a id="sym-579053"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 272 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569560)

<a id="sym-579054"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 273 · prototype

```
UE_API bool FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569562)

<a id="sym-579055"></a>

## FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 292 · function

```
FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric(const TArrayView<ObjectType> & InObjects)
```

AST · строки 292–295

```
293 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false) , Objects(InObjects)
295 Пустое тело функции.
```

<a id="sym-579056"></a>

## FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 297 · function

```
FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric(const TArrayView<const ObjectType> & InObjects)
```

AST · строки 297–300

```
298 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Objects(const_cast<ObjectType*>(InObjects.GetData()), InObjects.Num())
300 Пустое тело функции.
```

<a id="sym-579057"></a>

## FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 302 · function

```
FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric(ObjectType & InObject)
```

AST · строки 302–304

```
303 Инициализирует — : FPCGAttributeAccessorKeysGeneric(TArrayView<ObjectType>(&InObject, 1))
304 Пустое тело функции.
```

<a id="sym-579058"></a>

## FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 306 · function

```
FPCGAttributeAccessorKeysGeneric::FPCGAttributeAccessorKeysGeneric(const ObjectType & InObject)
```

AST · строки 306–308

```
307 Инициализирует — : FPCGAttributeAccessorKeysGeneric(TArrayView<const ObjectType>(&InObject, 1))
308 Пустое тело функции.
```

<a id="sym-579059"></a>

## FPCGAttributeAccessorKeysGeneric::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 310 · function

```
int32 FPCGAttributeAccessorKeysGeneric::GetNum() const
```

Возвращает результат Objects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает Objects.Num()
```

<a id="sym-579060"></a>

## FPCGAttributeAccessorKeysGeneric::IsClassSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 312 · function

```
bool FPCGAttributeAccessorKeysGeneric::IsClassSupported(const UStruct * InClass) const
```

AST · строки 312–315

```
314 Возвращает PCGAttributeAccessorKeys::IsClassSupported<ObjectType>(InClass)
```

<a id="sym-579061"></a>

## FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 318 · function

```
bool FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

AST · строки 318–321

```
320 Возвращает PCGAttributeAccessorKeys::GetKeys(Objects, InStart, OutObjects, [](ObjectType& Obj) -> ObjectType* { return &Obj; })
```

<a id="sym-579062"></a>

## FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys::__anon601e8b2e0102

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 320 · function

```
ObjectType * FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys::__anon601e8b2e0102(ObjectType& Obj)
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — []
320 Возвращает &Obj
```

<a id="sym-579063"></a>

## FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 323 · function

```
bool FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

AST · строки 323–326

```
325 Возвращает PCGAttributeAccessorKeys::GetKeys(Objects, InStart, OutObjects, [](const ObjectType& Obj) -> const ObjectType* { return &Obj; })
```

<a id="sym-579064"></a>

## FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys::__anon601e8b2e0202

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 325 · function

```
const ObjectType * FPCGAttributeAccessorKeysGeneric::GetGenericObjectKeys::__anon601e8b2e0202(const ObjectType& Obj)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — []
325 Возвращает &Obj
```

<a id="sym-579065"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::FPCGAttributeAccessorKeysSingleObjectPtr

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 345 · function

```
FPCGAttributeAccessorKeysSingleObjectPtr::FPCGAttributeAccessorKeysSingleObjectPtr()
```

AST · строки 345–348

```
346 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Ptr(nullptr)
348 Пустое тело функции.
```

<a id="sym-579066"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::FPCGAttributeAccessorKeysSingleObjectPtr

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 350 · function

```
FPCGAttributeAccessorKeysSingleObjectPtr::FPCGAttributeAccessorKeysSingleObjectPtr(ObjectType * InPtr)
```

AST · строки 350–353

```
351 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false) , Ptr(InPtr)
353 Пустое тело функции.
```

<a id="sym-579067"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::FPCGAttributeAccessorKeysSingleObjectPtr

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 355 · function

```
FPCGAttributeAccessorKeysSingleObjectPtr::FPCGAttributeAccessorKeysSingleObjectPtr(const ObjectType * InPtr)
```

AST · строки 355–358

```
356 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Ptr(const_cast<ObjectType*>(InPtr))
358 Пустое тело функции.
```

<a id="sym-579068"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 360 · function

```
int32 FPCGAttributeAccessorKeysSingleObjectPtr::GetNum() const
```

AST · строки 360–360

```
360 Возвращает 1
```

<a id="sym-579069"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::IsClassSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 362 · function

```
bool FPCGAttributeAccessorKeysSingleObjectPtr::IsClassSupported(const UStruct * InClass) const
```

AST · строки 362–365

```
364 Возвращает PCGAttributeAccessorKeys::IsClassSupported<ObjectType>(InClass)
```

<a id="sym-579070"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 368 · function

```
bool FPCGAttributeAccessorKeysSingleObjectPtr::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

AST · строки 368–381

```
370 Если (Ptr == nullptr)
372   Возвращает false
375 Цикл — for (int32 i = 0; i < OutObjects.Num(); ++i)
377   Записывает в OutObjects[i] значение Ptr
380 Возвращает true
```

<a id="sym-579071"></a>

## FPCGAttributeAccessorKeysSingleObjectPtr::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 383 · function

```
bool FPCGAttributeAccessorKeysSingleObjectPtr::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

AST · строки 383–396

```
385 Если (Ptr == nullptr)
387   Возвращает false
390 Цикл — for (int32 i = 0; i < OutObjects.Num(); ++i)
392   Записывает в OutObjects[i] значение Ptr
395 Возвращает true
```

<a id="sym-579072"></a>

## FPCGAttributeAccessorKeysGenericPtrs::FPCGAttributeAccessorKeysGenericPtrs

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 412 · function

```
FPCGAttributeAccessorKeysGenericPtrs::FPCGAttributeAccessorKeysGenericPtrs(const TArrayView<void * > & InPtrs)
```

AST · строки 412–415

```
413 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false) , Ptrs(InPtrs)
415 Пустое тело функции.
```

<a id="sym-579073"></a>

## FPCGAttributeAccessorKeysGenericPtrs::FPCGAttributeAccessorKeysGenericPtrs

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 417 · function

```
FPCGAttributeAccessorKeysGenericPtrs::FPCGAttributeAccessorKeysGenericPtrs(const TArrayView<const void * > & InPtrs)
```

AST · строки 417–420

```
418 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Ptrs(const_cast<void**>(InPtrs.GetData()), InPtrs.Num())
420 Пустое тело функции.
```

<a id="sym-579074"></a>

## FPCGAttributeAccessorKeysGenericPtrs::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 422 · function

```
int32 FPCGAttributeAccessorKeysGenericPtrs::GetNum() const
```

Возвращает результат Ptrs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает Ptrs.Num()
```

<a id="sym-579075"></a>

## FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 425 · function

```
bool FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

AST · строки 425–428

```
427 Возвращает PCGAttributeAccessorKeys::GetKeys(Ptrs, InStart, OutObjects, [](void* Ptr) -> void* { return Ptr; })
```

<a id="sym-579076"></a>

## FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys::__anon601e8b2e0302

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 427 · function

```
void * FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys::__anon601e8b2e0302(void* Ptr)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — []
427 Возвращает Ptr
```

<a id="sym-579077"></a>

## FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 430 · function

```
bool FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

AST · строки 430–433

```
432 Возвращает PCGAttributeAccessorKeys::GetKeys(Ptrs, InStart, OutObjects, [](const void* Ptr) -> const void* { return Ptr; })
```

<a id="sym-579078"></a>

## FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys::__anon601e8b2e0402

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 432 · function

```
const void * FPCGAttributeAccessorKeysGenericPtrs::GetGenericObjectKeys::__anon601e8b2e0402(const void* Ptr)
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — []
432 Возвращает Ptr
```

<a id="sym-579079"></a>

## FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 446 · prototype

```
FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData()
```

[Разбор связанной реализации](symbols-0570.md#sym-569564)

<a id="sym-579080"></a>

## FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 447 · prototype

```
FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData(PolyLineType * InPtr,bool bInGlobalData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569565)

<a id="sym-579081"></a>

## FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 448 · prototype

```
FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData(const PolyLineType * InPtr,bool bInGlobalData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569566)

<a id="sym-579082"></a>

## FPCGAttributeAccessorKeysPolyLineData::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 450 · prototype

```
int32 FPCGAttributeAccessorKeysPolyLineData::GetNum() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569567)

<a id="sym-579083"></a>

## FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 469 · prototype

```
FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries(const PolyLineType * InPolyLineData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569568)

<a id="sym-579084"></a>

## FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 470 · prototype

```
FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries(PolyLineType * InPolyLineData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569569)

<a id="sym-579085"></a>

## FPCGAttributeAccessorKeysPolyLineDataEntries::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 472 · prototype

```
int32 FPCGAttributeAccessorKeysPolyLineDataEntries::GetNum() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569570)

<a id="sym-579086"></a>

## IPCGAttributeAccessorKeys::GetKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 485 · function

```
bool IPCGAttributeAccessorKeys::GetKeys(int32 InStart,TArrayView<ObjectType * > OutKeys)
```

AST · строки 485–510

```
487 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGAttributeAccessorKeys::GetKeys)
489 Если (bIsReadOnly)
491   Возвращает false
494 Если (std::is_same_v<ObjectType, FPCGPoint>)
496   Возвращает GetPointKeys(InStart, OutKeys)
498 Иначе
498   Если (std::is_same_v<ObjectType, PCGMetadataEntryKey>)
500     Возвращает GetMetadataEntryKeys(InStart, OutKeys)
502   Иначе
502     Если (std::is_same_v<ObjectType, void>)
504       Возвращает GetGenericObjectKeys(InStart, OutKeys)
506     Иначе
508       Возвращает false
```

<a id="sym-579087"></a>

## IPCGAttributeAccessorKeys::GetKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 513 · function

```
bool IPCGAttributeAccessorKeys::GetKeys(int32 InStart,TArrayView<const ObjectType * > OutKeys) const
```

AST · строки 513–533

```
515 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGAttributeAccessorKeys::GetKeys)
517 Если (std::is_same_v<ObjectType, FPCGPoint>)
519   Возвращает GetPointKeys(InStart, OutKeys)
521 Иначе
521   Если (std::is_same_v<ObjectType, PCGMetadataEntryKey>)
523     Возвращает GetMetadataEntryKeys(InStart, OutKeys)
525   Иначе
525     Если (std::is_same_v<ObjectType, void>)
527       Возвращает GetGenericObjectKeys(InStart, OutKeys)
529     Иначе
531       Возвращает false
```

<a id="sym-579088"></a>

## PCGAttributeExtractor::CreateVectorExtractor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeExtractor.h, строка 82 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateVectorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569575)

Комментарий исходника

```
Only instantiated for FVector2D, FVector, FVector4 and FQuat
```

<a id="sym-579089"></a>

## PCGAttributeExtractor::CreateRotatorExtractor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeExtractor.h, строка 84 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateRotatorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569588)

<a id="sym-579090"></a>

## PCGAttributeExtractor::CreateQuatExtractor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeExtractor.h, строка 85 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateQuatExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569600)

<a id="sym-579091"></a>

## PCGAttributeExtractor::CreateTransformExtractor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeExtractor.h, строка 87 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateTransformExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569612)

<a id="sym-579092"></a>

## PCGAttributeExtractor::CreateStringExtractor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeExtractor.h, строка 90 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateStringExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569619)

<a id="sym-579093"></a>

## FPCGCustomPointAccessor::FPCGCustomPointAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 22 · function

```
FPCGCustomPointAccessor::FPCGCustomPointAccessor(const FPCGPoint::PointCustomPropertyGetter & InGetter,const FPCGPoint::PointCustomPropertySetter & InSetter)
```

AST · строки 22–26

```
23 Инициализирует — : Super(/*bInReadOnly=*/ false) , Getter(InGetter) , Setter(InSetter)
26 Пустое тело функции.
```

<a id="sym-579094"></a>

## FPCGCustomPointAccessor::FPCGCustomPointAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 28 · function

```
FPCGCustomPointAccessor::FPCGCustomPointAccessor(const FPCGPoint::PointCustomPropertyGetter & InGetter)
```

AST · строки 28–31

```
29 Инициализирует — : Super(/*bInReadOnly=*/ true) , Getter(InGetter)
31 Пустое тело функции.
```

<a id="sym-579095"></a>

## FPCGCustomPointAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 33 · function

```
bool FPCGCustomPointAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 33–49

```
35 Объявляет — TArray<const FPCGPoint*> PointKeys;
36 Вызывает PointKeys.SetNum(OutValues.Num())
37 Объявляет — TArrayView<const FPCGPoint*> PointKeysView(PointKeys);
38 Если (!Keys.GetKeys(Index, PointKeysView))
40   Возвращает false
43 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
45   Вызывает Getter(*PointKeys[i], &OutValues[i])
48 Возвращает true
```

<a id="sym-579096"></a>

## FPCGCustomPointAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 51 · function

```
bool FPCGCustomPointAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 51–67

```
53 Объявляет — TArray<FPCGPoint*> PointKeys;
54 Вызывает PointKeys.SetNum(InValues.Num())
55 Объявляет — TArrayView<FPCGPoint*> PointKeysView(PointKeys);
56 Если (!Keys.GetKeys(Index, PointKeysView))
58   Возвращает false
61 Цикл — for (int32 i = 0; i < InValues.Num(); ++i)
63   Вызывает Setter(*PointKeys[i], &InValues[i])
66 Возвращает true
```

<a id="sym-579097"></a>

## FPCGConstantValueAccessor::FPCGConstantValueAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 85 · function

```
FPCGConstantValueAccessor::FPCGConstantValueAccessor(const T & InValue)
```

AST · строки 85–88

```
86 Инициализирует — : Super(/*bInReadOnly=*/ true) , Value(InValue)
88 Пустое тело функции.
```

<a id="sym-579098"></a>

## FPCGConstantValueAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 90 · function

```
bool FPCGConstantValueAccessor::GetRangeImpl(TArrayView<T> OutValues,int32,const IPCGAttributeAccessorKeys &) const
```

AST · строки 90–98

```
92 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
94   Записывает в OutValues[i] значение Value
97 Возвращает true
```

<a id="sym-579099"></a>

## FPCGConstantValueAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 100 · function

```
bool FPCGConstantValueAccessor::SetRangeImpl(TArrayView<const T>,int32,IPCGAttributeAccessorKeys &,EPCGAttributeAccessorFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-579100"></a>

## FPCGChainAccessor::FPCGChainAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 124 · function

```
FPCGChainAccessor::FPCGChainAccessor(TUniquePtr<IPCGAttributeAccessor> InAccessor,const ChainGetter & InGetter)
```

AST · строки 124–131

```
125 Инициализирует — : Super(/*bInReadOnly=*/ true) , Accessor(std::move(InAccessor)) , Getter(InGetter) , Setter()
130 Вызывает check(Accessor)
```

<a id="sym-579101"></a>

## FPCGChainAccessor::FPCGChainAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 133 · function

```
FPCGChainAccessor::FPCGChainAccessor(TUniquePtr<IPCGAttributeAccessor> InAccessor,const ChainGetter & InGetter,const ChainSetter & InSetter)
```

AST · строки 133–140

```
134 Инициализирует — : Super(/*bInReadOnly=*/ !InAccessor || InAccessor->IsReadOnly()) , Accessor(std::move(InAccessor)) , Getter(InGetter) , Setter(InSetter)
139 Вызывает check(Accessor)
```

<a id="sym-579102"></a>

## FPCGChainAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 142 · function

```
bool FPCGChainAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 142–165

```
144 Объявляет — TArray<U> TempValues;
145 Если (std::is_trivially_copyable_v<U>)
147   Вызывает TempValues.SetNumUninitialized(OutValues.Num())
149 Иначе
151   Вызывает TempValues.SetNum(OutValues.Num())
154 Если (!Accessor->GetRange<U>(TempValues, Index, Keys))
156   Возвращает false
159 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
161   Записывает в OutValues[i] значение Getter(TempValues[i])
164 Возвращает true
```

<a id="sym-579103"></a>

## FPCGChainAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 167 · function

```
bool FPCGChainAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 167–190

```
169 Объявляет — TArray<U> TempValues;
170 Если (std::is_trivially_copyable_v<U>)
172   Вызывает TempValues.SetNumUninitialized(InValues.Num())
174 Иначе
176   Вызывает TempValues.SetNum(InValues.Num())
179 Если (!Accessor->GetRange<U>(TempValues, Index, Keys))
181   Возвращает false
184 Цикл — for (int32 i = 0; i < InValues.Num(); ++i)
186   Вызывает Setter(TempValues[i], InValues[i])
189 Возвращает Accessor->SetRange<U>(TempValues, Index, Keys, Flags)
```

<a id="sym-579104"></a>

## FPCGIndexAccessor::FPCGIndexAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 208 · function

```
FPCGIndexAccessor::FPCGIndexAccessor()
```

AST · строки 208–210

```
209 Инициализирует — : Super(/*bInReadOnly=*/ true)
210 Пустое тело функции.
```

<a id="sym-579105"></a>

## FPCGIndexAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 212 · function

```
bool FPCGIndexAccessor::GetRangeImpl(TArrayView<int32> OutValues,int32 Index,const IPCGAttributeAccessorKeys & InKeys) const
```

AST · строки 212–227

```
214 Объявляет — const int32 NumKeys = InKeys.GetNum();
215 Объявляет — int32 Counter = Index;
217 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
219   Записывает в OutValues[i] значение Counter++
220   Если (Counter >= NumKeys)
222     Записывает в Counter значение 0
226 Возвращает true
```

<a id="sym-579106"></a>

## FPCGIndexAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 229 · function

```
bool FPCGIndexAccessor::SetRangeImpl(TArrayView<const int32>,int32,IPCGAttributeAccessorKeys &,EPCGAttributeAccessorFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–232

```
231 Возвращает false
```

<a id="sym-579107"></a>

## FPCGAttributeAccessorKeysPointIndices::FPCGAttributeAccessorKeysPointIndices

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 238 · function

```
FPCGAttributeAccessorKeysPointIndices::FPCGAttributeAccessorKeysPointIndices(UPCGBasePointData * InPointData,bool bAllocateMetadataEntries=false)
```

AST · строки 238–246

```
239 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/false) , PointData(InPointData)
244 Записывает в MetadataEntryKeys значение PointData->GetMetadataEntryValueRange(bAllocateMetadataEntries)
245 Записывает в ConstMetadataEntryKeys значение PointData->GetConstMetadataEntryValueRange()
```

<a id="sym-579108"></a>

## FPCGAttributeAccessorKeysPointIndices::FPCGAttributeAccessorKeysPointIndices

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 248 · function

```
FPCGAttributeAccessorKeysPointIndices::FPCGAttributeAccessorKeysPointIndices(const UPCGBasePointData * InPointData)
```

AST · строки 248–253

```
249 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/true) , PointData(const_cast<UPCGBasePointData*>(InPointData))
252 Записывает в ConstMetadataEntryKeys значение PointData->GetConstMetadataEntryValueRange()
```

<a id="sym-579109"></a>

## FPCGAttributeAccessorKeysPointIndices::GetKeyIndices

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 255 · function

```
bool FPCGAttributeAccessorKeysPointIndices::GetKeyIndices(int32 InStart,int32 InCount,TArray<int32> & OutKeyIndices,bool & bOutContiguous) const
```

AST · строки 255–276

```
257 Если (PointData->GetNumPoints() == 0)
259   Возвращает false
263 Если (InStart + InCount <= PointData->GetNumPoints())
265   Записывает в bOutContiguous значение true
266   Возвращает true
269 Вызывает OutKeyIndices.SetNumUninitialized(InCount)
270 Цикл — for (int32 Index = 0; Index < InCount; ++Index)
272   Записывает в OutKeyIndices[Index] значение (InStart + Index) % PointData->GetNumPoints()
275 Возвращает true
```

<a id="sym-579110"></a>

## FPCGAttributeAccessorKeysPointIndices::GetNum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 278 · function

```
int32 FPCGAttributeAccessorKeysPointIndices::GetNum() const
```

AST · строки 278–281

```
280 Возвращает PointData ? PointData->GetNumPoints() : 0
```

<a id="sym-579111"></a>

## FPCGAttributeAccessorKeysPointIndices::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 284 · function

```
bool FPCGAttributeAccessorKeysPointIndices::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

AST · строки 284–300

```
286 Если (!PointData || PointData->GetNumPoints() == 0)
288   Возвращает false
291 Вызывает check(!MetadataEntryKeys.IsEmpty())
293 Цикл — for (int32 Index = 0; Index < OutEntryKeys.Num(); ++Index)
295   Объявляет — int32 EntryIndex = (InStart + Index) % MetadataEntryKeys.Num();
296   Записывает в OutEntryKeys[Index] значение &MetadataEntryKeys[EntryIndex]
299 Возвращает true
```

<a id="sym-579112"></a>

## FPCGAttributeAccessorKeysPointIndices::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 302 · function

```
bool FPCGAttributeAccessorKeysPointIndices::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

AST · строки 302–318

```
304 Если (!PointData || PointData->GetNumPoints() == 0)
306   Возвращает false
309 Вызывает check(!ConstMetadataEntryKeys.IsEmpty())
311 Цикл — for (int32 Index = 0; Index < OutEntryKeys.Num(); ++Index)
313   Объявляет — int32 EntryIndex = (InStart + Index) % ConstMetadataEntryKeys.Num();
314   Записывает в OutEntryKeys[Index] значение &ConstMetadataEntryKeys[EntryIndex]
317 Возвращает true
```

<a id="sym-579113"></a>

## PCGCustomAccessor::GetRange

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 329 · function

```
bool PCGCustomAccessor::GetRange(TArrayView<T> OutValues,int32 StartIndex,const IPCGAttributeAccessorKeys & Keys,const auto & Range)
```

AST · строки 329–354

```
331 Объявляет — TArray<int32> KeyIndices;
332 Объявляет — bool bContiguous = false;
333 Если (!Keys.GetKeyIndices(StartIndex, OutValues.Num(), KeyIndices, bContiguous))
335   Возвращает false
338 Если (bContiguous)
340   Цикл — for (int32 OutIndex = 0; OutIndex < OutValues.Num(); ++OutIndex)
342     Записывает в OutValues[OutIndex] значение static_cast<T>(Range[StartIndex + OutIndex])
345 Иначе
347   Цикл — for (int32 OutIndex = 0; OutIndex < OutValues.Num(); ++OutIndex)
349     Записывает в OutValues[OutIndex] значение static_cast<T>(Range[KeyIndices[OutIndex]])
353 Возвращает true
```

<a id="sym-579114"></a>

## FPCGNativePointPropertyConstAccessor::FPCGNativePointPropertyConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 364 · function

```
FPCGNativePointPropertyConstAccessor::FPCGNativePointPropertyConstAccessor(const UPCGBasePointData * InPointData,EPCGPointNativeProperties InNativeProperty)
```

AST · строки 364–368

```
365 Инициализирует — : Super(/*bReadOnly=*/true)
367 Записывает в ValueRange значение InPointData->GetConstValueRange<R>(InNativeProperty)
```

<a id="sym-579115"></a>

## FPCGNativePointPropertyConstAccessor::FPCGNativePointPropertyConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 370 · function

```
FPCGNativePointPropertyConstAccessor::FPCGNativePointPropertyConstAccessor(UPCGBasePointData * InPointData,EPCGPointNativeProperties InNativeProperty)
```

AST · строки 370–374

```
371 Инициализирует — : Super(/*bReadOnly=*/true)
373 Записывает в ValueRange значение InPointData->GetConstValueRange<R>(InNativeProperty)
```

<a id="sym-579116"></a>

## FPCGNativePointPropertyConstAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 376 · function

```
bool FPCGNativePointPropertyConstAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 StartIndex,const IPCGAttributeAccessorKeys & Keys) const
```

Возвращает результат PCGCustomAccessor::GetRange с аргументами OutValues, StartIndex, Keys, ValueRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает PCGCustomAccessor::GetRange(OutValues, StartIndex, Keys, ValueRange)
```

<a id="sym-579117"></a>

## FPCGNativePointPropertyConstAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 381 · function

```
bool FPCGNativePointPropertyConstAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 StartIndex,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 381–384

```
383 Возвращает false
```

<a id="sym-579118"></a>

## FPCGNativePointPropertyAccessor::FPCGNativePointPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 397 · function

```
FPCGNativePointPropertyAccessor::FPCGNativePointPropertyAccessor(const UPCGBasePointData * InPointData,EPCGPointNativeProperties InNativeProperty)
```

AST · строки 397–401

```
398 Инициализирует — : Super(/*bReadOnly=*/false)
400 Записывает в ValueRange значение const_cast<UPCGBasePointData*>(InPointData)->GetValueRange<R>(InNativeProperty, /*bAllocate=*/ true)
```

<a id="sym-579119"></a>

## FPCGNativePointPropertyAccessor::FPCGNativePointPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 403 · function

```
FPCGNativePointPropertyAccessor::FPCGNativePointPropertyAccessor(UPCGBasePointData * InPointData,EPCGPointNativeProperties InNativeProperty)
```

AST · строки 403–407

```
404 Инициализирует — : Super(/*bReadOnly=*/false)
406 Записывает в ValueRange значение InPointData->GetValueRange<R>(InNativeProperty, /*bAllocate=*/true)
```

<a id="sym-579120"></a>

## FPCGNativePointPropertyAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 409 · function

```
bool FPCGNativePointPropertyAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 StartIndex,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 409–412

```
411 Возвращает PCGCustomAccessor::GetRange<T>(OutValues, StartIndex, Keys, ValueRange)
```

<a id="sym-579121"></a>

## FPCGNativePointPropertyAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 414 · function

```
bool FPCGNativePointPropertyAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 StartIndex,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 414–444

```
416 Если (Keys.IsReadOnly())
418   Возвращает false
421 Объявляет — TArray<int32> KeyIndices;
422 Объявляет — bool bContiguous = false;
423 Если (!Keys.GetKeyIndices(StartIndex, InValues.Num(), KeyIndices, bContiguous))
425   Возвращает false
428 Если (bContiguous)
430   Цикл — for (int32 InIndex = 0; InIndex < InValues.Num(); ++InIndex)
432     Записывает в ValueRange[StartIndex + InIndex] значение (R)InValues[InIndex]
435 Иначе
437   Цикл — for (int32 InIndex = 0; InIndex < InValues.Num(); ++InIndex)
439     Записывает в ValueRange[KeyIndices[InIndex]] значение (R)InValues[InIndex]
443 Возвращает true
```

<a id="sym-579122"></a>

## FPCGNativePointPropertyEnumConstAccessor::FPCGNativePointPropertyEnumConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 458 · function

```
FPCGNativePointPropertyEnumConstAccessor::FPCGNativePointPropertyEnumConstAccessor(const UPCGBasePointData * InPointData)
```

AST · строки 458–462

```
459 Инициализирует — : Super(/*bReadOnly=*/true)
461 Записывает в ValueRange значение InPointData->GetConstValueRange<Property>()
```

<a id="sym-579123"></a>

## FPCGNativePointPropertyEnumConstAccessor::FPCGNativePointPropertyEnumConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 464 · function

```
FPCGNativePointPropertyEnumConstAccessor::FPCGNativePointPropertyEnumConstAccessor(UPCGBasePointData * InPointData)
```

AST · строки 464–468

```
465 Инициализирует — : Super(/*bReadOnly=*/true)
467 Записывает в ValueRange значение InPointData->GetConstValueRange<Property>()
```

<a id="sym-579124"></a>

## FPCGNativePointPropertyEnumConstAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 470 · function

```
bool FPCGNativePointPropertyEnumConstAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 StartIndex,const IPCGAttributeAccessorKeys & Keys) const
```

Возвращает результат PCGCustomAccessor::GetRange с аргументами OutValues, StartIndex, Keys, ValueRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает PCGCustomAccessor::GetRange(OutValues, StartIndex, Keys, ValueRange)
```

<a id="sym-579125"></a>

## FPCGNativePointPropertyEnumConstAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 475 · function

```
bool FPCGNativePointPropertyEnumConstAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 StartIndex,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 475–478

```
477 Возвращает false
```

<a id="sym-579126"></a>

## FPCGNativePointPropertyEnumAccessor::FPCGNativePointPropertyEnumAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 492 · function

```
FPCGNativePointPropertyEnumAccessor::FPCGNativePointPropertyEnumAccessor(const UPCGBasePointData * InPointData)
```

AST · строки 492–496

```
493 Инициализирует — : Super(/*bReadOnly=*/false)
495 Записывает в ValueRange значение const_cast<UPCGBasePointData*>(InPointData)->GetValueRange<Property>(/*bAllocate=*/ true)
```

<a id="sym-579127"></a>

## FPCGNativePointPropertyEnumAccessor::FPCGNativePointPropertyEnumAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 498 · function

```
FPCGNativePointPropertyEnumAccessor::FPCGNativePointPropertyEnumAccessor(UPCGBasePointData * InPointData)
```

AST · строки 498–502

```
499 Инициализирует — : Super(/*bReadOnly=*/false)
501 Записывает в ValueRange значение InPointData->GetValueRange<Property>(/*bAllocate=*/true)
```

<a id="sym-579128"></a>

## FPCGNativePointPropertyEnumAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 504 · function

```
bool FPCGNativePointPropertyEnumAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 StartIndex,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 504–507

```
506 Возвращает PCGCustomAccessor::GetRange<Type>(OutValues, StartIndex, Keys, ValueRange)
```

<a id="sym-579129"></a>

## FPCGNativePointPropertyEnumAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 509 · function

```
bool FPCGNativePointPropertyEnumAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 StartIndex,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 509–539

```
511 Если (Keys.IsReadOnly())
513   Возвращает false
516 Объявляет — TArray<int32> KeyIndices;
517 Объявляет — bool bContiguous = false;
518 Если (!Keys.GetKeyIndices(StartIndex, InValues.Num(), KeyIndices, bContiguous))
520   Возвращает false
523 Если (bContiguous)
525   Цикл — for (int32 InIndex = 0; InIndex < InValues.Num(); ++InIndex)
527     Записывает в ValueRange[StartIndex + InIndex] значение (PropertyType)InValues[InIndex]
530 Иначе
532   Цикл — for (int32 InIndex = 0; InIndex < InValues.Num(); ++InIndex)
534     Записывает в ValueRange[KeyIndices[InIndex]] значение (PropertyType)InValues[InIndex]
538 Возвращает true
```

<a id="sym-579130"></a>

## FPCGCustomPointPropertyAccessor::FPCGCustomPointPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 558 · function

```
FPCGCustomPointPropertyAccessor::FPCGCustomPointPropertyAccessor(const UPCGBasePointData * InPointData,const FPointCustomPropertyGetter<T,Args...> & InGetter,const FPointCustomPropertySetter<T,Args...> & InSetter,Args &&...InValueRanges)
```

AST · строки 558–565

```
559 Инициализирует — : Super(/*bInReadOnly=*/ false) , PointData(const_cast<UPCGBasePointData*>(InPointData)) , Getter(InGetter) , Setter(InSetter) , ValueRanges(std::forward<Args>(InValueRanges)...)
564 Пустое тело функции.
```

<a id="sym-579131"></a>

## FPCGCustomPointPropertyAccessor::FPCGCustomPointPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 567 · function

```
FPCGCustomPointPropertyAccessor::FPCGCustomPointPropertyAccessor(const UPCGBasePointData * InPointData,const FPointCustomPropertyGetter<T,Args...> & InGetter,Args &&...InValueRanges)
```

AST · строки 567–573

```
568 Инициализирует — : Super(/*bInReadOnly=*/ true) , PointData(const_cast<UPCGBasePointData*>(InPointData)) , Getter(InGetter) , ValueRanges(std::forward<Args>(InValueRanges)...)
572 Пустое тело функции.
```

<a id="sym-579132"></a>

## FPCGCustomPointPropertyAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 575 · function

```
bool FPCGCustomPointPropertyAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 StartIndex,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 575–600

```
577 Объявляет — TArray<int32> KeyIndices;
578 Объявляет — bool bContiguous = false;
579 Если (!Keys.GetKeyIndices(StartIndex, OutValues.Num(), KeyIndices, bContiguous))
581   Возвращает false
584 Если (bContiguous)
586   Цикл — for (int32 OutIndex = 0; OutIndex < OutValues.Num(); ++OutIndex)
588     Вызывает ValueRanges.ApplyAfter(Getter, StartIndex + OutIndex, OutValues[OutIndex])
591 Иначе
593   Цикл — for (int32 OutIndex = 0; OutIndex < OutValues.Num(); ++OutIndex)
595     Вызывает ValueRanges.ApplyAfter(Getter, KeyIndices[OutIndex], OutValues[OutIndex])
599 Возвращает true
```

<a id="sym-579133"></a>

## FPCGCustomPointPropertyAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGCustomAccessor.h, строка 602 · function

```
bool FPCGCustomPointPropertyAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 StartIndex,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 602–632

```
604 Если (Keys.IsReadOnly())
606   Возвращает false
609 Объявляет — TArray<int32> KeyIndices;
610 Объявляет — bool bContiguous = false;
611 Если (!Keys.GetKeyIndices(StartIndex, InValues.Num(), KeyIndices, bContiguous))
613   Возвращает false
616 Если (bContiguous)
618   Цикл — for (int32 InIndex = 0; InIndex < InValues.Num(); ++InIndex)
620     Вызывает ValueRanges.ApplyAfter(Setter, StartIndex + InIndex, InValues[InIndex])
623 Иначе
625   Цикл — for (int32 InIndex = 0; InIndex < InValues.Num(); ++InIndex)
627     Вызывает ValueRanges.ApplyAfter(Setter, KeyIndices[InIndex], InValues[InIndex])
631 Возвращает true
```

<a id="sym-579134"></a>

## FPCGPolygon2DVerticesAccessor::FPCGPolygon2DVerticesAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPolygon2DAccessor.h, строка 21 · function

```
FPCGPolygon2DVerticesAccessor::FPCGPolygon2DVerticesAccessor(bool bIsReadOnly)
```

AST · строки 21–24

```
22 Инициализирует — : Super(bIsReadOnly)
23 Пустое тело функции.
```

<a id="sym-579135"></a>

## FPCGPolygon2DVerticesAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPolygon2DAccessor.h, строка 26 · function

```
bool FPCGPolygon2DVerticesAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 26–107

```
28 Объявляет — const void* ContainerKeys = nullptr;
29 Объявляет — TArrayView<const void*> ContainerKeysView(&ContainerKeys, 1);
30 Если (!Keys.GetKeys(Index, ContainerKeysView))
32   Возвращает false
37 Если (!ensure(Keys.IsClassSupported(UPCGPolygon2DData::StaticClass())))
39   Возвращает false
42 Объявляет — const UPCGPolygon2DData* Data = static_cast<const UPCGPolygon2DData*>(ContainerKeys);
43 Объявляет — const FTransform& Transform = Data->GetTransform();
44 Объявляет — const UE::Geometry::FGeneralPolygon2d& Polygon = Data->GetPolygon();
45 Объявляет — const TMap<int, TPair<int, int>>& SegmentIndexToSegmentAndHoleIndices = Data->GetSegmentIndexToSegmentAndHoleIndices();
47 Объявляет — const int32 NumPoints = SegmentIndexToSegmentAndHoleIndices.Num();
48 Если (NumPoints == 0)
50   Возвращает false
53 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
55   Объявляет — const int32 CurrIndex = (Index + i) % NumPoints;
56   Объявляет — auto [SegmentIndex, HoleIndex] = SegmentIndexToSegmentAndHoleIndices[CurrIndex];
58   Если (Target == EPCGPolygon2DProperties::Position)
60     Операция — static_assert(std::is_same_v<Type, FVector>);
61     Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentIndex, HoleIndex);
62     Записывает в OutValues[i] значение Transform.TransformPosition(FVector(Segment.StartPoint(), 0.0))
64   Иначе
64     Если (Target == EPCGPolygon2DProperties::Rotation)
66       Операция — static_assert(std::is_same_v<Type, FQuat>);
68       Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentIndex, HoleIndex);
69       Записывает в OutValues[i] значение Transform.TransformRotation(FRotationMatrix::MakeFromXZ(FVector(Segment.Direction, 0.0), FVector::UpVector).ToQuat())
71     Иначе
71       Если (Target == EPCGPolygon2DProperties::SegmentIndex)
73         Операция — static_assert(std::is_same_v<Type, int32>);
74         Записывает в OutValues[i] значение SegmentIndex
76       Иначе
76         Если (Target == EPCGPolygon2DProperties::HoleIndex)
78           Операция — static_assert(std::is_same_v<Type, int32>);
79           Записывает в OutValues[i] значение HoleIndex
81         Иначе
81           Если (Target == EPCGPolygon2DProperties::SegmentLength)
83             Операция — static_assert(std::is_same_v<Type, double>);
84             Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentIndex, HoleIndex);
85             Записывает в OutValues[i] значение Segment.Length()
87           Иначе
87             Если (Target == EPCGPolygon2DProperties::LocalPosition)
89               Операция — static_assert(std::is_same_v<Type, FVector2d>);
90               Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentIndex, HoleIndex);
91               Записывает в OutValues[i] значение Segment.StartPoint()
93             Иначе
93               Если (Target == EPCGPolygon2DProperties::LocalRotation)
95                 Операция — static_assert(std::is_same_v<Type, FQuat>);
96                 Объявляет — const UE::Geometry::FSegment2d Segment = Polygon.Segment(SegmentIndex, HoleIndex);
97                 Записывает в OutValues[i] значение FRotationMatrix::MakeFromXZ(FVector(Segment.Direction, 0.0), FVector::UpVector).ToQuat()
99               Иначе
102                 Операция — static_assert(!std::is_same_v<Type, Type>);
106 Возвращает true
```

<a id="sym-579136"></a>

## FPCGPolygon2DVerticesAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPolygon2DAccessor.h, строка 109 · function

```
bool FPCGPolygon2DVerticesAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 109–173

```
111 Объявляет — void* ContainerKeys = nullptr;
112 Объявляет — TArrayView<void*> ContainerKeysView(&ContainerKeys, 1);
113 Если (!Keys.GetKeys(Index, ContainerKeysView))
115   Возвращает false
120 Если (!ensure(Keys.IsClassSupported(UPCGPolygon2DData::StaticClass())))
122   Возвращает false
125 Объявляет — UPCGPolygon2DData* Data = static_cast<UPCGPolygon2DData*>(ContainerKeys);
126 Объявляет — const FTransform& Transform = Data->GetTransform();
127 Объявляет — const TMap<int, TPair<int, int>>& SegmentIndexToSegmentAndHoleIndices = Data->GetSegmentIndexToSegmentAndHoleIndices();
129 Объявляет — const int32 NumPoints = SegmentIndexToSegmentAndHoleIndices.Num();
130 Если (NumPoints == 0)
132   Возвращает false
135 Если (Target != EPCGPolygon2DProperties::Position && Target != EPCGPolygon2DProperties::LocalPosition)
137   Возвращает false
139 Иначе
141   Объявляет — FTransform InverseTransform;
143   Если (Target == EPCGPolygon2DProperties::Position)
145     Записывает в InverseTransform значение Transform.Inverse()
148   Цикл — for (int i = 0; i < InValues.Num(); ++i)
150     Объявляет — const int32 CurrIndex = (Index + i) % NumPoints;
151     Объявляет — auto [SegmentIndex, HoleIndex] = SegmentIndexToSegmentAndHoleIndices[CurrIndex];
153     Если (Target == EPCGPolygon2DProperties::Position)
155       Операция — static_assert(std::is_same_v<Type, FVector3d>);
156       Объявляет — FVector LocalPosition = InverseTransform.TransformPosition(InValues[i]);
157       Вызывает Data->UpdateVertexInPlace(FVector2d(LocalPosition.X, LocalPosition.Y), HoleIndex, SegmentIndex)
159     Иначе
159       Если (Target == EPCGPolygon2DProperties::LocalPosition)
161         Операция — static_assert(std::is_same_v<Type, FVector2d>);
162         Вызывает Data->UpdateVertexInPlace(InValues[i], HoleIndex, SegmentIndex)
164       Иначе
167         Операция — static_assert(!std::is_same_v<Type, Type>);
171   Возвращает true
```

<a id="sym-579137"></a>

## FPCGPolygon2DDataAccessor::FPCGPolygon2DDataAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPolygon2DAccessor.h, строка 186 · function

```
FPCGPolygon2DDataAccessor::FPCGPolygon2DDataAccessor(bool bIsReadOnly)
```

AST · строки 186–189

```
187 Инициализирует — : Super(bIsReadOnly)
188 Пустое тело функции.
```

<a id="sym-579138"></a>

## FPCGPolygon2DDataAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPolygon2DAccessor.h, строка 191 · function

```
bool FPCGPolygon2DDataAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 191–284

```
193 Объявляет — const void* ContainerKeys = nullptr;
194 Объявляет — TArrayView<const void*> ContainerKeysView(&ContainerKeys, 1);
195 Если (!Keys.GetKeys(Index, ContainerKeysView))
197   Возвращает false
202 Если (!ensure(Keys.IsClassSupported(UPCGPolygon2DData::StaticClass())))
204   Возвращает false
207 Объявляет — const UPCGPolygon2DData* Data = static_cast<const UPCGPolygon2DData*>(ContainerKeys);
208 Объявляет — const FTransform& Transform = Data->GetTransform();
209 Объявляет — const UE::Geometry::FGeneralPolygon2d& Polygon = Data->GetPolygon();
211 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
213   Если (Target == EPCGPolygon2DDataProperties::Transform)
215     Операция — static_assert(std::is_same_v<Type, FTransform>);
216     Записывает в OutValues[i] значение Transform
218   Иначе
218     Если (Target == EPCGPolygon2DDataProperties::Area)
220       Операция — static_assert(std::is_same_v<Type, double>);
221       Записывает в OutValues[i] значение Polygon.SignedArea()
223     Иначе
223       Если (Target == EPCGPolygon2DDataProperties::Perimeter)
225         Операция — static_assert(std::is_same_v<Type, double>);
226         Записывает в OutValues[i] значение Polygon.Perimeter()
228       Иначе
228         Если (Target == EPCGPolygon2DDataProperties::BoundsMin)
230           Операция — static_assert(std::is_same_v<Type, FVector2d>);
231           Записывает в OutValues[i] значение Polygon.Bounds().Min
233         Иначе
233           Если (Target == EPCGPolygon2DDataProperties::BoundsMax)
235             Операция — static_assert(std::is_same_v<Type, FVector2d>);
236             Записывает в OutValues[i] значение Polygon.Bounds().Max
238           Иначе
238             Если (Target == EPCGPolygon2DDataProperties::SegmentCount)
240               Операция — static_assert(std::is_same_v<Type, int32>);
241               Записывает в OutValues[i] значение Data->GetNumSegments()
243             Иначе
243               Если (Target == EPCGPolygon2DDataProperties::OuterSegmentCount)
245                 Операция — static_assert(std::is_same_v<Type, int32>);
246                 Записывает в OutValues[i] значение Polygon.GetOuter().GetVertices().Num()
248               Иначе
248                 Если (Target == EPCGPolygon2DDataProperties::HoleCount)
250                   Операция — static_assert(std::is_same_v<Type, int32>);
251                   Записывает в OutValues[i] значение Polygon.GetHoles().Num()
253                 Иначе
253                   Если (Target == EPCGPolygon2DDataProperties::LongestOuterSegmentIndex)
255                     Объявляет — int32 LongestOuterSegmentIndex = INDEX_NONE;
256                     Объявляет — double MaxLength = -DBL_MAX;
257                     Объявляет — const int32 OuterSegmentCount = Polygon.GetOuter().GetVertices().Num();
258                     Цикл — for (int SegIndex = 0; SegIndex < OuterSegmentCount; ++SegIndex)
260                       Объявляет — const double SegLength = Polygon.Segment(SegIndex, -1).Length();
261                       Если (SegLength > MaxLength)
263                         Записывает в MaxLength значение SegLength
264                         Записывает в LongestOuterSegmentIndex значение SegIndex
268                     Операция — static_assert(std::is_same_v<Type, int32>);
269                     Записывает в OutValues[i] значение LongestOuterSegmentIndex
271                   Иначе
271                     Если (Target == EPCGPolygon2DDataProperties::IsClockwise)
273                       Операция — static_assert(std::is_same_v<Type, bool>);
274                       Записывает в OutValues[i] значение Polygon.OuterIsClockwise()
276                     Иначе
279                       Операция — static_assert(!std::is_same_v<Type, Type>);
283 Возвращает true
```

<a id="sym-579139"></a>

## FPCGPolygon2DDataAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPolygon2DAccessor.h, строка 286 · function

```
bool FPCGPolygon2DDataAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags AccessorFlags)
```

AST · строки 286–318

```
288 Объявляет — void* ContainerKeys = nullptr;
289 Объявляет — TArrayView<void*> ContainerKeysView(&ContainerKeys, 1);
290 Если (!Keys.GetKeys(Index, ContainerKeysView))
292   Возвращает false
297 Если (!ensure(Keys.IsClassSupported(UPCGPolygon2DData::StaticClass())))
299   Возвращает false
302 Объявляет — UPCGPolygon2DData* Data = static_cast<UPCGPolygon2DData*>(ContainerKeys);
304 Если (Target == EPCGPolygon2DDataProperties::Transform)
306   Операция — static_assert(std::is_same_v<Type, FTransform>);
307   Цикл — for (int i = 0; i < InValues.Num(); ++i)
309     Вызывает Data->SetTransform(InValues[i], /*bCheckWinding=*/true)
312   Возвращает true
314 Иначе
316   Возвращает false
```

<a id="sym-579140"></a>

## PCGPropertyAccessor::GetContainerKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 20 · function

```
void PCGPropertyAccessor::GetContainerKeys(int32 Index,int32 Range,IPCGAttributeAccessorKeys & Keys,TArray<KeyType *,ArrayArgs...> & OutContainer)
```

AST · строки 20–28

```
22 Вызывает OutContainer.SetNumUninitialized(Range)
23 Объявляет — TArrayView<KeyType*> ContainerKeysView(OutContainer);
24 Если (!Keys.GetKeys(Index, ContainerKeysView))
26   Вызывает OutContainer.Reset()
```

<a id="sym-579141"></a>

## PCGPropertyAccessor::GetContainerKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 31 · function

```
void PCGPropertyAccessor::GetContainerKeys(int32 Index,int32 Range,const IPCGAttributeAccessorKeys & Keys,TArray<const KeyType *,ArrayArgs...> & OutContainer)
```

AST · строки 31–39

```
33 Вызывает OutContainer.SetNumUninitialized(Range)
34 Объявляет — TArrayView<const KeyType*> ContainerKeysView(OutContainer);
35 Если (!Keys.GetKeys(Index, ContainerKeysView))
37   Вызывает OutContainer.Reset()
```

<a id="sym-579142"></a>

## PCGPropertyAccessor::AddressOffset

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 42 · function

```
void PCGPropertyAccessor::AddressOffset(const TArray<const FProperty * > & InProperties,TArrayView<T> InContainerKeys,bool bIgnoreLastProperty=false)
```

AST · строки 42–65

```
44 Цикл — for (int32 j = 0; j < (bIgnoreLastProperty ? InProperties.Num() - 1 : InProperties.Num()); ++j)
46   Объявляет — const FProperty* Property = InProperties[j];
47   Вызывает check(Property)
49   Объявляет — const FObjectProperty* ObjectProperty = (j < InProperties.Num() - 1) ? CastField<const FObjectProperty>(Property) : nullptr;
50   Если (ObjectProperty)
52     Цикл — for (int32 i = 0; i < InContainerKeys.Num(); ++i)
54       Записывает в InContainerKeys[i] значение InContainerKeys[i] ? ObjectProperty->GetObjectPropertyValue_InContainer(InContainerKeys[i]) : nullptr
57   Иначе
59     Цикл — for (int32 i = 0; i < InContainerKeys.Num(); ++i)
61       Записывает в InContainerKeys[i] значение InContainerKeys[i] ? Property->ContainerPtrToValuePtr<void>(InContainerKeys[i]) : nullptr
```

<a id="sym-579143"></a>

## PCGPropertyAccessor::IterateGet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 68 · function

```
bool PCGPropertyAccessor::IterateGet(const TArray<const FProperty * > & Properties,TArrayView<T> & OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,Func && Getter)
```

AST · строки 68–86

```
70 Объявляет — TArray<const void*, TInlineAllocator<256>> ContainerKeys;
71 Вызывает GetContainerKeys(Index, OutValues.Num(), Keys, ContainerKeys)
72 Если (ContainerKeys.IsEmpty())
74   Возвращает false
78 Вызывает AddressOffset<const void*>(Properties, ContainerKeys)
80 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
82   Записывает в OutValues[i] значение ContainerKeys[i] ? Getter(ContainerKeys[i]) : PCG::Private::MetadataTraits<T>::ZeroValue()
85 Возвращает true
```

<a id="sym-579144"></a>

## PCGPropertyAccessor::IterateSet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 89 · function

```
bool PCGPropertyAccessor::IterateSet(const TArray<const FProperty * > & Properties,TArrayView<const T> & InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,Func && Setter)
```

AST · строки 89–110

```
91 Объявляет — TArray<void*, TInlineAllocator<256>> ContainerKeys;
92 Вызывает GetContainerKeys(Index, InValues.Num(), Keys, ContainerKeys)
93 Если (ContainerKeys.IsEmpty())
95   Возвращает false
99 Вызывает AddressOffset<void*>(Properties, ContainerKeys)
101 Цикл — for (int32 i = 0; i < InValues.Num(); ++i)
103   Если (ContainerKeys[i])
105     Вызывает Setter(ContainerKeys[i], InValues[i])
109 Возвращает true
```

<a id="sym-579145"></a>

## PCGPropertyAccessor::LogErrorForInvalidObjectWrite

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 112 · prototype

```
void PCGPropertyAccessor::LogErrorForInvalidObjectWrite(const UClass * PropertyClass,const UClass * ObjectClass,const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569630)

<a id="sym-579146"></a>

## PCGPropertyAccessor::LogErrorForInvalidClassWrite

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 113 · prototype

```
void PCGPropertyAccessor::LogErrorForInvalidClassWrite(const UClass * MetaClass,const UClass * ObjectMetaClass,const FSoftClassPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569631)

<a id="sym-579147"></a>

## IPCGPropertyChain::~IPCGPropertyChain

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 122 · prototype

```
IPCGPropertyChain::~IPCGPropertyChain()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579148"></a>

## IPCGPropertyChain::IPCGPropertyChain

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 125 · prototype

```
IPCGPropertyChain::IPCGPropertyChain(const FProperty * Property,TArray<const FProperty * > && ExtraProperties)
```

[Разбор связанной реализации](symbols-0570.md#sym-569633)

<a id="sym-579149"></a>

## IPCGPropertyChain::GetPropertyChain

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 127 · function

```
const TArray<const FProperty * > & IPCGPropertyChain::GetPropertyChain() const
```

Границы Ctags · строки 127–127

```
127 Возвращает PropertyChain
```

<a id="sym-579150"></a>

## IPCGPropertyChain::GetTopPropertyStruct

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 130 · prototype

```
const UStruct * IPCGPropertyChain::GetTopPropertyStruct() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569634)

Комментарий исходника

```
Return the owner class/struct of the top property (if it is a class/struct). Useful to make sure the top property matches the keys type.
```

<a id="sym-579151"></a>

## FPCGNumericPropertyAccessor::FPCGNumericPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 149 · function

```
FPCGNumericPropertyAccessor::FPCGNumericPropertyAccessor(const FNumericProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 149–156

```
150 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
154 Операция — static_assert(std::is_integral_v<T> || std::is_floating_point_v<T>);
155 Вызывает check(Property)
```

<a id="sym-579152"></a>

## FPCGNumericPropertyAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 158 · function

```
bool FPCGNumericPropertyAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 158–171

```
160 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> T { if constexpr (std::is_integral_v<T>) { return T(Property->GetSignedIntPropertyValue(PropertyAddressData)); } else { return T(Property->GetFloatingPointPropertyValue(PropertyAddressData)); } })
```

<a id="sym-579153"></a>

## FPCGNumericPropertyAccessor::GetRangeImpl::__anon0e3c8a630102

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 161 · function

```
T FPCGNumericPropertyAccessor::GetRangeImpl::__anon0e3c8a630102(const void* PropertyAddressData)
```

Лямбда AST · строки 161–170

```
160 Захват лямбды — [this]
162 Если (std::is_integral_v<T>)
164   Возвращает T(Property->GetSignedIntPropertyValue(PropertyAddressData))
166 Иначе
168   Возвращает T(Property->GetFloatingPointPropertyValue(PropertyAddressData))
```

<a id="sym-579154"></a>

## FPCGNumericPropertyAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 173 · function

```
bool FPCGNumericPropertyAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 173–186

```
175 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const T& Value) -> void { if constexpr (std::is_integral_v<T>) { Property->SetIntPropertyValue(PropertyAddressData, static_cast<int64>(Value)); } else { Property->SetFloatingPointPropertyValue(PropertyAddressData, Value); } })
```

<a id="sym-579155"></a>

## FPCGNumericPropertyAccessor::SetRangeImpl::__anon0e3c8a630202

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 176 · function

```
void FPCGNumericPropertyAccessor::SetRangeImpl::__anon0e3c8a630202(void* PropertyAddressData, const T& Value)
```

Лямбда AST · строки 176–185

```
175 Захват лямбды — [this]
177 Если (std::is_integral_v<T>)
179   Вызывает Property->SetIntPropertyValue(PropertyAddressData, static_cast<int64>(Value))
181 Иначе
183   Вызывает Property->SetFloatingPointPropertyValue(PropertyAddressData, Value)
```

<a id="sym-579156"></a>

## FPCGEnumPropertyAccessor::FPCGEnumPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 205 · prototype

```
FPCGEnumPropertyAccessor::FPCGEnumPropertyAccessor(const FEnumProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569635)

<a id="sym-579157"></a>

## FPCGEnumPropertyAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 207 · prototype

```
bool FPCGEnumPropertyAccessor::GetRangeImpl(TArrayView<int64> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569636)

<a id="sym-579158"></a>

## FPCGEnumPropertyAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 208 · prototype

```
bool FPCGEnumPropertyAccessor::SetRangeImpl(TArrayView<const int64> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

[Разбор связанной реализации](symbols-0570.md#sym-569638)

<a id="sym-579159"></a>

## FPCGPropertyStructAccessor::FPCGPropertyStructAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 230 · function

```
FPCGPropertyStructAccessor::FPCGPropertyStructAccessor(const FStructProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 230–237

```
231 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
235 Операция — static_assert(PCG::Private::IsPCGType<T>());
236 Вызывает check(Property)
```

<a id="sym-579160"></a>

## FPCGPropertyStructAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 239 · function

```
bool FPCGPropertyStructAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 239–245

```
241 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> T { return *reinterpret_cast<const T*>(PropertyAddressData); })
```

<a id="sym-579161"></a>

## FPCGPropertyStructAccessor::GetRangeImpl::__anon0e3c8a630302

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 242 · function

```
T FPCGPropertyStructAccessor::GetRangeImpl::__anon0e3c8a630302(const void* PropertyAddressData)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [this]
243 Возвращает *reinterpret_cast<const T*>(PropertyAddressData)
```

<a id="sym-579162"></a>

## FPCGPropertyStructAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 247 · function

```
bool FPCGPropertyStructAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 247–253

```
249 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const T& Value) -> void { *reinterpret_cast<T*>(PropertyAddressData) = Value; })
```

<a id="sym-579163"></a>

## FPCGPropertyStructAccessor::SetRangeImpl::__anon0e3c8a630402

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 250 · function

```
void FPCGPropertyStructAccessor::SetRangeImpl::__anon0e3c8a630402(void* PropertyAddressData, const T& Value)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [this]
251 Записывает в *reinterpret_cast<T*>(PropertyAddressData) значение Value
```

<a id="sym-579164"></a>

## FPCGPropertyAccessor::FPCGPropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 272 · function

```
FPCGPropertyAccessor::FPCGPropertyAccessor(const PropertyType * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 272–279

```
273 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
277 Операция — static_assert(PCG::Private::IsPCGType<T>());
278 Вызывает check(Property)
```

<a id="sym-579165"></a>

## FPCGPropertyAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 281 · function

```
bool FPCGPropertyAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 281–287

```
283 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> T { return Property->GetPropertyValue(PropertyAddressData); })
```

<a id="sym-579166"></a>

## FPCGPropertyAccessor::GetRangeImpl::__anon0e3c8a630502

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 284 · function

```
T FPCGPropertyAccessor::GetRangeImpl::__anon0e3c8a630502(const void* PropertyAddressData)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [this]
285 Возвращает Property->GetPropertyValue(PropertyAddressData)
```

<a id="sym-579167"></a>

## FPCGPropertyAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 289 · function

```
bool FPCGPropertyAccessor::SetRangeImpl(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 289–295

```
291 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const T& Value) -> void { Property->SetPropertyValue(PropertyAddressData, Value); })
```

<a id="sym-579168"></a>

## FPCGPropertyAccessor::SetRangeImpl::__anon0e3c8a630602

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 292 · function

```
void FPCGPropertyAccessor::SetRangeImpl::__anon0e3c8a630602(void* PropertyAddressData, const T& Value)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [this]
293 Вызывает Property->SetPropertyValue(PropertyAddressData, Value)
```

<a id="sym-579169"></a>

## FPCGPropertyPathAccessor::FPCGPropertyPathAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 314 · function

```
FPCGPropertyPathAccessor::FPCGPropertyPathAccessor(const FProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 314–321

```
315 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
319 Операция — static_assert(std::is_same_v<FSoftObjectPath, T> || std::is_same_v<FSoftClassPath, T>);
320 Вызывает check(Property)
```

<a id="sym-579170"></a>

## FPCGPropertyPathAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 323 · function

```
bool FPCGPropertyPathAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 323–329

```
325 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> Type { return reinterpret_cast<const T*>(PropertyAddressData)->ToString(); })
```

<a id="sym-579171"></a>

## FPCGPropertyPathAccessor::GetRangeImpl::__anon0e3c8a630702

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 326 · function

```
Type FPCGPropertyPathAccessor::GetRangeImpl::__anon0e3c8a630702(const void* PropertyAddressData)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this]
327 Возвращает reinterpret_cast<const T*>(PropertyAddressData)->ToString()
```

<a id="sym-579172"></a>

## FPCGPropertyPathAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 331 · function

```
bool FPCGPropertyPathAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 331–337

```
333 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const Type& Value) -> void { reinterpret_cast<T*>(PropertyAddressData)->SetPath(Value); })
```

<a id="sym-579173"></a>

## FPCGPropertyPathAccessor::SetRangeImpl::__anon0e3c8a630802

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 334 · function

```
void FPCGPropertyPathAccessor::SetRangeImpl::__anon0e3c8a630802(void* PropertyAddressData, const Type& Value)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this]
335 Вызывает reinterpret_cast<T*>(PropertyAddressData)->SetPath(Value)
```

<a id="sym-579174"></a>

## FPCGPropertySoftObjectPathAccessor::FPCGPropertySoftObjectPathAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 354 · function

```
FPCGPropertySoftObjectPathAccessor::FPCGPropertySoftObjectPathAccessor(const FSoftObjectProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 354–360

```
355 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
359 Вызывает check(Property)
```

<a id="sym-579175"></a>

## FPCGPropertySoftObjectPathAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 362 · function

```
bool FPCGPropertySoftObjectPathAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 362–368

```
364 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> Type { return Property->GetPropertyValue(PropertyAddressData).ToSoftObjectPath(); })
```

<a id="sym-579176"></a>

## FPCGPropertySoftObjectPathAccessor::GetRangeImpl::__anon0e3c8a630902

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 365 · function

```
Type FPCGPropertySoftObjectPathAccessor::GetRangeImpl::__anon0e3c8a630902(const void* PropertyAddressData)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [this]
366 Возвращает Property->GetPropertyValue(PropertyAddressData).ToSoftObjectPath()
```

<a id="sym-579177"></a>

## FPCGPropertySoftObjectPathAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 370 · function

```
bool FPCGPropertySoftObjectPathAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 370–376

```
372 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const Type& Value) -> void { Property->SetPropertyValue(PropertyAddressData, FSoftObjectPtr(Value)); })
```

<a id="sym-579178"></a>

## FPCGPropertySoftObjectPathAccessor::SetRangeImpl::__anon0e3c8a630a02

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 373 · function

```
void FPCGPropertySoftObjectPathAccessor::SetRangeImpl::__anon0e3c8a630a02(void* PropertyAddressData, const Type& Value)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [this]
374 Вызывает Property->SetPropertyValue(PropertyAddressData, FSoftObjectPtr(Value))
```

<a id="sym-579179"></a>

## FPCGPropertySoftClassPathAccessor::FPCGPropertySoftClassPathAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 393 · function

```
FPCGPropertySoftClassPathAccessor::FPCGPropertySoftClassPathAccessor(const FSoftClassProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 393–399

```
394 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
398 Вызывает check(Property)
```

<a id="sym-579180"></a>

## FPCGPropertySoftClassPathAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 401 · function

```
bool FPCGPropertySoftClassPathAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 401–407

```
403 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> Type { return FSoftClassPath(Property->GetPropertyValue(PropertyAddressData).ToString()); })
```

<a id="sym-579181"></a>

## FPCGPropertySoftClassPathAccessor::GetRangeImpl::__anon0e3c8a630b02

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 404 · function

```
Type FPCGPropertySoftClassPathAccessor::GetRangeImpl::__anon0e3c8a630b02(const void* PropertyAddressData)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [this]
405 Возвращает FSoftClassPath(Property->GetPropertyValue(PropertyAddressData).ToString())
```

<a id="sym-579182"></a>

## FPCGPropertySoftClassPathAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 409 · function

```
bool FPCGPropertySoftClassPathAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 409–415

```
411 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const Type& Value) -> void { Property->SetPropertyValue(PropertyAddressData, FSoftObjectPtr(Value)); })
```

<a id="sym-579183"></a>

## FPCGPropertySoftClassPathAccessor::SetRangeImpl::__anon0e3c8a630c02

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 412 · function

```
void FPCGPropertySoftClassPathAccessor::SetRangeImpl::__anon0e3c8a630c02(void* PropertyAddressData, const Type& Value)
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [this]
413 Вызывает Property->SetPropertyValue(PropertyAddressData, FSoftObjectPtr(Value))
```

<a id="sym-579184"></a>

## FPCGPropertyObjectPtrAccessor::FPCGPropertyObjectPtrAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 436 · function

```
FPCGPropertyObjectPtrAccessor::FPCGPropertyObjectPtrAccessor(const PropertyType * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 436–442

```
437 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
441 Вызывает check(Property)
```

<a id="sym-579185"></a>

## FPCGPropertyObjectPtrAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 444 · function

```
bool FPCGPropertyObjectPtrAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 444–450

```
446 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> Type { return Property->GetPropertyValue(PropertyAddressData).GetPath(); })
```

<a id="sym-579186"></a>

## FPCGPropertyObjectPtrAccessor::GetRangeImpl::__anon0e3c8a630d02

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 447 · function

```
Type FPCGPropertyObjectPtrAccessor::GetRangeImpl::__anon0e3c8a630d02(const void* PropertyAddressData)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [this]
448 Возвращает Property->GetPropertyValue(PropertyAddressData).GetPath()
```

<a id="sym-579187"></a>

## FPCGPropertyObjectPtrAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 452 · function

```
bool FPCGPropertyObjectPtrAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 452–481

```
454 Объявляет — bool bWriteOK = true;
456 Объявляет — const bool bIterateOK = PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this, &bWriteOK](void* PropertyAddressData, const Type& Value) -> void { UObject* Object = Value.TryLoad(); if (Object && Property->PropertyClass && !Object->IsA(Property->PropertyClass)) { PCGPropertyAccessor::LogErrorForInvalidObjectWrite(Property->PropertyClass, Object->GetClass(), Value); bWriteOK = false; return; } if constexpr (std::is_base_of_v<FClassProperty, PropertyType>) { const UClass* Class = Cast<const UClass>(Object); if (Class && Property->MetaClass && !Class->IsChildOf(Property->MetaClass)) { PCGPropertyAccessor::LogErrorForInvalidObjectWrite(Property->MetaClass, Class, Value); bWriteOK = false; return; } } Property->SetPropertyValue(PropertyAddressData, Object); });
480 Возвращает bIterateOK && bWriteOK
```

<a id="sym-579188"></a>

## FPCGPropertyObjectPtrAccessor::SetRangeImpl::__anon0e3c8a630e02

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 457 · function

```
void FPCGPropertyObjectPtrAccessor::SetRangeImpl::__anon0e3c8a630e02(void* PropertyAddressData, const Type& Value)
```

Лямбда AST · строки 457–478

```
456 Захват лямбды — [this, &bWriteOK]
458 Объявляет — UObject* Object = Value.TryLoad();
459 Если (Object && Property->PropertyClass && !Object->IsA(Property->PropertyClass))
461   Вызывает PCGPropertyAccessor::LogErrorForInvalidObjectWrite(Property->PropertyClass, Object->GetClass(), Value)
462   Записывает в bWriteOK значение false
463   Завершает вызов без значения
466 Если (std::is_base_of_v<FClassProperty, PropertyType>)
468   Объявляет — const UClass* Class = Cast<const UClass>(Object);
469   Если (Class && Property->MetaClass && !Class->IsChildOf(Property->MetaClass))
471     Вызывает PCGPropertyAccessor::LogErrorForInvalidObjectWrite(Property->MetaClass, Class, Value)
472     Записывает в bWriteOK значение false
473     Завершает вызов без значения
477 Вызывает Property->SetPropertyValue(PropertyAddressData, Object)
```

<a id="sym-579189"></a>

## FPCGAttributePropertySelectorAccessor::FPCGAttributePropertySelectorAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 497 · function

```
FPCGAttributePropertySelectorAccessor::FPCGAttributePropertySelectorAccessor(const FStructProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 497–503

```
498 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
502 Вызывает ensure(InProperty && InProperty->Struct && InProperty->Struct->IsA(FPCGAttributePropertySelector::StaticStruct()->GetClass()))
```

<a id="sym-579190"></a>

## FPCGAttributePropertySelectorAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 505 · function

```
bool FPCGAttributePropertySelectorAccessor::GetRangeImpl(TArrayView<FString> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 505–511

```
507 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> FString { return reinterpret_cast<const FPCGAttributePropertySelector*>(PropertyAddressData)->GetDisplayText().ToString(); })
```

<a id="sym-579191"></a>

## FPCGAttributePropertySelectorAccessor::GetRangeImpl::__anon0e3c8a630f02

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 508 · function

```
FString FPCGAttributePropertySelectorAccessor::GetRangeImpl::__anon0e3c8a630f02(const void* PropertyAddressData)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [this]
509 Возвращает reinterpret_cast<const FPCGAttributePropertySelector*>(PropertyAddressData)->GetDisplayText().ToString()
```

<a id="sym-579192"></a>

## FPCGAttributePropertySelectorAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 513 · function

```
bool FPCGAttributePropertySelectorAccessor::SetRangeImpl(TArrayView<const FString> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 513–519

```
515 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const FString& Value) -> void { reinterpret_cast<FPCGAttributePropertySelector*>(PropertyAddressData)->Update(Value); })
```

<a id="sym-579193"></a>

## FPCGAttributePropertySelectorAccessor::SetRangeImpl::__anon0e3c8a631002

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 516 · function

```
void FPCGAttributePropertySelectorAccessor::SetRangeImpl::__anon0e3c8a631002(void* PropertyAddressData, const FString& Value)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [this]
517 Вызывает reinterpret_cast<FPCGAttributePropertySelector*>(PropertyAddressData)->Update(Value)
```

<a id="sym-579194"></a>

## FPCGLinearColorAccessor::FPCGLinearColorAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 535 · function

```
FPCGLinearColorAccessor::FPCGLinearColorAccessor(const FStructProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 535–541

```
536 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
540 Вызывает ensure(InProperty && InProperty->Struct && InProperty->Struct == TBaseStructure<FLinearColor>::Get())
```

<a id="sym-579195"></a>

## FPCGLinearColorAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 543 · function

```
bool FPCGLinearColorAccessor::GetRangeImpl(TArrayView<FVector4> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 543–550

```
545 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> FVector4 { const FLinearColor* Value = reinterpret_cast<const FLinearColor*>(PropertyAddressData); return FVector4(Value->R, Value->G, Value->B, Value->A); })
```

<a id="sym-579196"></a>

## FPCGLinearColorAccessor::GetRangeImpl::__anon0e3c8a631102

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 546 · function

```
FVector4 FPCGLinearColorAccessor::GetRangeImpl::__anon0e3c8a631102(const void* PropertyAddressData)
```

Лямбда AST · строки 546–549

```
545 Захват лямбды — [this]
547 Объявляет — const FLinearColor* Value = reinterpret_cast<const FLinearColor*>(PropertyAddressData);
548 Возвращает FVector4(Value->R, Value->G, Value->B, Value->A)
```

<a id="sym-579197"></a>

## FPCGLinearColorAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 552 · function

```
bool FPCGLinearColorAccessor::SetRangeImpl(TArrayView<const FVector4> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 552–558

```
554 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const FVector4& Value) -> void { *reinterpret_cast<FLinearColor*>(PropertyAddressData) = FLinearColor(Value); })
```

<a id="sym-579198"></a>

## FPCGLinearColorAccessor::SetRangeImpl::__anon0e3c8a631202

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 555 · function

```
void FPCGLinearColorAccessor::SetRangeImpl::__anon0e3c8a631202(void* PropertyAddressData, const FVector4& Value)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [this]
556 Записывает в *reinterpret_cast<FLinearColor*>(PropertyAddressData) значение FLinearColor(Value)
```

<a id="sym-579199"></a>

## FPCGColorAccessor::FPCGColorAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 574 · function

```
FPCGColorAccessor::FPCGColorAccessor(const FStructProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 574–580

```
575 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
579 Вызывает ensure(InProperty && InProperty->Struct && InProperty->Struct == TBaseStructure<FColor>::Get())
```

<a id="sym-579200"></a>

## FPCGColorAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 582 · function

```
bool FPCGColorAccessor::GetRangeImpl(TArrayView<FVector4> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 582–590

```
584 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> FVector4 { constexpr double Inv255 = 1.0 / 255.0; const FColor* Value = reinterpret_cast<const FColor*>(PropertyAddressData); return FVector4(Value->R * Inv255, Value->G * Inv255, Value->B * Inv255, Value->A * Inv255); })
```

<a id="sym-579201"></a>

## FPCGColorAccessor::GetRangeImpl::__anon0e3c8a631302

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 585 · function

```
FVector4 FPCGColorAccessor::GetRangeImpl::__anon0e3c8a631302(const void* PropertyAddressData)
```

Лямбда AST · строки 585–589

```
584 Захват лямбды — [this]
586 Объявляет — constexpr double Inv255 = 1.0 / 255.0;
587 Объявляет — const FColor* Value = reinterpret_cast<const FColor*>(PropertyAddressData);
588 Возвращает FVector4(Value->R * Inv255, Value->G * Inv255, Value->B * Inv255, Value->A * Inv255)
```

<a id="sym-579202"></a>

## FPCGColorAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 592 · function

```
bool FPCGColorAccessor::SetRangeImpl(TArrayView<const FVector4> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 592–598

```
594 Возвращает PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this](void* PropertyAddressData, const FVector4& Value) -> void { *reinterpret_cast<FColor*>(PropertyAddressData) = FLinearColor(Value).QuantizeRound(); })
```

<a id="sym-579203"></a>

## FPCGColorAccessor::SetRangeImpl::__anon0e3c8a631402

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 595 · function

```
void FPCGColorAccessor::SetRangeImpl::__anon0e3c8a631402(void* PropertyAddressData, const FVector4& Value)
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — [this]
596 Записывает в *reinterpret_cast<FColor*>(PropertyAddressData) значение FLinearColor(Value).QuantizeRound()
```

<a id="sym-579204"></a>

## FPCGPropertyGenericAccessor::FPCGPropertyGenericAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 614 · prototype

```
FPCGPropertyGenericAccessor::FPCGPropertyGenericAccessor(const FProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569640)

<a id="sym-579205"></a>

## FPCGPropertyGenericAccessor::SupportsGet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 616 · prototype

```
bool FPCGPropertyGenericAccessor::SupportsGet(const PCG::Private::FOutValues & OutValues) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569641)

<a id="sym-579206"></a>

## FPCGPropertyGenericAccessor::SupportsSet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 617 · prototype

```
bool FPCGPropertyGenericAccessor::SupportsSet(const PCG::Private::FInValues & InValues) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569642)

<a id="sym-579207"></a>

## FPCGPropertyGenericAccessor::GetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 618 · prototype

```
bool FPCGPropertyGenericAccessor::GetRangeVirtual(PCG::Private::FOutValues OutValues,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569643)

<a id="sym-579208"></a>

## FPCGPropertyGenericAccessor::SetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 619 · prototype

```
bool FPCGPropertyGenericAccessor::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

[Разбор связанной реализации](symbols-0570.md#sym-569646)

<a id="sym-579209"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Values

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 623 · prototype

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Values(const PCG::Private::FInValuesByValue & InValues,TArrayView<void * > ContainerKeys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569649)

Комментарий исходника

```
Functions that validate and copy objects.
```

<a id="sym-579210"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Ptr

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 624 · prototype

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Ptr(const PCG::Private::FInValuesByPtr & InValues,TArrayView<void * > ContainerKeys) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569650)

<a id="sym-579211"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Arrays

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 625 · prototype

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Arrays(FScriptArrayHelper & Helper,const PCG::Private::FInValuesAsArray & InValues,int32 Index) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569651)

<a id="sym-579212"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Sets

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 626 · prototype

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Sets(FScriptSetHelper & Helper,const PCG::Private::FInValuesAsSet & InValues,int32 Index) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569652)

<a id="sym-579213"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Maps

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 627 · prototype

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Maps(FScriptMapHelper & Helper,const PCG::Private::FInValuesAsMap & InValues,int32 Index) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569653)

<a id="sym-579214"></a>

## FPCGPropertyGenericAccessor::ValidateValue

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGPropertyAccessor.h, строка 629 · prototype

```
bool FPCGPropertyGenericAccessor::ValidateValue(const TObjectPtr<UObject> & InValue,const bool bUseKeyProperty) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569654)

<a id="sym-579215"></a>

## FPCGControlPointsAccessor::FPCGControlPointsAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 23 · function

```
FPCGControlPointsAccessor::FPCGControlPointsAccessor(const FStructProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 23–30

```
24 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties))
27 Операция — static_assert(PCG::Private::IsPCGType<Type>());
28 Вызывает check(InProperty && InProperty->Struct->IsChildOf<FPCGSplineStruct>())
29 Записывает в TopPropertyStruct значение GetTopPropertyStruct()
```

<a id="sym-579216"></a>

## FPCGControlPointsAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 32 · function

```
bool FPCGControlPointsAccessor::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 32–132

```
35 Объявляет — const void* ContainerKeys = nullptr;
36 Объявляет — TArrayView<const void*> ContainerKeysView(&ContainerKeys, 1);
37 Если (!Keys.GetKeys(Index, ContainerKeysView))
39   Возвращает false
44 Если (!ensure(Keys.IsClassSupported(TopPropertyStruct)))
46   Возвращает false
49 Вызывает PCGPropertyAccessor::AddressOffset(GetPropertyChain(), ContainerKeysView)
51 Объявляет — const FPCGSplineStruct& SplineStruct = *static_cast<const FPCGSplineStruct*>(ContainerKeys);
52 Объявляет — const FTransform SplineTransform = SplineStruct.GetTransform();
54 Объявляет — const int32 NumPoints = SplineStruct.GetNumberOfPoints();
55 Если (NumPoints == 0)
57   Возвращает false
60 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
62   Объявляет — const int32 CurrIndex = (Index + i) % NumPoints;
64   Если (Target == EPCGControlPointsAccessorTarget::Location)
66     Операция — static_assert(std::is_same_v<Type, FVector>);
67     Записывает в OutValues[i] значение SplineStruct.GetLocation(CurrIndex)
68     Если (bWorldCoordinates)
70       Записывает в OutValues[i] значение SplineTransform.TransformPosition(OutValues[i])
73   Иначе
73     Если (Target == EPCGControlPointsAccessorTarget::Rotation)
75       Операция — static_assert(std::is_same_v<Type, FQuat>);
76       Записывает в OutValues[i] значение SplineStruct.GetRotation(CurrIndex)
77       Если (bWorldCoordinates)
79         Записывает в OutValues[i] значение SplineTransform.TransformRotation(OutValues[i])
82     Иначе
82       Если (Target == EPCGControlPointsAccessorTarget::Scale)
85         Операция — static_assert(std::is_same_v<Type, FVector>);
86         Записывает в OutValues[i] значение SplineStruct.GetScale(CurrIndex)
87         Если (bWorldCoordinates)
89           Записывает в OutValues[i] значение (FTransform(FQuat::Identity, FVector::ZeroVector, OutValues[i]) * SplineTransform).GetScale3D()
92       Иначе
92         Если (Target == EPCGControlPointsAccessorTarget::Transform)
94           Операция — static_assert(std::is_same_v<Type, FTransform>);
95           Записывает в OutValues[i] значение FTransform(SplineStruct.GetRotation(CurrIndex), SplineStruct.GetLocation(CurrIndex), SplineStruct.GetScale(CurrIndex))
96           Если (bWorldCoordinates)
98             Записывает в OutValues[i] значение OutValues[i] * SplineTransform
101         Иначе
101           Если (Target == EPCGControlPointsAccessorTarget::ArriveTangent)
103             Операция — static_assert(std::is_same_v<Type, FVector>);
104             Записывает в OutValues[i] значение SplineStruct.GetArriveTangent(CurrIndex)
105             Если (bWorldCoordinates)
107               Записывает в OutValues[i] значение SplineTransform.TransformVector(OutValues[i])
110           Иначе
110             Если (Target == EPCGControlPointsAccessorTarget::LeaveTangent)
112               Операция — static_assert(std::is_same_v<Type, FVector>);
113               Записывает в OutValues[i] значение SplineStruct.GetLeaveTangent(CurrIndex)
114               Если (bWorldCoordinates)
116                 Записывает в OutValues[i] значение SplineTransform.TransformVector(OutValues[i])
119             Иначе
119               Если (Target == EPCGControlPointsAccessorTarget::InterpMode)
121                 Операция — static_assert(std::is_same_v<Type, FPCGEnumPropertyAccessor::Type>);
122                 Записывает в OutValues[i] значение static_cast<Type>(ConvertInterpCurveModeToSplinePointType(SplineStruct.GetSplinePointType(CurrIndex)))
124               Иначе
127                 Операция — static_assert(!std::is_same_v<Type, Type>);
131 Возвращает true
```

<a id="sym-579217"></a>

## FPCGControlPointsAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 134 · function

```
bool FPCGControlPointsAccessor::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 134–241

```
137 Объявляет — void* ContainerKeys = nullptr;
138 Объявляет — TArrayView<void*> ContainerKeysView(&ContainerKeys, 1);
139 Если (!Keys.GetKeys(Index, ContainerKeysView))
141   Возвращает false
146 Если (!ensure(Keys.IsClassSupported(TopPropertyStruct)))
148   Возвращает false
151 Вызывает PCGPropertyAccessor::AddressOffset(GetPropertyChain(), ContainerKeysView)
153 Объявляет — FPCGSplineStruct& SplineStruct = *static_cast<FPCGSplineStruct*>(ContainerKeys);
154 Объявляет — const FTransform InverseSplineTransform = SplineStruct.GetTransform().Inverse();
156 Объявляет — const int32 NumPoints = SplineStruct.GetNumberOfPoints();
157 Если (NumPoints == 0)
159   Возвращает false
162 Цикл — for (int32 i = 0; i < InValues.Num(); ++i)
164   Объявляет — const int32 CurrIndex = (Index + i) % NumPoints;
166   Если (Target == EPCGControlPointsAccessorTarget::Location)
168     Операция — static_assert(std::is_same_v<Type, FVector>);
169     Объявляет — FVector OutPosition = InValues[i];
170     Если (bWorldCoordinates)
172       Записывает в OutPosition значение InverseSplineTransform.TransformPosition(OutPosition)
174     Вызывает SplineStruct.SetLocation(CurrIndex, OutPosition)
176   Иначе
176     Если (Target == EPCGControlPointsAccessorTarget::Rotation)
178       Операция — static_assert(std::is_same_v<Type, FQuat>);
179       Объявляет — FQuat OutRotation = InValues[i];
180       Если (bWorldCoordinates)
182         Записывает в OutRotation значение InverseSplineTransform.TransformRotation(OutRotation)
184       Вызывает SplineStruct.SetRotation(CurrIndex, OutRotation)
186     Иначе
186       Если (Target == EPCGControlPointsAccessorTarget::Scale)
188         Операция — static_assert(std::is_same_v<Type, FVector>);
189         Объявляет — FVector OutScale = InValues[i];
190         Если (bWorldCoordinates)
192           Записывает в OutScale значение (FTransform(FQuat::Identity, FVector::ZeroVector, OutScale) * InverseSplineTransform).GetScale3D()
194         Вызывает SplineStruct.SetScale(CurrIndex, OutScale)
196       Иначе
196         Если (Target == EPCGControlPointsAccessorTarget::Transform)
198           Операция — static_assert(std::is_same_v<Type, FTransform>);
199           Объявляет — FTransform Transform = InValues[i];
200           Если (bWorldCoordinates)
202             Записывает в Transform значение Transform * InverseSplineTransform
204           Вызывает SplineStruct.SetLocation(CurrIndex, Transform.GetLocation())
205           Вызывает SplineStruct.SetRotation(CurrIndex, Transform.GetRotation())
206           Вызывает SplineStruct.SetScale(CurrIndex, Transform.GetScale3D())
208         Иначе
208           Если (Target == EPCGControlPointsAccessorTarget::ArriveTangent)
210             Операция — static_assert(std::is_same_v<Type, FVector>);
211             Объявляет — FVector OutArriveTangent = InValues[i];
212             Если (bWorldCoordinates)
214               Записывает в OutArriveTangent значение InverseSplineTransform.TransformVector(OutArriveTangent)
216             Вызывает SplineStruct.SetArriveTangent(CurrIndex, OutArriveTangent)
218           Иначе
218             Если (Target == EPCGControlPointsAccessorTarget::LeaveTangent)
220               Операция — static_assert(std::is_same_v<Type, FVector>);
221               Объявляет — FVector OutLeaveTangent = InValues[i];
222               Если (bWorldCoordinates)
224                 Записывает в OutLeaveTangent значение InverseSplineTransform.TransformVector(OutLeaveTangent)
226               Вызывает SplineStruct.SetLeaveTangent(CurrIndex, OutLeaveTangent)
228             Иначе
228               Если (Target == EPCGControlPointsAccessorTarget::InterpMode)
230                 Операция — static_assert(std::is_same_v<Type, FPCGEnumPropertyAccessor::Type>);
231                 Вызывает SplineStruct.SetSplinePointType(CurrIndex, ConvertSplinePointTypeToInterpCurveMode(static_cast<ESplinePointType::Type>(InValues[i])))
233               Иначе
236                 Операция — static_assert(!std::is_same_v<Type, Type>);
240 Возвращает true
```

<a id="sym-579218"></a>

## FPCGSplineAccessorV2::FPCGSplineAccessorV2

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 259 · function

```
FPCGSplineAccessorV2::FPCGSplineAccessorV2(const FStructProperty * InProperty,TArray<const FProperty * > && ExtraProperties={})
```

AST · строки 259–266

```
260 Инициализирует — : Super(/*bInReadOnly=*/ Target != EPCGSplineDataProperties::SplineTransform) , IPCGPropertyChain(InProperty, std::move(ExtraProperties))
263 Операция — static_assert(PCG::Private::IsPCGType<Type>());
264 Вызывает check(InProperty && InProperty->Struct->IsChildOf<FPCGSplineStruct>())
265 Записывает в TopPropertyStruct значение GetTopPropertyStruct()
```

<a id="sym-579219"></a>

## FPCGSplineAccessorV2::GetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 268 · function

```
bool FPCGSplineAccessorV2::GetRangeImpl(TArrayView<Type> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 268–317

```
271 Объявляет — const void* ContainerKeys = nullptr;
272 Объявляет — TArrayView<const void*> ContainerKeysView(&ContainerKeys, 1);
273 Если (!Keys.GetKeys(Index, ContainerKeysView))
275   Возвращает false
280 Если (!ensure(Keys.IsClassSupported(TopPropertyStruct)))
282   Возвращает false
285 Вызывает PCGPropertyAccessor::AddressOffset(GetPropertyChain(), ContainerKeysView)
287 Объявляет — const FPCGSplineStruct& SplineStruct = *static_cast<const FPCGSplineStruct*>(ContainerKeys);
289 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
291   Если (Target == EPCGSplineDataProperties::SplineTransform)
293     Операция — using SplineTransformType = decltype(SplineStruct.GetTransform());
294     Операция — static_assert(std::is_same_v<Type, SplineTransformType>);
295     Записывает в OutValues[i] значение SplineStruct.GetTransform()
297   Иначе
297     Если (Target == EPCGSplineDataProperties::IsClosed)
299       Операция — using SplineIsClosedType = decltype(SplineStruct.IsClosedLoop());
300       Операция — static_assert(std::is_same_v<Type, SplineIsClosedType>);
301       Записывает в OutValues[i] значение SplineStruct.IsClosedLoop()
303     Иначе
303       Если (Target == EPCGSplineDataProperties::Length)
305         Операция — using SplineLengthType = decltype(SplineStruct.GetSplineLength());
306         Операция — static_assert(std::is_same_v<Type, SplineLengthType>);
307         Записывает в OutValues[i] значение SplineStruct.GetSplineLength()
309       Иначе
312         Операция — static_assert(!std::is_same_v<Type, Type>);
316 Возвращает true
```

<a id="sym-579220"></a>

## FPCGSplineAccessorV2::SetRangeImpl

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 319 · function

```
bool FPCGSplineAccessorV2::SetRangeImpl(TArrayView<const Type> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 319–362

```
321 Если (Target != EPCGSplineDataProperties::SplineTransform)
324   Возвращает false
326 Иначе
329   Объявляет — void* ContainerKeys = nullptr;
330   Объявляет — TArrayView<void*> ContainerKeysView(&ContainerKeys, 1);
331   Если (!Keys.GetKeys(Index, ContainerKeysView))
333     Возвращает false
338   Если (!ensure(Keys.IsClassSupported(TopPropertyStruct)))
340     Возвращает false
343   Вызывает PCGPropertyAccessor::AddressOffset(GetPropertyChain(), ContainerKeysView)
345   Объявляет — FPCGSplineStruct& SplineStruct = *static_cast<FPCGSplineStruct*>(ContainerKeys);
347   Если (std::is_same_v<Type, decltype(SplineStruct.Transform)>)
349     Цикл — for (int32 i = 0; i < InValues.Num(); ++i)
351       Записывает в SplineStruct.Transform значение InValues[i]
354   Иначе
357     Операция — static_assert(!std::is_same_v<Type, Type>);
360   Возвращает true
```

<a id="sym-579221"></a>

## DeprecationSplineAccessorTarget

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGSplineAccessor.h, строка 379 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPCGSplineDataProperties DeprecationSplineAccessorTarget()
```

AST · строки 379–395

```
381 Если (Target == EPCGSplineAccessorTarget::Transform)
383   Возвращает EPCGSplineDataProperties::SplineTransform
385 Иначе
385   Если (Target == EPCGSplineAccessorTarget::ClosedLoop)
387     Возвращает EPCGSplineDataProperties::IsClosed
389   Иначе
392     Операция — static_assert(!std::is_same_v<decltype(Target), EPCGSplineAccessorTarget>);
393     Возвращает {}
```

<a id="sym-579222"></a>

## FPCGAttributePropertySelector::FPCGAttributePropertySelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 53 · prototype

```
FPCGAttributePropertySelector::FPCGAttributePropertySelector()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579223"></a>

## FPCGAttributePropertySelector::~FPCGAttributePropertySelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 54 · prototype

```
FPCGAttributePropertySelector::~FPCGAttributePropertySelector()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579224"></a>

## FPCGAttributePropertySelector::operator ==

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 56 · prototype

```
UE_API bool FPCGAttributePropertySelector::operator ==(const FPCGAttributePropertySelector & Other) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569670)

<a id="sym-579225"></a>

## FPCGAttributePropertySelector::IsSame

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 57 · prototype

```
UE_API bool FPCGAttributePropertySelector::IsSame(const FPCGAttributePropertySelector & Other,bool bIncludeExtraNames=true) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569671)

<a id="sym-579226"></a>

## FPCGAttributePropertySelector::Reset

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 59 · prototype

```
UE_API bool FPCGAttributePropertySelector::Reset()
```

[Разбор связанной реализации](symbols-0570.md#sym-569674)

<a id="sym-579227"></a>

## FPCGAttributePropertySelector::ResetExtraNames

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 60 · prototype

```
UE_API bool FPCGAttributePropertySelector::ResetExtraNames()
```

[Разбор связанной реализации](symbols-0570.md#sym-569675)

<a id="sym-579228"></a>

## FPCGAttributePropertySelector::SetPointProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 63 · prototype

```
UE_API bool FPCGAttributePropertySelector::SetPointProperty(EPCGPointProperties InPointProperty,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569664)

Комментарий исходника

```
Setters, return true if something changed.
```

<a id="sym-579229"></a>

## FPCGAttributePropertySelector::SetExtraProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 64 · prototype

```
UE_API bool FPCGAttributePropertySelector::SetExtraProperty(EPCGExtraProperties InExtraProperty,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569665)

<a id="sym-579230"></a>

## FPCGAttributePropertySelector::SetAttributeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 65 · prototype

```
UE_API bool FPCGAttributePropertySelector::SetAttributeName(FName InAttributeName,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569661)

<a id="sym-579231"></a>

## FPCGAttributePropertySelector::SetPropertyName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 66 · prototype

```
UE_API bool FPCGAttributePropertySelector::SetPropertyName(FName InPropertyName,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569663)

<a id="sym-579232"></a>

## FPCGAttributePropertySelector::SetDomainName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 67 · prototype

```
UE_API bool FPCGAttributePropertySelector::SetDomainName(FName InDomainName,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569662)

<a id="sym-579233"></a>

## FPCGAttributePropertySelector::GetSelection

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 70 · function

```
EPCGAttributePropertySelection FPCGAttributePropertySelector::GetSelection() const
```

AST · строки 70–70

```
70 Возвращает Selection
```

<a id="sym-579234"></a>

## FPCGAttributePropertySelector::GetExtraNames

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 71 · function

```
const TArray<FString> & FPCGAttributePropertySelector::GetExtraNames() const
```

Границы Ctags · строки 71–71

```
71 Возвращает ExtraNames
```

<a id="sym-579235"></a>

## FPCGAttributePropertySelector::GetExtraNamesMutable

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 72 · function

```
TArray<FString> & FPCGAttributePropertySelector::GetExtraNamesMutable()
```

Границы Ctags · строки 72–72

```
72 Возвращает ExtraNames
```

<a id="sym-579236"></a>

## FPCGAttributePropertySelector::GetAttributeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 73 · function

```
FName FPCGAttributePropertySelector::GetAttributeName() const
```

AST · строки 73–73

```
73 Возвращает AttributeName
```

<a id="sym-579237"></a>

## FPCGAttributePropertySelector::GetPointProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 74 · prototype

```
UE_API EPCGPointProperties FPCGAttributePropertySelector::GetPointProperty() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569681)

<a id="sym-579238"></a>

## FPCGAttributePropertySelector::GetExtraProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 75 · function

```
EPCGExtraProperties FPCGAttributePropertySelector::GetExtraProperty() const
```

AST · строки 75–75

```
75 Возвращает ExtraProperty
```

<a id="sym-579239"></a>

## FPCGAttributePropertySelector::GetPropertyName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 76 · function

```
FName FPCGAttributePropertySelector::GetPropertyName() const
```

AST · строки 76–76

```
76 Возвращает PropertyName
```

<a id="sym-579240"></a>

## FPCGAttributePropertySelector::GetDomainName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 77 · function

```
FName FPCGAttributePropertySelector::GetDomainName() const
```

AST · строки 77–77

```
77 Возвращает DomainName
```

<a id="sym-579241"></a>

## FPCGAttributePropertySelector::IsBasicAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 80 · prototype

```
UE_API bool FPCGAttributePropertySelector::IsBasicAttribute() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569682)

Комментарий исходника

```
Convenient function to know if it is a basic attribute (attribute and no extra names)
```

<a id="sym-579242"></a>

## FPCGAttributePropertySelector::GetName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 83 · prototype

```
UE_API FName FPCGAttributePropertySelector::GetName() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569660)

Комментарий исходника

```
Return the name of the selector.
```

<a id="sym-579243"></a>

## FPCGAttributePropertySelector::ToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 86 · prototype

```
UE_API FString FPCGAttributePropertySelector::ToString(bool bSkipDomain=false) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569669)

Комментарий исходника

```
Returns qualified attribute/property name with the accessors.
```

<a id="sym-579244"></a>

## FPCGAttributePropertySelector::GetDomainString

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 89 · prototype

```
UE_API FString FPCGAttributePropertySelector::GetDomainString(bool bAddLeadingQualifier=true) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569666)

Комментарий исходника

```
Returns attribute/property name only, with optional '@' qualifier for domains.
```

<a id="sym-579245"></a>

## FPCGAttributePropertySelector::GetAttributePropertyString

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 92 · prototype

```
UE_API FString FPCGAttributePropertySelector::GetAttributePropertyString(bool bAddPropertyQualifier=true) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569667)

Комментарий исходника

```
Returns attribute/property name only, with optional '$' qualifier for properties and '.'.
```

<a id="sym-579246"></a>

## FPCGAttributePropertySelector::GetAttributePropertyAccessorsString

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 95 · prototype

```
UE_API FString FPCGAttributePropertySelector::GetAttributePropertyAccessorsString(bool bAddLeadingSeparator) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569668)

Комментарий исходника

```
Returns the accessor part of the selector, with optional leading '.' separator.
```

<a id="sym-579247"></a>

## FPCGAttributePropertySelector::GetDisplayText

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 98 · function

```
FText FPCGAttributePropertySelector::GetDisplayText(bool bSkipDomain=false) const
```

AST · строки 98–98

```
98 Возвращает FText::FromString(ToString(bSkipDomain))
```

<a id="sym-579248"></a>

## FPCGAttributePropertySelector::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 101 · prototype

```
UE_API bool FPCGAttributePropertySelector::IsValid() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569673)

Комментарий исходника

```
Return true if the underlying name is valid.
```

<a id="sym-579249"></a>

## FPCGAttributePropertySelector::Update

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 104 · prototype

```
UE_API bool FPCGAttributePropertySelector::Update(const FStringView NewValue)
```

[Разбор связанной реализации](symbols-0570.md#sym-569676)

Комментарий исходника

```
Update the selector with an incoming string.
```

<a id="sym-579250"></a>

## FPCGAttributePropertySelector::Update

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 109 · prototype

```
UE_API bool FPCGAttributePropertySelector::Update(const char * NewValue)
```

[Разбор связанной реализации](symbols-0570.md#sym-569678)

Комментарий исходника

```
For deprecation of Update(const FString&)
@todo_pcg in another pass
UE_DEPRECATED(5.8, "Make sure to use the string view version")
```

<a id="sym-579251"></a>

## FPCGAttributePropertySelector::CreateFromOtherSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 112 · function

```
T FPCGAttributePropertySelector::CreateFromOtherSelector(const FPCGAttributePropertySelector & InOther)
```

AST · строки 112–118

```
114 Операция — static_assert(std::is_base_of_v<FPCGAttributePropertySelector, T>, "The type must be of base class 'FPCGAttributePropertySelector'");
115 Объявляет — T OutSelector;
116 Вызывает OutSelector.ImportFromOtherSelector(InOther)
117 Возвращает OutSelector
```

<a id="sym-579252"></a>

## FPCGAttributePropertySelector::CreateAttributeSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 122 · function

```
T FPCGAttributePropertySelector::CreateAttributeSelector(const FName AttributeName,const FName DomainName=NAME_None,const TArrayView<const FString> & InExtraNames={})
```

AST · строки 122–130

```
124 Операция — static_assert(std::is_base_of_v<FPCGAttributePropertySelector, T>, "The type must be of base class 'FPCGAttributePropertySelector'");
125 Объявляет — T Selector;
126 Вызывает Selector.SetDomainName(DomainName)
127 Вызывает Selector.SetAttributeName(AttributeName)
128 Записывает в Selector.GetExtraNamesMutable() значение InExtraNames
129 Возвращает Selector
```

<a id="sym-579253"></a>

## FPCGAttributePropertySelector::CreatePropertySelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 133 · function

```
T FPCGAttributePropertySelector::CreatePropertySelector(FName PropertyName,const FName DomainName=NAME_None,const TArrayView<const FString> & InExtraNames={})
```

AST · строки 133–141

```
135 Операция — static_assert(std::is_base_of_v<FPCGAttributePropertySelector, T>, "The type must be of base class 'FPCGAttributePropertySelector'");
136 Объявляет — T Selector;
137 Вызывает Selector.SetDomainName(DomainName)
138 Вызывает Selector.SetPropertyName(PropertyName)
139 Записывает в Selector.GetExtraNamesMutable() значение InExtraNames
140 Возвращает Selector
```

<a id="sym-579254"></a>

## FPCGAttributePropertySelector::CreatePointPropertySelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 144 · function

```
T FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties PointProperty,const FName DomainName=NAME_None,const TArrayView<const FString> & InExtraNames={})
```

AST · строки 144–152

```
146 Операция — static_assert(std::is_base_of_v<FPCGAttributePropertySelector, T>, "The type must be of base class 'FPCGAttributePropertySelector'");
147 Объявляет — T Selector;
148 Вызывает Selector.SetDomainName(DomainName)
149 Вызывает Selector.SetPointProperty(PointProperty)
150 Записывает в Selector.GetExtraNamesMutable() значение InExtraNames
151 Возвращает Selector
```

<a id="sym-579255"></a>

## FPCGAttributePropertySelector::CreateExtraPropertySelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 155 · function

```
T FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties ExtraProperty,const FName DomainName=NAME_None,const TArrayView<const FString> & InExtraNames={})
```

AST · строки 155–163

```
157 Операция — static_assert(std::is_base_of_v<FPCGAttributePropertySelector, T>, "The type must be of base class 'FPCGAttributePropertySelector'");
158 Объявляет — T Selector;
159 Вызывает Selector.SetDomainName(DomainName)
160 Вызывает Selector.SetExtraProperty(ExtraProperty)
161 Записывает в Selector.GetExtraNamesMutable() значение InExtraNames
162 Возвращает Selector
```

<a id="sym-579256"></a>

## FPCGAttributePropertySelector::CreateSelectorFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 166 · function

```
T FPCGAttributePropertySelector::CreateSelectorFromString(const FStringView String)
```

AST · строки 166–172

```
168 Операция — static_assert(std::is_base_of_v<FPCGAttributePropertySelector, T>, "The type must be of base class 'FPCGAttributePropertySelector'");
169 Объявляет — T Selector;
170 Вызывает Selector.Update(String)
171 Возвращает Selector
```

<a id="sym-579257"></a>

## FPCGAttributePropertySelector::FPCGAttributePropertySelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 175 · function

```
FPCGAttributePropertySelector::FPCGAttributePropertySelector(const FName InName)
```

Передаёт управление SetAttributeName с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает SetAttributeName(InName)
```

<a id="sym-579258"></a>

## FPCGAttributePropertySelector::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 180 · function

```
FPCGAttributePropertySelector & FPCGAttributePropertySelector::operator =(const FName InName)
```

Границы Ctags · строки 180–184

```
182 Вызывает SetAttributeName(InName)
183 Возвращает *this
```

<a id="sym-579259"></a>

## FPCGAttributePropertySelector::operator FName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 186 · function

```
FPCGAttributePropertySelector::operator FName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–189

```
188 Возвращает GetName()
```

<a id="sym-579260"></a>

## FPCGAttributePropertySelector::ImportFromOtherSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 191 · prototype

```
UE_API void FPCGAttributePropertySelector::ImportFromOtherSelector(const FPCGAttributePropertySelector & InOther)
```

[Разбор связанной реализации](symbols-0570.md#sym-569672)

<a id="sym-579261"></a>

## FPCGAttributePropertySelector::AddToCrc

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 193 · prototype

```
UE_API void FPCGAttributePropertySelector::AddToCrc(FArchiveCrc32 & Ar) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569679)

<a id="sym-579262"></a>

## FPCGAttributePropertySelector::ExportTextItem

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 197 · prototype

```
UE_API bool FPCGAttributePropertySelector::ExportTextItem(FString & ValueStr,FPCGAttributePropertySelector const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569658)

<a id="sym-579263"></a>

## FPCGAttributePropertySelector::ImportTextItem

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 198 · prototype

```
UE_API bool FPCGAttributePropertySelector::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0570.md#sym-569659)

<a id="sym-579264"></a>

## FPCGAttributePropertySelector::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 200 · prototype

```
UE_API bool FPCGAttributePropertySelector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0570.md#sym-569656)

<a id="sym-579265"></a>

## FPCGAttributePropertySelector::PostSerialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 201 · prototype

```
UE_API void FPCGAttributePropertySelector::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0570.md#sym-569657)

<a id="sym-579266"></a>

## FPCGAttributePropertyInputSelector::FPCGAttributePropertyInputSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 239 · prototype

```
UE_API FPCGAttributePropertyInputSelector::FPCGAttributePropertyInputSelector()
```

[Разбор связанной реализации](symbols-0570.md#sym-569683)

<a id="sym-579267"></a>

## FPCGAttributePropertyInputSelector::CopyAndFixLast

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 242 · prototype

```
UE_API FPCGAttributePropertyInputSelector FPCGAttributePropertyInputSelector::CopyAndFixLast(const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569684)

Комментарий исходника

```
Get a copy of the selector, with @Last replaced by the right selector.
```

<a id="sym-579268"></a>

## FPCGAttributePropertyInputSelector::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 245 · prototype

```
UE_API bool FPCGAttributePropertyInputSelector::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0570.md#sym-569685)

Комментарий исходника

```
To support previously saved nodes, that used FPCGAttributePropertySelector, we need to define this function to de-serialize the new class using the old. And add a trait (see below).
```

<a id="sym-579269"></a>

## FPCGAttributePropertyInputSelector::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 248 · prototype

```
UE_API void FPCGAttributePropertyInputSelector::ApplyDeprecation(int32 InPCGCustomVersion)
```

[Разбор связанной реализации](symbols-0570.md#sym-569686)

Комментарий исходника

```
For older nodes, before the split between Input and Output, force any last attribute to be last created to preserve the old behavior. Will be called by the PCGSetting deprecation function. Not meant to be used otherwise.
```

<a id="sym-579270"></a>

## FPCGAttributePropertyOutputNoSourceSelector::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 258 · prototype

```
UE_API bool FPCGAttributePropertyOutputNoSourceSelector::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0570.md#sym-569687)

Комментарий исходника

```
To support previously saved nodes, that used FPCGAttributePropertySelector, we need to define this function to de-serialize the new class using the old. And add a trait (see below).
```

<a id="sym-579271"></a>

## FPCGAttributePropertyOutputSelector::FPCGAttributePropertyOutputSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 267 · prototype

```
UE_API FPCGAttributePropertyOutputSelector::FPCGAttributePropertyOutputSelector()
```

[Разбор связанной реализации](symbols-0570.md#sym-569688)

<a id="sym-579272"></a>

## FPCGAttributePropertyOutputSelector::CopyAndFixSource

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 270 · prototype

```
UE_API FPCGAttributePropertyOutputSelector FPCGAttributePropertyOutputSelector::CopyAndFixSource(const FPCGAttributePropertyInputSelector * InSourceSelector,const UPCGData * InOptionalData=nullptr) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569689)

Комментарий исходника

```
Get a copy of the selector, with @Source replaced by the right selector. Can add extra data for specific deprecation cases.
```

<a id="sym-579273"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetPointProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 319 · prototype

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetPointProperty(FPCGAttributePropertySelector & Selector,EPCGPointProperties InPointProperty,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569690)

<a id="sym-579274"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetAttributeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 322 · prototype

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetAttributeName(FPCGAttributePropertySelector & Selector,FName InAttributeName,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569691)

<a id="sym-579275"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetPropertyName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 325 · prototype

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetPropertyName(FPCGAttributePropertySelector & Selector,FName InPropertyName,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569692)

<a id="sym-579276"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetExtraProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 328 · prototype

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetExtraProperty(FPCGAttributePropertySelector & Selector,EPCGExtraProperties InExtraProperty,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569694)

<a id="sym-579277"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetDomainName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 331 · prototype

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetDomainName(FPCGAttributePropertySelector & Selector,FName InDomainName,bool bResetExtraNames=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569693)

<a id="sym-579278"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetSelection

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 334 · prototype

```
EPCGAttributePropertySelection UPCGAttributePropertySelectorBlueprintHelpers::GetSelection(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569695)

<a id="sym-579279"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetPointProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 337 · prototype

```
EPCGPointProperties UPCGAttributePropertySelectorBlueprintHelpers::GetPointProperty(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569696)

<a id="sym-579280"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetAttributeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 340 · prototype

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetAttributeName(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569697)

<a id="sym-579281"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetPropertyName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 343 · prototype

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetPropertyName(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569700)

<a id="sym-579282"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetDomainName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 346 · prototype

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetDomainName(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569701)

<a id="sym-579283"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetExtraProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 349 · prototype

```
EPCGExtraProperties UPCGAttributePropertySelectorBlueprintHelpers::GetExtraProperty(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569698)

<a id="sym-579284"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetExtraNames

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 352 · prototype

```
const TArray<FString> & UPCGAttributePropertySelectorBlueprintHelpers::GetExtraNames(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569699)

<a id="sym-579285"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetName

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 355 · prototype

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetName(const FPCGAttributePropertySelector & Selector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569702)

<a id="sym-579286"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixLast

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 358 · prototype

```
FPCGAttributePropertyInputSelector UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixLast(const FPCGAttributePropertyInputSelector & Selector,const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569703)

<a id="sym-579287"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixSource

Plugins/PCG/Source/PCG/Public/Metadata/PCGAttributePropertySelector.h, строка 361 · prototype

```
FPCGAttributePropertyOutputSelector UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixSource(const FPCGAttributePropertyOutputSelector & OutputSelector,const FPCGAttributePropertyInputSelector & InputSelector,const UPCGData * InOptionalData=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569704)

<a id="sym-579288"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 20 · prototype

```
ENUM_CLASS_FLAGS(EPCGSettingDefaultValueExtraFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-579289"></a>

## FPCGPinDefaultValueInfo::FPCGPinDefaultValueInfo

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 36 · prototype

```
FPCGPinDefaultValueInfo::FPCGPinDefaultValueInfo()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579290"></a>

## FPCGPinDefaultValueInfo::FPCGPinDefaultValueInfo

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 38 · function

```
FPCGPinDefaultValueInfo::FPCGPinDefaultValueInfo(FInitParams InParams)
```

AST · строки 38–43

```
39 Инициализирует — : CurrentType(InParams.InitialType) , AvailableTypes(MoveTemp(InParams.AvailableTypes)) , InitialType(InParams.InitialType) , InitialValue(MoveTemp(InParams.InitialValue))
43 Пустое тело функции.
```

<a id="sym-579291"></a>

## IPCGSettingsDefaultValueProvider::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 77 · function

```
bool IPCGSettingsDefaultValueProvider::DefaultValuesAreEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-579292"></a>

## IPCGSettingsDefaultValueProvider::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 80 · function

```
bool IPCGSettingsDefaultValueProvider::IsPinDefaultValueEnabled(FName PinLabel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-579293"></a>

## IPCGSettingsDefaultValueProvider::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 83 · function

```
bool IPCGSettingsDefaultValueProvider::IsPinDefaultValueActivated(FName PinLabel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-579294"></a>

## IPCGSettingsDefaultValueProvider::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 86 · function

```
EPCGMetadataTypes IPCGSettingsDefaultValueProvider::GetPinDefaultValueType(FName PinLabel) const
```

AST · строки 86–86

```
86 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-579295"></a>

## IPCGSettingsDefaultValueProvider::CreateInitialDefaultValueAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 89 · function

```
bool IPCGSettingsDefaultValueProvider::CreateInitialDefaultValueAttribute(FName PinLabel,UPCGMetadata * OutMetadata) const
```

AST · строки 89–97

```
91 Объявляет — EPCGMetadataTypes AttributeType = GetPinDefaultValueType(PinLabel);
92 Возвращает OutMetadata && PCGMetadataAttribute::CallbackWithRightType(static_cast<uint16>(AttributeType), [OutMetadata]<typename T>(T) -> bool { T Value = PCG::Private::MetadataTraits<T>::ZeroValue(); return nullptr != OutMetadata->CreateAttribute(NAME_None, Value, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false); })
```

<a id="sym-579296"></a>

## IPCGSettingsDefaultValueProvider::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 101 · function

```
bool IPCGSettingsDefaultValueProvider::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-579297"></a>

## IPCGSettingsDefaultValueProvider::ResetDefaultValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 104 · function

```
void IPCGSettingsDefaultValueProvider::ResetDefaultValues()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-579298"></a>

## IPCGSettingsDefaultValueProvider::ResetDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 107 · function

```
void IPCGSettingsDefaultValueProvider::ResetDefaultValue(FName PinLabel)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-579299"></a>

## IPCGSettingsDefaultValueProvider::SetPinDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 110 · function

```
void IPCGSettingsDefaultValueProvider::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-579300"></a>

## IPCGSettingsDefaultValueProvider::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 113 · function

```
void IPCGSettingsDefaultValueProvider::ConvertPinDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-579301"></a>

## IPCGSettingsDefaultValueProvider::CanDefaultValueBeToggled

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 116 · function

```
bool IPCGSettingsDefaultValueProvider::CanDefaultValueBeToggled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-579302"></a>

## IPCGSettingsDefaultValueProvider::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 119 · prototype

```
void IPCGSettingsDefaultValueProvider::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated,bool bDirtySettings=true)
```

Явное объявление · строки 119–119

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-579303"></a>

## IPCGSettingsDefaultValueProvider::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 122 · function

```
FString IPCGSettingsDefaultValueProvider::GetPinDefaultValueAsString(FName PinLabel) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает FString()
```

<a id="sym-579304"></a>

## IPCGSettingsDefaultValueProvider::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 125 · function

```
FString IPCGSettingsDefaultValueProvider::GetPinInitialDefaultValueString(FName PinLabel) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает FString()
```

<a id="sym-579305"></a>

## IPCGSettingsDefaultValueProvider::GetDefaultValueExtraFlags

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 128 · function

```
EPCGSettingDefaultValueExtraFlags IPCGSettingsDefaultValueProvider::GetDefaultValueExtraFlags(FName PinLabel) const
```

AST · строки 128–128

```
128 Возвращает EPCGSettingDefaultValueExtraFlags::None
```

<a id="sym-579306"></a>

## IPCGSettingsDefaultValueProvider::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Metadata/PCGDefaultValueInterface.h, строка 134 · function

```
EPCGMetadataTypes IPCGSettingsDefaultValueProvider::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 134–134

```
134 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-579307"></a>

## FPCGInlineConstantState::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 24 · prototype

```
bool FPCGInlineConstantState::DefaultValuesAreEnabled() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569707)

Комментарий исходника

```
One or more pins on this node has a 'default value' and can be adjusted via an inline constant.
```

<a id="sym-579308"></a>

## FPCGInlineConstantState::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 27 · prototype

```
bool FPCGInlineConstantState::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569708)

Комментарий исходника

```
The specified pin can accommodate 'default value' inline constants.
```

<a id="sym-579309"></a>

## FPCGInlineConstantState::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 30 · prototype

```
bool FPCGInlineConstantState::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569709)

Комментарий исходника

```
The specified pin has a 'default value' currently activated.
```

<a id="sym-579310"></a>

## FPCGInlineConstantState::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 33 · prototype

```
EPCGMetadataTypes FPCGInlineConstantState::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569710)

Комментарий исходника

```
Get the current 'default value' type, if supported, for the pin.
```

<a id="sym-579311"></a>

## FPCGInlineConstantState::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 36 · prototype

```
const UPCGParamData * FPCGInlineConstantState::CreateDefaultValueParamData(FPCGContext * InContext,FName PropertyKey,FName AttributeName=NAME_None) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569711)

Комментарий исходника

```
Create a Param Data with the inline constant default value properties inserted as metadata.
```

<a id="sym-579312"></a>

## FPCGInlineConstantState::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 40 · prototype

```
bool FPCGInlineConstantState::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569712)

Комментарий исходника

```
Returns true if the pin supports the provided metadata type.
```

<a id="sym-579313"></a>

## FPCGInlineConstantState::PinIsMapped

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 43 · prototype

```
bool FPCGInlineConstantState::PinIsMapped(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569713)

Комментарий исходника

```
Returns true if the pin has been registered for default values.
```

<a id="sym-579314"></a>

## FPCGInlineConstantState::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 46 · prototype

```
EPCGMetadataTypes FPCGInlineConstantState::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569714)

Комментарий исходника

```
For the initial 'default value' type of the pin.
```

<a id="sym-579315"></a>

## FPCGInlineConstantState::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 49 · prototype

```
FString FPCGInlineConstantState::GetPinDefaultValueAsString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569715)

Комментарий исходника

```
Get the 'default value', if supported, for the pin.
```

<a id="sym-579316"></a>

## FPCGInlineConstantState::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 52 · prototype

```
FString FPCGInlineConstantState::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569716)

Комментарий исходника

```
Get the initial 'default value' of the pin.
```

<a id="sym-579317"></a>

## FPCGInlineConstantState::GetDefaultValueExtraFlags

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 55 · prototype

```
EPCGSettingDefaultValueExtraFlags FPCGInlineConstantState::GetDefaultValueExtraFlags(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569717)

Комментарий исходника

```
Extra flags related to displaying the value.
```

<a id="sym-579318"></a>

## FPCGInlineConstantState::AddDefaultValueToPin

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 58 · prototype

```
bool FPCGInlineConstantState::AddDefaultValueToPin(FName PinLabel,FPCGPinDefaultValueInfo::FInitParams InitParams=FPCGPinDefaultValueInfo::FInitParams{})
```

[Разбор связанной реализации](symbols-0570.md#sym-569718)

Комментарий исходника

```
Register a pin for inline constant support. Returns false if already registered.
```

<a id="sym-579319"></a>

## FPCGInlineConstantState::RemoveDefaultValueFromPin

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 61 · prototype

```
bool FPCGInlineConstantState::RemoveDefaultValueFromPin(FName PinLabel)
```

[Разбор связанной реализации](symbols-0570.md#sym-569719)

Комментарий исходника

```
Unregister a pin from inline constant support. Returns false if not registered.
```

<a id="sym-579320"></a>

## FPCGInlineConstantState::ResetDefaultValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 64 · prototype

```
bool FPCGInlineConstantState::ResetDefaultValues()
```

[Разбор связанной реализации](symbols-0570.md#sym-569720)

Комментарий исходника

```
Reset all values to their initial type/value. Returns true if any reset occurred.
```

<a id="sym-579321"></a>

## FPCGInlineConstantState::ResetDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 67 · prototype

```
bool FPCGInlineConstantState::ResetDefaultValue(FName PinLabel)
```

[Разбор связанной реализации](symbols-0570.md#sym-569721)

Комментарий исходника

```
Reset a single pin's value. Returns true if reset occurred.
```

<a id="sym-579322"></a>

## FPCGInlineConstantState::SetPinDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 70 · prototype

```
bool FPCGInlineConstantState::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569722)

Комментарий исходника

```
Set the pin's default value string directly. Returns true if value changed.
```

<a id="sym-579323"></a>

## FPCGInlineConstantState::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 73 · prototype

```
bool FPCGInlineConstantState::ConvertPinDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569723)

Комментарий исходника

```
Attempt a metadata type conversion. Returns true if conversion occurred.
```

<a id="sym-579324"></a>

## FPCGInlineConstantState::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 76 · prototype

```
bool FPCGInlineConstantState::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated)
```

[Разбор связанной реализации](symbols-0570.md#sym-569724)

Комментарий исходника

```
Set the default value to active/inactive. Returns true if activation state changed.
```

<a id="sym-579325"></a>

## FPCGInlineConstantState::ResetDefaultValueInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 81 · prototype

```
void FPCGInlineConstantState::ResetDefaultValueInternal(FName PinLabel)
```

[Разбор связанной реализации](symbols-0570.md#sym-569725)

<a id="sym-579326"></a>

## IPCGSettingsInlineConstant::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 115 · prototype

```
const UPCGParamData * IPCGSettingsInlineConstant::CreateDefaultValueParamData(FPCGContext * InContext,FName PropertyKey,FName AttributeName=NAME_None) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569726)

Комментарий исходника

```
Creates a Param Data with the inline constant default value properties inserted as metadata.
```

<a id="sym-579327"></a>

## IPCGSettingsInlineConstant::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 118 · prototype

```
bool IPCGSettingsInlineConstant::DefaultValuesAreEnabled() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569727)

Комментарий исходника

```
~Begin IPCGSettingsDefaultValueProvider interface
```

<a id="sym-579328"></a>

## IPCGSettingsInlineConstant::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 119 · prototype

```
bool IPCGSettingsInlineConstant::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569728)

<a id="sym-579329"></a>

## IPCGSettingsInlineConstant::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 120 · prototype

```
bool IPCGSettingsInlineConstant::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569729)

<a id="sym-579330"></a>

## IPCGSettingsInlineConstant::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 121 · prototype

```
EPCGMetadataTypes IPCGSettingsInlineConstant::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569730)

<a id="sym-579331"></a>

## IPCGSettingsInlineConstant::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 124 · prototype

```
bool IPCGSettingsInlineConstant::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569731)

<a id="sym-579332"></a>

## IPCGSettingsInlineConstant::ResetDefaultValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 125 · prototype

```
void IPCGSettingsInlineConstant::ResetDefaultValues()
```

[Разбор связанной реализации](symbols-0570.md#sym-569732)

<a id="sym-579333"></a>

## IPCGSettingsInlineConstant::ResetDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 126 · prototype

```
void IPCGSettingsInlineConstant::ResetDefaultValue(FName PinLabel)
```

[Разбор связанной реализации](symbols-0570.md#sym-569733)

<a id="sym-579334"></a>

## IPCGSettingsInlineConstant::SetPinDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 127 · prototype

```
void IPCGSettingsInlineConstant::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569734)

<a id="sym-579335"></a>

## IPCGSettingsInlineConstant::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 128 · prototype

```
void IPCGSettingsInlineConstant::ConvertPinDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569735)

<a id="sym-579336"></a>

## IPCGSettingsInlineConstant::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 129 · prototype

```
void IPCGSettingsInlineConstant::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated,bool bDirtySettings=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569736)

<a id="sym-579337"></a>

## IPCGSettingsInlineConstant::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 130 · prototype

```
FString IPCGSettingsInlineConstant::GetPinDefaultValueAsString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569737)

<a id="sym-579338"></a>

## IPCGSettingsInlineConstant::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 131 · prototype

```
FString IPCGSettingsInlineConstant::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569738)

<a id="sym-579339"></a>

## IPCGSettingsInlineConstant::GetDefaultValueExtraFlags

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 132 · prototype

```
EPCGSettingDefaultValueExtraFlags IPCGSettingsInlineConstant::GetDefaultValueExtraFlags(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569739)

<a id="sym-579340"></a>

## IPCGSettingsInlineConstant::GetInlineConstantState

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 138 · prototype

```
const FPCGInlineConstantState * IPCGSettingsInlineConstant::GetInlineConstantState() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-579341"></a>

## IPCGSettingsInlineConstant::GetMutableInlineConstantState

Plugins/PCG/Source/PCG/Public/Metadata/PCGInlineConstantInterface.h, строка 141 · prototype

```
FPCGInlineConstantState * IPCGSettingsInlineConstant::GetMutableInlineConstantState()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-579342"></a>

## FPCGMetadataInitializeParams::FPCGMetadataInitializeParams

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 23 · function

```
FPCGMetadataInitializeParams::FPCGMetadataInitializeParams(const UPCGMetadata * InParent)
```

AST · строки 23–25

```
24 Инициализирует — : Parent(InParent)
25 Пустое тело функции.
```

<a id="sym-579343"></a>

## FPCGMetadataInitializeParams::FPCGMetadataInitializeParams

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 28 · prototype

```
FPCGMetadataInitializeParams::FPCGMetadataInitializeParams(const UPCGMetadata * InParent,const TArray<PCGMetadataEntryKey> * InOptionalEntriesToCopy)
```

[Разбор связанной реализации](symbols-0570.md#sym-569753)

Комментарий исходника

```
Will create a new DomainInitializeParams with the Default metadata domain, to ease deprecation.
```

<a id="sym-579344"></a>

## FPCGMetadataInitializeParams::FPCGMetadataInitializeParams

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 31 · prototype

```
FPCGMetadataInitializeParams::FPCGMetadataInitializeParams(const UPCGMetadata * InParent,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode=EPCGMetadataFilterMode::ExcludeAttributes,EPCGStringMatchingOperator InMatchOperator=EPCGStringMatchingOperator::Equal,const TArray<PCGMetadataEntryKey> * InOptionalEntriesToCopy=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569754)

Комментарий исходника

```
Will create a new DomainInitializeParams with the Default metadata domain, to ease deprecation.
```

<a id="sym-579345"></a>

## FPCGMetadataInitializeParams::PopulateDomainInitializeParamsFromParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 37 · prototype

```
void FPCGMetadataInitializeParams::PopulateDomainInitializeParamsFromParent()
```

[Разбор связанной реализации](symbols-0570.md#sym-569755)

<a id="sym-579346"></a>

## UPCGMetadata::UPCGMetadata

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 61 · prototype

```
UE_API UPCGMetadata::UPCGMetadata(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0570.md#sym-569756)

<a id="sym-579347"></a>

## UPCGMetadata::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 64 · prototype

```
UE_API void UPCGMetadata::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0570.md#sym-569759)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-579348"></a>

## UPCGMetadata::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 65 · prototype

```
UE_API void UPCGMetadata::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0570.md#sym-569760)

<a id="sym-579349"></a>

## UPCGMetadata::SetupDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 69 · prototype

```
UE_API void UPCGMetadata::SetupDomain(FPCGMetadataDomainID DomainID,bool bIsDefault)
```

[Разбор связанной реализации](symbols-0570.md#sym-569757)

Комментарий исходника

```
To be called by the outer pcg data to initialize the domains supported for this data. Can mark this one as default, will override previously set default.
```

<a id="sym-579350"></a>

## UPCGMetadata::SetupDomainsFromPCGDataType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 73 · function

```
void UPCGMetadata::SetupDomainsFromPCGDataType()
```

AST · строки 73–73

```
73 Вызывает SetupDomainsFromPCGDataType(DataType::StaticClass())
```

<a id="sym-579351"></a>

## UPCGMetadata::SetupDomainsFromPCGDataType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 75 · prototype

```
UE_API void UPCGMetadata::SetupDomainsFromPCGDataType(const TSubclassOf<UPCGData> & PCGDataType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569758)

<a id="sym-579352"></a>

## UPCGMetadata::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 79 · prototype

```
UE_API void UPCGMetadata::Initialize(const UPCGMetadata * InParent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569766)

Комментарий исходника

```
Initializes the metadata from a parent metadata, if any (can be null). Copies attributes and values.
```

<a id="sym-579353"></a>

## UPCGMetadata::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 82 · prototype

```
UE_API void UPCGMetadata::Initialize(const UPCGMetadata * InParent,bool bAddAttributesFromParent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569767)

Комментарий исходника

```
Initializes the metadata from a parent metadata, if any (can be null) with the option to not add attributes from the parent.
```

<a id="sym-579354"></a>

## UPCGMetadata::Initialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 84 · prototype

```
UE_API void UPCGMetadata::Initialize(const FPCGMetadataInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569769)

<a id="sym-579355"></a>

## UPCGMetadata::InitializeWithAttributeFilter

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 94 · prototype

```
UE_API void UPCGMetadata::InitializeWithAttributeFilter(const UPCGMetadata * InParent,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode=EPCGMetadataFilterMode::ExcludeAttributes,EPCGStringMatchingOperator InMatchOperator=EPCGStringMatchingOperator::Equal)
```

[Разбор связанной реализации](symbols-0570.md#sym-569768)

Комментарий исходника

```
Initializes the metadata from a parent metadata. Copies attributes and values.
@param InParent              The parent metadata to use as a template, if any (can be null).
@param InFilteredAttributes  Optional list of attributes to exclude or include when adding the attributes from the parent.
@param InFilterMode          Defines attribute filter operation.
@param InMatchOperator       How to match the names for the filtering
```

<a id="sym-579356"></a>

## UPCGMetadata::InitializeAsCopy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 97 · prototype

```
UE_API void UPCGMetadata::InitializeAsCopy(const UPCGMetadata * InMetadataToCopy,const TArray<PCGMetadataEntryKey> * InOptionalEntriesToCopy=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569772)

<a id="sym-579357"></a>

## UPCGMetadata::InitializeAsCopy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 100 · prototype

```
UE_API void UPCGMetadata::InitializeAsCopy(const FPCGMetadataInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569774)

Комментарий исходника

```
Initializes the metadata from a parent metadata by copying all attributes to it.
```

<a id="sym-579358"></a>

## UPCGMetadata::InitializeAsCopyWithAttributeFilter

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 103 · prototype

```
UE_API void UPCGMetadata::InitializeAsCopyWithAttributeFilter(const UPCGMetadata * InMetadataToCopy,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode=EPCGMetadataFilterMode::ExcludeAttributes,const TArray<PCGMetadataEntryKey> * InOptionalEntriesToCopy=nullptr,EPCGStringMatchingOperator InMatchOperator=EPCGStringMatchingOperator::Equal)
```

[Разбор связанной реализации](symbols-0570.md#sym-569773)

<a id="sym-579359"></a>

## UPCGMetadata::AddAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 107 · prototype

```
UE_API void UPCGMetadata::AddAttributes(const UPCGMetadata * InOther)
```

[Разбор связанной реализации](symbols-0570.md#sym-569777)

Комментарий исходника

```
Creates missing attributes from another metadata if they are not currently present - note that this does not copy values
```

<a id="sym-579360"></a>

## UPCGMetadata::AddAttributesFiltered

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 117 · prototype

```
UE_API void UPCGMetadata::AddAttributesFiltered(const UPCGMetadata * InOther,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode=EPCGMetadataFilterMode::ExcludeAttributes,EPCGStringMatchingOperator InMatchOperator=EPCGStringMatchingOperator::Equal)
```

[Разбор связанной реализации](symbols-0570.md#sym-569778)

Комментарий исходника

```
Creates missing attributes from another metadata if they are not currently present - note that this does not copy values.
@param InOther               The other metadata to obtain a list of attributes from.
@param InFilteredAttributes  Optional list of attributes to exclude or include when adding the attributes.
@param InFilterMode          Defines attribute filter operation.
@param InMatchOperator       How to match the names for the filtering
```

<a id="sym-579361"></a>

## UPCGMetadata::AddAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 119 · prototype

```
UE_API void UPCGMetadata::AddAttributes(const FPCGMetadataInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569779)

<a id="sym-579362"></a>

## UPCGMetadata::BP_AddAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 123 · prototype

```
UE_API void UPCGMetadata::BP_AddAttribute(const UPCGMetadata * InOther,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569782)

Комментарий исходника

```
Creates missing attribute from another metadata if it is not currently present - note that this does not copy values
```

<a id="sym-579363"></a>

## UPCGMetadata::AddAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 125 · prototype

```
UE_API void UPCGMetadata::AddAttribute(const UPCGMetadata * InOther,FPCGAttributeIdentifier AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569783)

<a id="sym-579364"></a>

## UPCGMetadata::CopyAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 129 · prototype

```
UE_API void UPCGMetadata::CopyAttributes(const UPCGMetadata * InOther)
```

[Разбор связанной реализации](symbols-0570.md#sym-569784)

Комментарий исходника

```
Copies attributes from another metadata, including entries & values. Warning: this is intended when dealing with the same data set
```

<a id="sym-579365"></a>

## UPCGMetadata::BP_CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 133 · prototype

```
UE_API void UPCGMetadata::BP_CopyAttribute(const UPCGMetadata * InOther,FName AttributeToCopy,FName NewAttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569786)

Комментарий исходника

```
Copies an attribute from another metadata, including entries & values. Warning: this is intended when dealing with the same data set
```

<a id="sym-579366"></a>

## UPCGMetadata::CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 135 · prototype

```
UE_API void UPCGMetadata::CopyAttribute(const UPCGMetadata * InOther,FPCGAttributeIdentifier AttributeToCopy,FName NewAttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569787)

<a id="sym-579367"></a>

## UPCGMetadata::CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 138 · prototype

```
UE_API FPCGMetadataAttributeBase * UPCGMetadata::CopyAttribute(const FPCGMetadataAttributeBase * OriginalAttribute,FPCGAttributeIdentifier NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

[Разбор связанной реализации](symbols-0570.md#sym-569819)

Комментарий исходника

```
Copies another attribute, with options to keep its parent and copy entries/values
```

<a id="sym-579368"></a>

## UPCGMetadata::GetParentPtr

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 141 · function

```
TWeakObjectPtr<const UPCGMetadata> UPCGMetadata::GetParentPtr() const
```

AST · строки 141–141

```
141 Возвращает Parent
```

<a id="sym-579369"></a>

## UPCGMetadata::GetParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 142 · function

```
const UPCGMetadata * UPCGMetadata::GetParent() const
```

Возвращает результат Parent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Parent.Get()
```

<a id="sym-579370"></a>

## UPCGMetadata::GetRoot

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 143 · prototype

```
UE_API const UPCGMetadata * UPCGMetadata::GetRoot() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569788)

<a id="sym-579371"></a>

## UPCGMetadata::HasParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 144 · prototype

```
UE_API bool UPCGMetadata::HasParent(const UPCGMetadata * InTentativeParent) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569789)

<a id="sym-579372"></a>

## UPCGMetadata::Flatten

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 148 · prototype

```
UE_API void UPCGMetadata::Flatten()
```

[Разбор связанной реализации](symbols-0570.md#sym-569790)

Комментарий исходника

```
Unparents current metadata by flattening the attributes (values, entries, etc.) and potentially compress the data to remove unused values.
```

<a id="sym-579373"></a>

## UPCGMetadata::FlattenImpl

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 151 · prototype

```
UE_API void UPCGMetadata::FlattenImpl()
```

[Разбор связанной реализации](symbols-0570.md#sym-569791)

Комментарий исходника

```
Unparents current metadata by flattening the attributes (values, entries, etc.)
```

<a id="sym-579374"></a>

## UPCGMetadata::FlattenAndCompress

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 154 · prototype

```
UE_API bool UPCGMetadata::FlattenAndCompress(const TArray<PCGMetadataEntryKey> & InEntryKeysToKeep)
```

[Разбор связанной реализации](symbols-0570.md#sym-569793)

<a id="sym-579375"></a>

## UPCGMetadata::FlattenAndCompress

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 157 · prototype

```
UE_API bool UPCGMetadata::FlattenAndCompress(const TMap<FPCGMetadataDomainID,TArrayView<const PCGMetadataEntryKey>> & InEntryKeysToKeepMapping)
```

[Разбор связанной реализации](symbols-0570.md#sym-569795)

Комментарий исходника

```
Unparents current metadata, flatten attribute and only keep the entries specified. Return true if something has changed and keys needs be updated.
```

<a id="sym-579376"></a>

## UPCGMetadata::CreateInteger32Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 161 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateInteger32Attribute(FName AttributeName,int32 DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Комментарий исходника

```
TODO: Will be moved at the end of the class before commit, as they are functions planned to be deprecated.
```

<a id="sym-579377"></a>

## UPCGMetadata::CreateInteger64Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 164 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateInteger64Attribute(FName AttributeName,int64 DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579378"></a>

## UPCGMetadata::CreateFloatAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 167 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateFloatAttribute(FName AttributeName,float DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579379"></a>

## UPCGMetadata::CreateDoubleAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 170 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateDoubleAttribute(FName AttributeName,double DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579380"></a>

## UPCGMetadata::CreateVectorAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 173 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateVectorAttribute(FName AttributeName,FVector DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579381"></a>

## UPCGMetadata::CreateVector4Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 176 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateVector4Attribute(FName AttributeName,FVector4 DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579382"></a>

## UPCGMetadata::CreateVector2Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 179 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateVector2Attribute(FName AttributeName,FVector2D DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579383"></a>

## UPCGMetadata::CreateRotatorAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 182 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateRotatorAttribute(FName AttributeName,FRotator DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579384"></a>

## UPCGMetadata::CreateQuatAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 185 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateQuatAttribute(FName AttributeName,FQuat DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579385"></a>

## UPCGMetadata::CreateTransformAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 188 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateTransformAttribute(FName AttributeName,FTransform DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579386"></a>

## UPCGMetadata::CreateStringAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 191 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateStringAttribute(FName AttributeName,FString DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579387"></a>

## UPCGMetadata::CreateNameAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 194 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateNameAttribute(FName AttributeName,FName DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579388"></a>

## UPCGMetadata::CreateBoolAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 197 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateBoolAttribute(FName AttributeName,bool DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579389"></a>

## UPCGMetadata::CreateSoftObjectPathAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 200 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateSoftObjectPathAttribute(FName AttributeName,const FSoftObjectPath & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579390"></a>

## UPCGMetadata::CreateSoftClassPathAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 203 · prototype

```
UE_API UPCGMetadata * UPCGMetadata::CreateSoftClassPathAttribute(FName AttributeName,const FSoftClassPath & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-579391"></a>

## UPCGMetadata::CreateAttributeFromProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 211 · prototype

```
UE_API bool UPCGMetadata::CreateAttributeFromProperty(FPCGAttributeIdentifier AttributeName,const UObject * Object,const FProperty * Property)
```

Комментарий исходника

```
Creates an attribute given a property.
@param AttributeName: Target attribute to create
@param Object: Object to get the property value from
@param Property: The property to set from
@returns true if the attribute creation succeeded
```

<a id="sym-579392"></a>

## UPCGMetadata::CreateAttributeFromDataProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 219 · prototype

```
UE_API bool UPCGMetadata::CreateAttributeFromDataProperty(FPCGAttributeIdentifier AttributeName,const void * Data,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0570.md#sym-569812)

Комментарий исходника

```
Creates an attribute given a property.
@param AttributeName: Target attribute to create
@param Data: Data pointer to get the property value from
@param Property: The property to set from
@returns true if the attribute creation succeeded
```

<a id="sym-579393"></a>

## UPCGMetadata::SetAttributeFromProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 229 · prototype

```
UE_API bool UPCGMetadata::SetAttributeFromProperty(FPCGAttributeIdentifier AttributeName,PCGMetadataEntryKey & EntryKey,const UObject * Object,const FProperty * Property,bool bCreate)
```

[Разбор связанной реализации](symbols-0570.md#sym-569813)

Комментарий исходника

```
Set an attribute given a property and its value.
@param AttributeName: Target attribute to set the property's value to
@param EntryKey: Metadata entry key to set the value to
@param Object: Object to get the property value from
@param Property: The property to set from
@param bCreate: If true and the attribute doesn't exists, it will create an attribute based on the property type
@returns true if the attribute creation (if required) and the value set succeeded
```

<a id="sym-579394"></a>

## UPCGMetadata::SetAttributeFromDataProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 239 · prototype

```
UE_API bool UPCGMetadata::SetAttributeFromDataProperty(FPCGAttributeIdentifier AttributeName,PCGMetadataEntryKey & EntryKey,const void * Data,const FProperty * Property,bool bCreate)
```

[Разбор связанной реализации](symbols-0570.md#sym-569814)

Комментарий исходника

```
Set an attribute given a property and its value.
@param AttributeName: Target attribute to set the property's value to
@param EntryKey: Metadata entry key to set the value to
@param Data: Data pointer to get the property value from
@param Property: The property to set from
@param bCreate: If true and the attribute doesn't exists, it will create an attribute based on the property type
@returns true if the attribute creation (if required) and the value set succeeded
```

<a id="sym-579395"></a>

## UPCGMetadata::GetMutableAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 243 · prototype

```
UE_API FPCGMetadataAttributeBase * UPCGMetadata::GetMutableAttribute(FPCGAttributeIdentifier AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569797)

Комментарий исходника

```
Get attributes
```

<a id="sym-579396"></a>

## UPCGMetadata::GetConstAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 244 · prototype

```
UE_API const FPCGMetadataAttributeBase * UPCGMetadata::GetConstAttribute(FPCGAttributeIdentifier AttributeName) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569798)

<a id="sym-579397"></a>

## UPCGMetadata::BP_HasAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 247 · prototype

```
UE_API bool UPCGMetadata::BP_HasAttribute(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569799)

<a id="sym-579398"></a>

## UPCGMetadata::HasAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 248 · prototype

```
UE_API bool UPCGMetadata::HasAttribute(FPCGAttributeIdentifier AttributeName) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569800)

<a id="sym-579399"></a>

## UPCGMetadata::HasCommonAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 251 · prototype

```
UE_API bool UPCGMetadata::HasCommonAttributes(const UPCGMetadata * InMetadata) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569801)

<a id="sym-579400"></a>

## UPCGMetadata::GetAttributeCount

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 255 · prototype

```
UE_API int32 UPCGMetadata::GetAttributeCount() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569803)

Комментарий исходника

```
Return the number of attributes in this metadata.
```

<a id="sym-579401"></a>

## UPCGMetadata::GetMutableTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 258 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::GetMutableTypedAttribute(FPCGAttributeIdentifier AttributeName)
```

[Разбор связанной реализации](symbols-0580.md#sym-579483)

<a id="sym-579402"></a>

## UPCGMetadata::GetMutableTypedAttribute_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 262 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::GetMutableTypedAttribute_Unsafe(FPCGAttributeIdentifier AttributeName)
```

[Разбор связанной реализации](symbols-0580.md#sym-579482)

<a id="sym-579403"></a>

## UPCGMetadata::GetConstTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 265 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)const FPCGMetadataAttribute<T> * UPCGMetadata::GetConstTypedAttribute(FPCGAttributeIdentifier AttributeName) const
```

[Разбор связанной реализации](symbols-0580.md#sym-579484)

<a id="sym-579404"></a>

## UPCGMetadata::GetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 269 · prototype

```
UE_API void UPCGMetadata::GetAttributes(TArray<FName> & AttributeNames,TArray<EPCGMetadataTypes> & AttributeTypes) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569805)

Комментарий исходника

```
Get all the attributes names and type on the default domain. If you need all the attributes on all domains, use GetAllAttributes.
```

<a id="sym-579405"></a>

## UPCGMetadata::GetAllAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 272 · prototype

```
UE_API void UPCGMetadata::GetAllAttributes(TArray<FPCGAttributeIdentifier> & AttributeNames,TArray<EPCGMetadataTypes> & AttributeTypes) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569806)

Комментарий исходника

```
Get all the attributes identifiers and their type for all domains.
```

<a id="sym-579406"></a>

## UPCGMetadata::GetLatestAttributeNameOrNone

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 275 · prototype

```
UE_API FName UPCGMetadata::GetLatestAttributeNameOrNone() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569809)

Комментарий исходника

```
Returns name of the most recently created attribute, or none if no attributes are present.
```

<a id="sym-579407"></a>

## UPCGMetadata::BP_DeleteAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 280 · prototype

```
UE_API void UPCGMetadata::BP_DeleteAttribute(FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569825)

Комментарий исходника

```
Due to stream inheriting, we might want to consider "hiding" parent stream and deleting local streams only
```

<a id="sym-579408"></a>

## UPCGMetadata::DeleteAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 282 · prototype

```
UE_API void UPCGMetadata::DeleteAttribute(FPCGAttributeIdentifier AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569826)

<a id="sym-579409"></a>

## UPCGMetadata::BP_CopyExistingAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 286 · prototype

```
UE_API bool UPCGMetadata::BP_CopyExistingAttribute(FName AttributeToCopy,FName NewAttributeName,bool bKeepParent=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569815)

Комментарий исходника

```
Copy attribute
```

<a id="sym-579410"></a>

## UPCGMetadata::CopyExistingAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 288 · prototype

```
UE_API bool UPCGMetadata::CopyExistingAttribute(FPCGAttributeIdentifier AttributeToCopy,FName NewAttributeName,bool bKeepParent=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569816)

<a id="sym-579411"></a>

## UPCGMetadata::BP_RenameAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 292 · prototype

```
UE_API bool UPCGMetadata::BP_RenameAttribute(FName AttributeToRename,FName NewAttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569821)

Комментарий исходника

```
Rename attribute
```

<a id="sym-579412"></a>

## UPCGMetadata::RenameAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 294 · prototype

```
UE_API bool UPCGMetadata::RenameAttribute(FPCGAttributeIdentifier AttributeToRename,FName NewAttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569822)

<a id="sym-579413"></a>

## UPCGMetadata::BP_ClearAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 298 · prototype

```
UE_API void UPCGMetadata::BP_ClearAttribute(FName AttributeToClear)
```

[Разбор связанной реализации](symbols-0570.md#sym-569823)

Комментарий исходника

```
Clear/Reinit attribute
```

<a id="sym-579414"></a>

## UPCGMetadata::ClearAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 300 · prototype

```
UE_API void UPCGMetadata::ClearAttribute(FPCGAttributeIdentifier AttributeToClear)
```

[Разбор связанной реализации](symbols-0570.md#sym-569824)

<a id="sym-579415"></a>

## UPCGMetadata::ChangeAttributeType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 303 · prototype

```
UE_API bool UPCGMetadata::ChangeAttributeType(FPCGAttributeIdentifier AttributeName,const FPCGMetadataAttributeDesc & AttributeNewDesc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569827)

Комментарий исходника

```
Change type of an attribute
```

<a id="sym-579416"></a>

## UPCGMetadata::ChangeAttributeType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 306 · prototype

```
UE_API bool UPCGMetadata::ChangeAttributeType(FPCGAttributeIdentifier AttributeName,int16 AttributeNewType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569828)

<a id="sym-579417"></a>

## UPCGMetadata::AddEntry

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 310 · prototype

```
UE_API int64 UPCGMetadata::AddEntry(int64 ParentEntryKey=-1)
```

[Разбор связанной реализации](symbols-0570.md#sym-569831)

Комментарий исходника

```
Adds a unique entry key to the metadata
```

<a id="sym-579418"></a>

## UPCGMetadata::AddEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 313 · prototype

```
UE_API TArray<int64> UPCGMetadata::AddEntries(TArrayView<const int64> ParentEntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569832)

Комментарий исходника

```
Adds a unique entry key to the metadata for all the parent entry keys.
```

<a id="sym-579419"></a>

## UPCGMetadata::AddEntriesInPlace

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 316 · prototype

```
UE_API void UPCGMetadata::AddEntriesInPlace(TArrayView<int64 * > ParentEntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569833)

Комментарий исходника

```
Adds a unique entry key to the metadata for all the parent entry keys, in place.
```

<a id="sym-579420"></a>

## UPCGMetadata::AddEntryPlaceholder

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 323 · prototype

```
UE_API int64 UPCGMetadata::AddEntryPlaceholder()
```

[Разбор связанной реализации](symbols-0570.md#sym-569834)

Комментарий исходника

```
Advanced method.
  In a MT context, we might not want to add the entry directly (because of write lock). Call this to generate an unique index in the MT context
  And call AddDelayedEntries at the end when you want to add all the entries.
  Make sure to not call AddEntry in a different thread or even in the same thread if you use this function, or it will change all the indexes.
```

<a id="sym-579421"></a>

## UPCGMetadata::AddDelayedEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 330 · prototype

```
UE_API void UPCGMetadata::AddDelayedEntries(const TArray<TTuple<int64,int64>> & AllEntries)
```

[Разбор связанной реализации](symbols-0570.md#sym-569835)

Комментарий исходника

```
Advanced method.
  If you used AddEntryPlaceholder, call this function at the end of your MT processing to add all the entries in one shot.
  Make sure to call this one at the end!!
  @param AllEntries Array of pairs. First item is the EntryIndex generated by AddEntryPlaceholder, the second the ParentEntryKey (cf AddEntry)
```

<a id="sym-579422"></a>

## UPCGMetadata::InitializeOnSet

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 333 · prototype

```
UE_API bool UPCGMetadata::InitializeOnSet(PCGMetadataEntryKey & InOutKey,PCGMetadataEntryKey InParentKeyA=PCGInvalidEntryKey,const UPCGMetadata * InParentMetadataA=nullptr,PCGMetadataEntryKey InParentKeyB=PCGInvalidEntryKey,const UPCGMetadata * InParentMetadataB=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569836)

Комментарий исходника

```
Initializes the metadata entry key. Returns true if key set from either parent
```

<a id="sym-579423"></a>

## UPCGMetadata::GetParentKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 336 · prototype

```
UE_API PCGMetadataEntryKey UPCGMetadata::GetParentKey(PCGMetadataEntryKey LocalItemKey) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569837)

Комментарий исходника

```
Metadata chaining mechanism
```

<a id="sym-579424"></a>

## UPCGMetadata::GetParentKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 339 · prototype

```
UE_API void UPCGMetadata::GetParentKeys(TArrayView<PCGMetadataEntryKey> LocalItemKeys,const TBitArray<> * Mask=nullptr) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569838)

Комментарий исходника

```
Metadata chaining mechanism for bulk version. Can provide a mask to only update only a subset of the passed keys.
```

<a id="sym-579425"></a>

## UPCGMetadata::MergeAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 342 · prototype

```
UE_API void UPCGMetadata::MergeAttributes(PCGMetadataEntryKey InKeyA,const UPCGMetadata * InMetadataA,PCGMetadataEntryKey InKeyB,const UPCGMetadata * InMetadataB,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0570.md#sym-569841)

Комментарий исходника

```
Attributes operations
```

<a id="sym-579426"></a>

## UPCGMetadata::MergeAttributesSubset

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 343 · prototype

```
UE_API void UPCGMetadata::MergeAttributesSubset(PCGMetadataEntryKey InKeyA,const UPCGMetadata * InMetadataA,const UPCGMetadata * InMetadataSubetA,PCGMetadataEntryKey InKeyB,const UPCGMetadata * InMetadataB,const UPCGMetadata * InMetadataSubsetb,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0570.md#sym-569842)

<a id="sym-579427"></a>

## UPCGMetadata::ResetWeightedAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 345 · prototype

```
UE_API void UPCGMetadata::ResetWeightedAttributes(PCGMetadataEntryKey & OutKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569843)

<a id="sym-579428"></a>

## UPCGMetadata::AccumulateWeightedAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 346 · prototype

```
UE_API void UPCGMetadata::AccumulateWeightedAttributes(PCGMetadataEntryKey InKey,const UPCGMetadata * InMetadata,float Weight,bool bSetNonInterpolableAttributes,PCGMetadataEntryKey & OutKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569844)

<a id="sym-579429"></a>

## UPCGMetadata::SetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 348 · prototype

```
UE_API void UPCGMetadata::SetAttributes(PCGMetadataEntryKey InKey,const UPCGMetadata * InMetadata,PCGMetadataEntryKey & OutKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569849)

<a id="sym-579430"></a>

## UPCGMetadata::SetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 349 · prototype

```
UE_API void UPCGMetadata::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InOriginalKeys,const UPCGMetadata * InMetadata,const TArrayView<PCGMetadataEntryKey> * InOutOptionalKeys=nullptr,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569853)

<a id="sym-579431"></a>

## UPCGMetadata::SetAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 350 · prototype

```
UE_API void UPCGMetadata::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InKeys,const UPCGMetadata * InMetadata,const TArrayView<PCGMetadataEntryKey> & OutKeys,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569855)

<a id="sym-579432"></a>

## UPCGMetadata::MergePointAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 354 · prototype

```
UE_API void UPCGMetadata::MergePointAttributes(const FPCGPoint & InPointA,const FPCGPoint & InPointB,FPCGPoint & OutPoint,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0570.md#sym-569839)

Комментарий исходника

```
Attributes operations - shorthand for points
```

<a id="sym-579433"></a>

## UPCGMetadata::MergePointAttributesSubset

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 355 · prototype

```
UE_API void UPCGMetadata::MergePointAttributesSubset(const FPCGPoint & InPointA,const UPCGMetadata * InMetadataA,const UPCGMetadata * InMetadataSubetA,const FPCGPoint & InPointB,const UPCGMetadata * InMetadataB,const UPCGMetadata * InMetadataSubsetb,FPCGPoint & OutPoint,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0570.md#sym-569840)

<a id="sym-579434"></a>

## UPCGMetadata::SetPointAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 356 · prototype

```
UE_API void UPCGMetadata::SetPointAttributes(const TArrayView<const FPCGPoint> & InPoints,const UPCGMetadata * InMetadata,const TArrayView<FPCGPoint> & OutPoints,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569851)

<a id="sym-579435"></a>

## UPCGMetadata::MergeAttributesByKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 360 · prototype

```
UE_API void UPCGMetadata::MergeAttributesByKey(int64 KeyA,const UPCGMetadata * MetadataA,int64 KeyB,const UPCGMetadata * MetadataB,int64 TargetKey,EPCGMetadataOp Op,int64 & OutKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569856)

Комментарий исходника

```
Blueprint-friend versions
```

<a id="sym-579436"></a>

## UPCGMetadata::ResetWeightedAttributesByKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 363 · prototype

```
UE_API void UPCGMetadata::ResetWeightedAttributesByKey(int64 TargetKey,int64 & OutKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569858)

<a id="sym-579437"></a>

## UPCGMetadata::AccumulateWeightedAttributesByKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 366 · prototype

```
UE_API void UPCGMetadata::AccumulateWeightedAttributesByKey(int64 Key,const UPCGMetadata * Metadata,float Weight,bool bSetNonInterpolableAttributes,int64 TargetKey,int64 & OutKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-579438"></a>

## UPCGMetadata::SetAttributesByKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 369 · prototype

```
UE_API void UPCGMetadata::SetAttributesByKey(int64 Key,const UPCGMetadata * InMetadata,int64 TargetKey,int64 & OutKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569857)

<a id="sym-579439"></a>

## UPCGMetadata::MergePointAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 372 · prototype

```
UE_API void UPCGMetadata::MergePointAttributes(const FPCGPoint & PointA,const UPCGMetadata * MetadataA,const FPCGPoint & PointB,const UPCGMetadata * MetadataB,FPCGPoint & TargetPoint,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0570.md#sym-569860)

<a id="sym-579440"></a>

## UPCGMetadata::SetPointAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 375 · prototype

```
UE_API void UPCGMetadata::SetPointAttributes(const FPCGPoint & Point,const UPCGMetadata * Metadata,FPCGPoint & OutPoint)
```

[Разбор связанной реализации](symbols-0570.md#sym-569861)

<a id="sym-579441"></a>

## UPCGMetadata::ResetPointWeightedAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 378 · prototype

```
UE_API void UPCGMetadata::ResetPointWeightedAttributes(FPCGPoint & OutPoint)
```

[Разбор связанной реализации](symbols-0570.md#sym-569862)

<a id="sym-579442"></a>

## UPCGMetadata::AccumulatePointWeightedAttributes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 381 · prototype

```
UE_API void UPCGMetadata::AccumulatePointWeightedAttributes(const FPCGPoint & InPoint,const UPCGMetadata * InMetadata,float Weight,bool bSetNonInterpolableAttributes,FPCGPoint & OutPoint)
```

[Разбор связанной реализации](symbols-0570.md#sym-569863)

<a id="sym-579443"></a>

## UPCGMetadata::ComputePointWeightedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 383 · prototype

```
UE_API void UPCGMetadata::ComputePointWeightedAttribute(FPCGPoint & OutPoint,const TArrayView<TPair<const FPCGPoint *,float>> & InWeightedPoints,const UPCGMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569845)

<a id="sym-579444"></a>

## UPCGMetadata::ComputeWeightedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 384 · prototype

```
UE_API void UPCGMetadata::ComputeWeightedAttribute(PCGMetadataEntryKey & OutKey,const TArrayView<TPair<PCGMetadataEntryKey,float>> & InWeightedKeys,const UPCGMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569847)

<a id="sym-579445"></a>

## UPCGMetadata::GetItemKeyCountForParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 387 · prototype

```
UE_API int64 UPCGMetadata::GetItemKeyCountForParent() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569848)

<a id="sym-579446"></a>

## UPCGMetadata::GetLocalItemCount

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 388 · prototype

```
UE_API int64 UPCGMetadata::GetLocalItemCount() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569830)

<a id="sym-579447"></a>

## UPCGMetadata::GetItemCountForChild

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 392 · prototype

```
UE_API int64 UPCGMetadata::GetItemCountForChild() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569829)

Комментарий исходника

```
Return the number of entries in metadata including the parent entries.
```

<a id="sym-579448"></a>

## UPCGMetadata::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 400 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::CreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent)
```

[Разбор связанной реализации](symbols-0580.md#sym-579478)

Комментарий исходника

```
Create a new attribute. If the attribute already exists, it will raise a warning (use FindOrCreateAttribute if this usecase can arise)
If the attribute already exists but is of the wrong type, it will fail and return nullptr. Same if the name is invalid.
Return a typed attribute pointer, of the requested type T.
```

<a id="sym-579449"></a>

## UPCGMetadata::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 409 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * UPCGMetadata::CreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue,bool bAllowsInterpolation=true,bool bOverrideParent=true)
```

[Разбор связанной реализации](symbols-0580.md#sym-579479)

Комментарий исходника

```
Create a new attribute, that will be generic and not typed. This should never be static cast to a FPCGMetadataAttribute<T>* as this would
be undefined behavior.
If the attribute already exists, it will raise a warning (use FindOrCreateAttribute if this usecase can arise)
If the attribute already exists but is of the wrong type, it will fail and return nullptr. Same if the name is invalid.
```

<a id="sym-579450"></a>

## UPCGMetadata::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 416 · prototype

```
UE_API FPCGMetadataAttributeBase * UPCGMetadata::CreateAttribute(FPCGAttributeIdentifier AttributeName,const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation=true,bool bOverrideParent=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569762)

Комментарий исходника

```
Create a new attribute, that will be either generic or typed, depending the type given by the desc. The default value will not be set.
If the attribute already exists, it will raise a warning (use FindOrCreateAttribute if this usecase can arise)
If the attribute already exists but is of the wrong type, it will fail and return nullptr. Same if the name is invalid.
```

<a id="sym-579451"></a>

## UPCGMetadata::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 425 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::FindOrCreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue=T{},bool bAllowsInterpolation=true,bool bOverrideParent=true,bool bOverwriteIfTypeMismatch=true)
```

[Разбор связанной реализации](symbols-0580.md#sym-579480)

Комментарий исходника

```
Find or create an attribute. Follows CreateAttribute signature.
Extra boolean bOverwriteIfTypeMismatch allows to overwrite an existing attribute if the type mismatch.
Same as CreateAttribute, it will return nullptr if the attribute name is invalid.
Return a typed attribute pointer, of the requested type T.
```

<a id="sym-579452"></a>

## UPCGMetadata::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 434 · prototype

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * UPCGMetadata::FindOrCreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue=T{},bool bAllowsInterpolation=true,bool bOverrideParent=true,bool bOverwriteIfTypeMismatch=true)
```

[Разбор связанной реализации](symbols-0580.md#sym-579481)

Комментарий исходника

```
Find or create an attribute. Follows CreateAttribute signature.
Extra boolean bOverwriteIfTypeMismatch allows to overwrite an existing attribute if the type mismatch.
Same as CreateAttribute, it will return nullptr if the attribute name is invalid.
Return a generic attribute pointer
```

<a id="sym-579453"></a>

## UPCGMetadata::K2_InitializeAsCopy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 443 · prototype

```
UE_API void UPCGMetadata::K2_InitializeAsCopy(const UPCGMetadata * InMetadataToCopy,const TArray<int64> & InOptionalEntriesToCopy)
```

[Разбор связанной реализации](symbols-0570.md#sym-569763)

Комментарий исходника

```
Initializes the metadata from a parent metadata by copying all attributes to it.
@param InMetadataToCopy Metadata to copy from
@param InOptionalEntriesToCopy Optional array that contains the keys to copy over. This array order will be respected, so it can also be used to re-order entries. If empty, copy them all.
```

<a id="sym-579454"></a>

## UPCGMetadata::K2_InitializeAsCopyWithAttributeFilter

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 453 · prototype

```
UE_API void UPCGMetadata::K2_InitializeAsCopyWithAttributeFilter(const UPCGMetadata * InMetadataToCopy,const TSet<FName> & InFilteredAttributes,const TArray<int64> & InOptionalEntriesToCopy,EPCGMetadataFilterMode InFilterMode=EPCGMetadataFilterMode::ExcludeAttributes,EPCGStringMatchingOperator InMatchOperator=EPCGStringMatchingOperator::Equal)
```

[Разбор связанной реализации](symbols-0570.md#sym-569764)

Комментарий исходника

```
Initializes the metadata from a parent metadata by copy filtered attributes only to it
@param InMetadataToCopy         Metadata to copy from
@param InFilteredAttributes     Attributes to keep/exclude, can be empty.
@param InOptionalEntriesToCopy  Optional array that contains the keys to copy over. This array order will be respected, so it can also be used to re-order entries. If empty, copy them all.
@param InFilterMode             Filter to know if we should keep or exclude InFilteredAttributes.
@param InMatchOperator          How to match the names for the filtering
```

<a id="sym-579455"></a>

## UPCGMetadata::AddToCrc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 456 · prototype

```
UE_API void UPCGMetadata::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569765)

Комментарий исходника

```
Computes Crc from all attributes & keys from outer's data.
```

<a id="sym-579456"></a>

## UPCGMetadata::GetMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 459 · prototype

```
UE_API FPCGMetadataDomain * UPCGMetadata::GetMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID)
```

[Разбор связанной реализации](symbols-0570.md#sym-569747)

Комментарий исходника

```
Expected to be used when metadata domains are already setup.
```

<a id="sym-579457"></a>

## UPCGMetadata::GetMetadataDomainFromSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 460 · prototype

```
UE_API FPCGMetadataDomain * UPCGMetadata::GetMetadataDomainFromSelector(const FPCGAttributePropertySelector & InSelector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569748)

<a id="sym-579458"></a>

## UPCGMetadata::GetConstMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 463 · prototype

```
UE_API const FPCGMetadataDomain * UPCGMetadata::GetConstMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569749)

Комментарий исходника

```
Expected to be used when metadata domain are already setup.
```

<a id="sym-579459"></a>

## UPCGMetadata::GetConstMetadataDomainFromSelector

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 464 · prototype

```
UE_API const FPCGMetadataDomain * UPCGMetadata::GetConstMetadataDomainFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569750)

<a id="sym-579460"></a>

## UPCGMetadata::GetDefaultMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 466 · function

```
FPCGMetadataDomain * UPCGMetadata::GetDefaultMetadataDomain()
```

Возвращает результат GetMetadataDomain с аргументами PCGMetadataDomainID::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает GetMetadataDomain(PCGMetadataDomainID::Default)
```

<a id="sym-579461"></a>

## UPCGMetadata::GetConstDefaultMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 467 · function

```
const FPCGMetadataDomain * UPCGMetadata::GetConstDefaultMetadataDomain() const
```

Возвращает результат GetConstMetadataDomain с аргументами PCGMetadataDomainID::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–467

```
467 Возвращает GetConstMetadataDomain(PCGMetadataDomainID::Default)
```

<a id="sym-579462"></a>

## UPCGMetadata::MetadataDomainSupportsMultiEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 470 · prototype

```
UE_API bool UPCGMetadata::MetadataDomainSupportsMultiEntries(const FPCGMetadataDomainID & InDomainID) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569865)

Комментарий исходника

```
Mirror functions to be called on the outer data. If there is no outer, we will use the default object for a UPCGData.
```

<a id="sym-579463"></a>

## UPCGMetadata::MetadataDomainSupportsParenting

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 471 · prototype

```
UE_API bool UPCGMetadata::MetadataDomainSupportsParenting(const FPCGMetadataDomainID & InDomainID) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569866)

<a id="sym-579464"></a>

## UPCGMetadata::BP_GetMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 476 · prototype

```
FPCGMetadataDomainHandle UPCGMetadata::BP_GetMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID)
```

[Разбор связанной реализации](symbols-0570.md#sym-569868)

Комментарий исходника

```
Return a mutable metadata domain. Will allow for Create/Get/Set attributes. Should never be called on input data (as input data is const).
```

<a id="sym-579465"></a>

## UPCGMetadata::BP_GetConstMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 480 · prototype

```
FPCGMetadataDomainHandle UPCGMetadata::BP_GetConstMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569869)

Комментарий исходника

```
Return a const metadata domain. Will allow for Get attributes. Create/Set will fail.
```

<a id="sym-579466"></a>

## UPCGMetadata::WithMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 484 · prototype

```
decltype(auto) UPCGMetadata::WithMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID,Func InFunc,Args &&...InArgs)
```

[Разбор связанной реализации](symbols-0570.md#sym-569742)

Комментарий исходника

```
Utility functions to forward calls to FPCGMetadataDomain.
```

<a id="sym-579467"></a>

## UPCGMetadata::WithMetadataDomain_Lambda

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 487 · prototype

```
decltype(auto) UPCGMetadata::WithMetadataDomain_Lambda(const FPCGMetadataDomainID & InMetadataDomainID,Func InFunc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569743)

<a id="sym-579468"></a>

## UPCGMetadata::WithConstMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 490 · prototype

```
decltype(auto) UPCGMetadata::WithConstMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID,Func InFunc,Args &&...InArgs) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569744)

<a id="sym-579469"></a>

## UPCGMetadata::ForEachValidUniqueConstMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 493 · prototype

```
void UPCGMetadata::ForEachValidUniqueConstMetadataDomain(Func InFunc) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569745)

<a id="sym-579470"></a>

## UPCGMetadata::ForEachValidUniqueMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 496 · prototype

```
void UPCGMetadata::ForEachValidUniqueMetadataDomain(Func InFunc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569746)

<a id="sym-579471"></a>

## UPCGMetadata::FindFixOrCreateDomainInitializeParams

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 499 · prototype

```
void UPCGMetadata::FindFixOrCreateDomainInitializeParams(const FPCGMetadataInitializeParams & InParams,const FPCGMetadataDomainID DomainID,const FPCGMetadataDomain & OtherMetadataDomain,Func && InFunc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569740)

<a id="sym-579472"></a>

## UPCGMetadata::FindOrCreateMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 502 · prototype

```
UE_API FPCGMetadataDomain * UPCGMetadata::FindOrCreateMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID)
```

[Разбор связанной реализации](symbols-0570.md#sym-569751)

<a id="sym-579473"></a>

## UPCGMetadata::CreateMetadataDomain_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 504 · prototype

```
UE_API FPCGMetadataDomain * UPCGMetadata::CreateMetadataDomain_Unsafe(const FPCGMetadataDomainID & InMetadataDomainID)
```

[Разбор связанной реализации](symbols-0570.md#sym-569752)

<a id="sym-579474"></a>

## UPCGMetadata::CopyAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 506 · prototype

```
UE_API FPCGMetadataAttributeBase * UPCGMetadata::CopyAttribute(FPCGAttributeIdentifier AttributeToCopy,FName NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

[Разбор связанной реализации](symbols-0570.md#sym-569817)

<a id="sym-579475"></a>

## UPCGMetadata::ParentHasAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 508 · prototype

```
UE_API bool UPCGMetadata::ParentHasAttribute(FPCGAttributeIdentifier AttributeName) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569810)

<a id="sym-579476"></a>

## UPCGMetadata::SetLastCachedSelectorOnOwner

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 510 · prototype

```
UE_API void UPCGMetadata::SetLastCachedSelectorOnOwner(FName AttributeName,FPCGMetadataDomainID DomainID)
```

[Разбор связанной реализации](symbols-0570.md#sym-569864)

<a id="sym-579477"></a>

## UPCGMetadata::SetupDomainsFromOtherMetadataIfNeeded

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 512 · prototype

```
UE_API void UPCGMetadata::SetupDomainsFromOtherMetadataIfNeeded(const UPCGMetadata * OtherMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569867)

<a id="sym-579478"></a>

## UPCGMetadata::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 523 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::CreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent)
```

AST · строки 523–527

```
525 Объявляет — FPCGMetadataDomain* FoundSubMetadata = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
526 Возвращает FoundSubMetadata ? FoundSubMetadata->CreateAttribute<T>(AttributeName.Name, DefaultValue, bAllowsInterpolation, bOverrideParent) : nullptr
```

<a id="sym-579479"></a>

## UPCGMetadata::CreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 530 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * UPCGMetadata::CreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent)
```

AST · строки 530–534

```
532 Объявляет — FPCGMetadataDomain* FoundSubMetadata = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
533 Возвращает FoundSubMetadata ? FoundSubMetadata->CreateAttribute<T>(AttributeName.Name, DefaultValue, bAllowsInterpolation, bOverrideParent) : nullptr
```

<a id="sym-579480"></a>

## UPCGMetadata::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 537 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::FindOrCreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent,bool bOverwriteIfTypeMismatch)
```

AST · строки 537–541

```
539 Объявляет — FPCGMetadataDomain* FoundSubMetadata = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
540 Возвращает FoundSubMetadata ? FoundSubMetadata->FindOrCreateAttribute<T>(AttributeName.Name, DefaultValue, bAllowsInterpolation, bOverrideParent, bOverwriteIfTypeMismatch) : nullptr
```

<a id="sym-579481"></a>

## UPCGMetadata::FindOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 544 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==false)FPCGMetadataAttributeBase * UPCGMetadata::FindOrCreateAttribute(FPCGAttributeIdentifier AttributeName,const T & DefaultValue,bool bAllowsInterpolation,bool bOverrideParent,bool bOverwriteIfTypeMismatch)
```

AST · строки 544–548

```
546 Объявляет — FPCGMetadataDomain* FoundSubMetadata = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
547 Возвращает FoundSubMetadata ? FoundSubMetadata->FindOrCreateAttribute<T>(AttributeName.Name, DefaultValue, bAllowsInterpolation, bOverrideParent, bOverwriteIfTypeMismatch) : nullptr
```

<a id="sym-579482"></a>

## UPCGMetadata::GetMutableTypedAttribute_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 551 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::GetMutableTypedAttribute_Unsafe(FPCGAttributeIdentifier AttributeName)
```

AST с фрагментами · строки 551–557

```
553 Объявляет — FPCGMetadataDomain* FoundSubMetadata = GetMetadataDomain(AttributeName.MetadataDomain);
554 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FoundSubMetadata ? FoundSubMetadata->GetMutableTypedAttribute_Unsafe<T>(AttributeName.Name) : nullptr;
556 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-579483"></a>

## UPCGMetadata::GetMutableTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 560 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)FPCGMetadataAttribute<T> * UPCGMetadata::GetMutableTypedAttribute(FPCGAttributeIdentifier AttributeName)
```

AST · строки 560–564

```
562 Объявляет — FPCGMetadataDomain* FoundSubMetadata = GetMetadataDomain(AttributeName.MetadataDomain);
563 Возвращает FoundSubMetadata ? FoundSubMetadata->GetMutableTypedAttribute<T>(AttributeName.Name) : nullptr
```

<a id="sym-579484"></a>

## UPCGMetadata::GetConstTypedAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadata.h, строка 567 · function

```
requires (PCG::Private::TIsBasicType<T>::Value==true)const FPCGMetadataAttribute<T> * UPCGMetadata::GetConstTypedAttribute(FPCGAttributeIdentifier AttributeName) const
```

AST · строки 567–571

```
569 Объявляет — const FPCGMetadataDomain* FoundSubMetadata = GetConstMetadataDomain(AttributeName.MetadataDomain);
570 Возвращает FoundSubMetadata ? FoundSubMetadata->GetConstTypedAttribute<T>(AttributeName.Name) : nullptr
```

<a id="sym-579485"></a>

## UPCGMetadataAccessorHelpers::GetInteger32AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 22 · prototype

```
int32 UPCGMetadataAccessorHelpers::GetInteger32AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569876)

Комментарий исходника

```
Id-based metadata functions
```

<a id="sym-579486"></a>

## UPCGMetadataAccessorHelpers::SetInteger32AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 25 · prototype

```
void UPCGMetadataAccessorHelpers::SetInteger32AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,int32 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569877)

<a id="sym-579487"></a>

## UPCGMetadataAccessorHelpers::GetInteger64AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 28 · prototype

```
int64 UPCGMetadataAccessorHelpers::GetInteger64AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569878)

<a id="sym-579488"></a>

## UPCGMetadataAccessorHelpers::SetInteger64AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 31 · prototype

```
void UPCGMetadataAccessorHelpers::SetInteger64AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,int64 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569879)

<a id="sym-579489"></a>

## UPCGMetadataAccessorHelpers::GetFloatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 34 · prototype

```
float UPCGMetadataAccessorHelpers::GetFloatAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569880)

<a id="sym-579490"></a>

## UPCGMetadataAccessorHelpers::SetFloatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 37 · prototype

```
void UPCGMetadataAccessorHelpers::SetFloatAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,float Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569881)

<a id="sym-579491"></a>

## UPCGMetadataAccessorHelpers::GetDoubleAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 40 · prototype

```
double UPCGMetadataAccessorHelpers::GetDoubleAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569882)

<a id="sym-579492"></a>

## UPCGMetadataAccessorHelpers::SetDoubleAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 43 · prototype

```
void UPCGMetadataAccessorHelpers::SetDoubleAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,double Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569883)

<a id="sym-579493"></a>

## UPCGMetadataAccessorHelpers::GetVectorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 46 · prototype

```
FVector UPCGMetadataAccessorHelpers::GetVectorAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569884)

<a id="sym-579494"></a>

## UPCGMetadataAccessorHelpers::SetVectorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 49 · prototype

```
void UPCGMetadataAccessorHelpers::SetVectorAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FVector & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569885)

<a id="sym-579495"></a>

## UPCGMetadataAccessorHelpers::GetVector4AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 52 · prototype

```
FVector4 UPCGMetadataAccessorHelpers::GetVector4AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569886)

<a id="sym-579496"></a>

## UPCGMetadataAccessorHelpers::SetVector4AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 55 · prototype

```
void UPCGMetadataAccessorHelpers::SetVector4AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569887)

<a id="sym-579497"></a>

## UPCGMetadataAccessorHelpers::GetVector2AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 58 · prototype

```
FVector2D UPCGMetadataAccessorHelpers::GetVector2AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569888)

<a id="sym-579498"></a>

## UPCGMetadataAccessorHelpers::SetVector2AttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 61 · prototype

```
void UPCGMetadataAccessorHelpers::SetVector2AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569889)

<a id="sym-579499"></a>

## UPCGMetadataAccessorHelpers::GetRotatorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 64 · prototype

```
FRotator UPCGMetadataAccessorHelpers::GetRotatorAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569890)

<a id="sym-579500"></a>

## UPCGMetadataAccessorHelpers::SetRotatorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 67 · prototype

```
void UPCGMetadataAccessorHelpers::SetRotatorAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FRotator & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569891)

<a id="sym-579501"></a>

## UPCGMetadataAccessorHelpers::GetQuatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 70 · prototype

```
FQuat UPCGMetadataAccessorHelpers::GetQuatAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569892)

<a id="sym-579502"></a>

## UPCGMetadataAccessorHelpers::SetQuatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 73 · prototype

```
void UPCGMetadataAccessorHelpers::SetQuatAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FQuat & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569893)

<a id="sym-579503"></a>

## UPCGMetadataAccessorHelpers::GetTransformAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 76 · prototype

```
FTransform UPCGMetadataAccessorHelpers::GetTransformAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569894)

<a id="sym-579504"></a>

## UPCGMetadataAccessorHelpers::SetTransformAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 79 · prototype

```
void UPCGMetadataAccessorHelpers::SetTransformAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FTransform & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569895)

<a id="sym-579505"></a>

## UPCGMetadataAccessorHelpers::GetStringAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 82 · prototype

```
FString UPCGMetadataAccessorHelpers::GetStringAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569896)

<a id="sym-579506"></a>

## UPCGMetadataAccessorHelpers::SetStringAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 85 · prototype

```
void UPCGMetadataAccessorHelpers::SetStringAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FString & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569897)

<a id="sym-579507"></a>

## UPCGMetadataAccessorHelpers::GetBoolAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 88 · prototype

```
bool UPCGMetadataAccessorHelpers::GetBoolAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569898)

<a id="sym-579508"></a>

## UPCGMetadataAccessorHelpers::SetBoolAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 91 · prototype

```
void UPCGMetadataAccessorHelpers::SetBoolAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,bool Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569899)

<a id="sym-579509"></a>

## UPCGMetadataAccessorHelpers::GetSoftObjectPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 94 · prototype

```
FSoftObjectPath UPCGMetadataAccessorHelpers::GetSoftObjectPathAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569900)

<a id="sym-579510"></a>

## UPCGMetadataAccessorHelpers::SetSoftObjectPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 97 · prototype

```
void UPCGMetadataAccessorHelpers::SetSoftObjectPathAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569901)

<a id="sym-579511"></a>

## UPCGMetadataAccessorHelpers::GetSoftClassPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 100 · prototype

```
FSoftClassPath UPCGMetadataAccessorHelpers::GetSoftClassPathAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569902)

<a id="sym-579512"></a>

## UPCGMetadataAccessorHelpers::SetSoftClassPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 103 · prototype

```
void UPCGMetadataAccessorHelpers::SetSoftClassPathAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FSoftClassPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569903)

<a id="sym-579513"></a>

## UPCGMetadataAccessorHelpers::SetAttributeFromPropertyByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 106 · prototype

```
bool UPCGMetadataAccessorHelpers::SetAttributeFromPropertyByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const UObject * Object,FName PropertyName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569904)

<a id="sym-579514"></a>

## UPCGMetadataAccessorHelpers::HasAttributeSetByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 109 · prototype

```
bool UPCGMetadataAccessorHelpers::HasAttributeSetByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 575](symbols-0570.md#sym-569939)

<a id="sym-579515"></a>

## UPCGMetadataAccessorHelpers::CopyPoint

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 113 · prototype

```
void UPCGMetadataAccessorHelpers::CopyPoint(const FPCGPoint & InPoint,FPCGPoint & OutPoint,bool bCopyMetadata=true,const UPCGMetadata * InMetadata=nullptr,UPCGMetadata * OutMetadata=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569905)

Комментарий исходника

```
Point functions
```

<a id="sym-579516"></a>

## UPCGMetadataAccessorHelpers::InitializeMetadata

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 115 · prototype

```
void UPCGMetadataAccessorHelpers::InitializeMetadata(FPCGPoint & Point,UPCGMetadata * Metadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569906)

<a id="sym-579517"></a>

## UPCGMetadataAccessorHelpers::InitializeMetadataWithParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 118 · prototype

```
void UPCGMetadataAccessorHelpers::InitializeMetadataWithParent(FPCGPoint & Point,UPCGMetadata * Metadata,const FPCGPoint & ParentPoint,const UPCGMetadata * ParentMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569908)

Комментарий исходника

```
Assigns a metadata entry but does not copy values if from a non-parented metadata
```

<a id="sym-579518"></a>

## UPCGMetadataAccessorHelpers::InitializeMetadata

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 122 · prototype

```
void UPCGMetadataAccessorHelpers::InitializeMetadata(FPCGPoint & Point,UPCGMetadata * Metadata,const FPCGPoint & ParentPoint,const UPCGMetadata * ParentMetadata=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569907)

Комментарий исходника

```
Assigns a metadata entry key and will copy attribute values if from an unrelated metadata. Note: a null ParentMetadata assumes this is the same as Metadata
```

<a id="sym-579519"></a>

## UPCGMetadataAccessorHelpers::GetInteger32Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 125 · prototype

```
int32 UPCGMetadataAccessorHelpers::GetInteger32Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569909)

<a id="sym-579520"></a>

## UPCGMetadataAccessorHelpers::SetInteger32Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 128 · prototype

```
void UPCGMetadataAccessorHelpers::SetInteger32Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,int32 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569910)

<a id="sym-579521"></a>

## UPCGMetadataAccessorHelpers::GetInteger64Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 131 · prototype

```
int64 UPCGMetadataAccessorHelpers::GetInteger64Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569911)

<a id="sym-579522"></a>

## UPCGMetadataAccessorHelpers::SetInteger64Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 134 · prototype

```
void UPCGMetadataAccessorHelpers::SetInteger64Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,int64 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569912)

<a id="sym-579523"></a>

## UPCGMetadataAccessorHelpers::GetFloatAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 137 · prototype

```
float UPCGMetadataAccessorHelpers::GetFloatAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569913)

<a id="sym-579524"></a>

## UPCGMetadataAccessorHelpers::SetFloatAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 140 · prototype

```
void UPCGMetadataAccessorHelpers::SetFloatAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,float Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569914)

<a id="sym-579525"></a>

## UPCGMetadataAccessorHelpers::GetDoubleAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 143 · prototype

```
double UPCGMetadataAccessorHelpers::GetDoubleAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569915)

<a id="sym-579526"></a>

## UPCGMetadataAccessorHelpers::SetDoubleAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 146 · prototype

```
void UPCGMetadataAccessorHelpers::SetDoubleAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,double Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569916)

<a id="sym-579527"></a>

## UPCGMetadataAccessorHelpers::GetVectorAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 149 · prototype

```
FVector UPCGMetadataAccessorHelpers::GetVectorAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569917)

<a id="sym-579528"></a>

## UPCGMetadataAccessorHelpers::SetVectorAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 152 · prototype

```
void UPCGMetadataAccessorHelpers::SetVectorAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FVector & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569918)

<a id="sym-579529"></a>

## UPCGMetadataAccessorHelpers::GetVector4Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 155 · prototype

```
FVector4 UPCGMetadataAccessorHelpers::GetVector4Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569919)

<a id="sym-579530"></a>

## UPCGMetadataAccessorHelpers::SetVector4Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 158 · prototype

```
void UPCGMetadataAccessorHelpers::SetVector4Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569920)

<a id="sym-579531"></a>

## UPCGMetadataAccessorHelpers::GetVector2Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 161 · prototype

```
FVector2D UPCGMetadataAccessorHelpers::GetVector2Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569921)

<a id="sym-579532"></a>

## UPCGMetadataAccessorHelpers::SetVector2Attribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 164 · prototype

```
void UPCGMetadataAccessorHelpers::SetVector2Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569922)

<a id="sym-579533"></a>

## UPCGMetadataAccessorHelpers::GetRotatorAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 167 · prototype

```
FRotator UPCGMetadataAccessorHelpers::GetRotatorAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569923)

<a id="sym-579534"></a>

## UPCGMetadataAccessorHelpers::SetRotatorAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 170 · prototype

```
void UPCGMetadataAccessorHelpers::SetRotatorAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FRotator & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569924)

<a id="sym-579535"></a>

## UPCGMetadataAccessorHelpers::GetQuatAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 173 · prototype

```
FQuat UPCGMetadataAccessorHelpers::GetQuatAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569925)

<a id="sym-579536"></a>

## UPCGMetadataAccessorHelpers::SetQuatAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 176 · prototype

```
void UPCGMetadataAccessorHelpers::SetQuatAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FQuat & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569926)

<a id="sym-579537"></a>

## UPCGMetadataAccessorHelpers::GetTransformAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 179 · prototype

```
FTransform UPCGMetadataAccessorHelpers::GetTransformAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569927)

<a id="sym-579538"></a>

## UPCGMetadataAccessorHelpers::SetTransformAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 182 · prototype

```
void UPCGMetadataAccessorHelpers::SetTransformAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FTransform & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569928)

<a id="sym-579539"></a>

## UPCGMetadataAccessorHelpers::GetStringAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 185 · prototype

```
FString UPCGMetadataAccessorHelpers::GetStringAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569929)

<a id="sym-579540"></a>

## UPCGMetadataAccessorHelpers::SetStringAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 188 · prototype

```
void UPCGMetadataAccessorHelpers::SetStringAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FString & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569930)

<a id="sym-579541"></a>

## UPCGMetadataAccessorHelpers::GetNameAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 191 · prototype

```
FName UPCGMetadataAccessorHelpers::GetNameAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569931)

<a id="sym-579542"></a>

## UPCGMetadataAccessorHelpers::SetNameAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 194 · prototype

```
void UPCGMetadataAccessorHelpers::SetNameAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FName & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569932)

<a id="sym-579543"></a>

## UPCGMetadataAccessorHelpers::GetBoolAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 197 · prototype

```
bool UPCGMetadataAccessorHelpers::GetBoolAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569933)

<a id="sym-579544"></a>

## UPCGMetadataAccessorHelpers::SetBoolAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 200 · prototype

```
void UPCGMetadataAccessorHelpers::SetBoolAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,bool Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569934)

<a id="sym-579545"></a>

## UPCGMetadataAccessorHelpers::GetSoftObjectPathAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 203 · prototype

```
FSoftObjectPath UPCGMetadataAccessorHelpers::GetSoftObjectPathAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569935)

<a id="sym-579546"></a>

## UPCGMetadataAccessorHelpers::SetSoftObjectPathAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 206 · prototype

```
void UPCGMetadataAccessorHelpers::SetSoftObjectPathAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569936)

<a id="sym-579547"></a>

## UPCGMetadataAccessorHelpers::GetSoftClassPathAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 209 · prototype

```
FSoftClassPath UPCGMetadataAccessorHelpers::GetSoftClassPathAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569937)

<a id="sym-579548"></a>

## UPCGMetadataAccessorHelpers::SetSoftClassPathAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 212 · prototype

```
void UPCGMetadataAccessorHelpers::SetSoftClassPathAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FSoftClassPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569938)

<a id="sym-579549"></a>

## UPCGMetadataAccessorHelpers::HasAttributeSet

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 215 · prototype

```
bool UPCGMetadataAccessorHelpers::HasAttributeSet(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569939)

<a id="sym-579550"></a>

## UPCGMetadataAccessorHelpers::SetAttributeValueByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 228 · prototype

```
bool UPCGMetadataAccessorHelpers::SetAttributeValueByMetadataKey(UPCGMetadata * Metadata,int64 & Key,FName AttributeName,const int32 & Value)
```

Комментарий исходника

```
Set an arbitrary value to an attribute, using a given metadata entry key. The value needs to be the same type of the attribute or able
to convert to it.
@param Key Metadata entry key to set. The key can be modified.
@param Metadata Pointer to a mutable metadata
@param AttributeName Name of the attribute to set the value on
@param Value Wildcard pin to hold the value to set.
@return true if the set succeeded, false otherwise.
```

<a id="sym-579551"></a>

## UPCGMetadataAccessorHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 229 · prototype

```
UPCGMetadataAccessorHelpers::DECLARE_FUNCTION(execSetAttributeValueByMetadataKey)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-579552"></a>

## UPCGMetadataAccessorHelpers::SetAttributeValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 241 · prototype

```
bool UPCGMetadataAccessorHelpers::SetAttributeValue(UPCGMetadata * Metadata,FPCGPoint & Point,FName AttributeName,const int32 & Value)
```

Комментарий исходника

```
Set an arbitrary value to an attribute on a given point. The value needs to be the same type of the attribute or able
to convert to it.
@param Point Ref of the point to set the attribute on.
@param Metadata Pointer to a mutable metadata
@param AttributeName Name of the attribute to set the value on
@param Value Wildcard pin to hold the value to set.
@return true if the set succeeded, false otherwise.
```

<a id="sym-579553"></a>

## UPCGMetadataAccessorHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 242 · prototype

```
UPCGMetadataAccessorHelpers::DECLARE_FUNCTION(execSetAttributeValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-579554"></a>

## UPCGMetadataAccessorHelpers::GetAttributeValueByMetadataKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 254 · prototype

```
bool UPCGMetadataAccessorHelpers::GetAttributeValueByMetadataKey(const UPCGMetadata * Metadata,int64 Key,FName AttributeName,int32 & Value)
```

Комментарий исходника

```
Get an arbitrary value from an attribute, using a given metadata entry key. The value needs to be the same type of the attribute or able
to convert from it.
@param Key Metadata entry key to get.
@param Metadata Pointer to a const metadata
@param AttributeName Name of the attribute to get the value from
@param Value Wildcard pin to retrieve the read value.
@return true if the get succeeded, false otherwise.
```

<a id="sym-579555"></a>

## UPCGMetadataAccessorHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 255 · prototype

```
UPCGMetadataAccessorHelpers::DECLARE_FUNCTION(execGetAttributeValueByMetadataKey)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-579556"></a>

## UPCGMetadataAccessorHelpers::GetAttributeValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 267 · prototype

```
bool UPCGMetadataAccessorHelpers::GetAttributeValue(const UPCGMetadata * Metadata,const FPCGPoint & Point,FName AttributeName,int32 & Value)
```

Комментарий исходника

```
Get an arbitrary value from an attribute on a given point. The value needs to be the same type of the attribute or able
to convert from it.
@param Point Const ref of the point to get the attribute from.
@param Metadata Pointer to a const metadata
@param AttributeName Name of the attribute to get the value from
@param Value Wildcard pin to retrieve the read value.
@return true if the get succeeded, false otherwise.
```

<a id="sym-579557"></a>

## UPCGMetadataAccessorHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 268 · prototype

```
UPCGMetadataAccessorHelpers::DECLARE_FUNCTION(execGetAttributeValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-579558"></a>

## UPCGMetadataAccessorHelpers::SetAttributeValueByMetadataKeyOnDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 280 · prototype

```
bool UPCGMetadataAccessorHelpers::SetAttributeValueByMetadataKeyOnDomain(FPCGMetadataDomainHandle MetadataDomain,int64 & Key,FName AttributeName,const int32 & Value)
```

Комментарий исходника

```
Set an arbitrary value to an attribute, using a given metadata entry key. The value needs to be the same type of the attribute or able
to convert to it.
@param Key Metadata entry key to set. The key can be modified.
@param MetadataDomain Pointer to a mutable metadata domain handle
@param AttributeName Name of the attribute to set the value on
@param Value Wildcard pin to hold the value to set.
@return true if the set succeeded, false otherwise.
```

<a id="sym-579559"></a>

## UPCGMetadataAccessorHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 281 · prototype

```
UPCGMetadataAccessorHelpers::DECLARE_FUNCTION(execSetAttributeValueByMetadataKeyOnDomain)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-579560"></a>

## UPCGMetadataAccessorHelpers::GetAttributeValueByMetadataKeyOnDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 293 · prototype

```
bool UPCGMetadataAccessorHelpers::GetAttributeValueByMetadataKeyOnDomain(FPCGMetadataDomainHandle MetadataDomain,int64 Key,FName AttributeName,int32 & Value)
```

Комментарий исходника

```
Get an arbitrary value from an attribute, using a given metadata entry key. The value needs to be the same type of the attribute or able
to convert from it.
@param Key Metadata entry key to get.
@param Metadata Pointer to a const metadata domain handle
@param AttributeName Name of the attribute to get the value from
@param Value Wildcard pin to retrieve the read value.
@return true if the get succeeded, false otherwise.
```

<a id="sym-579561"></a>

## UPCGMetadataAccessorHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 294 · prototype

```
UPCGMetadataAccessorHelpers::DECLARE_FUNCTION(execGetAttributeValueByMetadataKeyOnDomain)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-579562"></a>

## UPCGMetadataAccessorHelpers::GetElementsDomainID

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 297 · function

```
FPCGMetadataDomainID UPCGMetadataAccessorHelpers::GetElementsDomainID()
```

AST · строки 297–297

```
297 Возвращает PCGMetadataDomainID::Elements
```

<a id="sym-579563"></a>

## UPCGMetadataAccessorHelpers::GetDataDomainID

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 300 · function

```
FPCGMetadataDomainID UPCGMetadataAccessorHelpers::GetDataDomainID()
```

AST · строки 300–300

```
300 Возвращает PCGMetadataDomainID::Data
```

<a id="sym-579564"></a>

## UPCGMetadataAccessorHelpers::GetDefaultDomainID

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 303 · function

```
FPCGMetadataDomainID UPCGMetadataAccessorHelpers::GetDefaultDomainID()
```

AST · строки 303–303

```
303 Возвращает PCGMetadataDomainID::Default
```

<a id="sym-579565"></a>

## UPCGMetadataAccessorHelpers::GetAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 307 · prototype

```
T UPCGMetadataAccessorHelpers::GetAttribute(PCGMetadataEntryKey Key,const UPCGMetadata * Metadata,FName AttributeName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569873)

<a id="sym-579566"></a>

## UPCGMetadataAccessorHelpers::SetAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAccessor.h, строка 310 · prototype

```
void UPCGMetadataAccessorHelpers::SetAttribute(PCGMetadataEntryKey & Key,UPCGMetadata * Metadata,FName AttributeName,const T & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569874)

<a id="sym-579567"></a>

## FPCGAttributeDefaultValue::FPCGAttributeDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 44 · prototype

```
FPCGAttributeDefaultValue::FPCGAttributeDefaultValue()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579568"></a>

## FPCGAttributeDefaultValue::~FPCGAttributeDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 45 · prototype

```
FPCGAttributeDefaultValue::~FPCGAttributeDefaultValue()
```

[Разбор связанной реализации](symbols-0570.md#sym-569961)

<a id="sym-579569"></a>

## FPCGAttributeDefaultValue::UE_NONCOPYABLE

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 48 · prototype

```
FPCGAttributeDefaultValue::UE_NONCOPYABLE(FPCGAttributeDefaultValue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
Since this is an internal struct and attributes are never copied with constructor/assignment, just delete the copy/move
```

<a id="sym-579570"></a>

## FPCGAttributeDefaultValue::Init

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 50 · prototype

```
void FPCGAttributeDefaultValue::Init(TSharedPtr<FPCGAttributeProperty> InUnderlyingProperty)
```

[Разбор связанной реализации](symbols-0570.md#sym-569962)

<a id="sym-579571"></a>

## FPCGAttributeDefaultValue::CopyFrom

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 51 · prototype

```
void FPCGAttributeDefaultValue::CopyFrom(const void * SrcData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569963)

<a id="sym-579572"></a>

## FPCGAttributeDefaultValue::GetRawPtr

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 53 · function

```
void * FPCGAttributeDefaultValue::GetRawPtr()
```

AST · строки 53–53

```
53 Возвращает Memory
```

<a id="sym-579573"></a>

## FPCGAttributeDefaultValue::GetRawPtr

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 54 · function

```
const void * FPCGAttributeDefaultValue::GetRawPtr() const
```

AST · строки 54–54

```
54 Возвращает Memory
```

<a id="sym-579574"></a>

## FPCGAttributeDefaultValue::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 55 · function

```
bool FPCGAttributeDefaultValue::IsValid() const
```

Результат определяет оператор != для левого операнда Memory и правого операнда nullptr.

AST · строки 55–55

```
55 Возвращает Memory != nullptr
```

<a id="sym-579575"></a>

## FPCGAttributeDefaultValue::Destroy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 58 · prototype

```
void FPCGAttributeDefaultValue::Destroy()
```

[Разбор связанной реализации](symbols-0570.md#sym-569964)

<a id="sym-579576"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 68 · prototype

```
UE_API FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(FPCGMetadataDomain * InMetadata,FName InName,const FPCGMetadataAttributeBase * InParent,bool bInAllowsInterpolation)
```

[Разбор связанной реализации](symbols-0570.md#sym-569966)

<a id="sym-579577"></a>

## FPCGMetadataAttributeBase::~FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 70 · prototype

```
UE_API FPCGMetadataAttributeBase::~FPCGMetadataAttributeBase()
```

[Разбор связанной реализации](symbols-0570.md#sym-569970)

<a id="sym-579578"></a>

## FPCGMetadataAttributeBase::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 72 · prototype

```
UE_API void FPCGMetadataAttributeBase::Serialize(FPCGMetadataDomain * InMetadata,FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0570.md#sym-569974)

<a id="sym-579579"></a>

## FPCGMetadataAttributeBase::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 73 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569971)

<a id="sym-579580"></a>

## FPCGMetadataAttributeBase::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 74 · prototype

```
UE_API void FPCGMetadataAttributeBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569975)

<a id="sym-579581"></a>

## FPCGMetadataAttributeBase::SerializeValuesForEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 76 · prototype

```
UE_API void FPCGMetadataAttributeBase::SerializeValuesForEntryKeys(TConstArrayView<PCGMetadataEntryKey> EntryKeys,FArchive & InArchive) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569976)

<a id="sym-579582"></a>

## FPCGMetadataAttributeBase::SerializeValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 77 · prototype

```
UE_API void FPCGMetadataAttributeBase::SerializeValues(TConstArrayView<PCGMetadataValueKey> ValueKeys,FArchive & InArchive) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569977)

<a id="sym-579583"></a>

## FPCGMetadataAttributeBase::GetAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 79 · function

```
const FPCGMetadataAttributeDesc & FPCGMetadataAttributeBase::GetAttributeDesc() const
```

Границы Ctags · строки 79–79

```
79 Возвращает CachedDesc
```

<a id="sym-579584"></a>

## FPCGMetadataAttributeBase::DoesCompressData

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 80 · function

```
bool FPCGMetadataAttributeBase::DoesCompressData() const
```

AST · строки 80–80

```
80 Возвращает UnderlyingProperty && UnderlyingProperty->CompressData()
```

<a id="sym-579585"></a>

## FPCGMetadataAttributeBase::IsOfType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 83 · function

```
bool FPCGMetadataAttributeBase::IsOfType() const
```

AST · строки 83–86

```
85 Возвращает PCG::Private::IsEquivalentDesc<T>(CachedDesc)
```

<a id="sym-579586"></a>

## FPCGMetadataAttributeBase::Flatten

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 89 · prototype

```
UE_API void FPCGMetadataAttributeBase::Flatten()
```

[Разбор связанной реализации](symbols-0570.md#sym-569994)

Комментарий исходника

```
Unparents current attribute by flattening the values, entries, etc.
```

<a id="sym-579587"></a>

## FPCGMetadataAttributeBase::FlattenAndCompress

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 91 · prototype

```
UE_API void FPCGMetadataAttributeBase::FlattenAndCompress(const TArrayView<const PCGMetadataEntryKey> & InEntryKeysToKeep)
```

[Разбор связанной реализации](symbols-0570.md#sym-569995)

Комментарий исходника

```
Unparents current attribute by flattening the values, entries, etc while only keeping the entries referenced in InEntryKeysToKeep. There must be NO invalid entry keys.
```

<a id="sym-579588"></a>

## FPCGMetadataAttributeBase::Reset

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 94 · prototype

```
UE_API void FPCGMetadataAttributeBase::Reset()
```

[Разбор связанной реализации](symbols-0570.md#sym-569996)

Комментарий исходника

```
Remove all entries, values and parenting.
```

<a id="sym-579589"></a>

## FPCGMetadataAttributeBase::GetMetadata

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 96 · prototype

```
UE_API const UPCGMetadata * FPCGMetadataAttributeBase::GetMetadata() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570029)

<a id="sym-579590"></a>

## FPCGMetadataAttributeBase::GetMetadataDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 97 · function

```
const FPCGMetadataDomain * FPCGMetadataAttributeBase::GetMetadataDomain() const
```

AST · строки 97–97

```
97 Возвращает Metadata
```

<a id="sym-579591"></a>

## FPCGMetadataAttributeBase::GetTypeId

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 99 · function

```
int16 FPCGMetadataAttributeBase::GetTypeId() const
```

AST · строки 99–99

```
99 Возвращает TypeId
```

<a id="sym-579592"></a>

## FPCGMetadataAttributeBase::Copy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 101 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataAttributeBase::Copy(FName NewName,FPCGMetadataDomain * InMetadata,bool bKeepParent,bool bCopyEntries=true,bool bCopyValues=true) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569997)

<a id="sym-579593"></a>

## FPCGMetadataAttributeBase::CopyToAnotherType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 102 · prototype

```
UE_API FPCGMetadataAttributeBase * FPCGMetadataAttributeBase::CopyToAnotherType(int16 Type) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569998)

<a id="sym-579594"></a>

## FPCGMetadataAttributeBase::GetValueKeyOffsetForChild

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 104 · prototype

```
UE_API PCGMetadataValueKey FPCGMetadataAttributeBase::GetValueKeyOffsetForChild() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569972)

<a id="sym-579595"></a>

## FPCGMetadataAttributeBase::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 105 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,PCGMetadataEntryKey InEntryKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570001)

<a id="sym-579596"></a>

## FPCGMetadataAttributeBase::SetZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 106 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetZeroValue(PCGMetadataEntryKey ItemKey)
```

[Разбор связанной реализации](symbols-0571.md#sym-570002)

<a id="sym-579597"></a>

## FPCGMetadataAttributeBase::AccumulateValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 107 · prototype

```
UE_API void FPCGMetadataAttributeBase::AccumulateValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,float Weight)
```

[Разбор связанной реализации](symbols-0571.md#sym-570003)

<a id="sym-579598"></a>

## FPCGMetadataAttributeBase::SetWeightedValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 108 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetWeightedValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,const TArrayView<const TPair<PCGMetadataEntryKey,float>> & InWeightedKeys)
```

[Разбор связанной реализации](symbols-0571.md#sym-570004)

<a id="sym-579599"></a>

## FPCGMetadataAttributeBase::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 109 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB,EPCGMetadataOp Op)
```

[Разбор связанной реализации](symbols-0571.md#sym-570005)

<a id="sym-579600"></a>

## FPCGMetadataAttributeBase::IsEqualToDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 110 · prototype

```
UE_API bool FPCGMetadataAttributeBase::IsEqualToDefaultValue(PCGMetadataValueKey ValueKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570006)

<a id="sym-579601"></a>

## FPCGMetadataAttributeBase::SetDefaultValueToFirstEntry

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 112 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetDefaultValueToFirstEntry()
```

[Разбор связанной реализации](symbols-0571.md#sym-570007)

Комментарий исходника

```
In the case of multi entry attribute and after some operations, we might have a single entry attribute with a default value that is different than the first entry. Use this function to fix that. Only valid if there is one and only one value.
```

<a id="sym-579602"></a>

## FPCGMetadataAttributeBase::UsesValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 114 · prototype

```
UE_API bool FPCGMetadataAttributeBase::UsesValueKeys() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570008)

<a id="sym-579603"></a>

## FPCGMetadataAttributeBase::AreValuesEqualForEntryKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 115 · prototype

```
UE_API bool FPCGMetadataAttributeBase::AreValuesEqualForEntryKeys(PCGMetadataEntryKey EntryKey1,PCGMetadataEntryKey EntryKey2) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570009)

<a id="sym-579604"></a>

## FPCGMetadataAttributeBase::AreValuesEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 116 · prototype

```
UE_API bool FPCGMetadataAttributeBase::AreValuesEqual(PCGMetadataValueKey ValueKey1,PCGMetadataValueKey ValueKey2) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570010)

<a id="sym-579605"></a>

## FPCGMetadataAttributeBase::SetValueFromValueKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 118 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValueFromValueKey(PCGMetadataEntryKey EntryKey,PCGMetadataValueKey ValueKey,bool bResetValueOnDefaultValueKey=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570030)

<a id="sym-579606"></a>

## FPCGMetadataAttributeBase::GetValueKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 119 · prototype

```
UE_API PCGMetadataValueKey FPCGMetadataAttributeBase::GetValueKey(PCGMetadataEntryKey EntryKey) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2250](symbols-0571.md#sym-570047)

<a id="sym-579607"></a>

## FPCGMetadataAttributeBase::HasNonDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 120 · prototype

```
UE_API bool FPCGMetadataAttributeBase::HasNonDefaultValue(PCGMetadataEntryKey EntryKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570047)

<a id="sym-579608"></a>

## FPCGMetadataAttributeBase::ClearEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 121 · prototype

```
UE_API void FPCGMetadataAttributeBase::ClearEntries()
```

[Разбор связанной реализации](symbols-0571.md#sym-570048)

<a id="sym-579609"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 124 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetValueKeys(const TArrayView<const PCGMetadataEntryKey> & EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570039)

Комментарий исходника

```
Bulk getter, to lock in read only once per parent.
```

<a id="sym-579610"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 127 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetValueKeys(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570040)

Комментарий исходника

```
Bulk getter, to lock in read only once per parent.
```

<a id="sym-579611"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 130 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetValueKeys(TArrayView<PCGMetadataEntryKey> EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570041)

Комментарий исходника

```
Optimized version that take ownership on the Entries passed.
```

<a id="sym-579612"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 133 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetValueKeys(TPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570042)

Комментарий исходника

```
Optimized version that take ownership on the Entries passed.
```

<a id="sym-579613"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 136 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValuesFromValueKeys(const TArrayView<const TTuple<PCGMetadataEntryKey,PCGMetadataValueKey>> & EntryValuePairs,bool bResetValueOnDefaultValueKey=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570032)

Комментарий исходника

```
Bulk setter to lock in write only once.
```

<a id="sym-579614"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 139 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValuesFromValueKeys(const TArrayView<const PCGMetadataEntryKey> & EntryKeys,const TArrayView<const PCGMetadataValueKey> & ValueKeys,bool bResetValueOnDefaultValueKey=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570033)

Комментарий исходника

```
Two arrays version of bulk setter to lock in write only once. Both arrays must be the same size.
```

<a id="sym-579615"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 140 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValuesFromValueKeys(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,const TArrayView<const PCGMetadataValueKey> & ValueKeys,bool bResetValueOnDefaultValueKey=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570034)

<a id="sym-579616"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 141 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValuesFromValueKeys(const TArrayView<const PCGMetadataEntryKey * const> & EntryKeys,const TArrayView<const PCGMetadataValueKey> & ValueKeys,bool bResetValueOnDefaultValueKey=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570035)

<a id="sym-579617"></a>

## FPCGMetadataAttributeBase::AttributePartition

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 148 · prototype

```
TArray<BucketType> FPCGMetadataAttributeBase::AttributePartition(TConstArrayView<PCGMetadataEntryKey> EntryKeys) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570036)

Комментарий исходника

```
Allow partitioning of the entries. Container can be either TArray<TArray<int32>> or TArray<TBitArray<>>
If the underlying type is not comparable, it will return an empty array, meaning that all the entry keys are effectively all different.
```

<a id="sym-579618"></a>

## FPCGMetadataAttributeBase::AllowsInterpolation

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 150 · function

```
bool FPCGMetadataAttributeBase::AllowsInterpolation() const
```

AST · строки 150–150

```
150 Возвращает bAllowsInterpolation
```

<a id="sym-579619"></a>

## FPCGMetadataAttributeBase::GetNumberOfEntries

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 152 · function

```
int32 FPCGMetadataAttributeBase::GetNumberOfEntries() const
```

Возвращает результат EntryToValueKeyMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает EntryToValueKeyMap.Num()
```

<a id="sym-579620"></a>

## FPCGMetadataAttributeBase::GetNumberOfEntriesWithParents

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 153 · function

```
int32 FPCGMetadataAttributeBase::GetNumberOfEntriesWithParents() const
```

AST · строки 153–153

```
153 Возвращает EntryToValueKeyMap.Num() + (Parent ? Parent->GetNumberOfEntries() : 0)
```

<a id="sym-579621"></a>

## FPCGMetadataAttributeBase::GetEntryToValueKeyMap_NotThreadSafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 156 · function

```
const TMap<PCGMetadataEntryKey,PCGMetadataValueKey> & FPCGMetadataAttributeBase::GetEntryToValueKeyMap_NotThreadSafe() const
```

Границы Ctags · строки 156–156

```
156 Возвращает EntryToValueKeyMap
```

<a id="sym-579622"></a>

## FPCGMetadataAttributeBase::GetParent

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 158 · function

```
const FPCGMetadataAttributeBase * FPCGMetadataAttributeBase::GetParent() const
```

AST · строки 158–158

```
158 Возвращает Parent
```

<a id="sym-579623"></a>

## FPCGMetadataAttributeBase::IsValidName

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 161 · prototype

```
UE_API bool FPCGMetadataAttributeBase::IsValidName(const FString & Name)
```

[Разбор связанной реализации](symbols-0571.md#sym-570049)

Комментарий исходника

```
Returns true if for valid attribute names, which are alphanumeric with some special characters allowed.
```

<a id="sym-579624"></a>

## FPCGMetadataAttributeBase::IsValidName

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 162 · prototype

```
UE_API bool FPCGMetadataAttributeBase::IsValidName(const FName & Name)
```

[Разбор связанной реализации](symbols-0571.md#sym-570050)

<a id="sym-579625"></a>

## FPCGMetadataAttributeBase::SanitizeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 165 · prototype

```
UE_API bool FPCGMetadataAttributeBase::SanitizeName(FString & InOutName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570051)

Комментарий исходника

```
Replaces any invalid characters in name with underscores. Returns true if Name was changed.
```

<a id="sym-579626"></a>

## FPCGMetadataAttributeBase::GetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 181 · function

```
requires (!std::is_pointer_v<T>)void FPCGMetadataAttributeBase::GetValues(TArrayView<const PCGMetadataValueKey> ValueKeys,TArrayView<T> OutValues) const
```

AST · строки 181–201

```
183 Если (ValueKeys.IsEmpty())
185   Завершает вызов без значения
188 Если (!IsOfType<T>())
191   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on GetValues")
192   Завершает вызов без значения
195 Если (!ensure(ValueKeys.Num() == OutValues.Num()))
197   Завершает вызов без значения
200 Вызывает GetValues_Internal(ValueKeys, PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesByValue>{}, OutValues.GetData(), OutValues.Num()})
```

<a id="sym-579627"></a>

## FPCGMetadataAttributeBase::GetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 204 · function

```
void FPCGMetadataAttributeBase::GetValues(TArrayView<const PCGMetadataValueKey> ValueKeys,TArrayView<const T * > OutValues) const
```

AST · строки 204–231

```
206 Если (ValueKeys.IsEmpty())
208   Завершает вызов без значения
211 Если (!IsOfType<T>())
214   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on GetValues")
215   Завершает вызов без значения
218 Если (!ensure(ValueKeys.Num() == OutValues.Num()))
220   Завершает вызов без значения
224 Объявляет — TArray<const void*, TInlineAllocator<256>> Temp;
225 Вызывает Temp.SetNumUninitialized(OutValues.Num())
226 Вызывает GetValues_Internal(ValueKeys, PCG::Private::FOutValues{ TInPlaceType<PCG::Private::FOutValuesByPtr>{}, Temp })
227 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
229   Записывает в OutValues[i] значение static_cast<const T*>(Temp[i])
```

<a id="sym-579628"></a>

## FPCGMetadataAttributeBase::GetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 234 · function

```
void FPCGMetadataAttributeBase::GetValues(TArrayView<const PCGMetadataValueKey> ValueKeys,TArrayView<TConstArrayView<T>> OutValues) const
```

AST · строки 234–260

```
236 Если (ValueKeys.IsEmpty())
238   Завершает вызов без значения
241 Если (!IsOfType<TArray<T>>())
244   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on GetValues")
245   Завершает вызов без значения
248 Если (!ensure(ValueKeys.Num() == OutValues.Num()))
250   Завершает вызов без значения
253 Объявляет — TArray<TTuple<const void*, int32>, TInlineAllocator<256>> Temp;
254 Вызывает Temp.SetNumUninitialized(OutValues.Num())
255 Вызывает GetValues_Internal(ValueKeys, PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsArray>{}, Temp})
256 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
258   Записывает в OutValues[i] значение MakeConstArrayView<T>(static_cast<const T*>(Temp[i].Get<0>()), Temp[i].Get<1>())
```

<a id="sym-579629"></a>

## FPCGMetadataAttributeBase::GetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 264 · function

```
void FPCGMetadataAttributeBase::GetValues(TArrayView<const PCGMetadataValueKey> ValueKeys,TArrayView<PCG::TScriptSetWrapper<T>> OutValues) const
```

AST · строки 264–290

```
266 Если (ValueKeys.IsEmpty())
268   Завершает вызов без значения
271 Если (!IsOfType<TSet<T>>())
274   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on GetValues")
275   Завершает вызов без значения
278 Если (!ensure(ValueKeys.Num() == OutValues.Num()))
280   Завершает вызов без значения
283 Объявляет — TArray<FScriptSetHelper*, TInlineAllocator<256>> Temp;
284 Вызывает Temp.Reserve(OutValues.Num())
285 Перебор — for (PCG::TScriptSetWrapper<T>& Value : OutValues)
287   Вызывает Temp.Add(&Value.Helper)
289 Вызывает GetValues_Internal(ValueKeys, PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsSet>{}, Temp})
```

<a id="sym-579630"></a>

## FPCGMetadataAttributeBase::GetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 294 · function

```
void FPCGMetadataAttributeBase::GetValues(TArrayView<const PCGMetadataValueKey> ValueKeys,TArrayView<PCG::TScriptMapWrapper<KeyType,ValueType>> OutValues) const
```

AST · строки 294–320

```
296 Если (ValueKeys.IsEmpty())
298   Завершает вызов без значения
301 Если (!IsOfType<TMap<KeyType, ValueType>>())
304   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on GetValues")
305   Завершает вызов без значения
308 Если (!ensure(ValueKeys.Num() == OutValues.Num()))
310   Завершает вызов без значения
313 Объявляет — TArray<FScriptMapHelper*, TInlineAllocator<256>> Temp;
314 Вызывает Temp.Reserve(OutValues.Num())
315 Перебор — for (PCG::TScriptMapWrapper<KeyType, ValueType>& Value : OutValues)
317   Вызывает Temp.Add(&Value.Helper)
319 Вызывает GetValues_Internal(ValueKeys, PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsMap>{}, Temp})
```

<a id="sym-579631"></a>

## FPCGMetadataAttributeBase::GetValuesFromItemKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 327 · function

```
void FPCGMetadataAttributeBase::GetValuesFromItemKeys(TConstArrayView<PCGMetadataEntryKey> EntryKeys,TArrayView<T> OutValues) const
```

AST · строки 327–330

```
329 Вызывает GetValuesFromItemKeys(PCGValueRangeHelpers::MakeConstValueRange(EntryKeys), OutValues)
```

<a id="sym-579632"></a>

## FPCGMetadataAttributeBase::GetValuesFromItemKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 335 · function

```
void FPCGMetadataAttributeBase::GetValuesFromItemKeys(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArrayView<T> OutValues) const
```

AST · строки 335–345

```
337 Если (EntryKeys.IsEmpty() || !ensure(EntryKeys.Num() == OutValues.Num()))
339   Завершает вызов без значения
342 Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
343 Вызывает GetValueKeys(EntryKeys, ValueKeys)
344 Вызывает GetValues(ValueKeys, OutValues)
```

<a id="sym-579633"></a>

## FPCGMetadataAttributeBase::GetValueFromItemKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 348 · function

```
T FPCGMetadataAttributeBase::GetValueFromItemKey(const PCGMetadataEntryKey InEntryKey) const
```

AST · строки 348–353

```
350 Объявляет — T OutValue{};
351 Вызывает GetValuesFromItemKeys(MakeArrayView(&InEntryKey, 1), MakeArrayView(&OutValue, 1))
352 Возвращает OutValue
```

<a id="sym-579634"></a>

## FPCGMetadataAttributeBase::SetDefaultValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 358 · function

```
void FPCGMetadataAttributeBase::SetDefaultValue(const T & Value)
```

AST · строки 358–365

```
360 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); Helper.IsSet())
362   Вызывает check(DefaultValue.IsValid())
363   Вызывает AddValues(MakeArrayView(&Value, 1), /*ExistingIndex=*/PCG::Private::ExistingIndexForDefaultValue)
```

<a id="sym-579635"></a>

## FPCGMetadataAttributeBase::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 368 · function

```
void FPCGMetadataAttributeBase::SetValue(const PCGMetadataEntryKey InEntryKey,const T & InValue)
```

AST · строки 368–371

```
370 Вызывает SetValuesFromValueKeys(MakeArrayView(&InEntryKey, 1), AddValues<T>({InValue}))
```

<a id="sym-579636"></a>

## FPCGMetadataAttributeBase::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 374 · function

```
void FPCGMetadataAttributeBase::SetValues(TArrayView<const PCGMetadataEntryKey * const> ItemKeys,TArrayView<const T> InValues)
```

AST · строки 374–377

```
376 Вызывает SetValuesFromValueKeys(ItemKeys, AddValues(InValues))
```

<a id="sym-579637"></a>

## FPCGMetadataAttributeBase::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 380 · function

```
void FPCGMetadataAttributeBase::SetValues(TArrayView<const PCGMetadataEntryKey> ItemKeys,TArrayView<const T> InValues)
```

AST · строки 380–383

```
382 Вызывает SetValuesFromValueKeys(ItemKeys, AddValues(InValues))
```

<a id="sym-579638"></a>

## FPCGMetadataAttributeBase::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 386 · function

```
void FPCGMetadataAttributeBase::SetValues(TConstPCGValueRange<PCGMetadataEntryKey> ItemKeys,TArrayView<const T> InValues)
```

AST · строки 386–389

```
388 Вызывает SetValuesFromValueKeys(ItemKeys, AddValues(InValues))
```

<a id="sym-579639"></a>

## FPCGMetadataAttributeBase::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 392 · function

```
void FPCGMetadataAttributeBase::SetValues(TPCGValueRange<PCGMetadataEntryKey> ItemKeys,TArrayView<const T> InValues)
```

AST · строки 392–395

```
394 Вызывает SetValuesFromValueKeys(PCGValueRangeHelpers::MakeConstValueRange(ItemKeys), AddValues(InValues))
```

<a id="sym-579640"></a>

## FPCGMetadataAttributeBase::SetValues_TryLockless

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 399 · function

```
void FPCGMetadataAttributeBase::SetValues_TryLockless(TArrayView<PCGMetadataEntryKey * > ItemKeys,const TArrayView<const T> & InValues,int32 StartIndex)
```

AST · строки 399–417

```
401 Если (InValues.IsEmpty())
403   Завершает вызов без значения
406 Если (UnderlyingProperty->CompressData())
408   Вызывает SetValues(ItemKeys, InValues)
410 Иначе
412   Вызывает check(StartIndex != INDEX_NONE && Values.IsValidIndex(StartIndex + InValues.Num() - 1))
415   Вызывает AddValues(InValues, StartIndex, /*bLockless=*/true)
```

<a id="sym-579641"></a>

## FPCGMetadataAttributeBase::SetValueFromProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 421 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValueFromProperty(PCGMetadataEntryKey ItemKey,const void * SrcPtr,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0571.md#sym-570025)

Комментарий исходника

```
Copy values from SrcPtr to the attribute. Property must match the attribute property, and the SrcPtr is expected to be
reinterpreted as the property type. The ItemKey can be the invalid entry key to set the default value.
```

<a id="sym-579642"></a>

## FPCGMetadataAttributeBase::PreallocateValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 423 · prototype

```
UE_API int32 FPCGMetadataAttributeBase::PreallocateValues(TArrayView<PCGMetadataEntryKey * > EntryKeys,bool bLockless)
```

[Разбор связанной реализации](symbols-0571.md#sym-570026)

<a id="sym-579643"></a>

## FPCGMetadataAttributeBase::Prepare

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 425 · prototype

```
UE_API void FPCGMetadataAttributeBase::Prepare(int32 Count)
```

[Разбор связанной реализации](symbols-0571.md#sym-570027)

<a id="sym-579644"></a>

## FPCGMetadataAttributeBase::BuildStructForDebug

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 428 · prototype

```
UE_API FInstancedPropertyBag FPCGMetadataAttributeBase::BuildStructForDebug(PCGMetadataEntryKey EntryKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570021)

Комментарий исходника

```
@todo_pcg: Temporary for debug. Build a struct that will contain the value at the entry key.
```

<a id="sym-579645"></a>

## FPCGMetadataAttributeBase::GetReadAddressForValueKey_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 431 · prototype

```
UE_API const void * FPCGMetadataAttributeBase::GetReadAddressForValueKey_Unsafe(const PCGMetadataValueKey InValueKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570023)

Комментарий исходника

```
Utility function to get the pointer to a value using a value key. Return nullptr if invalid. Advanced function, use at your own risk.
```

<a id="sym-579646"></a>

## FPCGMetadataAttributeBase::GetReadAddressFromEntryKey_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 434 · prototype

```
UE_API const void * FPCGMetadataAttributeBase::GetReadAddressFromEntryKey_Unsafe(const PCGMetadataEntryKey InEntryKey) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570024)

Комментарий исходника

```
Utility function to get the pointer to a value using an entry key. Return nullptr if invalid. Advanced function, use at your own risk.
```

<a id="sym-579647"></a>

## FPCGMetadataAttributeBase::BaseSerialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 438 · prototype

```
UE_API void FPCGMetadataAttributeBase::BaseSerialize(FPCGMetadataDomain * InMetadata,FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0570.md#sym-569973)

Комментарий исходника

```
Base serialize for deprecation, what was done before the merge with generic
```

<a id="sym-579648"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 445 · prototype

```
UE_API FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(const FPCGMetadataAttributeDesc & InAttributeDesc,FPCGMetadataDomain * InMetadata,bool bInAllowsInterpolation)
```

[Разбор связанной реализации](symbols-0570.md#sym-569967)

Комментарий исходника

```
New attribute with no parent, name is contained in the InAttributeDesc.
```

<a id="sym-579649"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 448 · prototype

```
UE_API FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(TNotNull<const FPCGMetadataAttributeBase * > InParent,FPCGMetadataDomain * InMetadata,bool bInAllowsInterpolation,TOptional<FName> InName={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569968)

Комментарий исходника

```
New attribute with an existing parent, can override the name.
```

<a id="sym-579650"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 451 · prototype

```
UE_API FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(const FPCGMetadataAttributeDesc & InAttributeDesc,const FPCGMetadataAttributeBase * InParent,FPCGMetadataDomain * InMetadata,bool bInAllowsInterpolation)
```

[Разбор связанной реализации](symbols-0570.md#sym-569969)

Комментарий исходника

```
For deprecation purposes of the typed attributes
```

<a id="sym-579651"></a>

## FPCGMetadataAttributeBase::AllocateValues_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 455 · prototype

```
UE_API int32 FPCGMetadataAttributeBase::AllocateValues_Unsafe(int32 Count)
```

[Разбор связанной реализации](symbols-0571.md#sym-570028)

Комментарий исходника

```
Allocate the values (without initialization if it can) and return the first index of that new memory space.
Return INDEX_NONE if it didn't work.
```

<a id="sym-579652"></a>

## FPCGMetadataAttributeBase::MakeArrayHelper

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 460 · prototype

```
UE_API TOptional<FScriptArrayHelper> FPCGMetadataAttributeBase::MakeArrayHelper() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570022)

Комментарий исходника

```
Used to make an array helper of the local FScriptArray.
Optional, since the attribute can be ill-formed, so the user should always check if it is set before
using it.
```

<a id="sym-579653"></a>

## FPCGMetadataAttributeBase::GetValues_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 467 · function

```
void FPCGMetadataAttributeBase::GetValues_Internal(const TArrayView<const PCGMetadataValueKey> ValueKeys,PCG::Private::FOutValues OutValues) const
```

AST · строки 467–473

```
470 Объявляет — TBitArray<> UnretrievedValues(true, ValueKeys.Num());
472 Возвращает GetValues_Internal(ValueKeys, MoveTemp(OutValues), UnretrievedValues)
```

<a id="sym-579654"></a>

## FPCGMetadataAttributeBase::AddValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 490 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddValues(TArrayView<const T> InValues,int32 ExistingIndex=INDEX_NONE,bool bLockless=false)
```

AST · строки 490–528

```
492 Если (InValues.IsEmpty())
494   Возвращает {}
497 Если (!IsOfType<T>())
500   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on AddValues")
501   Возвращает {}
506 Если (PCG::Concepts::CIsComparable<T, T>)
508   Если (UnderlyingProperty->CompressData() && ExistingIndex == INDEX_NONE)
512     Объявляет — TArray<T, TInlineAllocator<256>> UniqueValues;
515     Объявляет — TArray<PCGMetadataValueKey> FoundValueKeys;
516     Вызывает FoundValueKeys.Reserve(InValues.Num())
518     Цикл — for (int ValueIndex = 0; ValueIndex < InValues.Num(); ++ValueIndex)
520       Вызывает FoundValueKeys.Emplace(UniqueValues.AddUnique(InValues[ValueIndex]))
523     Возвращает AddCompressedValues(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, UniqueValues.GetData(), UniqueValues.Num()}, UniqueValues.Num(), FoundValueKeys)
527 Возвращает AddValues_Internal(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, InValues.GetData(), InValues.Num()}, InValues.Num(), ExistingIndex, bLockless)
```

<a id="sym-579655"></a>

## FPCGMetadataAttributeBase::AddValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 534 · function

```
requires (PCG::Concepts::CIsArrayLike<ArrayContainer>)TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddValues(TConstArrayView<ArrayContainer> InValues,int32 ExistingIndex=INDEX_NONE,bool bLockless=false)
```

AST · строки 534–588

```
536 Если (InValues.IsEmpty())
538   Возвращает {}
541 Операция — using T = std::remove_const_t<typename ArrayContainer::ElementType>;
542 Если (!IsOfType<TArray<T>>())
545   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on AddValues")
546   Возвращает {}
551 Если (PCG::Concepts::CIsComparable<T, T>)
553   Если (UnderlyingProperty->CompressData() && ExistingIndex == INDEX_NONE)
557     Объявляет — TArray<TTuple<const void*, int32>, TInlineAllocator<256>> UniqueValues;
560     Объявляет — TArray<PCGMetadataValueKey> FoundValueKeys;
561     Вызывает FoundValueKeys.Reserve(InValues.Num())
563     Цикл — for (int ValueIndex = 0; ValueIndex < InValues.Num(); ++ValueIndex)
565       Объявляет — const ArrayContainer& Value = InValues[ValueIndex];
566       Объявляет — int32 UniqueIndex = UniqueValues.IndexOfByPredicate([&Value](const TTuple<const void*, int32>& UniqueValue) -> bool { TConstArrayView<T> TypedUniqueValue = MakeConstArrayView(static_cast<const T*>(UniqueValue.Key), UniqueValue.Value); return (Value.Num() == TypedUniqueValue.Num()) && Algo::Compare(Value, TypedUniqueValue); });
572       Если (UniqueIndex == INDEX_NONE)
574         Записывает в UniqueIndex значение UniqueValues.Emplace(Value.GetData(), Value.Num())
577       Вызывает FoundValueKeys.Emplace(UniqueIndex)
580     Возвращает AddCompressedValues(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, UniqueValues}, UniqueValues.Num(), FoundValueKeys)
584 Объявляет — TArray<TTuple<const void*, int32>, TInlineAllocator<256>> InValuesTuple;
585 Вызывает InValuesTuple.Reserve(InValues.Num())
586 Вызывает Algo::Transform(InValues, InValuesTuple, [](const auto& Item) { return TTuple<const void*, int32>{Item.GetData(), Item.Num()}; })
587 Возвращает AddValues_Internal(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, InValuesTuple}, InValues.Num(), ExistingIndex, bLockless)
```

<a id="sym-579656"></a>

## FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0102

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 567 · function

```
bool FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0102(const TTuple<const void*, int32>& UniqueValue)
```

Лямбда AST · строки 567–570

```
566 Захват лямбды — [&Value]
568 Объявляет — TConstArrayView<T> TypedUniqueValue = MakeConstArrayView(static_cast<const T*>(UniqueValue.Key), UniqueValue.Value);
569 Возвращает (Value.Num() == TypedUniqueValue.Num()) && Algo::Compare(Value, TypedUniqueValue)
```

<a id="sym-579657"></a>

## FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0202

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 586 · function

```
FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0202(const auto& Item)
```

Лямбда AST · строки 586–586

```
586 Захват лямбды — []
586 Возвращает TTuple<const void*, int32>{Item.GetData(), Item.Num()}
```

<a id="sym-579658"></a>

## FPCGMetadataAttributeBase::AddValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 594 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddValues(TConstArrayView<TSet<T,Extra...>> InValues,int32 ExistingIndex=INDEX_NONE,bool bLockless=false)
```

AST · строки 594–618

```
596 Если (InValues.IsEmpty())
598   Возвращает {}
601 Если (!IsOfType<TSet<std::remove_const_t<T>>>())
604   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on AddValues")
605   Возвращает {}
608 Объявляет — TArray<TArray<const void*>, TInlineAllocator<256>> InSetValues;
609 Вызывает InSetValues.Reserve(InValues.Num())
610 Вызывает Algo::Transform(InValues, InSetValues, [](const auto& Item) -> TArray<const void*> { TArray<const void*> SetValues; SetValues.Reserve(Item.Num()); Algo::Transform(Item, SetValues, [](const T& Value) -> const T* { return &Value;}); return SetValues; })
617 Возвращает AddValues_Internal(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsSet>{}, InSetValues}, InValues.Num(), ExistingIndex, bLockless)
```

<a id="sym-579659"></a>

## FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0302

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 611 · function

```
TArray<const void * > FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0302(const auto& Item)
```

Лямбда AST · строки 611–616

```
610 Захват лямбды — []
612 Объявляет — TArray<const void*> SetValues;
613 Вызывает SetValues.Reserve(Item.Num())
614 Вызывает Algo::Transform(Item, SetValues, [](const T& Value) -> const T* { return &Value;})
615 Возвращает SetValues
```

<a id="sym-579660"></a>

## FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0302::__anon95bdf64b0402

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 614 · function

```
const T * FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0302::__anon95bdf64b0402(const T& Value)
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — []
614 Возвращает &Value
```

<a id="sym-579661"></a>

## FPCGMetadataAttributeBase::AddValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 624 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddValues(TConstArrayView<TMap<KeyType,ValueType,Extra...>> InValues,int32 ExistingIndex=INDEX_NONE,bool bLockless=false)
```

AST · строки 624–648

```
626 Если (InValues.IsEmpty())
628   Возвращает {}
631 Если (!IsOfType<TMap<std::remove_const_t<KeyType>, std::remove_const_t<ValueType>>>())
634   Вызывает UE_LOGF(LogPCG, Error, "Type mismatch on AddValues")
635   Возвращает {}
638 Объявляет — TArray<TArray<TPair<const void*, const void*>>, TInlineAllocator<256>> InMapValues;
639 Вызывает InMapValues.Reserve(InValues.Num())
640 Вызывает Algo::Transform(InValues, InMapValues, [](const auto& Item) -> TArray<TPair<const void*, const void*>> { TArray<TPair<const void*, const void*>> MapValues; MapValues.Reserve(Item.Num()); Algo::Transform(Item, MapValues, [](const auto& It) -> TPair<const void*, const void*> { return {&It.Key, &It.Value};}); return MapValues; })
647 Возвращает AddValues_Internal(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsMap>{}, InMapValues}, InValues.Num(), ExistingIndex, bLockless)
```

<a id="sym-579662"></a>

## FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0502

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 641 · function

```
TArray<TPair<const void *,const void * >> FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0502(const auto& Item)
```

Лямбда AST · строки 641–646

```
640 Захват лямбды — []
642 Объявляет — TArray<TPair<const void*, const void*>> MapValues;
643 Вызывает MapValues.Reserve(Item.Num())
644 Вызывает Algo::Transform(Item, MapValues, [](const auto& It) -> TPair<const void*, const void*> { return {&It.Key, &It.Value};})
645 Возвращает MapValues
```

<a id="sym-579663"></a>

## FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0502::__anon95bdf64b0602

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 644 · function

```
TPair<const void *,const void * > FPCGMetadataAttributeBase::AddValues::__anon95bdf64b0502::__anon95bdf64b0602(const auto& It)
```

Лямбда AST · строки 644–644

```
644 Захват лямбды — []
644 Возвращает {&It.Key, &It.Value}
```

<a id="sym-579664"></a>

## FPCGMetadataAttributeBase::AddValues_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 651 · prototype

```
UE_API TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddValues_Internal(const PCG::Private::FInValues & InValues,int32 Count,int32 ExistingIndex=INDEX_NONE,bool bLockless=false,TOptional<TConstArrayView<int32>> OptionalIndices={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569978)

Комментарий исходника

```
Internal implementation that will do the dispatch using the typed erased variant.
```

<a id="sym-579665"></a>

## FPCGMetadataAttributeBase::AddCompressedValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 654 · prototype

```
UE_API TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddCompressedValues(PCG::Private::FInValues InUniqueValues,int32 Count,TArray<PCGMetadataValueKey> & FoundValueKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569986)

Комментарий исходника

```
Internal implementation for compressed data
```

<a id="sym-579666"></a>

## FPCGMetadataAttributeBase::AddCompressedValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 657 · prototype

```
UE_API TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddCompressedValues(const PCG::Private::FInValues & InValues,int32 Count)
```

[Разбор связанной реализации](symbols-0570.md#sym-569987)

Комментарий исходника

```
Internal implementation for typed-erased compressed data. Will create a temporary storage to find all the unique values then will call AddCompressedValues with those.
```

<a id="sym-579667"></a>

## FPCGMetadataAttributeBase::FindValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 664 · prototype

```
UE_API bool FPCGMetadataAttributeBase::FindValues(TArray<PCGMetadataValueKey> & OutValueKeys,const PCG::Private::FInValues & InValues,int32 Count,int32 * OutValueKeysSet=nullptr,bool bShouldLock=true) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569988)

Комментарий исходника

```
Find all the value keys associated to InValues for compressed data. Return true if all the values were found.
If the ValueLock is already held, we can set bShouldLock to false. 
Can also provide an out value ValueKeysSet to initialize/store the number of values found. Useful for partial find.
```

<a id="sym-579668"></a>

## FPCGMetadataAttributeBase::FindValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 671 · prototype

```
UE_API bool FPCGMetadataAttributeBase::FindValues(TArrayView<PCGMetadataValueKey> OutValueKeys,const PCG::Private::FInValues & InValues,int32 Count,int32 * OutValueKeysSet=nullptr,bool bShouldLock=true) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569989)

Комментарий исходника

```
Find all the value keys associated to InValues for compressed data. Return true if all the values were found. Preallocated version.
If the ValueLock is already held, we can set bShouldLock to false. 
Can also provide an out value ValueKeysSet to initialize/store the number of values found. Useful for partial find.
```

<a id="sym-579669"></a>

## FPCGMetadataAttributeBase::InitForDeprecation

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 674 · function

```
void FPCGMetadataAttributeBase::InitForDeprecation(TArray<T> InValues,const T & InDefaultValue)
```

AST · строки 674–688

```
676 Записывает в CachedDesc.Name значение Name
678 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); ensure(Helper))
680   Вызывает Helper->EmptyValues(InValues.Num())
681   Вызывает SetDefaultValue<T>(InDefaultValue)
684   Вызывает Helper->MoveAssign(&InValues)
686   Записывает в ValueKeyOffset значение GetParent() ? GetParent()->GetValueKeyOffsetForChild() : 0
```

<a id="sym-579670"></a>

## FPCGMetadataAttributeBase::CopyInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 691 · prototype

```
UE_API void FPCGMetadataAttributeBase::CopyInternal(FPCGMetadataAttributeBase * NewAttribute,bool bKeepParent,bool bCopyEntries=true,bool bCopyValues=true,FCopyFunctor CopyFunctor={}) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569999)

<a id="sym-579671"></a>

## FPCGMetadataAttributeBase::Init

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 694 · prototype

```
void FPCGMetadataAttributeBase::Init()
```

[Разбор связанной реализации](symbols-0570.md#sym-569993)

<a id="sym-579672"></a>

## FPCGMetadataAttributeBase::SetValueFromValueKey_Unsafe

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 697 · prototype

```
UE_API void FPCGMetadataAttributeBase::SetValueFromValueKey_Unsafe(PCGMetadataEntryKey EntryKey,PCGMetadataValueKey ValueKey,bool bResetValueOnDefaultValueKey,bool bAllowInvalidEntries=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570031)

Комментарий исходника

```
Unsafe version, needs to be write lock protected.
```

<a id="sym-579673"></a>

## FPCGMetadataAttributeBase::GetValueKeys_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 703 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetValueKeys_Internal(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArrayView<PCGMetadataValueKey> OutValueKeys,TBitArray<> & UnsetValues,bool bOwnerOfEntryKeysView=false) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570043)

Комментарий исходника

```
Gather the value keys for the list of entry keys.
Because we need to update the entry keys if we look for the value keys in the parent, but because the EntryKeys are coming from the outside, we can't modify them.
(as entry keys need to be put into the parent referential when looking for value keys).
So we will copy internally the EntryKeys to modify them (and only once) if we are not owner of the memory.
```

<a id="sym-579674"></a>

## FPCGMetadataAttributeBase::GetValues_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 705 · prototype

```
UE_API void FPCGMetadataAttributeBase::GetValues_Internal(const TArrayView<const PCGMetadataValueKey> ValueKeys,PCG::Private::FOutValues OutValues,TBitArray<> & UnretrievedValues) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570011)

<a id="sym-579675"></a>

## FPCGMetadataAttributeBase::FindValuesInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttribute.h, строка 706 · prototype

```
void FPCGMetadataAttributeBase::FindValuesInternal(const PCG::Private::FInValues & InValues,int32 Count,TArrayView<PCGMetadataValueKey> ValueKeys,int & ValueKeysSet,bool bIsRoot,bool bShouldLock) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569990)

<a id="sym-579676"></a>

## FPCGMetadataAttribute::FPCGMetadataAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 39 · function

```
FPCGMetadataAttribute::FPCGMetadataAttribute(FProtectedToken,FPCGMetadataDomain * InMetadata,FName InName,const FPCGMetadataAttributeBase * InParent,const T & InDefaultValue,bool bInAllowsInterpolation)
```

AST · строки 39–49

```
40 Инициализирует — : FPCGMetadataAttributeBase(PCG::Private::MakeAttributeDesc<T>(InName), InParent, InMetadata, bInAllowsInterpolation)
42 Операция — static_assert(PCG::Private::TIsBasicType<T>::Value, "Only supports legacy types, such as int32 or float");
43 Записывает в TypeId значение PCG::Private::MetadataTypes<T>::Id
45 Если (!InParent)
47   Вызывает SetDefaultValue(InDefaultValue)
```

<a id="sym-579677"></a>

## FPCGMetadataAttribute::FPCGMetadataAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 52 · function

```
FPCGMetadataAttribute::FPCGMetadataAttribute(FProtectedToken)
```

AST · строки 52–57

```
53 Инициализирует — : FPCGMetadataAttributeBase(PCG::Private::MakeAttributeDesc<T>(NAME_None), nullptr, false)
55 Операция — static_assert(PCG::Private::TIsBasicType<T>::Value, "Only supports legacy types, such as int32 or float");
56 Записывает в TypeId значение PCG::Private::MetadataTypes<T>::Id
```

<a id="sym-579678"></a>

## FPCGMetadataAttribute::FPCGMetadataAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 61 · function

```
FPCGMetadataAttribute::FPCGMetadataAttribute(FPCGMetadataDomain * InMetadata,FName InName,const FPCGMetadataAttributeBase * InParent,const T & InDefaultValue,bool bInAllowsInterpolation)
```

AST · строки 61–63

```
62 Инициализирует — : FPCGMetadataAttribute(FProtectedToken{}, InMetadata, InName, InParent, InDefaultValue, bInAllowsInterpolation)
63 Пустое тело функции.
```

<a id="sym-579679"></a>

## FPCGMetadataAttribute::FPCGMetadataAttribute

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 67 · function

```
FPCGMetadataAttribute::FPCGMetadataAttribute()
```

AST · строки 67–69

```
68 Инициализирует — : FPCGMetadataAttribute(FProtectedToken{})
69 Пустое тело функции.
```

<a id="sym-579680"></a>

## FPCGMetadataAttribute::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 71 · function

```
void FPCGMetadataAttribute::Serialize(FPCGMetadataDomain * InMetadata,FArchive & InArchive)
```

AST · строки 71–91

```
73 Вызывает InArchive.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
75 Если (InArchive.IsLoading() && InArchive.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ConvertFPCGMetadataAttributeToGenericAttributes)
78   Вызывает FPCGMetadataAttributeBase::BaseSerialize(InMetadata, InArchive)
80   Объявляет — TArray<T> PreviousValues;
81   Объявляет — T PreviousDefaultValue{};
82   Операция — InArchive << PreviousValues
83   Операция — InArchive << PreviousDefaultValue
85   Вызывает InitForDeprecation<T>(MoveTemp(PreviousValues), PreviousDefaultValue)
87 Иначе
89   Вызывает FPCGMetadataAttributeBase::Serialize(InMetadata, InArchive)
```

<a id="sym-579681"></a>

## FPCGMetadataAttribute::TypedCopy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 93 · function

```
FPCGMetadataAttribute * FPCGMetadataAttribute::TypedCopy(FName NewName,FPCGMetadataDomain * InMetadata,bool bKeepParent,bool bCopyEntries=true,bool bCopyValues=true)
```

AST · строки 93–96

```
95 Возвращает static_cast<FPCGMetadataAttribute*>(Copy(NewName, InMetadata, bKeepParent, bCopyEntries, bCopyValues))
```

<a id="sym-579682"></a>

## FPCGMetadataAttribute::Copy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 98 · function

```
FPCGMetadataAttributeBase * FPCGMetadataAttribute::Copy(FName NewName,FPCGMetadataDomain * InMetadata,bool bKeepParent,bool bCopyEntries=true,bool bCopyValues=true) const
```

AST · строки 98–101

```
100 Возвращает CopyInternal<T>(NewName, InMetadata, bKeepParent, bCopyEntries, bCopyValues)
```

<a id="sym-579683"></a>

## FPCGMetadataAttribute::CopyToAnotherType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 103 · prototype

```
FPCGMetadataAttributeBase * FPCGMetadataAttribute::CopyToAnotherType(int16 TargetType) const
```

[Разбор связанной реализации](symbols-0580.md#sym-579720)

<a id="sym-579684"></a>

## FPCGMetadataAttribute::CopyInternal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 109 · function

```
FPCGMetadataAttributeBase * FPCGMetadataAttribute::CopyInternal(FName NewName,FPCGMetadataDomain * InMetadata,bool bKeepParent,bool bCopyEntries,bool bCopyValues) const
```

AST с фрагментами · строки 109–152

```
115 Вызывает checkSlow(!bKeepParent || PCGMetadataHelpers::HasSameRoot(Metadata, InMetadata))
118 Если (!IsValidName(NewName))
120   Вызывает UE_LOGF(LogPCG, Error, "Try to create a new attribute with an invalid name: %ls", *NewName.ToString())
121   Возвращает nullptr
125 Объявляет — FPCGMetadataAttribute<U>* AttributeCopy = new FPCGMetadataAttribute<U>(typename FPCGMetadataAttribute<U>::FProtectedToken(), InMetadata, NewName, bKeepParent ? this : nullptr, U{}, bAllowsInterpolation);
127 Объявляет — auto CopyFunctor = [](void* DestData, const void* SrcData, const int32 Count) { if constexpr (std::is_same_v<T, U> && std::is_trivially_copyable_v<T>) { FMemory::Memcpy(DestData, SrcData, Count * sizeof(T)); } else if constexpr (PCG::Private::IsBroadcastableOrConstructible<T, U>()) { TArrayView<U> DestDataView(static_cast<U*>(DestData), Count); TConstArrayView<T> SrcDataView(static_cast<const T*>(SrcData), Count); for (int32 i = 0; i < Count; ++i) { PCG::Private::GetValueWithBroadcastAndConstructible(SrcDataView[i], DestDataView[i]); } } else { static_assert(!std::is_same_v<T, T>, "Copy Internal should never be called with a pair of types that are incompatible."); } };
149 Вызывает FPCGMetadataAttributeBase::CopyInternal(AttributeCopy, bKeepParent, bCopyEntries, bCopyValues, CopyFunctor)
151 Возвращает AttributeCopy
```

<a id="sym-579685"></a>

## FPCGMetadataAttribute::CopyInternal::__anona2612e5b0102

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 128 · function

```
FPCGMetadataAttribute::CopyInternal::__anona2612e5b0102(void* DestData, const void* SrcData, const int32 Count)
```

Лямбда AST · строки 128–147

```
127 Захват лямбды — []
129 Если (std::is_same_v<T, U> && std::is_trivially_copyable_v<T>)
131   Вызывает FMemory::Memcpy(DestData, SrcData, Count * sizeof(T))
133 Иначе
133   Если (PCG::Private::IsBroadcastableOrConstructible<T, U>())
135     Объявляет — TArrayView<U> DestDataView(static_cast<U*>(DestData), Count);
136     Объявляет — TConstArrayView<T> SrcDataView(static_cast<const T*>(SrcData), Count);
138     Цикл — for (int32 i = 0; i < Count; ++i)
140       Вызывает PCG::Private::GetValueWithBroadcastAndConstructible(SrcDataView[i], DestDataView[i])
143   Иначе
145     Операция — static_assert(!std::is_same_v<T, T>, "Copy Internal should never be called with a pair of types that are incompatible.");
```

<a id="sym-579686"></a>

## FPCGMetadataAttribute::SetZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 155 · function

```
void FPCGMetadataAttribute::SetZeroValue(PCGMetadataEntryKey ItemKey)
```

AST · строки 155–159

```
157 Вызывает check(ItemKey != PCGInvalidEntryKey)
158 Вызывает ZeroValue(ItemKey)
```

<a id="sym-579687"></a>

## FPCGMetadataAttribute::AccumulateValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 161 · function

```
void FPCGMetadataAttribute::AccumulateValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,PCGMetadataEntryKey InEntryKey,float Weight)
```

AST · строки 161–174

```
163 Если (PCG::Private::MetadataTraits<T>::CanInterpolate)
165   Вызывает check(ItemKey != PCGInvalidEntryKey)
167   Если (InAttribute && !InAttribute->IsOfType<T>())
169     Завершает вызов без значения
172   Вызывает Accumulate(ItemKey, InAttribute, InEntryKey, Weight)
```

<a id="sym-579688"></a>

## FPCGMetadataAttribute::SetWeightedValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 176 · function

```
void FPCGMetadataAttribute::SetWeightedValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,const TArrayView<const TPair<PCGMetadataEntryKey,float>> & InWeightedKeys)
```

AST · строки 176–189

```
178 Если (PCG::Private::MetadataTraits<T>::CanInterpolate)
180   Вызывает check(ItemKey != PCGInvalidEntryKey)
182   Если (InAttribute && !InAttribute->IsOfType<T>())
184     Завершает вызов без значения
187   Вызывает Accumulate(ItemKey, InAttribute, InWeightedKeys)
```

<a id="sym-579689"></a>

## FPCGMetadataAttribute::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 193 · function

```
void FPCGMetadataAttribute::SetValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,PCGMetadataEntryKey InEntryKey)
```

Возвращает результат FPCGMetadataAttributeBase::SetValue с аргументами ItemKey, InAttribute, InEntryKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает FPCGMetadataAttributeBase::SetValue(ItemKey, InAttribute, InEntryKey)
```

<a id="sym-579690"></a>

## FPCGMetadataAttribute::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 198 · function

```
void FPCGMetadataAttribute::SetValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB,EPCGMetadataOp Op)
```

AST · строки 198–296

```
200 Вызывает check(ItemKey != PCGInvalidEntryKey)
201 Объявляет — bool bAppliedValue = false;
203 Если ((InAttributeA && !InAttributeA->IsOfType<T>()) || (InAttributeB && !InAttributeB->IsOfType<T>()))
205   Завершает вызов без значения
208 Если (Op == EPCGMetadataOp::TargetValue && InAttributeB)
211   Если (InAttributeB == this)
213     Вызывает SetValueFromValueKey(ItemKey, GetValueKey(InEntryKeyB))
215   Иначе
217     Вызывает SetValue(ItemKey, InAttributeB->GetValueFromItemKey<T>(InEntryKeyB))
220   Записывает в bAppliedValue значение true
222 Иначе
222   Если (Op == EPCGMetadataOp::SourceValue && InAttributeA)
225     Если (InAttributeA == this)
227       Вызывает SetValueFromValueKey(ItemKey, GetValueKey(InEntryKeyA))
229     Иначе
231       Вызывает SetValue(ItemKey, InAttributeA->GetValueFromItemKey<T>(InEntryKeyA))
234     Записывает в bAppliedValue значение true
236   Иначе
236     Если (InAttributeA && InAttributeB && bAllowsInterpolation)
239       Если (Op == EPCGMetadataOp::Min)
241         Записывает в bAppliedValue значение SetMin(ItemKey, InAttributeA, InEntryKeyA, InAttributeB, InEntryKeyB)
243       Иначе
243         Если (Op == EPCGMetadataOp::Max)
245           Записывает в bAppliedValue значение SetMax(ItemKey, InAttributeA, InEntryKeyA, InAttributeB, InEntryKeyB)
247         Иначе
247           Если (Op == EPCGMetadataOp::Sub)
249             Записывает в bAppliedValue значение SetSub(ItemKey, InAttributeA, InEntryKeyA, InAttributeB, InEntryKeyB)
251           Иначе
251             Если (Op == EPCGMetadataOp::Add)
253               Записывает в bAppliedValue значение SetAdd(ItemKey, InAttributeA, InEntryKeyA, InAttributeB, InEntryKeyB)
255             Иначе
255               Если (Op == EPCGMetadataOp::Mul)
257                 Записывает в bAppliedValue значение SetMul(ItemKey, InAttributeA, InEntryKeyA, InAttributeB, InEntryKeyB)
259               Иначе
259                 Если (Op == EPCGMetadataOp::Div)
261                   Записывает в bAppliedValue значение SetDiv(ItemKey, InAttributeA, InEntryKeyA, InAttributeB, InEntryKeyB)
264     Иначе
264       Если (InAttributeA && InAttributeB && HasNonDefaultValue(ItemKey))
267         Записывает в bAppliedValue значение true
270 Если (bAppliedValue)
274 Иначе
274   Если (InAttributeA)
276     Если (InAttributeA == this)
278       Вызывает SetValueFromValueKey(ItemKey, GetValueKey(InEntryKeyA))
280     Иначе
282       Вызывает SetValue(ItemKey, InAttributeA->GetValueFromItemKey<T>(InEntryKeyA))
285   Иначе
285     Если (InAttributeB)
287       Если (InAttributeB == this)
289         Вызывает SetValueFromValueKey(ItemKey, GetValueKey(InEntryKeyB))
291       Иначе
293         Вызывает SetValue(ItemKey, InAttributeB->GetValueFromItemKey<T>(InEntryKeyB))
```

<a id="sym-579691"></a>

## FPCGMetadataAttribute::AddValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 299 · function

```
PCGMetadataValueKey FPCGMetadataAttribute::AddValue(const T & InValue)
```

AST · строки 299–303

```
301 Объявляет — TArray<PCGMetadataValueKey> Result = FPCGMetadataAttributeBase::AddValues<T>(MakeArrayView<const T>(&InValue, 1));
302 Возвращает !Result.IsEmpty() ? Result[0] : PCGDefaultValueKey
```

<a id="sym-579692"></a>

## FPCGMetadataAttribute::AddValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 305 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttribute::AddValues(const TArrayView<const T> & InValues)
```

AST · строки 305–308

```
307 Возвращает FPCGMetadataAttributeBase::AddValues<T>(InValues)
```

<a id="sym-579693"></a>

## FPCGMetadataAttribute::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 310 · function

```
void FPCGMetadataAttribute::SetValue(PCGMetadataEntryKey ItemKey,const T & InValue)
```

AST · строки 310–313

```
312 Вызывает FPCGMetadataAttributeBase::SetValue<T>(ItemKey, InValue)
```

<a id="sym-579694"></a>

## FPCGMetadataAttribute::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 315 · function

```
void FPCGMetadataAttribute::SetValues(const TArrayView<const PCGMetadataEntryKey> & ItemKeys,const TArrayView<const T> & InValues)
```

AST · строки 315–318

```
317 Вызывает FPCGMetadataAttributeBase::SetValues<T>(ItemKeys, InValues)
```

<a id="sym-579695"></a>

## FPCGMetadataAttribute::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 320 · function

```
void FPCGMetadataAttribute::SetValues(const TArrayView<const PCGMetadataEntryKey * const> & ItemKeys,const TArrayView<const T> & InValues)
```

AST · строки 320–323

```
322 Вызывает FPCGMetadataAttributeBase::SetValues<T>(ItemKeys, InValues)
```

<a id="sym-579696"></a>

## FPCGMetadataAttribute::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 325 · function

```
void FPCGMetadataAttribute::SetValues(TConstPCGValueRange<PCGMetadataEntryKey> ItemKeys,const TArrayView<const T> & InValues)
```

AST · строки 325–328

```
327 Вызывает FPCGMetadataAttributeBase::SetValues<T>(ItemKeys, InValues)
```

<a id="sym-579697"></a>

## FPCGMetadataAttribute::SetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 330 · function

```
void FPCGMetadataAttribute::SetValues(TPCGValueRange<PCGMetadataEntryKey> ItemKeys,const TArrayView<const T> & InValues)
```

AST · строки 330–333

```
332 Вызывает FPCGMetadataAttributeBase::SetValues<T>(ItemKeys, InValues)
```

<a id="sym-579698"></a>

## FPCGMetadataAttribute::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 336 · function

```
requires (!std::is_same_v<T,U> && PCG::Private::IsBroadcastableOrConstructible<U,T> ())void FPCGMetadataAttribute::SetValue(PCGMetadataEntryKey ItemKey,const U & InValue)
```

AST · строки 336–341

```
338 Объявляет — T Value{};
339 Вызывает PCG::Private::GetValueWithBroadcastAndConstructible(InValue, Value)
340 Вызывает FPCGMetadataAttributeBase::SetValue<T>(ItemKey, Value)
```

<a id="sym-579699"></a>

## FPCGMetadataAttribute::SetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 345 · function

```
requires (!std::is_same_v<T,U> &&!PCG::Private::IsBroadcastableOrConstructible<U,T> ()&& std::is_enum_v<U> && std::is_convertible_v<std::underlying_type_t<U>,T>)void FPCGMetadataAttribute::SetValue(PCGMetadataEntryKey ItemKey,const U & InValue)
```

AST · строки 345–348

```
347 Вызывает FPCGMetadataAttributeBase::SetValue<T>(ItemKey, static_cast<T>(InValue))
```

<a id="sym-579700"></a>

## FPCGMetadataAttribute::GetValueFromItemKey

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 350 · function

```
T FPCGMetadataAttribute::GetValueFromItemKey(PCGMetadataEntryKey ItemKey) const
```

AST · строки 350–353

```
352 Возвращает FPCGMetadataAttributeBase::GetValueFromItemKey<T>(ItemKey)
```

<a id="sym-579701"></a>

## FPCGMetadataAttribute::GetValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 355 · function

```
T FPCGMetadataAttribute::GetValue(PCGMetadataValueKey ValueKey) const
```

AST · строки 355–360

```
357 Объявляет — T Value{};
358 Вызывает FPCGMetadataAttributeBase::GetValues<T>(MakeConstArrayView(&ValueKey, 1), MakeArrayView(&Value, 1))
359 Возвращает Value
```

<a id="sym-579702"></a>

## FPCGMetadataAttribute::GetValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 366 · function

```
void FPCGMetadataAttribute::GetValues(const TArrayView<const PCGMetadataValueKey> ValueKeys,TArrayView<T> OutValues) const
```

AST · строки 366–369

```
368 Возвращает FPCGMetadataAttributeBase::GetValues<T>(ValueKeys, OutValues)
```

<a id="sym-579703"></a>

## FPCGMetadataAttribute::GetValuesFromItemKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 377 · function

```
void FPCGMetadataAttribute::GetValuesFromItemKeys(TConstArrayView<PCGMetadataEntryKey> EntryKeys,TArrayView<T> OutValues) const
```

AST · строки 377–380

```
379 Вызывает FPCGMetadataAttributeBase::GetValuesFromItemKeys<T>(EntryKeys, OutValues)
```

<a id="sym-579704"></a>

## FPCGMetadataAttribute::GetValuesFromItemKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 382 · function

```
void FPCGMetadataAttribute::GetValuesFromItemKeys(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArrayView<T> OutValues) const
```

AST · строки 382–385

```
384 Вызывает FPCGMetadataAttributeBase::GetValuesFromItemKeys<T>(EntryKeys, OutValues)
```

<a id="sym-579705"></a>

## FPCGMetadataAttribute::GetValuesFromItemKeys

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 392 · function

```
void FPCGMetadataAttribute::GetValuesFromItemKeys(TArrayView<PCGMetadataEntryKey> EntryKeys,TArrayView<T> OutValues) const
```

AST · строки 392–395

```
394 Вызывает FPCGMetadataAttributeBase::GetValuesFromItemKeys<T>(EntryKeys, OutValues)
```

<a id="sym-579706"></a>

## FPCGMetadataAttribute::FindValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 397 · function

```
PCGMetadataValueKey FPCGMetadataAttribute::FindValue(const T & InValue) const
```

AST · строки 397–409

```
399 Если (PCG::Private::MetadataTraits<T>::CompressData)
401   Объявляет — TArray<PCGMetadataValueKey> OutValueKeys;
402   Объявляет — const bool bSuccess = FindValues(MakeConstArrayView(&InValue, 1), OutValueKeys);
403   Возвращает bSuccess && !OutValueKeys.IsEmpty() ? OutValueKeys[0] : PCGDefaultValueKey
405 Иначе
407   Возвращает PCGNotFoundValueKey
```

<a id="sym-579707"></a>

## FPCGMetadataAttribute::FindValues

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 411 · function

```
bool FPCGMetadataAttribute::FindValues(const TArrayView<const T> & InValues,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

AST · строки 411–422

```
413 Если (PCG::Private::MetadataTraits<T>::CompressData)
415   Возвращает FPCGMetadataAttributeBase::FindValues(OutValueKeys, PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, InValues.GetData(), InValues.Num()}, InValues.Num())
417 Иначе
419   Вызывает OutValueKeys.Init(PCGNotFoundValueKey, InValues.Num())
420   Возвращает false
```

<a id="sym-579708"></a>

## FPCGMetadataAttribute::SetValues_TryLockless

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 424 · function

```
void FPCGMetadataAttribute::SetValues_TryLockless(TArrayView<PCGMetadataEntryKey * > EntryKeys,TArrayView<const T> InValues,int32 StartIndex)
```

AST · строки 424–427

```
426 Вызывает FPCGMetadataAttributeBase::SetValues_TryLockless<T>(EntryKeys, InValues, StartIndex)
```

<a id="sym-579709"></a>

## FPCGMetadataAttribute::SetMin

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 431 · function

```
bool FPCGMetadataAttribute::SetMin(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB)
```

AST · строки 431–446

```
433 Если (PCG::Private::MetadataTraits<T>::CanMinMax)
435   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::Min( InAttributeA->GetValueFromItemKey<T>(InEntryKeyA), InAttributeB->GetValueFromItemKey<T>(InEntryKeyB)))
440   Возвращает true
442 Иначе
444   Возвращает false
```

<a id="sym-579710"></a>

## FPCGMetadataAttribute::SetMax

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 448 · function

```
bool FPCGMetadataAttribute::SetMax(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB)
```

AST · строки 448–462

```
450 Если (PCG::Private::MetadataTraits<T>::CanMinMax)
452   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::Max( InAttributeA->GetValueFromItemKey<T>(InEntryKeyA), InAttributeB->GetValueFromItemKey<T>(InEntryKeyB)))
456   Возвращает true
458 Иначе
460   Возвращает false
```

<a id="sym-579711"></a>

## FPCGMetadataAttribute::SetAdd

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 464 · function

```
bool FPCGMetadataAttribute::SetAdd(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB)
```

AST · строки 464–478

```
466 Если (PCG::Private::MetadataTraits<T>::CanSubAdd)
468   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::Add( InAttributeA->GetValueFromItemKey<T>(InEntryKeyA), InAttributeB->GetValueFromItemKey<T>(InEntryKeyB)))
472   Возвращает true
474 Иначе
476   Возвращает false
```

<a id="sym-579712"></a>

## FPCGMetadataAttribute::SetSub

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 480 · function

```
bool FPCGMetadataAttribute::SetSub(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB)
```

AST · строки 480–494

```
482 Если (PCG::Private::MetadataTraits<T>::CanSubAdd)
484   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::Sub( InAttributeA->GetValueFromItemKey<T>(InEntryKeyA), InAttributeB->GetValueFromItemKey<T>(InEntryKeyB)))
488   Возвращает true
490 Иначе
492   Возвращает false
```

<a id="sym-579713"></a>

## FPCGMetadataAttribute::SetMul

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 496 · function

```
bool FPCGMetadataAttribute::SetMul(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB)
```

AST · строки 496–510

```
498 Если (PCG::Private::MetadataTraits<T>::CanMulDiv)
500   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::Mul( InAttributeA->GetValueFromItemKey<T>(InEntryKeyA), InAttributeB->GetValueFromItemKey<T>(InEntryKeyB)))
504   Возвращает true
506 Иначе
508   Возвращает false
```

<a id="sym-579714"></a>

## FPCGMetadataAttribute::SetDiv

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 512 · function

```
bool FPCGMetadataAttribute::SetDiv(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB)
```

AST · строки 512–526

```
514 Если (PCG::Private::MetadataTraits<T>::CanMulDiv)
516   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::Div( InAttributeA->GetValueFromItemKey<T>(InEntryKeyA), InAttributeB->GetValueFromItemKey<T>(InEntryKeyB)))
520   Возвращает true
522 Иначе
524   Возвращает false
```

<a id="sym-579715"></a>

## FPCGMetadataAttribute::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 529 · function

```
void FPCGMetadataAttribute::ZeroValue(PCGMetadataEntryKey ItemKey)
```

AST · строки 529–535

```
531 Если (PCG::Private::MetadataTraits<T>::CanInterpolate)
533   Вызывает SetValue(ItemKey, PCG::Private::MetadataTraits<T>::ZeroValue())
```

<a id="sym-579716"></a>

## FPCGMetadataAttribute::Accumulate

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 537 · function

```
void FPCGMetadataAttribute::Accumulate(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,PCGMetadataEntryKey InEntryKey,float Weight)
```

AST · строки 537–556

```
539 Если (PCG::Private::MetadataTraits<T>::CanInterpolate)
541   Объявляет — T Value = PCG::Private::MetadataTraits<T>::WeightedSum( GetValueFromItemKey(ItemKey), InAttribute->GetValueFromItemKey<T>(InEntryKey), Weight);
546   Если (PCG::Private::MetadataTraits<T>::InterpolationNeedsNormalization)
548     Операция — static_assert(PCG::Private::MetadataTraits<T>::CanNormalize);
551     Вызывает PCG::Private::MetadataTraits<T>::Normalize(Value)
554   Вызывает SetValue(ItemKey, Value)
```

<a id="sym-579717"></a>

## FPCGMetadataAttribute::Accumulate

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 558 · function

```
void FPCGMetadataAttribute::Accumulate(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,const TArrayView<const TPair<PCGMetadataEntryKey,float>> & InWeightedKeys)
```

AST · строки 558–596

```
560 Если (PCG::Private::MetadataTraits<T>::CanInterpolate)
564   Если (std::is_integral_v<T>)
566     Объявляет — double WeightedValue = 0.0;
567     Перебор — for (const TPair<PCGMetadataEntryKey, float>& WeightedEntry : InWeightedKeys)
569       Обновляет WeightedValue операцией += с static_cast<double>(InAttribute->GetValueFromItemKey<T>(WeightedEntry.Key)) * WeightedEntry.Value
572     Вызывает SetValue(ItemKey, static_cast<T>(FMath::RoundToDouble(WeightedValue)))
574   Иначе
576     Объявляет — T Value = PCG::Private::MetadataTraits<T>::ZeroValueForWeightedSum();
577     Перебор — for (const TPair<PCGMetadataEntryKey, float>& WeightedEntry : InWeightedKeys)
579       Записывает в Value значение PCG::Private::MetadataTraits<T>::WeightedSum( Value, InAttribute->GetValueFromItemKey<T>(WeightedEntry.Key), WeightedEntry.Value)
585     Если (PCG::Private::MetadataTraits<T>::InterpolationNeedsNormalization)
587       Операция — static_assert(PCG::Private::MetadataTraits<T>::CanNormalize);
590       Вызывает PCG::Private::MetadataTraits<T>::Normalize(Value)
593     Вызывает SetValue(ItemKey, Value)
```

<a id="sym-579718"></a>

## PCGMetadataAttribute::AllocateEmptyAttributeFromType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 602 · function

```
FPCGMetadataAttributeBase * PCGMetadataAttribute::AllocateEmptyAttributeFromType(int16 TypeId)
```

AST с фрагментами · строки 602–616

```
604 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
615 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-579719"></a>

## PCGMetadataAttribute::CallbackWithRightType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 619 · function

```
decltype(auto) PCGMetadataAttribute::CallbackWithRightType(uint16 TypeId,Func Callback,Args &&...InArgs)
```

AST с фрагментами · строки 619–643

```
621 Операция — using ReturnType = decltype(Callback(double{}, std::forward<Args>(InArgs)...));
623 Выбор ветви — switch (TypeId)
626   Операция — #define PCG_CALLBACKWITHRIGHTTYPE_DECL(T) case (uint16)(PCG::Private::MetadataTypes<T>::Id): CALLSITE_FORCEINLINE return Callback(T{}, std::forward<Args>(InArgs)...);
627   Вызывает PCG_FOREACH_SUPPORTEDTYPES(PCG_CALLBACKWITHRIGHTTYPE_DECL)
628   Операция — #undef PCG_CALLBACKWITHRIGHTTYPE_DECL
630   Ветка default
633     Если (std::is_same_v<ReturnType, void>)
635       Завершает вызов без значения
637     Иначе
639       Возвращает ReturnType{}
```

<a id="sym-579720"></a>

## FPCGMetadataAttribute::CopyToAnotherType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 647 · function

```
FPCGMetadataAttributeBase * FPCGMetadataAttribute::CopyToAnotherType(int16 TargetType) const
```

AST · строки 647–663

```
649 Возвращает PCGMetadataAttribute::CallbackWithRightType(TargetType, [this](auto Dummy) -> FPCGMetadataAttributeBase* { using U = decltype(Dummy); if constexpr (PCG::Private::IsBroadcastableOrConstructible(PCG::Private::MetadataTypes<T>::Id, PCG::Private::MetadataTypes<U>::Id)) { return CopyInternal<U>(Name, Metadata, /*bKeepParent=*/false, /*bCopyEntries=*/true, /*bCopyValues=*/true); } else { UE_LOGF(LogPCG, Error, "Metadata attribute '%ls' cannot change its type - delete and create instead", *Name.ToString()); return nullptr; } })
```

<a id="sym-579721"></a>

## FPCGMetadataAttribute::CopyToAnotherType::__anona2612e5b0202

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTpl.h, строка 650 · function

```
FPCGMetadataAttributeBase * FPCGMetadataAttribute::CopyToAnotherType::__anona2612e5b0202(auto Dummy)
```

Лямбда AST · строки 650–662

```
649 Захват лямбды — [this]
651 Операция — using U = decltype(Dummy);
653 Если (PCG::Private::IsBroadcastableOrConstructible(PCG::Private::MetadataTypes<T>::Id, PCG::Private::MetadataTypes<U>::Id))
655   Возвращает CopyInternal<U>(Name, Metadata, /*bKeepParent=*/false, /*bCopyEntries=*/true, /*bCopyValues=*/true)
657 Иначе
659   Вызывает UE_LOGF(LogPCG, Error, "Metadata attribute '%ls' cannot change its type - delete and create instead", *Name.ToString())
660   Возвращает nullptr
```

<a id="sym-579722"></a>

## PCG::Private::LogNotLoadedObjectNotOnGameThread

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 38 · prototype

```
void PCG::Private::LogNotLoadedObjectNotOnGameThread(const FSoftObjectPath & InObjectPath)
```

[Разбор связанной реализации](symbols-0571.md#sym-570052)

Комментарий исходника

```
Logging function that doesn't need to be in the headers.
```

<a id="sym-579723"></a>

## PCG::Private::ConstructMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 66 · function

```
void PCG::Private::ConstructMemory(void * DestPtr,int32 Count)
```

AST · строки 66–73

```
68 Объявляет — TArrayView<T> Dest(static_cast<T*>(DestPtr), Count);
69 Перебор — for (T& Value : Dest)
71   Операция — new (&Value) T()
```

<a id="sym-579724"></a>

## PCG::Private::DestructMemory

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 76 · function

```
void PCG::Private::DestructMemory(void * DestPtr,int32 Count)
```

AST · строки 76–79

```
78 Вызывает DestructItems(static_cast<T*>(DestPtr), Count)
```

<a id="sym-579725"></a>

## PCG::Private::GetValueWithBroadcast

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 83 · prototype

```
bool PCG::Private::GetValueWithBroadcast(const InType & InValue,OutType & OutValue)
```

[Разбор связанной реализации](symbols-0580.md#sym-579931)

Комментарий исходника

```
Forward declare
```

<a id="sym-579726"></a>

## PCG::Private::GetValuesWithBroadcast_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 86 · prototype

```
void PCG::Private::GetValuesWithBroadcast_Internal(void * DestPtr,const void * SrcPtr,int32 Count)
```

[Разбор связанной реализации](symbols-0580.md#sym-579933)

<a id="sym-579727"></a>

## PCG::Private::GetValuesWithConstructible_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 89 · prototype

```
void PCG::Private::GetValuesWithConstructible_Internal(void * DestPtr,const void * SrcPtr,int32 Count)
```

[Разбор связанной реализации](symbols-0580.md#sym-579934)

<a id="sym-579728"></a>

## PCG::Private::InvalidTypeStaticAssert

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 101 · function

```
void PCG::Private::InvalidTypeStaticAssert()
```

AST · строки 101–111

```
103 Если (std::is_base_of_v<UObject, std::remove_pointer_t<std::remove_const_t<T>>>)
105   Операция — static_assert(!std::is_same_v<T,T>, "For UObjects*, use TObjectPtr<>");
107 Иначе
109   Операция — static_assert(!std::is_same_v<T,T>, "This type is not supported for metadata.");
```

<a id="sym-579729"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 118 · function

```
const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 118–125

```
120 Объявляет — static const FPCGMetadataAttributeDesc EmptyDesc{};
122 Вызывает InvalidTypeStaticAssert<T>()
124 Возвращает EmptyDesc
```

<a id="sym-579730"></a>

## PCG::Private::IsEquivalentDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 132 · function

```
bool PCG::Private::IsEquivalentDesc(const FPCGMetadataAttributeDesc & Desc)
```

AST · строки 132–136

```
134 Вызывает InvalidTypeStaticAssert<T>()
135 Возвращает false
```

<a id="sym-579731"></a>

## PCG::Private::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 143 · function

```
bool PCG::Private::IsSameType(const EPCGMetadataTypes InType,const UObject * InTypeObject)
```

AST · строки 143–159

```
145 Если (!TIsBasicType<T>::Value)
147   Вызывает InvalidTypeStaticAssert<T>()
148   Возвращает false
150 Иначе
150   Если (PCG::Concepts::CIsBasicStruct<T>)
153     Возвращает static_cast<uint16>(InType) == MetadataTypes<T>::Id || (InType == EPCGMetadataTypes::Struct && InTypeObject == TBaseStructure<T>::Get())
155   Иначе
157     Возвращает static_cast<uint16>(InType) == MetadataTypes<T>::Id
```

<a id="sym-579732"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 170 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(float,Float)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579733"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 171 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(double,Double)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579734"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 172 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(int32,Integer32)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579735"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 173 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(int64,Integer64)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579736"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 174 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FVector2D,Vector2)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579737"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 175 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FVector,Vector)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579738"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 176 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FVector4,Vector4)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579739"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 177 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FQuat,Quaternion)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579740"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 178 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FTransform,Transform)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579741"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 179 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FString,String)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579742"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 180 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(bool,Boolean)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579743"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 181 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FRotator,Rotator)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579744"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 182 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FName,Name)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579745"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 183 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FSoftObjectPath,SoftObjectPath)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579746"></a>

## PCG::Private::PCGMetadataGenerateDataTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 184 · prototype

```
PCG::Private::PCGMetadataGenerateDataTypes(FSoftClassPath,SoftClassPath)
```

[Одноимённые определения макроса](macros.md#macro-1631)

<a id="sym-579747"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 198 · function

```
requires (TModels_V<CStaticStructProvider,T> &&!std::is_base_of_v<FSoftObjectPath,T>)const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 198–206

```
200 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc{ .ValueType = EPCGMetadataTypes::Struct, .ValueTypeObject = T::StaticStruct() };
205 Возвращает TypedDesc
```

<a id="sym-579748"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 209 · function

```
requires (TIsTObjectPtr_V<T>)const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 209–219

```
211 Операция — using ElementType = typename T::ElementType;
213 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc{ .ValueType = std::is_base_of_v<UClass, ElementType> ? EPCGMetadataTypes::Class : EPCGMetadataTypes::Object, .ValueTypeObject = ElementType::StaticClass() };
218 Возвращает TypedDesc
```

<a id="sym-579749"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 222 · function

```
requires UE::CTSoftObjectPtr<T> const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 222–231

```
224 Операция — using ElementType = typename T::ElementType;
225 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc{ .ValueType = EPCGMetadataTypes::SoftObject, .ValueTypeObject = ElementType::StaticClass() };
230 Возвращает TypedDesc
```

<a id="sym-579750"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 234 · function

```
requires UE::CTSoftClassPtr<T> const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 234–243

```
236 Операция — using ElementType = typename T::ElementType;
237 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc{ .ValueType = EPCGMetadataTypes::SoftClass, .ValueTypeObject = ElementType::StaticClass() };
242 Возвращает TypedDesc
```

<a id="sym-579751"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 246 · function

```
requires (TIsUEnumClass<T>::Value==true)const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 246–254

```
248 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc{ .ValueType = EPCGMetadataTypes::Enum, .ValueTypeObject = StaticEnum<T>() };
253 Возвращает TypedDesc
```

<a id="sym-579752"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 257 · function

```
requires TIsTArray_V<Container> const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 257–269

```
259 Операция — using T = typename Container::ElementType;
261 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc = []() { FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<T>(); Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Array); return Result; }();
268 Возвращает TypedDesc
```

<a id="sym-579753"></a>

## PCG::Private::GetDefaultAttributeDesc::__anon30ac38e20302

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 262 · function

```
PCG::Private::GetDefaultAttributeDesc::__anon30ac38e20302()
```

Лямбда AST · строки 262–266

```
261 Захват лямбды — []
263 Объявляет — FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<T>();
264 Вызывает Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Array)
265 Возвращает Result
```

<a id="sym-579754"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 272 · function

```
requires (TIsTSet_V<Container>)const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 272–284

```
274 Операция — using T = typename Container::ElementType;
276 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc = []() { FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<T>(); Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Set); return Result; }();
283 Возвращает TypedDesc
```

<a id="sym-579755"></a>

## PCG::Private::GetDefaultAttributeDesc::__anon30ac38e20402

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 277 · function

```
PCG::Private::GetDefaultAttributeDesc::__anon30ac38e20402()
```

Лямбда AST · строки 277–281

```
276 Захват лямбды — []
278 Объявляет — FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<T>();
279 Вызывает Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Set)
280 Возвращает Result
```

<a id="sym-579756"></a>

## PCG::Private::GetDefaultAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 287 · function

```
requires (TIsTMap_V<Container>)const FPCGMetadataAttributeDesc & PCG::Private::GetDefaultAttributeDesc()
```

Границы Ctags · строки 287–305

```
289 Операция — using KeyType = typename TMapTypeExtractor<Container>::KeyType;
290 Операция — using ValueType = typename TMapTypeExtractor<Container>::ValueType;
292 Объявляет — static const FPCGMetadataAttributeDesc TypedDesc = []() { FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<ValueType>(); const FPCGMetadataAttributeDesc& Key = GetDefaultAttributeDesc<KeyType>(); Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Map); Result.KeyType = Key.ValueType; Result.KeyTypeObject = Key.ValueTypeObject; return Result; }();
304 Возвращает TypedDesc
```

<a id="sym-579757"></a>

## PCG::Private::GetDefaultAttributeDesc::__anon30ac38e20502

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 293 · function

```
PCG::Private::GetDefaultAttributeDesc::__anon30ac38e20502()
```

Лямбда AST · строки 293–302

```
292 Захват лямбды — []
294 Объявляет — FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<ValueType>();
295 Объявляет — const FPCGMetadataAttributeDesc& Key = GetDefaultAttributeDesc<KeyType>();
297 Вызывает Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Map)
298 Записывает в Result.KeyType значение Key.ValueType
299 Записывает в Result.KeyTypeObject значение Key.ValueTypeObject
301 Возвращает Result
```

<a id="sym-579758"></a>

## PCG::Private::MakeAttributeDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 313 · function

```
FPCGMetadataAttributeDesc PCG::Private::MakeAttributeDesc(FName AttributeName)
```

AST · строки 313–318

```
315 Объявляет — FPCGMetadataAttributeDesc Result = GetDefaultAttributeDesc<T>();
316 Записывает в Result.Name значение AttributeName
317 Возвращает Result
```

<a id="sym-579759"></a>

## PCG::Private::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 323 · function

```
requires (TModels_V<CStaticStructProvider,T> &&!std::is_base_of_v<FSoftObjectPath,T>)bool PCG::Private::IsSameType(const EPCGMetadataTypes InType,const UObject * InTypeObject)
```

AST · строки 323–327

```
325 Возвращает InType == EPCGMetadataTypes::Struct && InTypeObject == T::StaticStruct()
```

<a id="sym-579760"></a>

## PCG::Private::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 330 · function

```
requires (TIsUEnumClass<T>::Value==true)bool PCG::Private::IsSameType(const EPCGMetadataTypes InType,const UObject * InTypeObject)
```

AST · строки 330–334

```
332 Возвращает InType == EPCGMetadataTypes::Enum && InTypeObject == StaticEnum<T>()
```

<a id="sym-579761"></a>

## PCG::Private::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 337 · function

```
requires TIsTObjectPtr_V<T> bool PCG::Private::IsSameType(const EPCGMetadataTypes InType,const UObject * InTypeObject)
```

AST · строки 337–343

```
339 Операция — using ElementType = typename T::ElementType;
341 Возвращает (InType == EPCGMetadataTypes::Object || (std::is_base_of_v<UClass, ElementType> && InType == EPCGMetadataTypes::Class)) && InTypeObject == ElementType::StaticClass()
```

<a id="sym-579762"></a>

## PCG::Private::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 346 · function

```
requires UE::CTSoftObjectPtr<T> bool PCG::Private::IsSameType(const EPCGMetadataTypes InType,const UObject * InTypeObject)
```

AST · строки 346–352

```
348 Операция — using ElementType = typename T::ElementType;
350 Возвращает InType == EPCGMetadataTypes::SoftObject && InTypeObject == ElementType::StaticClass()
```

<a id="sym-579763"></a>

## PCG::Private::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 355 · function

```
requires UE::CTSoftClassPtr<T> bool PCG::Private::IsSameType(const EPCGMetadataTypes InType,const UObject * InTypeObject)
```

AST · строки 355–361

```
357 Операция — using ElementType = typename T::ElementType;
359 Возвращает InType == EPCGMetadataTypes::SoftClass && InTypeObject == ElementType::StaticClass()
```

<a id="sym-579764"></a>

## PCG::Private::IsEquivalentDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 366 · function

```
requires ((TModels_V<CStaticStructProvider,T> &&!std::is_base_of_v<FSoftObjectPath,T>)||TIsUEnumClass<T>::Value==true)bool PCG::Private::IsEquivalentDesc(const FPCGMetadataAttributeDesc & Desc)
```

AST · строки 366–369

```
368 Возвращает Desc.IsSingleValue() && IsSameType<T>(Desc.ValueType, Desc.ValueTypeObject)
```

<a id="sym-579765"></a>

## PCG::Private::IsEquivalentDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 372 · function

```
requires TIsTArray_V<Container> bool PCG::Private::IsEquivalentDesc(const FPCGMetadataAttributeDesc & Desc)
```

AST · строки 372–376

```
374 Операция — using T = typename Container::ElementType;
375 Возвращает Desc.IsArray() && IsSameType<T>(Desc.ValueType, Desc.ValueTypeObject)
```

<a id="sym-579766"></a>

## PCG::Private::IsEquivalentDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 379 · function

```
requires (TIsTSet_V<Container>)bool PCG::Private::IsEquivalentDesc(const FPCGMetadataAttributeDesc & Desc)
```

AST · строки 379–383

```
381 Операция — using T = typename Container::ElementType;
382 Возвращает Desc.IsSet() && IsSameType<T>(Desc.ValueType, Desc.ValueTypeObject)
```

<a id="sym-579767"></a>

## PCG::Private::IsEquivalentDesc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 386 · function

```
requires (TIsTMap_V<Container>)bool PCG::Private::IsEquivalentDesc(const FPCGMetadataAttributeDesc & Desc)
```

AST · строки 386–394

```
388 Операция — using KeyType = typename TMapTypeExtractor<Container>::KeyType;
389 Операция — using ValueType = typename TMapTypeExtractor<Container>::ValueType;
391 Возвращает Desc.IsMap() && IsSameType<KeyType>(Desc.KeyType, Desc.KeyTypeObject) && IsSameType<ValueType>(Desc.ValueType, Desc.ValueTypeObject)
```

<a id="sym-579768"></a>

## PCG::Private::IsPCGType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 423 · function

```
bool PCG::Private::IsPCGType(uint16 TypeId)
```

AST · строки 423–426

```
425 Возвращает TypeId < (uint16)EPCGMetadataTypes::Count
```

<a id="sym-579769"></a>

## PCG::Private::IsPCGType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 429 · function

```
bool PCG::Private::IsPCGType()
```

Возвращает результат IsPCGType с аргументами MetadataTypes<T>::Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает IsPCGType(MetadataTypes<T>::Id)
```

<a id="sym-579770"></a>

## PCG::Private::IsOfTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 437 · function

```
bool PCG::Private::IsOfTypes(uint16 TypeId)
```

AST · строки 437–440

```
439 Возвращает (TypeId < (uint16)EPCGMetadataTypes::Unknown) && ((TypeId == MetadataTypes<Types>::Id) || ...)
```

<a id="sym-579771"></a>

## PCG::Private::IsOfTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 446 · function

```
bool PCG::Private::IsOfTypes()
```

AST · строки 446–449

```
448 Возвращает IsOfTypes<Types...>(MetadataTypes<T>::Id)
```

<a id="sym-579772"></a>

## PCG::Private::GetTypeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 451 · function

```
FString PCG::Private::GetTypeName(uint16 InType)
```

AST · строки 451–455

```
453 Объявляет — UEnum* PCGDataTypeEnum = StaticEnum<EPCGMetadataTypes>();
454 Возвращает PCGDataTypeEnum ? PCGDataTypeEnum->GetNameStringByValue(InType) : FString(TEXT("Unknown"))
```

<a id="sym-579773"></a>

## PCG::Private::GetTypeName

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 458 · function

```
FString PCG::Private::GetTypeName()
```

Возвращает результат GetTypeName с аргументами MetadataTypes<T>::Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает GetTypeName(MetadataTypes<T>::Id)
```

<a id="sym-579774"></a>

## PCG::Private::GetTypeNameText

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 463 · function

```
FText PCG::Private::GetTypeNameText(uint16 InType)
```

AST · строки 463–466

```
465 Возвращает FText::FromString(GetTypeName(InType))
```

<a id="sym-579775"></a>

## PCG::Private::GetTypeNameText

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 469 · function

```
FText PCG::Private::GetTypeNameText()
```

AST · строки 469–472

```
471 Возвращает FText::FromString(GetTypeName<T>())
```

<a id="sym-579776"></a>

## PCG::Private::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 475 · function

```
void PCG::Private::Serialize(FArchive & Ar,T & A)
```

AST · строки 475–478

```
477 Операция — Ar << A
```

<a id="sym-579777"></a>

## PCG::Private::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 482 · function

```
void PCG::Private::Serialize(FArchive & Ar,FSoftObjectPath & A)
```

Передаёт управление A.Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает A.Serialize(Ar)
```

<a id="sym-579778"></a>

## PCG::Private::Serialize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 488 · function

```
void PCG::Private::Serialize(FArchive & Ar,const T & A)
```

AST · строки 488–492

```
490 Вызывает ensure(!Ar.IsLoading())
491 Вызывает Serialize(Ar, const_cast<T&>(A))
```

<a id="sym-579779"></a>

## PCG::Private::FBroadcastableTypes::FBroadcastableTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 498 · function

```
PCG::Private::FBroadcastableTypes::FBroadcastableTypes()
```

AST с фрагментами · строки 498–585

```
499 Инициализирует — : Values{ {false} } , TransformFuncs { {nullptr} }
503 Цикл — for (uint8 i = 0; i < (uint8)EPCGMetadataTypes::Count; ++i)
505   Записывает в Values[i][i] значение true
508 Операция — #define PCGMetadataBroadcastable(FirstType, SecondType) \ Values[MetadataTypes<FirstType>::Id][MetadataTypes<SecondType>::Id] = true;\ TransformFuncs[MetadataTypes<FirstType>::Id][MetadataTypes<SecondType>::Id] = &GetValuesWithBroadcast_Internal<FirstType, SecondType>
512 Операция — #define PCGMetadataBroadcastableBothWays(FirstType, SecondType) \ PCGMetadataBroadcastable(FirstType, SecondType);\ PCGMetadataBroadcastable(SecondType, FirstType)
517 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(bool, int32)
517 Операция — ;
518 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(bool, int64)
518 Операция — ;
519 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(bool, float)
519 Операция — ;
520 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(bool, double)
520 Операция — ;
522 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(float, double)
522 Операция — ;
523 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(float, FVector2D)
523 Операция — ;
524 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(float, FVector)
524 Операция — ;
525 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(float, FVector4)
525 Операция — ;
527 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(double, FVector2D)
527 Операция — ;
528 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(double, FVector)
528 Операция — ;
529 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(double, FVector4)
529 Операция — ;
531 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(int32, float)
531 Операция — ;
532 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(int32, double)
532 Операция — ;
533 Вызывает PCGMetadataBroadcastable(int32, int64)
534 Вызывает PCGMetadataBroadcastable(int32, FVector2D)
535 Вызывает PCGMetadataBroadcastable(int32, FVector)
536 Вызывает PCGMetadataBroadcastable(int32, FVector4)
538 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(int64, float)
538 Операция — ;
539 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(int64, double)
539 Операция — ;
540 Вызывает PCGMetadataBroadcastable(int64, FVector2D)
541 Вызывает PCGMetadataBroadcastable(int64, FVector)
542 Вызывает PCGMetadataBroadcastable(int64, FVector4)
544 Вызывает PCGMetadataBroadcastable(FVector2D, FVector)
545 Вызывает PCGMetadataBroadcastable(FVector2D, FVector4)
547 Вызывает PCGMetadataBroadcastable(FVector, FVector4)
549 Вызывает PCGMetadataBroadcastable(FQuat, FRotator)
550 Вызывает PCGMetadataBroadcastable(FRotator, FQuat)
552 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(float, FString)
552 Операция — ;
553 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(double, FString)
553 Операция — ;
554 Вызывает PCGMetadataBroadcastable(int32, FString)
555 Вызывает PCGMetadataBroadcastable(int64, FString)
556 Вызывает PCGMetadataBroadcastable(FVector2D, FString)
557 Вызывает PCGMetadataBroadcastable(FVector, FString)
558 Вызывает PCGMetadataBroadcastable(FVector4, FString)
559 Вызывает PCGMetadataBroadcastable(FQuat, FString)
560 Вызывает PCGMetadataBroadcastable(FTransform, FString)
561 Фрагмент с неоднозначным синтаксисом — PCGMetadataBroadcastable(bool, FString)
561 Операция — ;
562 Вызывает PCGMetadataBroadcastable(FRotator, FString)
563 Вызывает PCGMetadataBroadcastable(FName, FString)
564 Вызывает PCGMetadataBroadcastable(FString, FName)
566 Вызывает PCGMetadataBroadcastable(FSoftObjectPath, FString)
567 Вызывает PCGMetadataBroadcastable(FSoftClassPath, FString)
569 Вызывает PCGMetadataBroadcastableBothWays(TObjectPtr<UObject>, FString)
570 Вызывает PCGMetadataBroadcastableBothWays(TObjectPtr<UObject>, FSoftObjectPath)
571 Вызывает PCGMetadataBroadcastableBothWays(TObjectPtr<UObject>, TSoftObjectPtr<>)
573 Вызывает PCGMetadataBroadcastableBothWays(TObjectPtr<UClass>, FString)
574 Вызывает PCGMetadataBroadcastableBothWays(TObjectPtr<UClass>, FSoftClassPath)
575 Вызывает PCGMetadataBroadcastableBothWays(TObjectPtr<UClass>, TSoftClassPtr<>)
577 Вызывает PCGMetadataBroadcastableBothWays(TSoftObjectPtr<>, FString)
578 Вызывает PCGMetadataBroadcastableBothWays(TSoftObjectPtr<>, FSoftObjectPath)
580 Вызывает PCGMetadataBroadcastableBothWays(TSoftClassPtr<>, FString)
581 Вызывает PCGMetadataBroadcastableBothWays(TSoftClassPtr<>, FSoftClassPath)
583 Операция — #undef PCGMetadataBroadcastableBothWays
584 Операция — #undef PCGMetadataBroadcastable
```

<a id="sym-579780"></a>

## PCG::Private::FBroadcastableTypes::operator []

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 587 · function

```
const bool * PCG::Private::FBroadcastableTypes::operator [](int i) const
```

Возвращает результат индексирования Values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 587–587

```
587 Возвращает Values[i]
```

<a id="sym-579781"></a>

## PCG::Private::FConstructibleTypes::UnrollSecond

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 610 · function

```
void PCG::Private::FConstructibleTypes::UnrollSecond(TypeHolder<void> InTypeHolder)
```

AST · строки 610–610

```
610 Пустое тело функции.
```

<a id="sym-579782"></a>

## PCG::Private::FConstructibleTypes::UnrollSecond

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 613 · function

```
void PCG::Private::FConstructibleTypes::UnrollSecond(TypeHolder<InputType,InputTypes...> InTypeHolder)
```

AST · строки 613–621

```
615 Если (std::is_constructible_v<OutputType, InputType>)
617   Записывает в Values[MetadataTypes<OutputType>::Id][MetadataTypes<InputType>::Id] значение true
618   Записывает в TransformFuncs[MetadataTypes<OutputType>::Id][MetadataTypes<InputType>::Id] значение &GetValuesWithConstructible_Internal<InputType, OutputType>
620 Вызывает UnrollSecond<OutputType>(TypeHolder<InputTypes...>{})
```

<a id="sym-579783"></a>

## PCG::Private::FConstructibleTypes::UnrollFirst

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 624 · function

```
void PCG::Private::FConstructibleTypes::UnrollFirst(TypeHolder<OutputType,OutputTypes...> InTypeHolder)
```

AST · строки 624–628

```
626 Вызывает UnrollSecond<OutputType>(AllTypes{})
627 Вызывает UnrollFirst(TypeHolder<OutputTypes...>{})
```

<a id="sym-579784"></a>

## PCG::Private::FConstructibleTypes::UnrollFirst

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 630 · function

```
void PCG::Private::FConstructibleTypes::UnrollFirst(TypeHolder<void> InTypeHolder)
```

AST · строки 630–630

```
630 Пустое тело функции.
```

<a id="sym-579785"></a>

## PCG::Private::FConstructibleTypes::FConstructibleTypes

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 633 · function

```
PCG::Private::FConstructibleTypes::FConstructibleTypes()
```

AST · строки 633–638

```
634 Инициализирует — : Values{ {false} } , TransformFuncs{ {nullptr} }
637 Вызывает UnrollFirst(AllTypes{})
```

<a id="sym-579786"></a>

## PCG::Private::FConstructibleTypes::operator []

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 640 · function

```
const bool * PCG::Private::FConstructibleTypes::operator [](int i) const
```

Возвращает результат индексирования Values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 640–640

```
640 Возвращает Values[i]
```

<a id="sym-579787"></a>

## PCG::Private::FTypesFundamental::Unroll

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 661 · function

```
void PCG::Private::FTypesFundamental::Unroll(TypeHolder<InputType,InputTypes...> InTypeHolder)
```

AST · строки 661–673

```
663 Записывает в ElementSize[MetadataTypes<InputType>::Id] значение sizeof(InputType)
664 Записывает в AlignmentSize[MetadataTypes<InputType>::Id] значение alignof(InputType)
665 Записывает в CanBeMemcpy[MetadataTypes<InputType>::Id] значение std::is_trivially_copyable_v<InputType>
666 Если (!std::is_trivially_constructible_v<InputType> || !std::is_trivially_destructible_v<InputType>)
668   Записывает в ConstructFuncs[MetadataTypes<InputType>::Id] значение &ConstructMemory<InputType>
669   Записывает в DestroyFuncs[MetadataTypes<InputType>::Id] значение &DestructMemory<InputType>
672 Вызывает Unroll(TypeHolder<InputTypes...>{})
```

<a id="sym-579788"></a>

## PCG::Private::FTypesFundamental::Unroll

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 675 · function

```
void PCG::Private::FTypesFundamental::Unroll(TypeHolder<> InTypeHolder)
```

AST · строки 675–675

```
675 Пустое тело функции.
```

<a id="sym-579789"></a>

## PCG::Private::FTypesFundamental::FTypesFundamental

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 678 · function

```
PCG::Private::FTypesFundamental::FTypesFundamental()
```

AST · строки 678–686

```
679 Инициализирует — : ElementSize{{}} , AlignmentSize{{}} , CanBeMemcpy{{}} , ConstructFuncs{{}} , DestroyFuncs{{}}
685 Вызывает Unroll(AllTypes{})
```

<a id="sym-579790"></a>

## PCG::Private::IsBroadcastable

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 699 · function

```
bool PCG::Private::IsBroadcastable(uint16 FirstType,uint16 SecondType)
```

AST · строки 699–708

```
702 Если (FirstType >= static_cast<uint16>(EPCGMetadataTypes::Count) || SecondType >= static_cast<uint16>(EPCGMetadataTypes::Count))
704   Возвращает false
707 Возвращает BroadcastableTypes[FirstType][SecondType]
```

<a id="sym-579791"></a>

## PCG::Private::IsBroadcastable

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 710 · function

```
bool PCG::Private::IsBroadcastable(const FPCGMetadataAttributeDesc & FirstType,const FPCGMetadataAttributeDesc & SecondType)
```

AST · строки 710–731

```
713 Если (FirstType.IsSameType(SecondType))
715   Возвращает true
719 Если (FirstType.ContainerTypes != SecondType.ContainerTypes)
721   Возвращает false
725 Если (FirstType.IsSet() || FirstType.IsMap())
727   Возвращает false
730 Возвращает IsBroadcastable(static_cast<int16>(FirstType.ValueType), static_cast<int16>(SecondType.ValueType))
```

<a id="sym-579792"></a>

## PCG::Private::IsBroadcastable

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 734 · function

```
bool PCG::Private::IsBroadcastable()
```

Возвращает результат IsBroadcastable с аргументами MetadataTypes<FirstType>::Id, MetadataTypes<SecondType>::Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает IsBroadcastable(MetadataTypes<FirstType>::Id, MetadataTypes<SecondType>::Id)
```

<a id="sym-579793"></a>

## PCG::Private::IsConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 739 · function

```
bool PCG::Private::IsConstructible(uint16 FirstType,uint16 SecondType)
```

AST · строки 739–748

```
742 Если (FirstType >= static_cast<uint16>(EPCGMetadataTypes::Count) || SecondType >= static_cast<uint16>(EPCGMetadataTypes::Count))
744   Возвращает false
747 Возвращает ConstructibleTypes[FirstType][SecondType]
```

<a id="sym-579794"></a>

## PCG::Private::IsConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 750 · function

```
bool PCG::Private::IsConstructible(const FPCGMetadataAttributeDesc & FirstType,const FPCGMetadataAttributeDesc & SecondType)
```

AST · строки 750–771

```
753 Если (FirstType.IsSameType(SecondType))
755   Возвращает true
759 Если (FirstType.ContainerTypes != SecondType.ContainerTypes)
761   Возвращает false
765 Если (FirstType.IsSet() || FirstType.IsMap())
767   Возвращает false
770 Возвращает IsConstructible(static_cast<int16>(FirstType.ValueType), static_cast<int16>(SecondType.ValueType))
```

<a id="sym-579795"></a>

## PCG::Private::IsBroadcastableOrConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 777 · function

```
bool PCG::Private::IsBroadcastableOrConstructible()
```

AST · строки 777–780

```
779 Возвращает IsBroadcastable<FirstType, SecondType>() || std::is_constructible_v<SecondType, FirstType>
```

<a id="sym-579796"></a>

## PCG::Private::IsBroadcastableOrConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 785 · function

```
bool PCG::Private::IsBroadcastableOrConstructible(uint16 FirstType,uint16 SecondType)
```

AST · строки 785–788

```
787 Возвращает IsBroadcastable(FirstType, SecondType) || IsConstructible(SecondType, FirstType)
```

<a id="sym-579797"></a>

## PCG::Private::IsBroadcastableOrConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 793 · function

```
bool PCG::Private::IsBroadcastableOrConstructible(const FPCGMetadataAttributeDesc & FirstType,const FPCGMetadataAttributeDesc & SecondType)
```

AST · строки 793–796

```
795 Возвращает IsBroadcastable(FirstType, SecondType) || IsConstructible(SecondType, FirstType)
```

<a id="sym-579798"></a>

## PCG::Private::IsMoreComplexType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 803 · function

```
bool PCG::Private::IsMoreComplexType(uint16 FirstType,uint16 SecondType)
```

AST · строки 803–806

```
805 Возвращает FirstType != SecondType && FirstType <= (uint16)(EPCGMetadataTypes::Count) && SecondType <= (uint16)(EPCGMetadataTypes::Count) && PCG::Private::BroadcastableTypes[SecondType][FirstType]
```

<a id="sym-579799"></a>

## PCG::Private::IsMoreComplexType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 812 · function

```
bool PCG::Private::IsMoreComplexType()
```

Возвращает результат IsMoreComplexType с аргументами MetadataTypes<FirstType>::Id, MetadataTypes<SecondType>::Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает IsMoreComplexType(MetadataTypes<FirstType>::Id, MetadataTypes<SecondType>::Id)
```

<a id="sym-579800"></a>

## PCG::Private::GetElementSize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 817 · function

```
size_t PCG::Private::GetElementSize(uint16 TypeId)
```

AST · строки 817–825

```
819 Если (TypeId >= static_cast<uint16>(EPCGMetadataTypes::Count))
821   Возвращает static_cast<size_t>(-1)
824 Возвращает TypesFundamental.ElementSize[TypeId]
```

<a id="sym-579801"></a>

## PCG::Private::GetAlignmentSize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 827 · function

```
size_t PCG::Private::GetAlignmentSize(uint16 TypeId)
```

AST · строки 827–835

```
829 Если (TypeId >= static_cast<uint16>(EPCGMetadataTypes::Count))
831   Возвращает static_cast<size_t>(-1)
834 Возвращает TypesFundamental.AlignmentSize[TypeId]
```

<a id="sym-579802"></a>

## PCG::Private::CanBeMemcpy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 837 · function

```
bool PCG::Private::CanBeMemcpy(uint16 TypeId)
```

AST · строки 837–845

```
839 Если (TypeId >= static_cast<uint16>(EPCGMetadataTypes::Count))
841   Возвращает false
844 Возвращает TypesFundamental.CanBeMemcpy[TypeId]
```

<a id="sym-579803"></a>

## PCG::Private::GetConstructMemoryFunc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 847 · function

```
FConstructMemoryFunc PCG::Private::GetConstructMemoryFunc(uint16 TypeId)
```

AST · строки 847–855

```
849 Если (TypeId >= static_cast<uint16>(EPCGMetadataTypes::Count))
851   Возвращает nullptr
854 Возвращает TypesFundamental.ConstructFuncs[TypeId]
```

<a id="sym-579804"></a>

## PCG::Private::GetDestroyMemoryFunc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 857 · function

```
FDestroyMemoryFunc PCG::Private::GetDestroyMemoryFunc(uint16 TypeId)
```

AST · строки 857–865

```
859 Если (TypeId >= static_cast<uint16>(EPCGMetadataTypes::Count))
861   Возвращает nullptr
864 Возвращает TypesFundamental.DestroyFuncs[TypeId]
```

<a id="sym-579805"></a>

## PCG::Private::GetBroadcastTransformFunc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 867 · function

```
FTransformFunc PCG::Private::GetBroadcastTransformFunc(uint16 FirstType,uint16 SecondType)
```

AST · строки 867–875

```
869 Если (FirstType >= static_cast<uint16>(EPCGMetadataTypes::Count) || SecondType >= static_cast<uint16>(EPCGMetadataTypes::Count))
871   Возвращает nullptr
874 Возвращает BroadcastableTypes.TransformFuncs[FirstType][SecondType]
```

<a id="sym-579806"></a>

## PCG::Private::GetConstructibleTransformFunc

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 877 · function

```
FTransformFunc PCG::Private::GetConstructibleTransformFunc(uint16 FirstType,uint16 SecondType)
```

AST · строки 877–885

```
879 Если (FirstType >= static_cast<uint16>(EPCGMetadataTypes::Count) || SecondType >= static_cast<uint16>(EPCGMetadataTypes::Count))
881   Возвращает nullptr
884 Возвращает ConstructibleTypes.TransformFuncs[FirstType][SecondType]
```

<a id="sym-579807"></a>

## PCG::Private::DefaultStringTraits::ToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 901 · function

```
FString PCG::Private::DefaultStringTraits::ToString(const T & A)
```

Возвращает результат A.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает A.ToString()
```

<a id="sym-579808"></a>

## PCG::Private::DefaultStringTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 906 · function

```
T PCG::Private::DefaultStringTraits::ParseFromString(const FString & InString,bool & bOutSuccess)
```

AST · строки 906–910

```
908 Записывает в bOutSuccess значение true
909 Возвращает T(InString)
```

<a id="sym-579809"></a>

## PCG::Private::DefaultStringTraits::ZeroValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 912 · prototype

```
FString PCG::Private::DefaultStringTraits::ZeroValueString()
```

[Разбор связанной реализации](symbols-0580.md#sym-579937)

<a id="sym-579810"></a>

## PCG::Private::LexToStringTraits::ToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 918 · function

```
FString PCG::Private::LexToStringTraits::ToString(const T & A)
```

Возвращает результат LexToString с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает LexToString(A)
```

<a id="sym-579811"></a>

## PCG::Private::LexToStringTraits::ZeroValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 923 · prototype

```
FString PCG::Private::LexToStringTraits::ZeroValueString()
```

[Разбор связанной реализации](symbols-0580.md#sym-579938)

<a id="sym-579812"></a>

## PCG::Private::DefaultOperationTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 933 · function

```
bool PCG::Private::DefaultOperationTraits::Equal(const T & A,const T & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 933–936

```
935 Возвращает A == B
```

<a id="sym-579813"></a>

## PCG::Private::DefaultOperationTraits::Sub

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 938 · function

```
T PCG::Private::DefaultOperationTraits::Sub(const T & A,const T & B)
```

AST · строки 938–941

```
940 Возвращает A - B
```

<a id="sym-579814"></a>

## PCG::Private::DefaultOperationTraits::Add

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 943 · function

```
T PCG::Private::DefaultOperationTraits::Add(const T & A,const T & B)
```

AST · строки 943–946

```
945 Возвращает A + B
```

<a id="sym-579815"></a>

## PCG::Private::DefaultOperationTraits::Mul

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 948 · function

```
T PCG::Private::DefaultOperationTraits::Mul(const T & A,const T & B)
```

AST · строки 948–951

```
950 Возвращает A * B
```

<a id="sym-579816"></a>

## PCG::Private::DefaultOperationTraits::Div

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 953 · function

```
T PCG::Private::DefaultOperationTraits::Div(const T & A,const T & B)
```

AST · строки 953–956

```
955 Возвращает A / B
```

<a id="sym-579817"></a>

## PCG::Private::DefaultCompareTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 964 · function

```
bool PCG::Private::DefaultCompareTraits::Less(const T & A,const T & B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 964–967

```
966 Возвращает A < B
```

<a id="sym-579818"></a>

## PCG::Private::DefaultCompareTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 969 · function

```
bool PCG::Private::DefaultCompareTraits::Greater(const T & A,const T & B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 969–972

```
971 Возвращает A > B
```

<a id="sym-579819"></a>

## PCG::Private::DefaultCompareTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 974 · function

```
bool PCG::Private::DefaultCompareTraits::LessOrEqual(const T & A,const T & B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 974–977

```
976 Возвращает A <= B
```

<a id="sym-579820"></a>

## PCG::Private::DefaultCompareTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 979 · function

```
bool PCG::Private::DefaultCompareTraits::GreaterOrEqual(const T & A,const T & B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 979–982

```
981 Возвращает A >= B
```

<a id="sym-579821"></a>

## PCG::Private::DefaultHashTraits::Hash

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 990 · function

```
uint32 PCG::Private::DefaultHashTraits::Hash(const T & A)
```

Возвращает результат GetTypeHash с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает GetTypeHash(A)
```

<a id="sym-579822"></a>

## PCG::Private::CompareBasedFindNearestTraits::IsCloserTo

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1004 · function

```
bool PCG::Private::CompareBasedFindNearestTraits::IsCloserTo(const T & A,const T & B,const T & Target)
```

AST · строки 1004–1008

```
1007 Возвращает (Traits::Less(B, A) && Traits::LessOrEqual(A, Target)) || (Traits::LessOrEqual(Target, A) && Traits::Less(A, B))
```

<a id="sym-579823"></a>

## PCG::Private::DistanceBasedFindNearestTraits::IsCloserTo

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1019 · function

```
bool PCG::Private::DistanceBasedFindNearestTraits::IsCloserTo(const T & A,const T & B,const T & Target)
```

AST · строки 1019–1022

```
1021 Возвращает Traits::Distance(A, Target) < Traits::Distance(B, Target)
```

<a id="sym-579824"></a>

## PCG::Private::DefaultWeightedSumTraits::WeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1031 · function

```
T PCG::Private::DefaultWeightedSumTraits::WeightedSum(const T & A,const T & B,float Weight)
```

AST · строки 1031–1042

```
1033 Если (std::is_integral_v<T>)
1036   Возвращает static_cast<T>(FMath::RoundToDouble(static_cast<double>(A) + static_cast<double>(B) * Weight))
1038 Иначе
1040   Возвращает A + B * Weight
```

<a id="sym-579825"></a>

## PCG::Private::DefaultWeightedSumTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1044 · function

```
T PCG::Private::DefaultWeightedSumTraits::ZeroValue()
```

AST · строки 1044–1047

```
1046 Возвращает T{}
```

<a id="sym-579826"></a>

## PCG::Private::DefaultWeightedSumTraits::ZeroValueForWeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1049 · function

```
T PCG::Private::DefaultWeightedSumTraits::ZeroValueForWeightedSum()
```

Возвращает результат ZeroValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1052

```
1051 Возвращает ZeroValue()
```

<a id="sym-579827"></a>

## PCG::Private::DefaultMinMaxTraits::Min

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1060 · function

```
T PCG::Private::DefaultMinMaxTraits::Min(const T & A,const T & B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1063

```
1062 Возвращает FMath::Min(A, B)
```

<a id="sym-579828"></a>

## PCG::Private::DefaultMinMaxTraits::Max

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1065 · function

```
T PCG::Private::DefaultMinMaxTraits::Max(const T & A,const T & B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1068

```
1067 Возвращает FMath::Max(A, B)
```

<a id="sym-579829"></a>

## PCG::Private::DefaultScalarDistanceTraits::Distance

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1076 · function

```
DistanceType PCG::Private::DefaultScalarDistanceTraits::Distance(const T & A,const T & B)
```

Возвращает результат FMath::Abs с аргументами A - B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает FMath::Abs(A - B)
```

<a id="sym-579830"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1098 · function

```
int32 PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1098–1104

```
1100 Записывает в bOutSuccess значение FDefaultValueHelper::IsStringValidInteger(InValue)
1103 Возвращает bOutSuccess ? FCString::Strtoi(*InValue, nullptr, InValue.StartsWith(TEXT("0x")) ? 16 : 10) : 0
```

<a id="sym-579831"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1115 · function

```
int64 PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1115–1120

```
1117 Записывает в bOutSuccess значение FDefaultValueHelper::IsStringValidInteger(InValue)
1119 Возвращает bOutSuccess ? FCString::Strtoi64(*InValue, nullptr, InValue.StartsWith(TEXT("0x")) ? 16 : 10) : 0
```

<a id="sym-579832"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1132 · function

```
bool PCG::Private::MetadataTraits::Equal(const float & A,const float & B,const double Tolerance=UE_SMALL_NUMBER)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает FMath::IsNearlyEqual(A, B, Tolerance)
```

<a id="sym-579833"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1137 · function

```
float PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1137–1142

```
1139 Объявляет — float OutValue;
1140 Записывает в bOutSuccess значение FDefaultValueHelper::ParseFloat(InValue, OutValue)
1141 Возвращает bOutSuccess ? OutValue : 0.0f
```

<a id="sym-579834"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1154 · function

```
bool PCG::Private::MetadataTraits::Equal(const double & A,const double & B,const double Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает FMath::IsNearlyEqual(A, B, Tolerance)
```

<a id="sym-579835"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1159 · function

```
double PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1159–1164

```
1161 Объявляет — double OutValue;
1162 Записывает в bOutSuccess значение FDefaultValueHelper::ParseDouble(InValue, OutValue)
1163 Возвращает bOutSuccess ? OutValue : 0.0
```

<a id="sym-579836"></a>

## PCG::Private::MetadataTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1183 · function

```
bool PCG::Private::MetadataTraits::ZeroValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1183–1186

```
1185 Возвращает false
```

<a id="sym-579837"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1188 · function

```
bool PCG::Private::MetadataTraits::Equal(const bool & A,const bool & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1188–1191

```
1190 Возвращает A == B
```

<a id="sym-579838"></a>

## PCG::Private::MetadataTraits::Min

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1193 · function

```
bool PCG::Private::MetadataTraits::Min(const bool & A,const bool & B)
```

AST · строки 1193–1196

```
1195 Возвращает A && B
```

<a id="sym-579839"></a>

## PCG::Private::MetadataTraits::Max

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1198 · function

```
bool PCG::Private::MetadataTraits::Max(const bool & A,const bool & B)
```

AST · строки 1198–1201

```
1200 Возвращает A || B
```

<a id="sym-579840"></a>

## PCG::Private::MetadataTraits::Add

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1203 · function

```
bool PCG::Private::MetadataTraits::Add(const bool & A,const bool & B)
```

AST · строки 1203–1206

```
1205 Возвращает A || B
```

<a id="sym-579841"></a>

## PCG::Private::MetadataTraits::Sub

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1208 · function

```
bool PCG::Private::MetadataTraits::Sub(const bool & A,const bool & B)
```

AST · строки 1208–1211

```
1210 Возвращает A && !B
```

<a id="sym-579842"></a>

## PCG::Private::MetadataTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1213 · function

```
bool PCG::Private::MetadataTraits::Less(const bool & A,const bool & B)
```

AST · строки 1213–1216

```
1215 Возвращает !A && B
```

<a id="sym-579843"></a>

## PCG::Private::MetadataTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1218 · function

```
bool PCG::Private::MetadataTraits::Greater(const bool & A,const bool & B)
```

AST · строки 1218–1221

```
1220 Возвращает A && !B
```

<a id="sym-579844"></a>

## PCG::Private::MetadataTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1223 · function

```
bool PCG::Private::MetadataTraits::LessOrEqual(const bool & A,const bool & B)
```

AST · строки 1223–1226

```
1225 Возвращает !Greater(A, B)
```

<a id="sym-579845"></a>

## PCG::Private::MetadataTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1228 · function

```
bool PCG::Private::MetadataTraits::GreaterOrEqual(const bool & A,const bool & B)
```

AST · строки 1228–1231

```
1230 Возвращает !Less(A, B)
```

<a id="sym-579846"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1233 · function

```
bool PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1233–1237

```
1235 Записывает в bOutSuccess значение true
1236 Возвращает FCString::ToBool(*InValue)
```

<a id="sym-579847"></a>

## PCG::Private::VectorTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1258 · function

```
T PCG::Private::VectorTraits::ZeroValue()
```

Возвращает результат T::Zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1261

```
1260 Возвращает T::Zero()
```

<a id="sym-579848"></a>

## PCG::Private::VectorTraits::ZeroValueForWeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1263 · function

```
T PCG::Private::VectorTraits::ZeroValueForWeightedSum()
```

Возвращает результат ZeroValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1263–1266

```
1265 Возвращает ZeroValue()
```

<a id="sym-579849"></a>

## PCG::Private::VectorTraits::WeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1268 · function

```
T PCG::Private::VectorTraits::WeightedSum(const T & A,const T & B,float Weight)
```

AST · строки 1268–1271

```
1270 Возвращает A + B * Weight
```

<a id="sym-579850"></a>

## PCG::Private::VectorTraits::Distance

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1273 · function

```
DistanceType PCG::Private::VectorTraits::Distance(const T & A,const T & B)
```

AST · строки 1273–1276

```
1275 Возвращает (A - B).Size()
```

<a id="sym-579851"></a>

## PCG::Private::VectorTraits::IsCloserTo

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1279 · function

```
bool PCG::Private::VectorTraits::IsCloserTo(const T & A,const T & B,const T & Target)
```

AST · строки 1279–1282

```
1281 Возвращает (A - Target).SizeSquared() < (B - Target).SizeSquared()
```

<a id="sym-579852"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1288 · function

```
bool PCG::Private::MetadataTraits::Equal(const FVector2D & A,const FVector2D & B,const FVector2D::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1291

```
1290 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-579853"></a>

## PCG::Private::MetadataTraits::Min

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1293 · function

```
FVector2D PCG::Private::MetadataTraits::Min(const FVector2D & A,const FVector2D & B)
```

Возвращает результат FVector2D::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1293–1296

```
1295 Возвращает FVector2D::Min(A, B)
```

<a id="sym-579854"></a>

## PCG::Private::MetadataTraits::Max

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1298 · function

```
FVector2D PCG::Private::MetadataTraits::Max(const FVector2D & A,const FVector2D & B)
```

Возвращает результат FVector2D::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1298–1301

```
1300 Возвращает FVector2D::Max(A, B)
```

<a id="sym-579855"></a>

## PCG::Private::MetadataTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1303 · function

```
bool PCG::Private::MetadataTraits::Less(const FVector2D & A,const FVector2D & B)
```

AST · строки 1303–1306

```
1305 Возвращает (A.X < B.X) && (A.Y < B.Y)
```

<a id="sym-579856"></a>

## PCG::Private::MetadataTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1308 · function

```
bool PCG::Private::MetadataTraits::Greater(const FVector2D & A,const FVector2D & B)
```

AST · строки 1308–1311

```
1310 Возвращает (A.X > B.X) && (A.Y > B.Y)
```

<a id="sym-579857"></a>

## PCG::Private::MetadataTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1313 · function

```
bool PCG::Private::MetadataTraits::LessOrEqual(const FVector2D & A,const FVector2D & B)
```

AST · строки 1313–1316

```
1315 Возвращает (A.X <= B.X) && (A.Y <= B.Y)
```

<a id="sym-579858"></a>

## PCG::Private::MetadataTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1318 · function

```
bool PCG::Private::MetadataTraits::GreaterOrEqual(const FVector2D & A,const FVector2D & B)
```

AST · строки 1318–1321

```
1320 Возвращает (A.X >= B.X) && (A.Y >= B.Y)
```

<a id="sym-579859"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1323 · function

```
FVector2D PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1323–1329

```
1325 Объявляет — FVector2D OutValue;
1327 Записывает в bOutSuccess значение FDefaultValueHelper::ParseVector2D(InValue, OutValue) || OutValue.InitFromString(InValue)
1328 Возвращает bOutSuccess ? OutValue : FVector2D::ZeroVector
```

<a id="sym-579860"></a>

## PCG::Private::MetadataTraits::Normalize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1331 · function

```
void PCG::Private::MetadataTraits::Normalize(FVector2D & InValue,const FVector2D::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Передаёт управление InValue.Normalize с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1331–1334

```
1333 Вызывает InValue.Normalize(Tolerance)
```

<a id="sym-579861"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1340 · function

```
bool PCG::Private::MetadataTraits::Equal(const FVector & A,const FVector & B,const FVector::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1340–1343

```
1342 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-579862"></a>

## PCG::Private::MetadataTraits::Min

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1345 · function

```
FVector PCG::Private::MetadataTraits::Min(const FVector & A,const FVector & B)
```

Возвращает результат FVector::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1345–1348

```
1347 Возвращает FVector::Min(A, B)
```

<a id="sym-579863"></a>

## PCG::Private::MetadataTraits::Max

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1350 · function

```
FVector PCG::Private::MetadataTraits::Max(const FVector & A,const FVector & B)
```

Возвращает результат FVector::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1350–1353

```
1352 Возвращает FVector::Max(A, B)
```

<a id="sym-579864"></a>

## PCG::Private::MetadataTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1355 · function

```
bool PCG::Private::MetadataTraits::Less(const FVector & A,const FVector & B)
```

AST · строки 1355–1358

```
1357 Возвращает (A.X < B.X) && (A.Y < B.Y) && (A.Z < B.Z)
```

<a id="sym-579865"></a>

## PCG::Private::MetadataTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1360 · function

```
bool PCG::Private::MetadataTraits::Greater(const FVector & A,const FVector & B)
```

AST · строки 1360–1363

```
1362 Возвращает (A.X > B.X) && (A.Y > B.Y) && (A.Z > B.Z)
```

<a id="sym-579866"></a>

## PCG::Private::MetadataTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1365 · function

```
bool PCG::Private::MetadataTraits::LessOrEqual(const FVector & A,const FVector & B)
```

AST · строки 1365–1368

```
1367 Возвращает (A.X <= B.X) && (A.Y <= B.Y) && (A.Z <= B.Z)
```

<a id="sym-579867"></a>

## PCG::Private::MetadataTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1370 · function

```
bool PCG::Private::MetadataTraits::GreaterOrEqual(const FVector & A,const FVector & B)
```

AST · строки 1370–1373

```
1372 Возвращает (A.X >= B.X) && (A.Y >= B.Y) && (A.Z >= B.Z)
```

<a id="sym-579868"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1375 · function

```
FVector PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1375–1381

```
1377 Объявляет — FVector OutValue;
1379 Записывает в bOutSuccess значение FDefaultValueHelper::ParseVector(InValue, OutValue) || OutValue.InitFromString(InValue)
1380 Возвращает bOutSuccess ? OutValue : FVector::ZeroVector
```

<a id="sym-579869"></a>

## PCG::Private::MetadataTraits::Normalize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1383 · function

```
void PCG::Private::MetadataTraits::Normalize(FVector & InValue,const FVector::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Передаёт управление InValue.Normalize с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1383–1386

```
1385 Вызывает InValue.Normalize(Tolerance)
```

<a id="sym-579870"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1392 · function

```
bool PCG::Private::MetadataTraits::Equal(const FVector4 & A,const FVector4 & B,const FVector4::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1395

```
1394 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-579871"></a>

## PCG::Private::MetadataTraits::Min

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1397 · function

```
FVector4 PCG::Private::MetadataTraits::Min(const FVector4 & A,const FVector4 & B)
```

AST · строки 1397–1400

```
1399 Возвращает FVector4(FMath::Min(A.X, B.X), FMath::Min(A.Y, B.Y), FMath::Min(A.Z, B.Z), FMath::Min(A.W, B.W))
```

<a id="sym-579872"></a>

## PCG::Private::MetadataTraits::Max

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1402 · function

```
FVector4 PCG::Private::MetadataTraits::Max(const FVector4 & A,const FVector4 & B)
```

AST · строки 1402–1405

```
1404 Возвращает FVector4(FMath::Max(A.X, B.X), FMath::Max(A.Y, B.Y), FMath::Max(A.Z, B.Z), FMath::Max(A.W, B.W))
```

<a id="sym-579873"></a>

## PCG::Private::MetadataTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1407 · function

```
bool PCG::Private::MetadataTraits::Less(const FVector4 & A,const FVector4 & B)
```

AST · строки 1407–1410

```
1409 Возвращает (A.X < B.X) && (A.Y < B.Y) && (A.Z < B.Z) && (A.W < B.W)
```

<a id="sym-579874"></a>

## PCG::Private::MetadataTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1412 · function

```
bool PCG::Private::MetadataTraits::Greater(const FVector4 & A,const FVector4 & B)
```

AST · строки 1412–1415

```
1414 Возвращает (A.X > B.X) && (A.Y > B.Y) && (A.Z > B.Z) && (A.W > B.W)
```

<a id="sym-579875"></a>

## PCG::Private::MetadataTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1417 · function

```
bool PCG::Private::MetadataTraits::LessOrEqual(const FVector4 & A,const FVector4 & B)
```

AST · строки 1417–1420

```
1419 Возвращает (A.X <= B.X) && (A.Y <= B.Y) && (A.Z <= B.Z) && (A.W <= B.W)
```

<a id="sym-579876"></a>

## PCG::Private::MetadataTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1422 · function

```
bool PCG::Private::MetadataTraits::GreaterOrEqual(const FVector4 & A,const FVector4 & B)
```

AST · строки 1422–1425

```
1424 Возвращает (A.X >= B.X) && (A.Y >= B.Y) && (A.Z >= B.Z) && (A.W >= B.W)
```

<a id="sym-579877"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1427 · function

```
FVector4 PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1427–1433

```
1429 Объявляет — FVector4 OutValue;
1431 Записывает в bOutSuccess значение FDefaultValueHelper::ParseVector4(InValue, OutValue) || OutValue.InitFromString(InValue)
1432 Возвращает bOutSuccess ? OutValue : FVector4::Zero()
```

<a id="sym-579878"></a>

## PCG::Private::MetadataTraits::Normalize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1435 · function

```
void PCG::Private::MetadataTraits::Normalize(FVector4 & InValue,const FVector4::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

AST · строки 1435–1438

```
1437 Записывает в InValue значение InValue.GetSafeNormal(Tolerance)
```

<a id="sym-579879"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1459 · function

```
bool PCG::Private::MetadataTraits::Equal(const FQuat & A,const FQuat & B,const DistanceType Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1459–1462

```
1461 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-579880"></a>

## PCG::Private::MetadataTraits::Add

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1464 · function

```
FQuat PCG::Private::MetadataTraits::Add(const FQuat & A,const FQuat & B)
```

AST · строки 1464–1467

```
1466 Возвращает A * B
```

<a id="sym-579881"></a>

## PCG::Private::MetadataTraits::Sub

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1469 · function

```
FQuat PCG::Private::MetadataTraits::Sub(const FQuat & A,const FQuat & B)
```

AST · строки 1469–1472

```
1471 Возвращает A * B.Inverse()
```

<a id="sym-579882"></a>

## PCG::Private::MetadataTraits::Mul

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1474 · function

```
FQuat PCG::Private::MetadataTraits::Mul(const FQuat & A,const FQuat & B)
```

AST · строки 1474–1477

```
1476 Возвращает A * B
```

<a id="sym-579883"></a>

## PCG::Private::MetadataTraits::Div

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1479 · function

```
FQuat PCG::Private::MetadataTraits::Div(const FQuat & A,const FQuat & B)
```

AST · строки 1479–1482

```
1481 Возвращает A * B.Inverse()
```

<a id="sym-579884"></a>

## PCG::Private::MetadataTraits::WeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1484 · function

```
FQuat PCG::Private::MetadataTraits::WeightedSum(const FQuat & A,const FQuat & B,float Weight)
```

AST · строки 1484–1493

```
1487 Объявляет — FQuat BlendQuat = B * Weight;
1489 Если ((A | BlendQuat) >= 0.0f)
1490   Возвращает A + BlendQuat
1491 Иначе
1492   Возвращает A - BlendQuat
```

<a id="sym-579885"></a>

## PCG::Private::MetadataTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1495 · function

```
FQuat PCG::Private::MetadataTraits::ZeroValue()
```

AST · строки 1495–1498

```
1497 Возвращает FQuat::Identity
```

<a id="sym-579886"></a>

## PCG::Private::MetadataTraits::ZeroValueForWeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1500 · function

```
FQuat PCG::Private::MetadataTraits::ZeroValueForWeightedSum()
```

Возвращает результат FQuat с аргументами 0.0, 0.0, 0.0, 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1500–1503

```
1502 Возвращает FQuat(0.0, 0.0, 0.0, 0.0)
```

<a id="sym-579887"></a>

## PCG::Private::MetadataTraits::Distance

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1505 · function

```
FQuat::FReal PCG::Private::MetadataTraits::Distance(const FQuat & A,const FQuat & B)
```

Возвращает результат A.AngularDistance с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1505–1508

```
1507 Возвращает A.AngularDistance(B)
```

<a id="sym-579888"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1510 · function

```
FQuat PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1510–1516

```
1512 Объявляет — FVector4 Temp;
1514 Записывает в bOutSuccess значение FDefaultValueHelper::ParseVector4(InValue, Temp) || Temp.InitFromString(InValue)
1515 Возвращает bOutSuccess ? FQuat(Temp.X, Temp.Y, Temp.Z, Temp.W) : FQuat::Identity
```

<a id="sym-579889"></a>

## PCG::Private::MetadataTraits::Normalize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1518 · function

```
void PCG::Private::MetadataTraits::Normalize(FQuat & InValue,const FQuat::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Передаёт управление InValue.Normalize с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1521

```
1520 Вызывает InValue.Normalize(Tolerance)
```

<a id="sym-579890"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1542 · function

```
bool PCG::Private::MetadataTraits::Equal(const FRotator & A,const FRotator & B,const DistanceType Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1542–1545

```
1544 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-579891"></a>

## PCG::Private::MetadataTraits::Add

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1547 · function

```
FRotator PCG::Private::MetadataTraits::Add(const FRotator & A,const FRotator & B)
```

AST · строки 1547–1550

```
1549 Возвращает A + B
```

<a id="sym-579892"></a>

## PCG::Private::MetadataTraits::Sub

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1552 · function

```
FRotator PCG::Private::MetadataTraits::Sub(const FRotator & A,const FRotator & B)
```

AST · строки 1552–1555

```
1554 Возвращает A - B
```

<a id="sym-579893"></a>

## PCG::Private::MetadataTraits::Mul

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1557 · function

```
FRotator PCG::Private::MetadataTraits::Mul(const FRotator & A,const FRotator & B)
```

AST · строки 1557–1560

```
1559 Возвращает A + B
```

<a id="sym-579894"></a>

## PCG::Private::MetadataTraits::Div

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1562 · function

```
FRotator PCG::Private::MetadataTraits::Div(const FRotator & A,const FRotator & B)
```

AST · строки 1562–1565

```
1564 Возвращает A - B
```

<a id="sym-579895"></a>

## PCG::Private::MetadataTraits::WeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1567 · function

```
FRotator PCG::Private::MetadataTraits::WeightedSum(const FRotator & A,const FRotator & B,float Weight)
```

AST · строки 1567–1571

```
1570 Возвращает A + (B * Weight)
```

<a id="sym-579896"></a>

## PCG::Private::MetadataTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1573 · function

```
FRotator PCG::Private::MetadataTraits::ZeroValue()
```

AST · строки 1573–1576

```
1575 Возвращает FRotator::ZeroRotator
```

<a id="sym-579897"></a>

## PCG::Private::MetadataTraits::ZeroValueForWeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1578 · function

```
FRotator PCG::Private::MetadataTraits::ZeroValueForWeightedSum()
```

Возвращает результат ZeroValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1581

```
1580 Возвращает ZeroValue()
```

<a id="sym-579898"></a>

## PCG::Private::MetadataTraits::Distance

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1583 · function

```
FRotator::FReal PCG::Private::MetadataTraits::Distance(const FRotator & A,const FRotator & B)
```

AST · строки 1583–1587

```
1586 Возвращает 180.0 * FQuat(A).AngularDistance(FQuat(B)) / UE_DOUBLE_PI
```

<a id="sym-579899"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1589 · function

```
FRotator PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1589–1594

```
1591 Объявляет — FRotator OutValue;
1592 Записывает в bOutSuccess значение FDefaultValueHelper::ParseRotator(InValue, OutValue)
1593 Возвращает bOutSuccess ? OutValue : FRotator::ZeroRotator
```

<a id="sym-579900"></a>

## PCG::Private::MetadataTraits::Hash

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1596 · function

```
uint32 PCG::Private::MetadataTraits::Hash(const FRotator & A)
```

AST · строки 1596–1599

```
1598 Возвращает GetTypeHash(FVector(A.Pitch, A.Yaw, A.Roll))
```

<a id="sym-579901"></a>

## PCG::Private::MetadataTraits::Normalize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1601 · function

```
void PCG::Private::MetadataTraits::Normalize(FRotator & InValue,const FRotator::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Передаёт управление InValue.Normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1601–1604

```
1603 Вызывает InValue.Normalize()
```

<a id="sym-579902"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1625 · function

```
bool PCG::Private::MetadataTraits::Equal(const FTransform & A,const FTransform & B,const FTransform::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1625–1628

```
1627 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-579903"></a>

## PCG::Private::MetadataTraits::Mul

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1630 · function

```
FTransform PCG::Private::MetadataTraits::Mul(const FTransform & A,const FTransform & B)
```

AST · строки 1630–1633

```
1632 Возвращает A * B
```

<a id="sym-579904"></a>

## PCG::Private::MetadataTraits::Div

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1635 · function

```
FTransform PCG::Private::MetadataTraits::Div(const FTransform & A,const FTransform & B)
```

AST · строки 1635–1638

```
1637 Возвращает A * B.Inverse()
```

<a id="sym-579905"></a>

## PCG::Private::MetadataTraits::WeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1640 · function

```
FTransform PCG::Private::MetadataTraits::WeightedSum(const FTransform & A,const FTransform & B,float Weight)
```

AST · строки 1640–1647

```
1643 Возвращает FTransform( MetadataTraits<FQuat>::WeightedSum(A.GetRotation(), B.GetRotation(), Weight), MetadataTraits<FVector>::WeightedSum(A.GetLocation(), B.GetLocation(), Weight), MetadataTraits<FVector>::WeightedSum(A.GetScale3D(), B.GetScale3D(), Weight))
```

<a id="sym-579906"></a>

## PCG::Private::MetadataTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1649 · function

```
FTransform PCG::Private::MetadataTraits::ZeroValue()
```

AST · строки 1649–1652

```
1651 Возвращает FTransform::Identity
```

<a id="sym-579907"></a>

## PCG::Private::MetadataTraits::ZeroValueForWeightedSum

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1654 · function

```
FTransform PCG::Private::MetadataTraits::ZeroValueForWeightedSum()
```

AST · строки 1654–1657

```
1656 Возвращает FTransform(FQuat(0.0, 0.0, 0.0, 0.0), FVector::ZeroVector, FVector::ZeroVector)
```

<a id="sym-579908"></a>

## PCG::Private::MetadataTraits::ParseFromString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1659 · function

```
FTransform PCG::Private::MetadataTraits::ParseFromString(const FString & InValue,bool & bOutSuccess)
```

AST · строки 1659–1664

```
1661 Объявляет — FTransform OutValue;
1662 Записывает в bOutSuccess значение OutValue.InitFromString(InValue)
1663 Возвращает bOutSuccess ? OutValue : FTransform::Identity
```

<a id="sym-579909"></a>

## PCG::Private::MetadataTraits::Normalize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1666 · function

```
void PCG::Private::MetadataTraits::Normalize(FTransform & InValue,const FTransform::FReal Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

AST · строки 1666–1669

```
1668 Вызывает InValue.SetRotation(InValue.GetRotation().GetNormalized(Tolerance))
```

<a id="sym-579910"></a>

## PCG::Private::MetadataTraits::ToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1686 · function

```
FString PCG::Private::MetadataTraits::ToString(const FString & A)
```

AST · строки 1686–1689

```
1688 Возвращает A
```

<a id="sym-579911"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1691 · function

```
bool PCG::Private::MetadataTraits::Equal(const FString & A,const FString & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1691–1694

```
1693 Возвращает A == B
```

<a id="sym-579912"></a>

## PCG::Private::MetadataTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1696 · function

```
FString PCG::Private::MetadataTraits::ZeroValue()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1696–1699

```
1698 Возвращает FString()
```

<a id="sym-579913"></a>

## PCG::Private::MetadataTraits::Substring

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1701 · function

```
bool PCG::Private::MetadataTraits::Substring(const FString & A,const FString & B,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

Возвращает результат A.Contains с аргументами B, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1701–1704

```
1703 Возвращает A.Contains(B, SearchCase)
```

<a id="sym-579914"></a>

## PCG::Private::MetadataTraits::Matches

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1706 · function

```
bool PCG::Private::MetadataTraits::Matches(const FString & A,const FString & B,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

Возвращает результат A.MatchesWildcard с аргументами B, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1706–1709

```
1708 Возвращает A.MatchesWildcard(B, SearchCase)
```

<a id="sym-579915"></a>

## PCG::Private::MetadataTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1726 · function

```
bool PCG::Private::MetadataTraits::Equal(const FName & A,const FName & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1726–1729

```
1728 Возвращает A == B
```

<a id="sym-579916"></a>

## PCG::Private::MetadataTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1731 · function

```
bool PCG::Private::MetadataTraits::Less(const FName & A,const FName & B)
```

AST · строки 1731–1734

```
1733 Возвращает A.Compare(B) < 0
```

<a id="sym-579917"></a>

## PCG::Private::MetadataTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1736 · function

```
bool PCG::Private::MetadataTraits::Greater(const FName & A,const FName & B)
```

AST · строки 1736–1739

```
1738 Возвращает A.Compare(B) > 0
```

<a id="sym-579918"></a>

## PCG::Private::MetadataTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1741 · function

```
bool PCG::Private::MetadataTraits::LessOrEqual(const FName & A,const FName & B)
```

AST · строки 1741–1744

```
1743 Возвращает A.Compare(B) <= 0
```

<a id="sym-579919"></a>

## PCG::Private::MetadataTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1746 · function

```
bool PCG::Private::MetadataTraits::GreaterOrEqual(const FName & A,const FName & B)
```

AST · строки 1746–1749

```
1748 Возвращает A.Compare(B) >= 0
```

<a id="sym-579920"></a>

## PCG::Private::MetadataTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1751 · function

```
FName PCG::Private::MetadataTraits::ZeroValue()
```

AST · строки 1751–1754

```
1753 Возвращает NAME_None
```

<a id="sym-579921"></a>

## PCG::Private::MetadataTraits::Substring

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1756 · function

```
bool PCG::Private::MetadataTraits::Substring(const FName & A,const FName & B,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 1756–1759

```
1758 Возвращает A.ToString().Contains(B.ToString(), SearchCase)
```

<a id="sym-579922"></a>

## PCG::Private::MetadataTraits::Matches

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1761 · function

```
bool PCG::Private::MetadataTraits::Matches(const FName & A,const FName & B,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 1761–1764

```
1763 Возвращает A.ToString().MatchesWildcard(B.ToString(), SearchCase)
```

<a id="sym-579923"></a>

## PCG::Private::SoftObjectPathTraits::Equal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1782 · function

```
bool PCG::Private::SoftObjectPathTraits::Equal(const T & A,const T & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1782–1785

```
1784 Возвращает A == B
```

<a id="sym-579924"></a>

## PCG::Private::SoftObjectPathTraits::ZeroValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1787 · function

```
T PCG::Private::SoftObjectPathTraits::ZeroValue()
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1787–1790

```
1789 Возвращает T()
```

<a id="sym-579925"></a>

## PCG::Private::SoftObjectPathTraits::Substring

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1792 · function

```
bool PCG::Private::SoftObjectPathTraits::Substring(const T & A,const T & B,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 1792–1795

```
1794 Возвращает A.ToString().Contains(B.ToString(), SearchCase)
```

<a id="sym-579926"></a>

## PCG::Private::SoftObjectPathTraits::Matches

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1797 · function

```
bool PCG::Private::SoftObjectPathTraits::Matches(const T & A,const T & B,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 1797–1800

```
1799 Возвращает A.ToString().MatchesWildcard(B.ToString(), SearchCase)
```

<a id="sym-579927"></a>

## PCG::Private::SoftObjectPathTraits::Less

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1802 · function

```
bool PCG::Private::SoftObjectPathTraits::Less(const T & A,const T & B)
```

AST · строки 1802–1805

```
1804 Возвращает A.ToString() < B.ToString()
```

<a id="sym-579928"></a>

## PCG::Private::SoftObjectPathTraits::Greater

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1807 · function

```
bool PCG::Private::SoftObjectPathTraits::Greater(const T & A,const T & B)
```

AST · строки 1807–1810

```
1809 Возвращает A.ToString() > B.ToString()
```

<a id="sym-579929"></a>

## PCG::Private::SoftObjectPathTraits::LessOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1812 · function

```
bool PCG::Private::SoftObjectPathTraits::LessOrEqual(const T & A,const T & B)
```

AST · строки 1812–1815

```
1814 Возвращает A.ToString() <= B.ToString()
```

<a id="sym-579930"></a>

## PCG::Private::SoftObjectPathTraits::GreaterOrEqual

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1817 · function

```
bool PCG::Private::SoftObjectPathTraits::GreaterOrEqual(const T & A,const T & B)
```

AST · строки 1817–1820

```
1819 Возвращает A.ToString() >= B.ToString()
```

<a id="sym-579931"></a>

## PCG::Private::GetValueWithBroadcast

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1843 · function

```
bool PCG::Private::GetValueWithBroadcast(const InType & InValue,OutType & OutValue)
```

AST · строки 1843–1905

```
1845 Если (std::is_same_v<OutType, InType>)
1847   Записывает в OutValue значение InValue
1848   Возвращает true
1850 Иначе
1852   Если (!IsBroadcastable<InType, OutType>())
1854     Возвращает false
1856   Иначе
1858     Если (std::is_same_v<OutType, FVector4>)
1862       Если (std::is_same_v<InType, FVector>)
1864         Записывает в OutValue значение FVector4(InValue, 1.0)
1866       Иначе
1866         Если (std::is_same_v<InType, FVector2D>)
1868           Записывает в OutValue значение FVector4(InValue.X, InValue.Y, 0.0, 1.0)
1870         Иначе
1872           Записывает в OutValue значение FVector4(InValue, InValue, InValue, InValue)
1875     Иначе
1878       Если (std::is_same_v<OutType, FVector>)
1880         Если (std::is_same_v<InType, FVector2D>)
1882           Записывает в OutValue значение FVector(InValue, 0.0)
1884         Иначе
1886           Записывает в OutValue значение OutType(InValue)
1889       Иначе
1891         Если (std::is_same_v<OutType, FString>)
1893           Записывает в OutValue значение MetadataTraits<InType>::ToString(InValue)
1895         Иначе
1897           Записывает в OutValue значение OutType(InValue)
1902     Возвращает true
```

<a id="sym-579932"></a>

## PCG::Private::GetValueWithBroadcast

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1909 · function

```
requires (TIsTObjectPtr_V<InType>||TIsTObjectPtr_V<OutType>||UE::CTSoftObjectPtr<InType>||UE::CTSoftObjectPtr<OutType>||UE::CTSoftClassPtr<InType>||UE::CTSoftClassPtr<OutType>)bool PCG::Private::GetValueWithBroadcast(const InType & InValue,OutType & OutValue)
```

AST · строки 1909–1996

```
1911 Если (std::is_base_of_v<FSoftObjectPath, OutType> || std::is_same_v<OutType, FString>)
1914   Объявляет — FString Value;
1915   Если (TIsTObjectPtr_V<InType>)
1917     Записывает в Value значение InValue.GetPath()
1919   Иначе
1921     Записывает в Value значение InValue.ToString()
1924   Если (std::is_same_v<OutType, FString>)
1926     Записывает в OutValue значение MoveTemp(Value)
1928   Иначе
1930     Записывает в OutValue значение OutType(MoveTemp(Value))
1933   Возвращает true
1935 Иначе
1935   Если (UE::CTSoftObjectPtr<InType> || UE::CTSoftClassPtr<InType> || std::is_base_of_v<FSoftObjectPath, InType> || std::is_same_v<InType, FString>)
1937     Объявляет — const FSoftObjectPath* ValuePtr = nullptr;
1938     Объявляет — FSoftObjectPath TempValue;
1940     Если (std::is_same_v<InType, FString>)
1942       Записывает в TempValue значение FSoftObjectPath(InValue)
1943       Записывает в ValuePtr значение &TempValue
1945     Иначе
1945       Если (UE::CTSoftObjectPtr<InType> || UE::CTSoftClassPtr<InType>)
1947         Записывает в ValuePtr значение &InValue.ToSoftObjectPath()
1949       Иначе
1951         Записывает в ValuePtr значение &InValue
1954     Если (TIsTObjectPtr_V<OutType>)
1958       Записывает в OutValue значение Cast<typename OutType::ElementType>(ValuePtr->ResolveObject())
1959       Если (!OutValue)
1961         Если (!IsInGameThread())
1963           Вызывает LogNotLoadedObjectNotOnGameThread(*ValuePtr)
1965         Иначе
1967           Записывает в OutValue значение Cast<typename OutType::ElementType>(ValuePtr->TryLoad())
1971     Иначе
1973       Записывает в OutValue значение OutType(*ValuePtr)
1976     Возвращает true
1978   Иначе
1978     Если (UE::CTSoftObjectPtr<OutType> || UE::CTSoftClassPtr<OutType>)
1980       Если (TIsTObjectPtr_V<InType> && std::is_base_of_v<UClass, typename InType::ElementType>)
1982         Записывает в OutValue значение OutType(InValue.Get())
1984       Иначе
1986         Записывает в OutValue значение InValue
1989       Возвращает true
1991     Иначе
1993       Операция — static_assert(!std::is_same_v<InType, InType>);
1994       Возвращает false
```

<a id="sym-579933"></a>

## PCG::Private::GetValuesWithBroadcast_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 1999 · function

```
void PCG::Private::GetValuesWithBroadcast_Internal(void * DestPtr,const void * SrcPtr,int32 Count)
```

AST · строки 1999–2021

```
2001 Объявляет — TConstArrayView<InType> Src(static_cast<const InType*>(SrcPtr), Count);
2002 Объявляет — TArrayView<OutType> Dest(static_cast<OutType*>(DestPtr), Count);
2004 Если (TIsTObjectPtr_V<OutType>)
2007   Объявляет — FGCScopeGuard Guard{};
2009   Цикл — for (int32 i = 0; i < Count; ++i)
2011     Вызывает GetValueWithBroadcast<InType, OutType>(Src[i], Dest[i])
2014 Иначе
2016   Цикл — for (int32 i = 0; i < Count; ++i)
2018     Вызывает GetValueWithBroadcast<InType, OutType>(Src[i], Dest[i])
```

<a id="sym-579934"></a>

## PCG::Private::GetValuesWithConstructible_Internal

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 2024 · function

```
void PCG::Private::GetValuesWithConstructible_Internal(void * DestPtr,const void * SrcPtr,int32 Count)
```

AST · строки 2024–2034

```
2026 Операция — static_assert(std::is_constructible_v<OutType, InType>);
2027 Объявляет — TConstArrayView<InType> Src(static_cast<const InType*>(SrcPtr), Count);
2028 Объявляет — TArrayView<OutType> Dest(static_cast<OutType*>(DestPtr), Count);
2030 Цикл — for (int32 i = 0; i < Count; ++i)
2032   Записывает в Dest[i] значение OutType(Src[i])
```

<a id="sym-579935"></a>

## PCG::Private::GetValueConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 2037 · function

```
bool PCG::Private::GetValueConstructible(const InType & InValue,OutType & OutValue)
```

AST · строки 2037–2048

```
2039 Если (std::is_constructible_v<OutType, InType>)
2041   Записывает в OutValue значение OutType(InValue)
2042   Возвращает true
2044 Иначе
2046   Возвращает false
```

<a id="sym-579936"></a>

## PCG::Private::GetValueWithBroadcastAndConstructible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 2051 · function

```
bool PCG::Private::GetValueWithBroadcastAndConstructible(const InType & InValue,OutType & OutValue)
```

AST · строки 2051–2069

```
2053 Если (std::is_same_v<OutType, InType>)
2055   Записывает в OutValue значение InValue
2056   Возвращает true
2058 Иначе
2060   Если (PCG::Private::IsBroadcastable<InType, OutType>())
2062     Возвращает GetValueWithBroadcast<InType, OutType>(InValue, OutValue)
2064   Иначе
2066     Возвращает GetValueConstructible<InType, OutType>(InValue, OutValue)
```

<a id="sym-579937"></a>

## PCG::Private::DefaultStringTraits::ZeroValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 2072 · function

```
FString PCG::Private::DefaultStringTraits::ZeroValueString()
```

AST · строки 2072–2082

```
2074 Если (std::is_same_v<T, FString>)
2076   Возвращает FString()
2078 Иначе
2080   Возвращает MetadataTraits<T>::ZeroValue().ToString()
```

<a id="sym-579938"></a>

## PCG::Private::LexToStringTraits::ZeroValueString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataAttributeTraits.h, строка 2085 · function

```
FString PCG::Private::LexToStringTraits::ZeroValueString()
```

AST · строки 2085–2088

```
2087 Возвращает LexToString(MetadataTraits<T>::ZeroValue())
```

<a id="sym-579939"></a>

## FPCGMetadataDomainID::FPCGMetadataDomainID

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 76 · prototype

```
FPCGMetadataDomainID::FPCGMetadataDomainID()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579940"></a>

## FPCGMetadataDomainID::FPCGMetadataDomainID

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 78 · function

```
FPCGMetadataDomainID::FPCGMetadataDomainID(EPCGMetadataDomainFlag InFlag,int32 InCustomFlag=-1,FName InDebugName=NAME_None)
```

AST · строки 78–84

```
79 Инициализирует — : Flag(InFlag) , CustomFlag(InCustomFlag) , DebugName(InDebugName)
83 Вызывает check(CustomFlag == -1 || InFlag == EPCGMetadataDomainFlag::Custom)
```

<a id="sym-579941"></a>

## FPCGMetadataDomainID::operator ==

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 86 · function

```
bool FPCGMetadataDomainID::operator ==(const FPCGMetadataDomainID & Other) const
```

AST · строки 86–89

```
88 Возвращает Flag == Other.Flag && CustomFlag == Other.CustomFlag
```

<a id="sym-579942"></a>

## FPCGMetadataDomainID::operator <

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 91 · function

```
bool FPCGMetadataDomainID::operator <(const FPCGMetadataDomainID & Other) const
```

AST · строки 91–94

```
93 Возвращает Flag < Other.Flag || (Flag == Other.Flag && CustomFlag < Other.CustomFlag)
```

<a id="sym-579943"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 96 · function

```
uint32 GetTypeHash(const FPCGMetadataDomainID & Item)
```

AST · строки 96–99

```
98 Возвращает HashCombine(static_cast<uint32>(Item.Flag), static_cast<uint32>(Item.CustomFlag))
```

<a id="sym-579944"></a>

## operator <<

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 101 · function

```
FArchive & operator <<(FArchive & Ar,FPCGMetadataDomainID & Item)
```

Границы Ctags · строки 101–106

```
103 Операция — Ar << Item.Flag
104 Операция — Ar << Item.CustomFlag
105 Возвращает Ar
```

<a id="sym-579945"></a>

## FPCGMetadataDomainID::IsDefault

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 108 · function

```
bool FPCGMetadataDomainID::IsDefault() const
```

Результат определяет оператор == для левого операнда Flag и правого операнда EPCGMetadataDomainFlag::Default.

AST · строки 108–108

```
108 Возвращает Flag == EPCGMetadataDomainFlag::Default
```

<a id="sym-579946"></a>

## FPCGMetadataDomainID::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 109 · function

```
bool FPCGMetadataDomainID::IsValid() const
```

Результат определяет оператор != для левого операнда Flag и правого операнда EPCGMetadataDomainFlag::Invalid.

AST · строки 109–109

```
109 Возвращает Flag != EPCGMetadataDomainFlag::Invalid
```

<a id="sym-579947"></a>

## FPCGAttributeIdentifier::FPCGAttributeIdentifier

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 133 · prototype

```
FPCGAttributeIdentifier::FPCGAttributeIdentifier()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579948"></a>

## FPCGAttributeIdentifier::FPCGAttributeIdentifier

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 137 · function

```
FPCGAttributeIdentifier::FPCGAttributeIdentifier(const T & InName,FPCGMetadataDomainID InMetadataDomainID=PCGMetadataDomainID::Default)
```

AST · строки 137–140

```
138 Инициализирует — : Name(InName) , MetadataDomain(InMetadataDomainID)
140 Пустое тело функции.
```

<a id="sym-579949"></a>

## FPCGAttributeIdentifier::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 143 · function

```
FPCGAttributeIdentifier & FPCGAttributeIdentifier::operator =(const T & InName)
```

Границы Ctags · строки 143–147

```
145 Записывает в Name значение FName(InName)
146 Возвращает *this
```

<a id="sym-579950"></a>

## FPCGAttributeIdentifier::operator FName

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 150 · function

```
FPCGAttributeIdentifier::operator FName() const
```

Границы Ctags · строки 150–153

```
152 Возвращает Name
```

<a id="sym-579951"></a>

## FPCGAttributeIdentifier::operator ==

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 155 · function

```
bool FPCGAttributeIdentifier::operator ==(const FPCGAttributeIdentifier & Other) const
```

AST · строки 155–158

```
157 Возвращает Name == Other.Name && MetadataDomain == Other.MetadataDomain
```

<a id="sym-579952"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 160 · function

```
uint32 GetTypeHash(const FPCGAttributeIdentifier & Item)
```

AST · строки 160–163

```
162 Возвращает HashCombine(GetTypeHash(Item.Name), GetTypeHash(Item.MetadataDomain))
```

<a id="sym-579953"></a>

## operator <<

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 165 · function

```
FArchive & operator <<(FArchive & Ar,FPCGAttributeIdentifier & Item)
```

Границы Ctags · строки 165–170

```
167 Операция — Ar << Item.Name
168 Операция — Ar << Item.MetadataDomain
169 Возвращает Ar
```

<a id="sym-579954"></a>

## FPCGAttributeIdentifier::TransformNameSet

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 172 · function

```
TSet<FPCGAttributeIdentifier> FPCGAttributeIdentifier::TransformNameSet(const TSet<FName> & InContainer)
```

AST · строки 172–178

```
174 Объявляет — TSet<FPCGAttributeIdentifier> OutContainer;
175 Вызывает OutContainer.Reserve(InContainer.Num())
176 Вызывает Algo::Transform(InContainer, OutContainer, [](const FName& InAttributeName) { return InAttributeName;})
177 Возвращает OutContainer
```

<a id="sym-579955"></a>

## FPCGAttributeIdentifier::TransformNameSet::__anon1bc03b800102

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 176 · function

```
FPCGAttributeIdentifier::TransformNameSet::__anon1bc03b800102(const FName& InAttributeName)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — []
176 Возвращает InAttributeName
```

<a id="sym-579956"></a>

## FPCGAttributeIdentifier::TransformNameArray

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 181 · function

```
TArray<FPCGAttributeIdentifier,AllocatorType> FPCGAttributeIdentifier::TransformNameArray(const TArray<FName,AllocatorType> & InContainer)
```

AST · строки 181–187

```
183 Объявляет — TArray<FPCGAttributeIdentifier, AllocatorType> OutContainer;
184 Вызывает OutContainer.Reserve(InContainer.Num())
185 Вызывает Algo::Transform(InContainer, OutContainer, [](const FName& InAttributeName) { return InAttributeName;})
186 Возвращает OutContainer
```

<a id="sym-579957"></a>

## FPCGAttributeIdentifier::TransformNameArray::__anon1bc03b800202

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 185 · function

```
FPCGAttributeIdentifier::TransformNameArray::__anon1bc03b800202(const FName& InAttributeName)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Возвращает InAttributeName
```

<a id="sym-579958"></a>

## FPCGAttributeIdentifier::SplitByDomain

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 190 · function

```
TMap<FPCGMetadataDomainID,TSet<FName>> FPCGAttributeIdentifier::SplitByDomain(const Container & InContainer)
```

AST · строки 190–199

```
192 Объявляет — TMap<FPCGMetadataDomainID, TSet<FName>> OutMap;
193 Перебор — for (const FPCGAttributeIdentifier& It : InContainer)
195   Вызывает OutMap.FindOrAdd(It.MetadataDomain).Add(It.Name)
198 Возвращает OutMap
```

<a id="sym-579959"></a>

## FPCGAttributeIdentifier::ToString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 201 · function

```
FString FPCGAttributeIdentifier::ToString() const
```

AST · строки 201–215

```
203 Если (!MetadataDomain.IsValid())
205   Возвращает TEXT("INVALID")
207 Иначе
207   Если (MetadataDomain.IsDefault())
209     Возвращает Name.ToString()
211   Иначе
213     Возвращает FString::Printf(TEXT("%s.%s"), *MetadataDomain.DebugName.ToString(), *Name.ToString())
```

<a id="sym-579960"></a>

## FPCGMetadataAttributeDesc::IsSameType

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 294 · prototype

```
bool FPCGMetadataAttributeDesc::IsSameType(const FPCGMetadataAttributeDesc & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570060)

<a id="sym-579961"></a>

## FPCGMetadataAttributeDesc::IsCompatible

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 297 · prototype

```
bool FPCGMetadataAttributeDesc::IsCompatible(const FPCGMetadataAttributeDesc & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570061)

Комментарий исходника

```
Return true if we can write this descriptor type into the other descriptor type. (i.e. if this is a AActor*, it is compatible to UObject*)
```

<a id="sym-579962"></a>

## FPCGMetadataAttributeDesc::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 299 · prototype

```
bool FPCGMetadataAttributeDesc::IsValid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570063)

<a id="sym-579963"></a>

## FPCGMetadataAttributeDesc::operator ==

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 302 · prototype

```
bool FPCGMetadataAttributeDesc::operator ==(const FPCGMetadataAttributeDesc & Other) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570065)

Комментарий исходника

```
Same type and same name
```

<a id="sym-579964"></a>

## FPCGMetadataAttributeDesc::FixLegacyTypeId

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 307 · prototype

```
void FPCGMetadataAttributeDesc::FixLegacyTypeId()
```

[Разбор связанной реализации](symbols-0571.md#sym-570066)

Комментарий исходника

```
For already predefined structs, replace `EPCGMetadataTypes::Struct` by its predefined type.
```

<a id="sym-579965"></a>

## FPCGMetadataAttributeDesc::IsSingleValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 310 · prototype

```
bool FPCGMetadataAttributeDesc::IsSingleValue() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570069)

Комментарий исходника

```
Returns true if the attribute is not a container (Array/Set/Map).
```

<a id="sym-579966"></a>

## FPCGMetadataAttributeDesc::IsArray

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 313 · prototype

```
bool FPCGMetadataAttributeDesc::IsArray() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570070)

Комментарий исходника

```
Returns true if the attribute is an array.
```

<a id="sym-579967"></a>

## FPCGMetadataAttributeDesc::IsSet

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 316 · prototype

```
bool FPCGMetadataAttributeDesc::IsSet() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570071)

Комментарий исходника

```
Returns true if the attribute is a set.
```

<a id="sym-579968"></a>

## FPCGMetadataAttributeDesc::IsMap

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 319 · prototype

```
bool FPCGMetadataAttributeDesc::IsMap() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570072)

Комментарий исходника

```
Returns true if the attribute is a map.
```

<a id="sym-579969"></a>

## FPCGMetadataAttributeDesc::ContainsObject

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 322 · prototype

```
bool FPCGMetadataAttributeDesc::ContainsObject() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570073)

Комментарий исходника

```
Returns true if the attribute contains an object type.
```

<a id="sym-579970"></a>

## FPCGMetadataAttributeDesc::GetTypeString

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 325 · prototype

```
FString FPCGMetadataAttributeDesc::GetTypeString() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570074)

Комментарий исходника

```
Returns the string representing the type of this descriptor.
```

<a id="sym-579971"></a>

## FPCGMetadataAttributeDesc::ConvertToArray

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 328 · prototype

```
FPCGMetadataAttributeDesc FPCGMetadataAttributeDesc::ConvertToArray() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570076)

Комментарий исходника

```
Convert to an array descriptor.
```

<a id="sym-579972"></a>

## FPCGMetadataAttributeDesc::ConvertToSingleValue

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 331 · prototype

```
FPCGMetadataAttributeDesc FPCGMetadataAttributeDesc::ConvertToSingleValue() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570077)

Комментарий исходника

```
Convert to a single value descriptor.
```

<a id="sym-579973"></a>

## FPCGMetadataAttributeDesc::GetTypeText

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 333 · function

```
FText FPCGMetadataAttributeDesc::GetTypeText() const
```

AST · строки 333–333

```
333 Возвращает FText::FromString(GetTypeString())
```

<a id="sym-579974"></a>

## FPCGMetadataAttributeDesc::ConvertObjectsToSoftPath

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 336 · prototype

```
void FPCGMetadataAttributeDesc::ConvertObjectsToSoftPath()
```

[Разбор связанной реализации](symbols-0571.md#sym-570078)

Комментарий исходника

```
Operation to transform a desc that contains objects into their SoftPath counterpart.
```

<a id="sym-579975"></a>

## FPCGMetadataAttributeDesc::CreateFromProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 339 · prototype

```
FPCGMetadataAttributeDesc FPCGMetadataAttributeDesc::CreateFromProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0571.md#sym-570080)

Комментарий исходника

```
Create a descriptor from a Property.
```

<a id="sym-579976"></a>

## FPCGAttributeProperty::FPCGAttributeProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 345 · prototype

```
FPCGAttributeProperty::FPCGAttributeProperty(const FPCGMetadataAttributeDesc & InAttributeDesc)
```

[Разбор связанной реализации](symbols-0571.md#sym-570083)

<a id="sym-579977"></a>

## FPCGAttributeProperty::~FPCGAttributeProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 346 · prototype

```
FPCGAttributeProperty::~FPCGAttributeProperty()
```

[Разбор связанной реализации](symbols-0571.md#sym-570084)

<a id="sym-579978"></a>

## FPCGAttributeProperty::FPCGAttributeProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 349 · prototype

```
FPCGAttributeProperty::FPCGAttributeProperty(const FPCGAttributeProperty & Other)
```

Явное объявление · строки 349–349

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-579979"></a>

## FPCGAttributeProperty::FPCGAttributeProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 350 · prototype

```
FPCGAttributeProperty::FPCGAttributeProperty(FPCGAttributeProperty && Other)
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579980"></a>

## FPCGAttributeProperty::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 352 · prototype

```
FPCGAttributeProperty & FPCGAttributeProperty::operator =(const FPCGAttributeProperty & Other)
```

Явное объявление · строки 352–352

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-579981"></a>

## FPCGAttributeProperty::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 353 · prototype

```
FPCGAttributeProperty & FPCGAttributeProperty::operator =(FPCGAttributeProperty && Other)
```

Явное объявление · строки 353–353

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-579982"></a>

## FPCGAttributeProperty::Copy

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 355 · prototype

```
void FPCGAttributeProperty::Copy(void * DestPtr,const void * SrcPtr,int32 Count=1) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570085)

<a id="sym-579983"></a>

## FPCGAttributeProperty::IsValid

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 356 · prototype

```
bool FPCGAttributeProperty::IsValid() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570086)

<a id="sym-579984"></a>

## FPCGAttributeProperty::GetProperty

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 357 · function

```
const FArrayProperty * FPCGAttributeProperty::GetProperty() const
```

Возвращает результат Property.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает Property.Get()
```

<a id="sym-579985"></a>

## FPCGAttributeProperty::CompressData

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 358 · function

```
bool FPCGAttributeProperty::CompressData() const
```

AST · строки 358–358

```
358 Возвращает bCompressData
```

<a id="sym-579986"></a>

## FPCGAttributeProperty::IsPlainOldData

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 359 · function

```
bool FPCGAttributeProperty::IsPlainOldData() const
```

AST · строки 359–359

```
359 Возвращает bIsPlainOldData
```

<a id="sym-579987"></a>

## FPCGAttributeProperty::GetInnerElementSize

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 360 · function

```
size_t FPCGAttributeProperty::GetInnerElementSize() const
```

AST · строки 360–360

```
360 Возвращает InnerElementCachedSize
```

<a id="sym-579988"></a>

## FPCGAttributeProperty::GetPtrInArray

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 363 · prototype

```
const void * FPCGAttributeProperty::GetPtrInArray(const void * InArrayStart,int32 Index) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570087)

Комментарий исходника

```
Unsafe method that will apply pointer arithmetic to get to the element in the array at the specified index.
```

<a id="sym-579989"></a>

## PCG::Private::CopyArray

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 374 · prototype

```
void PCG::Private::CopyArray(const FArrayProperty * InProperty,void * DestPtr,const void * SrcPtr,int32 Count)
```

[Разбор связанной реализации](symbols-0571.md#sym-570055)

<a id="sym-579990"></a>

## PCG::Private::ComputeHash

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 375 · prototype

```
TOptional<int32> PCG::Private::ComputeHash(const FProperty * InProperty,const void * InValuePtr,const int32 InCount)
```

[Разбор связанной реализации](symbols-0571.md#sym-570056)

<a id="sym-579991"></a>

## PCG::Private::CompareArrays

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataCommon.h, строка 376 · prototype

```
bool PCG::Private::CompareArrays(const FProperty * InProperty,const void * LHSPtr,const int32 LHSCount,const void * RHSPtr,const int32 RHSCount)
```

[Разбор связанной реализации](symbols-0571.md#sym-570057)

<a id="sym-579992"></a>

## PCG::ConstructRange

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 17 · function

```
requires (!std::is_trivially_constructible_v<T>)void PCG::ConstructRange(void * DestPtr,int32 Count)
```

AST · строки 17–24

```
19 Объявляет — TArrayView<T> View = MakeArrayView(static_cast<T*>(DestPtr), Count);
20 Перебор — for (T& Element : View)
22   Операция — new (&Element) T
```

<a id="sym-579993"></a>

## PCG::DestructRange

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 27 · function

```
requires (!std::is_trivially_destructible_v<T>)void PCG::DestructRange(void * DestPtr,int32 Count)
```

AST · строки 27–30

```
29 Вызывает DestructItems(static_cast<T*>(DestPtr), Count)
```

<a id="sym-579994"></a>

## PCG::CopyRange

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 33 · function

```
requires (!std::is_trivially_copyable_v<T>)void PCG::CopyRange(void * DestPtr,const void * SrcPtr,int32 Count)
```

AST · строки 33–41

```
35 Объявляет — TConstArrayView<T> SrcView = MakeArrayView(static_cast<const T*>(SrcPtr), Count);
36 Объявляет — TArrayView<T> DestView = MakeArrayView(static_cast<T*>(DestPtr), Count);
37 Перебор — for (auto [SrcElement, DestElement] : UE::Zip(SrcView, DestView))
39   Записывает в DestElement значение SrcElement
```

<a id="sym-579995"></a>

## PCG::FPCGAccessorBuffer::FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 53 · prototype

```
PCG::FPCGAccessorBuffer::FPCGAccessorBuffer()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-579996"></a>

## PCG::FPCGAccessorBuffer::FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 55 · prototype

```
PCG::FPCGAccessorBuffer::FPCGAccessorBuffer(const FPCGAccessorBuffer & Other)
```

[Разбор связанной реализации](symbols-0571.md#sym-570088)

<a id="sym-579997"></a>

## PCG::FPCGAccessorBuffer::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 56 · prototype

```
FPCGAccessorBuffer & PCG::FPCGAccessorBuffer::operator =(const FPCGAccessorBuffer & Other)
```

[Разбор связанной реализации](symbols-0571.md#sym-570089)

<a id="sym-579998"></a>

## PCG::FPCGAccessorBuffer::FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 57 · prototype

```
PCG::FPCGAccessorBuffer::FPCGAccessorBuffer(FPCGAccessorBuffer && Other)
```

[Разбор связанной реализации](symbols-0571.md#sym-570090)

<a id="sym-579999"></a>

## PCG::FPCGAccessorBuffer::operator =

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 58 · prototype

```
FPCGAccessorBuffer & PCG::FPCGAccessorBuffer::operator =(FPCGAccessorBuffer && Other)
```

[Разбор связанной реализации](symbols-0571.md#sym-570091)

<a id="sym-580000"></a>

## PCG::FPCGAccessorBuffer::~FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Public/Metadata/PCGMetadataContainerTypes.h, строка 60 · prototype

```
PCG::FPCGAccessorBuffer::~FPCGAccessorBuffer()
```

[Разбор связанной реализации](symbols-0571.md#sym-570092)

