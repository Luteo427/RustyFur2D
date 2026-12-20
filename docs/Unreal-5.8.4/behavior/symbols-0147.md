# Записи 146001–147000

[По модулям](README.md) · [Предыдущий том](symbols-0146.md) · [Следующий том](symbols-0148.md)

<a id="sym-146001"></a>

## ConcertSyncUtil::CanExportProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 24 · prototype

```
bool ConcertSyncUtil::CanExportProperty(const FProperty * Property,const bool InIncludeEditorOnlyData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145313)

<a id="sym-146002"></a>

## ConcertSyncUtil::ResetObjectPropertiesToArchetypeValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 26 · prototype

```
void ConcertSyncUtil::ResetObjectPropertiesToArchetypeValues(UObject * Object,const bool InIncludeEditorOnlyData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145321)

<a id="sym-146003"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 67 · prototype

```
void ConcertSyncUtil::ResetObjectPropertiesToTemplateValues(UObject * Object,const UObject * Template,const FResetValueOptions & Options)
```

[Разбор связанной реализации](symbols-0146.md#sym-145322)

<a id="sym-146004"></a>

## ConcertSyncUtil::GetSkipObjectPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 69 · prototype

```
const FSoftObjectPath & ConcertSyncUtil::GetSkipObjectPath()
```

[Разбор связанной реализации](symbols-0146.md#sym-145312)

<a id="sym-146005"></a>

## FConcertSyncWorldRemapper::FConcertSyncWorldRemapper

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 76 · prototype

```
FConcertSyncWorldRemapper::FConcertSyncWorldRemapper()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146006"></a>

## FConcertSyncWorldRemapper::FConcertSyncWorldRemapper

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 78 · function

```
FConcertSyncWorldRemapper::FConcertSyncWorldRemapper(FString InSourceWorldPathName,FString InDestWorldPathName)
```

AST · строки 78–82

```
79 Инициализирует — : SourceWorldPathName(MoveTemp(InSourceWorldPathName)) , DestWorldPathName(MoveTemp(InDestWorldPathName))
81 Пустое тело функции.
```

<a id="sym-146007"></a>

## FConcertSyncWorldRemapper::RemapObjectPathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 84 · prototype

```
UE_API FString FConcertSyncWorldRemapper::RemapObjectPathName(const FString & InObjectPathName) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145334)

<a id="sym-146008"></a>

## FConcertSyncWorldRemapper::ObjectBelongsToWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 86 · prototype

```
UE_API bool FConcertSyncWorldRemapper::ObjectBelongsToWorld(const FString & InObjectPathName) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145335)

<a id="sym-146009"></a>

## FConcertSyncWorldRemapper::HasMapping

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 88 · prototype

```
UE_API bool FConcertSyncWorldRemapper::HasMapping() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145336)

<a id="sym-146010"></a>

## FConcertSyncObjectWriter::FConcertSyncObjectWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 103 · prototype

```
UE_API FConcertSyncObjectWriter::FConcertSyncObjectWriter(FConcertLocalIdentifierTable * InLocalIdentifierTable,UObject * InObj,TArray<uint8> & OutBytes,const bool InIncludeEditorOnlyData,const bool InSkipAssets,const FConcertSyncRemapObjectPath & InRemapDelegate)
```

[Разбор связанной реализации](symbols-0146.md#sym-145337)

<a id="sym-146011"></a>

## FConcertSyncObjectWriter::FConcertSyncObjectWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 104 · prototype

```
UE_API FConcertSyncObjectWriter::FConcertSyncObjectWriter(FConcertLocalIdentifierTable * InLocalIdentifierTable,UObject * InObj,TArray<uint8> & OutBytes,const bool InIncludeEditorOnlyData,const bool InSkipAssets)
```

[Разбор связанной реализации](symbols-0146.md#sym-145338)

<a id="sym-146012"></a>

## FConcertSyncObjectWriter::SerializeObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 106 · prototype

```
UE_API void FConcertSyncObjectWriter::SerializeObject(const UObject * InObject,const TArray<const FProperty * > * InPropertiesToWrite=nullptr,bool bAllowOuters=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145339)

<a id="sym-146013"></a>

## FConcertSyncObjectWriter::SerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 107 · prototype

```
UE_API void FConcertSyncObjectWriter::SerializeProperty(const FProperty * InProp,const UObject * InObject)
```

[Разбор связанной реализации](symbols-0146.md#sym-145341)

<a id="sym-146014"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 112 · prototype

```
UE_API FArchive & FConcertSyncObjectWriter::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0146.md#sym-145342)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-146015"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 113 · prototype

```
UE_API FArchive & FConcertSyncObjectWriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145343)

<a id="sym-146016"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 114 · prototype

```
UE_API FArchive & FConcertSyncObjectWriter::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0146.md#sym-145344)

<a id="sym-146017"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 115 · prototype

```
UE_API FArchive & FConcertSyncObjectWriter::operator <<(FSoftObjectPtr & AssetPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145345)

<a id="sym-146018"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 116 · prototype

```
UE_API FArchive & FConcertSyncObjectWriter::operator <<(FSoftObjectPath & AssetPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145346)

<a id="sym-146019"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 117 · prototype

```
UE_API FArchive & FConcertSyncObjectWriter::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0146.md#sym-145347)

<a id="sym-146020"></a>

## FConcertSyncObjectWriter::GetArchiveName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 118 · prototype

```
UE_API FString FConcertSyncObjectWriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145348)

<a id="sym-146021"></a>

## FConcertSyncObjectWriter::ShouldSkipProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 119 · prototype

```
UE_API bool FConcertSyncObjectWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145349)

<a id="sym-146022"></a>

## FConcertSyncObjectWriter::SetSerializeNestedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 122 · function

```
void FConcertSyncObjectWriter::SetSerializeNestedObjects(bool bInSerializeNestedObjects)
```

Выполняет присваивание bSerializeNestedObjects из bInSerializeNestedObjects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в bSerializeNestedObjects значение bInSerializeNestedObjects
```

<a id="sym-146023"></a>

## FConcertSyncObjectReader::FConcertSyncObjectReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 140 · prototype

```
UE_API FConcertSyncObjectReader::FConcertSyncObjectReader(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertSyncWorldRemapper InWorldRemapper,const FConcertSessionVersionInfo * InVersionInfo,UObject * InObj,const TArray<uint8> & InBytes,const FConcertSyncEncounteredMissingObject & InEncounteredMissingObjectDelegate)
```

[Разбор связанной реализации](symbols-0146.md#sym-145351)

<a id="sym-146024"></a>

## FConcertSyncObjectReader::FConcertSyncObjectReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 141 · prototype

```
UE_API FConcertSyncObjectReader::FConcertSyncObjectReader(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertSyncWorldRemapper InWorldRemapper,const FConcertSessionVersionInfo * InVersionInfo,UObject * InObj,const TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0146.md#sym-145352)

<a id="sym-146025"></a>

## FConcertSyncObjectReader::SerializeObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 143 · prototype

```
UE_API void FConcertSyncObjectReader::SerializeObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0146.md#sym-145353)

<a id="sym-146026"></a>

## FConcertSyncObjectReader::SerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 144 · prototype

```
UE_API void FConcertSyncObjectReader::SerializeProperty(const FProperty * InProp,UObject * InObject)
```

[Разбор связанной реализации](symbols-0146.md#sym-145354)

<a id="sym-146027"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 149 · prototype

```
UE_API FArchive & FConcertSyncObjectReader::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0146.md#sym-145355)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-146028"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 150 · prototype

```
UE_API FArchive & FConcertSyncObjectReader::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145356)

<a id="sym-146029"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 151 · prototype

```
UE_API FArchive & FConcertSyncObjectReader::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0146.md#sym-145357)

<a id="sym-146030"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 152 · prototype

```
UE_API FArchive & FConcertSyncObjectReader::operator <<(FSoftObjectPtr & AssetPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145358)

<a id="sym-146031"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 153 · prototype

```
UE_API FArchive & FConcertSyncObjectReader::operator <<(FSoftObjectPath & AssetPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145359)

<a id="sym-146032"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 154 · prototype

```
UE_API FArchive & FConcertSyncObjectReader::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0146.md#sym-145360)

<a id="sym-146033"></a>

## FConcertSyncObjectReader::GetArchiveName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 155 · prototype

```
UE_API FString FConcertSyncObjectReader::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145361)

<a id="sym-146034"></a>

## FConcertSyncObjectReader::SetSerializeNestedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 158 · function

```
void FConcertSyncObjectReader::SetSerializeNestedObjects(bool bInSerializeNestedObjects)
```

Выполняет присваивание bSerializeNestedObjects из bInSerializeNestedObjects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в bSerializeNestedObjects значение bInSerializeNestedObjects
```

<a id="sym-146035"></a>

## FConcertSyncObjectReader::OnObjectSerialized

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 163 · function

```
void FConcertSyncObjectReader::OnObjectSerialized(const FSoftObjectPath & Obj)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-146036"></a>

## FConcertSyncObjectRewriter::FConcertSyncObjectRewriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 176 · prototype

```
UE_API FConcertSyncObjectRewriter::FConcertSyncObjectRewriter(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertLocalIdentifierTable * InRewriteIdentifierTable,const FConcertSessionVersionInfo * InVersionInfo,TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0146.md#sym-145362)

<a id="sym-146037"></a>

## FConcertSyncObjectRewriter::RewriteObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 178 · prototype

```
UE_API void FConcertSyncObjectRewriter::RewriteObject(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0146.md#sym-145363)

<a id="sym-146038"></a>

## FConcertSyncObjectRewriter::RewriteProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 179 · prototype

```
UE_API void FConcertSyncObjectRewriter::RewriteProperty(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0146.md#sym-145364)

<a id="sym-146039"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 184 · prototype

```
UE_API FArchive & FConcertSyncObjectRewriter::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0146.md#sym-145365)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-146040"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 185 · prototype

```
UE_API FArchive & FConcertSyncObjectRewriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145366)

<a id="sym-146041"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 186 · prototype

```
UE_API FArchive & FConcertSyncObjectRewriter::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0146.md#sym-145367)

<a id="sym-146042"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 187 · prototype

```
UE_API FArchive & FConcertSyncObjectRewriter::operator <<(FSoftObjectPtr & AssetPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145368)

<a id="sym-146043"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 188 · prototype

```
UE_API FArchive & FConcertSyncObjectRewriter::operator <<(FSoftObjectPath & AssetPtr)
```

[Разбор связанной реализации](symbols-0146.md#sym-145369)

<a id="sym-146044"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 189 · prototype

```
UE_API FArchive & FConcertSyncObjectRewriter::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0146.md#sym-145370)

<a id="sym-146045"></a>

## FConcertSyncObjectRewriter::GetArchiveName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 190 · prototype

```
UE_API FString FConcertSyncObjectRewriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145371)

<a id="sym-146046"></a>

## FConcertSyncObjectRewriter::OnObjectSerialized

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 195 · function

```
void FConcertSyncObjectRewriter::OnObjectSerialized(FSoftObjectPath & Obj)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-146047"></a>

## FConcertSyncObjectRewriter::GetOutputObjectPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncArchives.h, строка 198 · function

```
FSoftObjectPath FConcertSyncObjectRewriter::GetOutputObjectPath(const FSoftObjectPath & Obj)
```

AST · строки 198–198

```
198 Возвращает Obj
```

<a id="sym-146048"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActivityProduced,const FConcertSyncActivity &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActivityProduced,const FConcertSyncActivity &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-146049"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageSaved,const FName & PackageName)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageSaved,const FName & PackageName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-146050"></a>

## FConcertSyncSessionDatabase::FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 55 · prototype

```
UE_API FConcertSyncSessionDatabase::FConcertSyncSessionDatabase()
```

[Разбор связанной реализации](symbols-0146.md#sym-145504)

<a id="sym-146051"></a>

## FConcertSyncSessionDatabase::~FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 56 · prototype

```
UE_API FConcertSyncSessionDatabase::~FConcertSyncSessionDatabase()
```

[Разбор связанной реализации](symbols-0146.md#sym-145505)

<a id="sym-146052"></a>

## FConcertSyncSessionDatabase::FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 58 · prototype

```
FConcertSyncSessionDatabase::FConcertSyncSessionDatabase(const FConcertSyncSessionDatabase &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-146053"></a>

## FConcertSyncSessionDatabase::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 59 · prototype

```
FConcertSyncSessionDatabase & FConcertSyncSessionDatabase::operator =(const FConcertSyncSessionDatabase &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-146054"></a>

## FConcertSyncSessionDatabase::FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 61 · prototype

```
UE_API FConcertSyncSessionDatabase::FConcertSyncSessionDatabase(FConcertSyncSessionDatabase &&)
```

[Разбор связанной реализации](symbols-0146.md#sym-145506)

<a id="sym-146055"></a>

## FConcertSyncSessionDatabase::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 62 · prototype

```
UE_API FConcertSyncSessionDatabase & FConcertSyncSessionDatabase::operator =(FConcertSyncSessionDatabase &&)
```

[Разбор связанной реализации](symbols-0146.md#sym-145507)

<a id="sym-146056"></a>

## FConcertSyncSessionDatabase::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 67 · prototype

```
UE_API bool FConcertSyncSessionDatabase::IsValid() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145508)

Комментарий исходника

```
Is this a valid database? (ie, has been successfully opened).
```

<a id="sym-146057"></a>

## FConcertSyncSessionDatabase::Open

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 76 · prototype

```
UE_API bool FConcertSyncSessionDatabase::Open(const FString & InSessionPath)
```

[Разбор связанной реализации](symbols-0146.md#sym-145509)

Комментарий исходника

```
Open (or create) a database file.

@param InSessionPath				The root path to store all the data for this session under.

@return True if the database was opened, false otherwise.
```

<a id="sym-146058"></a>

## FConcertSyncSessionDatabase::Open

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 86 · prototype

```
UE_API bool FConcertSyncSessionDatabase::Open(const FString & InSessionPath,const ESQLiteDatabaseOpenMode InOpenMode)
```

[Разбор связанной реализации](symbols-0146.md#sym-145510)

Комментарий исходника

```
Open (or create) a database file.

@param InSessionPath				The root path to store all the data for this session under.
@param InOpenMode				How should the database be opened?

@return True if the database was opened, false otherwise.
```

<a id="sym-146059"></a>

## FConcertSyncSessionDatabase::Close

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 93 · prototype

```
UE_API bool FConcertSyncSessionDatabase::Close(const bool InDeleteDatabase=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145512)

Комментарий исходника

```
Close an open database file.

@param InDeleteDatabase			True if the session database and its associated data should be deleted after closing the database.
```

<a id="sym-146060"></a>

## FConcertSyncSessionDatabase::GetFilename

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 99 · prototype

```
UE_API FString FConcertSyncSessionDatabase::GetFilename() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145513)

Комментарий исходника

```
Get the filename of the currently open database, or an empty string.
@note The returned filename will be an absolute pathname.
```

<a id="sym-146061"></a>

## FConcertSyncSessionDatabase::GetLastError

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 104 · prototype

```
UE_API FString FConcertSyncSessionDatabase::GetLastError() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145514)

Комментарий исходника

```
Get the last error reported by this database.
```

<a id="sym-146062"></a>

## FConcertSyncSessionDatabase::AddConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 117 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity,int64 & OutActivityId,int64 & OutConnectionEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145515)

Комментарий исходника

```
Add a new connection activity to this database, assigning it both an activity and connection event ID.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the server to populate its version of the session database.

@param InConnectionActivity		The connection activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
@param OutActivityId				Populated with the ID of this activity in the database.
@param OutConnectionEventId		Populated with the ID of the connection event in the database (@see GetConnectionEvent).

@return True if the connection activity was added, false otherwise.
```

<a id="sym-146063"></a>

## FConcertSyncSessionDatabase::AddLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 130 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddLockActivity(const FConcertSyncLockActivity & InLockActivity,int64 & OutActivityId,int64 & OutLockEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145516)

Комментарий исходника

```
Add a new lock activity to this database, assigning it both an activity and lock event ID.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the server to populate its version of the session database.

@param InLockActivity			The lock activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
@param OutActivityId				Populated with the ID of this activity in the database.
@param OutLockEventId			Populated with the ID of the lock event in the database (@see GetLockEvent).

@return True if the lock activity was added, false otherwise.
```

<a id="sym-146064"></a>

## FConcertSyncSessionDatabase::AddTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 143 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity,int64 & OutActivityId,int64 & OutTransactionEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145517)

Комментарий исходника

```
Add a new transaction activity to this database, assigning it both an activity and transaction event ID.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the server to populate its version of the session database.

@param InTransactionActivity		The transaction activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
@param OutActivityId				Populated with the ID of this activity in the database.
@param OutTransactionEventId		Populated with the ID of the transaction event in the database (@see GetTransactionEvent).

@return True if the transaction activity was added, false otherwise.
```

<a id="sym-146065"></a>

## FConcertSyncSessionDatabase::AddPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 158 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddPackageActivity(const FConcertSyncActivity & InPackageActivity,const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream,int64 & OutActivityId,int64 & OutPackageEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145518)

Комментарий исходника

```
Add a new package activity to this database, assigning it both an activity and package event ID.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the server to populate its version of the session database.

@param InPackageActivity			The base part of the package activity to add (the ActivityId, EventTime, EventType, EventId, and PackageRevision members are ignored).
@param InPackageInfo				Information about the package affected.
@param InPackageDataStream		A stream to the package data if the activty is about adding or modifying a package. Can be empty when the activity is about deleting or discarding changes.
@param OutActivityId				Populated with the ID of this activity in the database.
@param OutPackageEventId			Populated with the ID of the package event in the database (@see GetPackageEvent).

@return True if the package activity was added, false otherwise.
```

<a id="sym-146066"></a>

## FConcertSyncSessionDatabase::AddReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 171 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddReplicationActivity(const FConcertSyncReplicationActivity & InReplicationActivity,int64 & OutActivityId,int64 & OutReplicationEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145519)

Комментарий исходника

```
Add a new replication activity to this database, assigning it both an activity and lock event ID.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the server to populate its version of the session database.

@param InReplicationActivity		The lock activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
@param OutActivityId				Populated with the ID of this activity in the database.
@param OutReplicationEventId			Populated with the ID of the lock event in the database (@see GetLockEvent).

@return True if the lock activity was added, false otherwise.
```

<a id="sym-146067"></a>

## FConcertSyncSessionDatabase::SetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 176 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetActivities(const TSet<int64> & ActivityIds,TFunctionRef<void (FConcertSyncActivity &)> UpdateCallback)
```

[Разбор связанной реализации](symbols-0146.md#sym-145520)

Комментарий исходника

```
Iterates the given range, calls UpdateCallback on each element, and commits the update.
```

<a id="sym-146068"></a>

## FConcertSyncSessionDatabase::SetConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 187 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity)
```

[Разбор связанной реализации](symbols-0146.md#sym-145521)

Комментарий исходника

```
Set a connection activity in this database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the client to populate its version of the session database from data synced from the server.

@param InConnectionActivity		The connection activity to set.

@return True if the connection activity was set, false otherwise.
```

<a id="sym-146069"></a>

## FConcertSyncSessionDatabase::SetLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 198 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetLockActivity(const FConcertSyncLockActivity & InLockActivity)
```

[Разбор связанной реализации](symbols-0146.md#sym-145522)

Комментарий исходника

```
Set a lock activity in this database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the client to populate its version of the session database from data synced from the server.

@param InLockActivity			The lock activity to set.

@return True if the lock activity was set, false otherwise.
```

<a id="sym-146070"></a>

## FConcertSyncSessionDatabase::SetTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 210 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity,const bool bMetaDataOnly=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145523)

Комментарий исходника

```
Set a transaction activity in this database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the client to populate its version of the session database from data synced from the server.

@param InTransactionActivity		The transaction activity to set.
@param bMetaDataOnly				True to store the meta data only, omitting the transaction data required to replay the transaction.

@return True if the transaction activity was set, false otherwise.
```

<a id="sym-146071"></a>

## FConcertSyncSessionDatabase::SetPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 223 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetPackageActivity(const FConcertSyncActivity & InPackageActivity,FConcertSyncPackageEventData & InPackageActivityEvent,const bool bMetaDataOnly=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145524)

Комментарий исходника

```
Set a package activity in this database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the client to populate its version of the session database from data synced from the server.

@param InPackageActivity			The base part of the package activity to set.
@param InPackageActivityEvent	The event meta data (package info + revision) and possibly the corresponding package data.
@param bMetaDataOnly				True to store the meta data only, omitting the package data itself.

@return True if the package activity was set, false otherwise.
```

<a id="sym-146072"></a>

## FConcertSyncSessionDatabase::SetReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 234 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetReplicationActivity(const FConcertSyncReplicationActivity & InReplicationActivity)
```

[Разбор связанной реализации](symbols-0146.md#sym-145525)

Комментарий исходника

```
Set a replication activity in this database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).
@note This function is expected to be called on the client to populate its version of the session database from data synced from the server.

@param InReplicationActivity		The replication activity to set.

@return True if the transaction activity was set, false otherwise.
```

<a id="sym-146073"></a>

## FConcertSyncSessionDatabase::GetActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 244 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetActivity(const int64 InActivityId,FConcertSyncActivity & OutActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145526)

Комментарий исходника

```
Get the generic part of an activity from this database.

@param InActivityId				The ID of the activity to find.
@param OutActivity				The generic part of an activity to populate with the result.

@return True if the activity was found, false otherwise.
```

<a id="sym-146074"></a>

## FConcertSyncSessionDatabase::GetConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 254 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetConnectionActivity(const int64 InActivityId,FConcertSyncConnectionActivity & OutConnectionActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145527)

Комментарий исходника

```
Get a connection activity from this database.

@param InActivityId				The ID of the activity to find.
@param OutConnectionActivity		The connection activity to populate with the result.

@return True if the connection activity was found, false otherwise.
```

<a id="sym-146075"></a>

## FConcertSyncSessionDatabase::GetLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 264 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetLockActivity(const int64 InActivityId,FConcertSyncLockActivity & OutLockActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145528)

Комментарий исходника

```
Get a lock activity from this database.

@param InActivityId				The ID of the activity to find.
@param OutLockActivity			The lock activity to populate with the result.

@return True if the lock activity was found, false otherwise.
```

<a id="sym-146076"></a>

## FConcertSyncSessionDatabase::GetTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 274 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetTransactionActivity(const int64 InActivityId,FConcertSyncTransactionActivity & OutTransactionActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145529)

Комментарий исходника

```
Get a transaction activity from this database.

@param InActivityId				The ID of the activity to find.
@param OutTransactionActivity	The transaction activity to populate with the result.

@return True if the transaction activity was found, false otherwise.
```

<a id="sym-146077"></a>

## FConcertSyncSessionDatabase::GetPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 285 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageActivity(const int64 InActivityId,FConsumePackageActivityFunc PackageActivityFn) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145530)

Комментарий исходника

```
Get a package activity from this database.

@param InActivityId			The ID of the activity to find.
@param PackageActivityFn		A callback invoked with the package activity components (the base activity part and the event part).
@note The package data stream passed to the callback through the FConcertSycnPackageEventData is only valid during the callback.

@return True if the package activity was found, false otherwise.
```

<a id="sym-146078"></a>

## FConcertSyncSessionDatabase::GetReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 295 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetReplicationActivity(const int64 InActivityId,FConcertSyncReplicationActivity & OutReplicationActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145532)

Комментарий исходника

```
Get a replication activity from this database.

@param InActivityId				The ID of the activity to find.
@param OutReplicationActivity	The replication activity to populate with the result.

@return True if the replication activity was found, false otherwise.
```

<a id="sym-146079"></a>

## FConcertSyncSessionDatabase::GetReplicationActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 305 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetReplicationActivityForEvent(const int64 InEventId,FConcertSyncReplicationActivity & OutReplicationActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145533)

Комментарий исходника

```
Get a replication activity from this database by its event ID

@param InEventId					The ID of the event that is saved in a replication activity.
@param OutReplicationActivity	The replication activity to populate with the result.

@return True if the replication activity was found, false otherwise.
```

<a id="sym-146080"></a>

## FConcertSyncSessionDatabase::GetActivityEventType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 315 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetActivityEventType(const int64 InActivityId,EConcertSyncActivityEventType & OutEventType) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145534)

Комментарий исходника

```
Get the type of an activity in this database.

@param InActivityId				The ID of the activity to query.
@param OutEventType				The event type to populate with the result.

@return True if the activity was found, false otherwise.
```

<a id="sym-146081"></a>

## FConcertSyncSessionDatabase::GetActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 326 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetActivityForEvent(const int64 InEventId,const EConcertSyncActivityEventType InEventType,FConcertSyncActivity & OutActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145535)

Комментарий исходника

```
Get the generic part of an activity for an event in this database.

@param InEventId					The ID of the event to find the activity for.
@param InEventType				The type of the event to find the activity for.
@param OutActivity				The generic part of an activity to populate with the result.

@return True if the activity was found, false otherwise.
```

<a id="sym-146082"></a>

## FConcertSyncSessionDatabase::GetConnectionActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 336 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetConnectionActivityForEvent(const int64 InConnectionEventId,FConcertSyncConnectionActivity & OutConnectionActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145536)

Комментарий исходника

```
Get a connection activity for an event in this database.

@param InConnectionEventId		The ID of the connection event to find the activity for.
@param OutConnectionActivity		The connection activity to populate with the result.

@return True if the connection activity was found, false otherwise.
```

<a id="sym-146083"></a>

## FConcertSyncSessionDatabase::GetLockActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 346 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetLockActivityForEvent(const int64 InLockEventId,FConcertSyncLockActivity & OutLockActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145537)

Комментарий исходника

```
Get a lock activity for an event in this database.

@param InLockEventId				The ID of the lock event to find the activity for.
@param OutLockActivity			The lock activity to populate with the result.

@return True if the lock activity was found, false otherwise.
```

<a id="sym-146084"></a>

## FConcertSyncSessionDatabase::GetTransactionActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 356 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetTransactionActivityForEvent(const int64 InTransactionEventId,FConcertSyncTransactionActivity & OutTransactionActivity) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145538)

Комментарий исходника

```
Get a transaction activity for an event in this database.

@param InTransactionEventId		The ID of the transaction event to find the activity for.
@param OutTransactionActivity	The transaction activity to populate with the result.

@return True if the transaction activity was found, false otherwise.
```

<a id="sym-146085"></a>

## FConcertSyncSessionDatabase::GetPackageActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 367 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageActivityForEvent(const int64 InPackageEventId,FIteratePackageActivityFunc PackageActivityFn) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145539)

Комментарий исходника

```
Get a package activity for an event in this database.

@param InPackageEventId		The ID of the package event to find the activity for.
@param PackageActivityFn		A callback invoked with the package activity components (the base activity part and the event part).
@note The package data stream passed to the callback through the FConcertSycnPackageEventData is only valid during the callback.

@return True if the package activity was found, false otherwise.
```

<a id="sym-146086"></a>

## FConcertSyncSessionDatabase::EnumerateActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 376 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateActivities(FIterateActivityFunc InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145541)

Комментарий исходника

```
Enumerate the generic part of the activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the activities were enumerated without error, false otherwise.
```

<a id="sym-146087"></a>

## FConcertSyncSessionDatabase::EnumerateConnectionActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 385 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateConnectionActivities(TFunctionRef<bool (FConcertSyncConnectionActivity &&)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145543)

Комментарий исходника

```
Enumerate all the connection activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the connection activities were enumerated without error, false otherwise.
```

<a id="sym-146088"></a>

## FConcertSyncSessionDatabase::EnumerateLockActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 394 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateLockActivities(TFunctionRef<bool (FConcertSyncLockActivity &&)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145545)

Комментарий исходника

```
Enumerate all the lock activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the lock activities were enumerated without error, false otherwise.
```

<a id="sym-146089"></a>

## FConcertSyncSessionDatabase::EnumerateTransactionActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 403 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateTransactionActivities(TFunctionRef<bool (FConcertSyncTransactionActivity &&)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145547)

Комментарий исходника

```
Enumerate all the transaction activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the transaction activities were enumerated without error, false otherwise.
```

<a id="sym-146090"></a>

## FConcertSyncSessionDatabase::EnumeratePackageActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 412 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumeratePackageActivities(FIteratePackageActivityFunc InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145549)

Комментарий исходника

```
Enumerate all the package activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the package activities were enumerated without error, false otherwise.
```

<a id="sym-146091"></a>

## FConcertSyncSessionDatabase::EnumerateReplicationActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 421 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateReplicationActivities(TFunctionRef<bool (FConcertSyncReplicationActivity &&)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145552)

Комментарий исходника

```
Enumerate all the replication activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the replication activities were enumerated without error, false otherwise.
```

<a id="sym-146092"></a>

## FConcertSyncSessionDatabase::EnumerateActivitiesForEventType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 431 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateActivitiesForEventType(const EConcertSyncActivityEventType InEventType,FIterateActivityFunc InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145554)

Комментарий исходника

```
Enumerate all the activities in this database of the given type.

@param InEventType				The type of the event to enumerate the activities for.
@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the activities were enumerated without error, false otherwise.
```

<a id="sym-146093"></a>

## FConcertSyncSessionDatabase::EnumerateActivitiesInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 442 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateActivitiesInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,FIterateActivityFunc InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145556)

Комментарий исходника

```
Enumerate all the activities in this database in the given range.

@param InFirstActivityId			The first activity ID to include in the results.
@param InMaxNumActivities		The maximum number of activities to include in the results.
@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the activities were enumerated without error, false otherwise.
```

<a id="sym-146094"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypes

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 451 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypes(TFunctionRef<bool (int64,EConcertSyncActivityEventType)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145558)

Комментарий исходника

```
Enumerate the IDs and event types of all the activities in this database.

@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the activities were enumerated without error, false otherwise.
```

<a id="sym-146095"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypesInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 462 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypesInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<bool (int64,EConcertSyncActivityEventType)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145560)

Комментарий исходника

```
Enumerate the IDs and event types of the activities in this database in the given range.

@param InFirstActivityId			The first activity ID to include in the results.
@param InMaxNumActivities		The maximum number of activities to include in the results.
@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the activities were enumerated without error, false otherwise.
```

<a id="sym-146096"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsWithEventTypesAndFlagsInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 473 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateActivityIdsWithEventTypesAndFlagsInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<bool (int64,EConcertSyncActivityEventType,EConcertSyncActivityFlags)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145562)

Комментарий исходника

```
Enumerate the IDs, event types and flags of the activities in this database in the given range.

@param InFirstActivityId			The first activity ID to include in the results.
@param InMaxNumActivities		The maximum number of activities to include in the results.
@param InCallback				Callback invoked for each activity; return true to continue enumeration, or false to stop.

@return True if the activities were enumerated without error, false otherwise.
```

<a id="sym-146097"></a>

## FConcertSyncSessionDatabase::GetActivityMaxId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 482 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetActivityMaxId(int64 & OutActivityId) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145564)

Комментарий исходника

```
Get the maximum ID of the activities in this database.

@param OutActivityId				The activity ID to populate with the result.

@return True if the activity ID was resolved, false otherwise.
```

<a id="sym-146098"></a>

## FConcertSyncSessionDatabase::SetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 492 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetEndpoint(const FGuid & InEndpointId,const FConcertSyncEndpointData & InEndpointData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145565)

Комментарий исходника

```
Set an endpoint in this database, creating or replacing it.

@param InEndpointId				The ID of the endpoint to set.
@param InEndpointData			The endpoint data to set.

@return True if the endpoint was set, false otherwise.
```

<a id="sym-146099"></a>

## FConcertSyncSessionDatabase::GetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 502 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetEndpoint(const FGuid & InEndpointId,FConcertSyncEndpointData & OutEndpointData) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145566)

Комментарий исходника

```
Get an endpoint from this database.

@param InEndpointId				The ID of the endpoint to find.
@param OutEndpointData			The endpoint data to populate with the result.

@return True if the endpoint was found, false otherwise.
```

<a id="sym-146100"></a>

## FConcertSyncSessionDatabase::EnumerateEndpoints

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 511 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateEndpoints(TFunctionRef<bool (FConcertSyncEndpointIdAndData &&)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145567)

Комментарий исходника

```
Enumerate all the endpoints in this database.

@param InCallback				Callback invoked for each endpoint; return true to continue enumeration, or false to stop.

@return True if the endpoints were enumerated without error, false otherwise.
```

<a id="sym-146101"></a>

## FConcertSyncSessionDatabase::EnumerateEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 520 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateEndpointIds(TFunctionRef<bool (FGuid)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145569)

Комментарий исходника

```
Enumerate all the endpoint IDs in this database.

@param InCallback				Callback invoked for each endpoint ID; return true to continue enumeration, or false to stop.

@return True if the endpoint IDs were enumerated without error, false otherwise.
```

<a id="sym-146102"></a>

## FConcertSyncSessionDatabase::GetConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 530 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetConnectionEvent(const int64 InConnectionEventId,FConcertSyncConnectionEvent & OutConnectionEvent) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145574)

Комментарий исходника

```
Get a connection event from this database.

@param InConnectionEventId		The ID of the connection event to find.
@param OutConnectionEvent		The connection event to populate with the result.

@return True if the connection event was found, false otherwise.
```

<a id="sym-146103"></a>

## FConcertSyncSessionDatabase::GetLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 540 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetLockEvent(const int64 InLockEventId,FConcertSyncLockEvent & OutLockEvent) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145577)

Комментарий исходника

```
Get a lock event from this database.

@param InLockEventId				The ID of the lock event to find.
@param OutLockEvent				The lock event to populate with the result.

@return True if the lock event was found, false otherwise.
```

<a id="sym-146104"></a>

## FConcertSyncSessionDatabase::GetTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 551 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetTransactionEvent(const int64 InTransactionEventId,FConcertSyncTransactionEvent & OutTransactionEvent,const bool InMetaDataOnly=false) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145582)

Комментарий исходника

```
Get a transaction event from this database.

@param InTransactionEventId		The ID of the transaction event to find.
@param OutTransactionEvent		The transaction event to populate with the result.
@param InMetaDataOnly			True to only get the meta-data for the transaction, and skip the bulk of the data.

@return True if the transaction event was found, false otherwise.
```

<a id="sym-146105"></a>

## FConcertSyncSessionDatabase::GetReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 561 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetReplicationEvent(const int64 InReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145583)

Комментарий исходника

```
Get a replication event from this database.

@param InReplicationEventId		The ID of the replication event to find.
@param OutReplicationEvent		The replication event to populate with the result.

@return True if the replication event was found, false otherwise.
```

<a id="sym-146106"></a>

## FConcertSyncSessionDatabase::GetTransactionMaxEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 570 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetTransactionMaxEventId(int64 & OutTransactionEventId) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145584)

Комментарий исходника

```
Get the maximum ID of the transaction events in this database.

@param OutTransactionEventId		The transaction event ID to populate with the result.

@return True if the transaction event ID was resolved, false otherwise.
```

<a id="sym-146107"></a>

## FConcertSyncSessionDatabase::IsLiveTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 580 · prototype

```
UE_API bool FConcertSyncSessionDatabase::IsLiveTransactionEvent(const int64 InTransactionEventId,bool & OutIsLive) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145585)

Комментарий исходника

```
Check whether the given transaction event ID is currently for a live transaction event.

@param InTransactionEventId		The ID of the transaction event to check.
@param OutIsLive					Bool to populate with the result.

@return True if the transaction event ID was queried successfully, false otherwise.
```

<a id="sym-146108"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 589 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetLiveTransactionEventIds(TArray<int64> & OutTransactionEventIds) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145587)

Комментарий исходника

```
Get the IDs of any live transaction events.

@param OutTransactionEventIds	The array of transaction event IDs to populate with the result (will be sorted in ascending order).

@return True if the live transaction event IDs were resolved, false otherwise.
```

<a id="sym-146109"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIdsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 599 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetLiveTransactionEventIdsForPackage(const FName InPackageName,TArray<int64> & OutTransactionEventIds) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145590)

Комментарий исходника

```
Get the IDs of any live transaction events for the given package name.

@param InPackageName				The name of the package to get the live transaction event IDs for.
@param OutTransactionEventIds	The array of transaction event IDs to populate with the result (will be sorted in ascending order).

@return True if the live transaction event IDs were resolved, false otherwise.
```

<a id="sym-146110"></a>

## FConcertSyncSessionDatabase::PackageHasLiveTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 609 · prototype

```
UE_API bool FConcertSyncSessionDatabase::PackageHasLiveTransactions(const FName InPackageName,bool & OutHasLiveTransaction) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145592)

Комментарий исходника

```
Get if a Package has any live transactions

@param InPackageName				The name of the package to check if it has live transactions.
@param OutHasLiveTransaction		Bool to populate with the result.

@return True if query was resolved correctly, false otherwise.
```

<a id="sym-146111"></a>

## FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 619 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage(const FName InPackageName,TFunctionRef<bool (int64)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145594)

Комментарий исходника

```
Enumerate the IDs of any live transaction events for the given package name.

@param InPackageName				The name of the package to get the live transaction event IDs for.
@param InCallback				Callback invoked for each transaction event ID; return true to continue enumeration, or false to stop.

@return True if the live transaction event IDs were enumerated without error, false otherwise.
```

<a id="sym-146112"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithLiveTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 628 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumeratePackageNamesWithLiveTransactions(TFunctionRef<bool (FName)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145595)

Комментарий исходника

```
Enumerate the names of of any packages that have live transaction events.

@param InCallback				Callback invoked for each package name; return true to continue enumeration, or false to stop.

@return True if the package names were enumerated without error, false otherwise.
```

<a id="sym-146113"></a>

## FConcertSyncSessionDatabase::AddDummyPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 639 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddDummyPackageEvent(const FName InPackageName,int64 & OutPackageEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145599)

Комментарий исходника

```
Add a new dummy package event to this database, assigning it a package event ID.
@note These are use to fence live transactions without generating a full activity entry (eg, when saving packages locally on the client during a persist operation).

@param InPackageName				The name of the package to add the event for.
@param OutPackageEventId			Populated with the ID of the package event in the database.

@return True if the package event was added, false otherwise.
```

<a id="sym-146114"></a>

## FConcertSyncSessionDatabase::GetPackageEventMetaData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 650 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageEventMetaData(const int64 InPackageEventId,int64 & OuptPackageRevision,FConcertPackageInfo & OutPackageInfo) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145606)

Комментарий исходника

```
Get a package event meta data (omitting the package data itself) from this database.

@param InPackageEventId		The ID of the package event to find.
@param OuptPackageRevision	The package revision number.
@param OutPackageInfo		The Package info.

@return True if the package event was found, false otherwise.
```

<a id="sym-146115"></a>

## FConcertSyncSessionDatabase::GetPackageHeadEventFromName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 660 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageHeadEventFromName(const FName InPackageName,int64 & OutPackageEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145607)

Комментарий исходника

```
Get Package Event Id from Package Name.  The event id will be from the head revision of the package.

@param InPackageName
@param OutPackageEventId

@return True if the package event was found, false otherwise
```

<a id="sym-146116"></a>

## FConcertSyncSessionDatabase::GetPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 670 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageEvent(const int64 InPackageEventId,const TFunctionRef<void (FConcertSyncPackageEventData &)> & PackageEventFn) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145608)

Комментарий исходника

```
Get a package event from this database.

@param InPackageEventId			The ID of the package event to find.
@param PackageEventFn			The callback invoked with the package event containing the event meta data and the package data if available.

@return True if the package event was found, false otherwise.
```

<a id="sym-146117"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 680 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision(TFunctionRef<bool (FName)> InCallback,bool IgnorePersisted) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145610)

Комментарий исходника

```
Enumerate package names for packages with a head revision (at least one package event)

@param InCallback				Callback invoked for each package name; return true to continue enumeration, or false to stop.
@param IgnorePersisted			Will skip enumeration of packages which head revision have been persisted.

@return True if the package data was enumerated without error, false otherwise.
```

<a id="sym-146118"></a>

## FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 689 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData(TFunctionRef<bool (const FConcertPackageInfo &,FConcertPackageDataStream &)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145613)

Комментарий исходника

```
Enumerate the head revision package data for all packages in this database.

@param InCallback				Callback invoked for each package; return true to continue enumeration, or false to stop.

@return True if the package data was enumerated without error, false otherwise.
```

<a id="sym-146119"></a>

## FConcertSyncSessionDatabase::GetPackageInfoForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 700 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageInfoForRevision(const FName InPackageName,FConcertPackageInfo & OutPackageInfo,const int64 * InPackageRevision=nullptr) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145618)

Комментарий исходника

```
Get the data from this database for the given package name for the given revision.

@param InPackageName				The name of the package to get the head revision for.
@param OutPackageInfo			The package info to populate with the result.
@param InPackageRevision			The revision of the package to get the data for, or null to get the head revision.

@return True if package data could be found for the given revision, false otherwise.
```

<a id="sym-146120"></a>

## FConcertSyncSessionDatabase::GetPackageDataForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 711 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageDataForRevision(const FName InPackageName,const TFunctionRef<void (const FConcertPackageInfo &,FConcertPackageDataStream &)> & InCallback,const int64 * InPackageRevision=nullptr) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145619)

Комментарий исходника

```
Get the data from this database for the given package name for the given revision.

@param InPackageName				The name of the package to get the head revision for.
@param InCallback				A callback invoked with the package info and package data.
@param InPackageRevision			The revision of the package to get the data for, or null to get the head revision.

@return True if package data could be found for the given revision, false otherwise.
```

<a id="sym-146121"></a>

## FConcertSyncSessionDatabase::GetPackageSizeForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 721 · prototype

```
UE_API TOptional<int64> FConcertSyncSessionDatabase::GetPackageSizeForRevision(const FName InPackageName,const int64 * InPackageRevision=nullptr) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145622)

Комментарий исходника

```
Gets the package size in bytes of a package

@param InPackageName				The name of the package to get the head revision for.
@param InPackageRevision			The revision of the package to get the data for, or null to get the head revision.

@return True if package data could be found for the given revision, false otherwise.
```

<a id="sym-146122"></a>

## FConcertSyncSessionDatabase::GetPackageHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 731 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageHeadRevision(const FName InPackageName,int64 & OutRevision) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145624)

Комментарий исходника

```
Get the head revision in this database for the given package name.

@param InPackageName				The name of the package to get the head revision for.
@param OutRevision				The package revision to populate with the result.

@return True if the head revision was resolved, false otherwise.
```

<a id="sym-146123"></a>

## FConcertSyncSessionDatabase::IsHeadRevisionPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 741 · prototype

```
UE_API bool FConcertSyncSessionDatabase::IsHeadRevisionPackageEvent(const int64 InPackageEventId,bool & OutIsHeadRevision) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145625)

Комментарий исходника

```
Check whether the given package event ID is currently for the head revision of the package in the event.

@param InPackageEventId			The ID of the package event to check.
@param OutIsHeadRevision			Bool to populate with the result.

@return True if the package event ID was queried successfully, false otherwise.
```

<a id="sym-146124"></a>

## FConcertSyncSessionDatabase::GetReplicationMaxEventIdByClientAndType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 752 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetReplicationMaxEventIdByClientAndType(const FGuid & EndpointId,EConcertSyncReplicationActivityType ActivityType,int64 & OutReplicationEventId) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145626)

Комментарий исходника

```
Get the maximum ID of the replication events in this database that was triggered by EndpointId and had ActivityType.

@param EndpointId				The ID of the client that created the activity
@param ActivityType				The activity type the replication activity should have 
@param OutReplicationEventId		The replication event ID to populate with the result.

@return True if the replication event ID was resolved, false otherwise.
```

<a id="sym-146125"></a>

## FConcertSyncSessionDatabase::AddPersistEventForHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 762 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddPersistEventForHeadRevision(FName InPackageName,int64 & OutPersistEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145617)

Комментарий исходника

```
Add a package event ID for the head revision to the persist events in this database, if not already existing.

@param PackageName				The package name to add an event for.
@param OutPersistEventId			Populated with the ID of the persist event in the database.

@return True if the persist event was added, false otherwise.
```

<a id="sym-146126"></a>

## FConcertSyncSessionDatabase::UpdateTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 771 · prototype

```
UE_API bool FConcertSyncSessionDatabase::UpdateTransactionEvent(const int64 InTransactionEventId,const FConcertSyncTransactionEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145580)

Комментарий исходника

```
Update the specified transaction event.
@note The function is meant to update a transaction event that was partially synced to store the corresponding transaction data.
@param InTransactionEventId		The ID of the event to update.
@param InTransactionEvent		The event to store.
@return True if the transaction was updated.
```

<a id="sym-146127"></a>

## FConcertSyncSessionDatabase::UpdatePackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 780 · prototype

```
UE_API bool FConcertSyncSessionDatabase::UpdatePackageEvent(const int64 InPackageEventId,FConcertSyncPackageEventData & PackageEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145602)

Комментарий исходника

```
Update the specified package event.
@note The function is meant to be update a partially synced package event to store the corresponding package data.
@param InPackageEventId			The ID of the event to update.
@param PackageEvent				The event to store.
@return True if the package was updated.
```

<a id="sym-146128"></a>

## FConcertSyncSessionDatabase::UpdateAsynchronousTasks

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 785 · prototype

```
UE_API void FConcertSyncSessionDatabase::UpdateAsynchronousTasks()
```

[Разбор связанной реализации](symbols-0146.md#sym-145644)

Комментарий исходника

```
Check Asynchronous Tasks Status
```

<a id="sym-146129"></a>

## FConcertSyncSessionDatabase::FlushAsynchronousTasks

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 790 · prototype

```
UE_API void FConcertSyncSessionDatabase::FlushAsynchronousTasks()
```

[Разбор связанной реализации](symbols-0146.md#sym-145642)

Комментарий исходника

```
Flush any ongoing asynchronous tasks.
```

<a id="sym-146130"></a>

## FConcertSyncSessionDatabase::HasWritePackageTasksCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 795 · prototype

```
UE_API bool FConcertSyncSessionDatabase::HasWritePackageTasksCompleted() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145643)

Комментарий исходника

```
Has all asynchronous package tasks completed.
```

<a id="sym-146131"></a>

## FConcertSyncSessionDatabase::OnActivityProduced

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 797 · function

```
FOnActivityProduced & FConcertSyncSessionDatabase::OnActivityProduced()
```

Границы Ctags · строки 797–797

```
797 Возвращает ActivityProducedEvent
```

<a id="sym-146132"></a>

## FConcertSyncSessionDatabase::HandleRequestPackageRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 803 · prototype

```
UE_API bool FConcertSyncSessionDatabase::HandleRequestPackageRequest(const FName InPackageName,const int64 * InPackageRevision,FProcessPackageRequest HandleFunc) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145645)

Комментарий исходника

```
Helper function which obtains package information and passes it to HandleFunc.
```

<a id="sym-146133"></a>

## FConcertSyncSessionDatabase::GetSpecifiedOrHeadPackageRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 806 · prototype

```
UE_API TOptional<int64> FConcertSyncSessionDatabase::GetSpecifiedOrHeadPackageRevision(FName InPackageName,const int64 * InPackageRevision) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145646)

Комментарий исходника

```
Helper functions that for getting a package revision for an optional package revision argument
```

<a id="sym-146134"></a>

## FConcertSyncSessionDatabase::ScheduleAsyncWrite

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 816 · prototype

```
UE_API void FConcertSyncSessionDatabase::ScheduleAsyncWrite(const FName & InPackageName,const FString & InDstPackageBlobPathname,FConcertPackageDataStream & InPackageDataStream)
```

[Разбор связанной реализации](symbols-0146.md#sym-145647)

Комментарий исходника

```
Schedule an asynchronous write for the given Package Stream.  The stream must be in-memory. File sharing
asynchronous write is not supported.

@param InPackageName	            Name of the package in content area.
@param InDstPackageBlobPathName  Full path of the destination package.
@param InPackageDataStream       The package data stream.
```

<a id="sym-146135"></a>

## FConcertSyncSessionDatabase::SetActivityIgnoredState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 826 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetActivityIgnoredState(const int64 InActivityId,const bool InIsIgnored)
```

[Разбор связанной реализации](symbols-0146.md#sym-145571)

Комментарий исходника

```
Set the active ignored state for the given activity.

@param InActivityId				The ID of the activity to update.
@param InIsIgnored				True if this activity should be ignored, false otherwise.

@return True if the ignored state was set, false otherwise.
```

<a id="sym-146136"></a>

## FConcertSyncSessionDatabase::AddConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 836 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddConnectionEvent(const FConcertSyncConnectionEvent & InConnectionEvent,int64 & OutConnectionEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145572)

Комментарий исходника

```
Add a new connection event to this database, assigning it a connection event ID.

@param InConnectionEvent			The connection event to add.
@param OutConnectionEventId		Populated with the ID of the connection event in the database.

@return True if the connection event was added, false otherwise.
```

<a id="sym-146137"></a>

## FConcertSyncSessionDatabase::SetConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 846 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetConnectionEvent(const int64 InConnectionEventId,const FConcertSyncConnectionEvent & InConnectionEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145573)

Комментарий исходника

```
Set a connection event in this database, creating or replacing it.

@param InConnectionEventId		The ID of the connection event to set.
@param InConnectionEvent			The connection event to set.

@return True if the connection event was set, false otherwise.
```

<a id="sym-146138"></a>

## FConcertSyncSessionDatabase::AddLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 856 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddLockEvent(const FConcertSyncLockEvent & InLockEvent,int64 & OutLockEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145575)

Комментарий исходника

```
Add a new lock event to this database, assigning it a lock event ID.

@param InLockEvent				The lock event to add.
@param OutLockEventId			Populated with the ID of the lock event in the database.

@return True if the lock event was added, false otherwise.
```

<a id="sym-146139"></a>

## FConcertSyncSessionDatabase::SetLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 866 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetLockEvent(const int64 InLockEventId,const FConcertSyncLockEvent & InLockEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145576)

Комментарий исходника

```
Set a lock event in this database, creating or replacing it.

@param InLockEventId				The ID of the lock event to set.
@param InLockEvent				The lock event to set.

@return True if the lock event was set, false otherwise.
```

<a id="sym-146140"></a>

## FConcertSyncSessionDatabase::AddTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 876 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddTransactionEvent(const FConcertSyncTransactionEvent & InTransactionEvent,int64 & OutTransactionEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145579)

Комментарий исходника

```
Add a new transaction event to this database, assigning it a transaction event ID.

@param InTransactionEvent		The transaction event to add.
@param OutTransactionEventId		Populated with the ID of the transaction event in the database.

@return True if the transaction event was added, false otherwise.
```

<a id="sym-146141"></a>

## FConcertSyncSessionDatabase::SetTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 887 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetTransactionEvent(const int64 InTransactionEventId,const FConcertSyncTransactionEvent & InTransactionEvent,const bool bMetaDataOnly=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145581)

Комментарий исходника

```
Set a transaction event in this database, creating or replacing it.

@param InTransactionEventId		The ID of the transaction event to set.
@param InTransactionEvent		The transaction event to set.
@param bMetaDataOnly				True to store the meta data only, omitting the transaction data.

@return True if the transaction event was set, false otherwise.
```

<a id="sym-146142"></a>

## FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 897 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage(const int64 InPackageNameId,TFunctionRef<bool (int64)> InCallback) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145597)

Комментарий исходника

```
Enumerate the IDs of any live transaction events for the given package name ID.

@param InPackageNameId			The package name ID to get the live transaction event IDs for.
@param InCallback				Callback invoked for each transaction event ID; return true to continue enumeration, or false to stop.

@return True if the live transaction event IDs were enumerated without error, false otherwise.
```

<a id="sym-146143"></a>

## FConcertSyncSessionDatabase::AddPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 908 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddPackageEvent(const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream,int64 & OutPackageEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145601)

Комментарий исходника

```
Add a new package event to this database, assigning it a package event ID.

@param InPackageInfo				The package info to add for this event.
@param InPackageDataStream		The package data to add for this event (may be empty if the event doesn't carry package data).
@param OutPackageEventId			Populated with the ID of the package event in the database.

@return True if the package event was added, false otherwise.
```

<a id="sym-146144"></a>

## FConcertSyncSessionDatabase::SetPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 920 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetPackageEvent(const int64 InPackageEventId,int64 PackageRevision,const FConcertPackageInfo & PackageInfo,FConcertPackageDataStream * InPackageDataStream)
```

[Разбор связанной реализации](symbols-0146.md#sym-145603)

Комментарий исходника

```
Set a package event in this database, creating or replacing it.

@param InPackageEventId			The ID of the package event to set.
@param PackageRevision			The package revision number.
@param PackageInfo				The package info.
@param InPackageDataStream		The package data stream or null to set only the package meta data (revision and package info).

@return True if the package event was set, false otherwise.
```

<a id="sym-146145"></a>

## FConcertSyncSessionDatabase::AddReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 930 · prototype

```
UE_API bool FConcertSyncSessionDatabase::AddReplicationEvent(const FConcertSyncReplicationEvent & InReplicationEvent,int64 & OutReplicationEventId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145604)

Комментарий исходника

```
Add a new replication event to this database, assigning it a replication event ID.

@param InReplicationEvent		The transaction event to add.
@param OutReplicationEventId		Populated with the ID of the transaction event in the database.

@return True if the replication event was added, false otherwise.
```

<a id="sym-146146"></a>

## FConcertSyncSessionDatabase::SetReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 940 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SetReplicationEvent(const int64 InReplicationEventId,const FConcertSyncReplicationEvent & InReplicationEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145605)

Комментарий исходника

```
Set a replication event in this database, creating or replacing it.

@param InReplicationEventId		The ID of the replication event to set.
@param InReplicationEvent		The replication event to set.

@return True if the replication event was set, false otherwise.
```

<a id="sym-146147"></a>

## FConcertSyncSessionDatabase::GetPackageMaxEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 949 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageMaxEventId(int64 & OutPackageEventId) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145616)

Комментарий исходника

```
Get the maximum ID of the package events in this database.

@param OutPackageId				The package event ID to populate with the result.

@return True if the package event ID was resolved, false otherwise.
```

<a id="sym-146148"></a>

## FConcertSyncSessionDatabase::GetObjectPathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 959 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetObjectPathName(const int64 InObjectNameId,FName & OutObjectPathName) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145627)

Комментарий исходника

```
Get the object path name from this database that matches the given object name ID.

@param InObjectNameId			The ID of the object path name to get the result for.
@param OutObjectPathName			The object path name to populate with the result.

@return True if the object path name was resolved, false otherwise.
```

<a id="sym-146149"></a>

## FConcertSyncSessionDatabase::GetObjectNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 969 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetObjectNameId(const FName InObjectPathName,int64 & OutObjectNameId) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145628)

Комментарий исходника

```
Get the object name ID from this database that matches the given object path name.

@param InObjectPathName			The object path name to get the result for.
@param OutObjectNameId			The object name ID to populate with the result.

@return True if the object name ID name was resolved, false otherwise.
```

<a id="sym-146150"></a>

## FConcertSyncSessionDatabase::EnsureObjectNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 979 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnsureObjectNameId(const FName InObjectPathName,int64 & OutObjectNameId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145629)

Комментарий исходника

```
Ensure that an object name ID in this database matches the given object path name, creating it if required.

@param InObjectPathName			The object path name to get the result for.
@param OutObjectNameId			The object name ID to populate with the result.

@return True if the object name ID name was resolved, false otherwise.
```

<a id="sym-146151"></a>

## FConcertSyncSessionDatabase::GetPackageName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 989 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageName(const int64 InPackageNameId,FName & OutPackageName) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145630)

Комментарий исходника

```
Get the package name from this database that matches the given package name ID.

@param InPackageNameId			The ID of the package name to get the result for.
@param OutPackageName			The package name to populate with the result.

@return True if the package name was resolved, false otherwise.
```

<a id="sym-146152"></a>

## FConcertSyncSessionDatabase::GetPackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 999 · prototype

```
UE_API bool FConcertSyncSessionDatabase::GetPackageNameId(const FName InPackageName,int64 & OutPackageNameId) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145631)

Комментарий исходника

```
Get the package name ID from this database that matches the given package name.

@param InPackageName				The package name to get the result for.
@param OutPackageNameId			The package name ID to populate with the result.

@return True if the package name ID name was resolved, false otherwise.
```

<a id="sym-146153"></a>

## FConcertSyncSessionDatabase::EnsurePackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1009 · prototype

```
UE_API bool FConcertSyncSessionDatabase::EnsurePackageNameId(const FName InPackageName,int64 & OutPackageNameId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145632)

Комментарий исходника

```
Ensure that a package name ID in this database matches the given package name, creating it if required.

@param InPackageName				The package name to get the result for.
@param OutPackageNameId			The package name ID to populate with the result.

@return True if the package name ID name was resolved, false otherwise.
```

<a id="sym-146154"></a>

## FConcertSyncSessionDatabase::MapResourceNamesForLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1019 · prototype

```
UE_API bool FConcertSyncSessionDatabase::MapResourceNamesForLock(const int64 InLockEventId,const TArray<FName> & InResourceNames)
```

[Разбор связанной реализации](symbols-0146.md#sym-145633)

Комментарий исходника

```
Map the resource names so that they have an association with the given lock event ID in this database.

@param InLockEventId				The lock event ID to map resource references to.
@param InResourceNames			The array of resource names to map.

@return True if the resource name references were mapped, false otherwise.
```

<a id="sym-146155"></a>

## FConcertSyncSessionDatabase::MapPackageNamesForTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1029 · prototype

```
UE_API bool FConcertSyncSessionDatabase::MapPackageNamesForTransaction(const int64 InTransactionEventId,const FConcertTransactionFinalizedEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145634)

Комментарий исходника

```
Map the package names in the given transaction so that they have an association with the given transaction event ID in this database.

@param InTransactionEventId		The transaction event ID to map package references to.
@param InTransactionEvent		The transaction containing potential package references.

@return True if the package name references were mapped, false otherwise.
```

<a id="sym-146156"></a>

## FConcertSyncSessionDatabase::MapObjectNamesForTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1039 · prototype

```
UE_API bool FConcertSyncSessionDatabase::MapObjectNamesForTransaction(const int64 InTransactionEventId,const FConcertTransactionFinalizedEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145635)

Комментарий исходника

```
Map the object path names in the given transaction so that they have an association with the given transaction event ID in this database.

@param InTransactionEventId		The transaction event ID to map object references to.
@param InTransactionEvent		The transaction containing potential object references.

@return True if the object path name references were mapped, false otherwise.
```

<a id="sym-146157"></a>

## FConcertSyncSessionDatabase::SaveTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1049 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SaveTransaction(const FString & InTransactionFilename,const FStructOnScope & InTransaction) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145636)

Комментарий исходника

```
Save and cache the given transaction data with the given filename.

@param InTransactionFilename		The filename to save the transaction data as.
@param InTransaction				The transaction data to save.

@return True if the transaction data was saved, false otherwise.
```

<a id="sym-146158"></a>

## FConcertSyncSessionDatabase::LoadTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1059 · prototype

```
UE_API bool FConcertSyncSessionDatabase::LoadTransaction(const FString & InTransactionFilename,FStructOnScope & OutTransaction) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145637)

Комментарий исходника

```
Load and cache the transaction data for the given filename.

@param InTransactionFilename		The filename to load the transaction data from.
@param OutTransaction			The transaction data to populate with the result.

@return True if the transaction data was loaded, false otherwise.
```

<a id="sym-146159"></a>

## FConcertSyncSessionDatabase::SavePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1070 · prototype

```
UE_API bool FConcertSyncSessionDatabase::SavePackage(const FString & InDstPackageBlobPathname,const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

[Разбор связанной реализации](symbols-0146.md#sym-145640)

Комментарий исходника

```
Save and cache the given package data with the given filename.

@param InDstPackageBlobPathname	The pathname to save the package data as. The package data may or may not be compressed.
@param InPackageInfo				The package info to save.
@param InPackageDataStream		The package data to save.

@return True if the package data was saved, false otherwise.
```

<a id="sym-146160"></a>

## FConcertSyncSessionDatabase::LoadPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1080 · prototype

```
UE_API bool FConcertSyncSessionDatabase::LoadPackage(const FString & InPackageBlobFilename,const TFunctionRef<void (FConcertPackageDataStream &)> & PackageDataStreamFn) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145641)

Комментарий исходника

```
Load the package data for the given filename.

@param InPackageBlobFilename			The blob filename containing the package data to extract.
@param PackageDataStreamFn			Callback invoked to let the caller stream the package data.
@note The archive passed as output is only valid during the callback, its position is set at the beginning of the data (not necessarily zero) and may contain data passed the supplied size.
@return True if the package data was loaded, false otherwise.
```

<a id="sym-146161"></a>

## UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1106 · prototype

```
FOnPackageSaved & UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate()
```

[Разбор связанной реализации](symbols-0146.md#sym-145386)

Комментарий исходника

```
Get the global saved package delegate
```

<a id="sym-146162"></a>

## ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1121 · prototype

```
bool ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter(const int64 InTransactionEventId,const FConcertSessionFilter & InSessionFilter,const FConcertSyncSessionDatabase & InDatabase)
```

[Разбор связанной реализации](symbols-0146.md#sym-145649)

Комментарий исходника

```
Check to see whether the transaction event with the given ID passes the given filter.

@param InTransactionEventId		The ID of the transaction event to query for.
@param InSessionFilter			The session filter used to query the event against.
@param InDatabase				The database to query data from.

@return True if the transaction event passes the filter, false otherwise.
```

<a id="sym-146163"></a>

## ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionDatabase.h, строка 1132 · prototype

```
bool ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter(const int64 InPackageEventId,const FConcertSessionFilter & InSessionFilter,const FConcertSyncSessionDatabase & InDatabase)
```

[Разбор связанной реализации](symbols-0146.md#sym-145650)

Комментарий исходника

```
Check to see whether the package event with the given ID passes the given filter.

@param InPackageEventId			The ID of the package event to query for.
@param InSessionFilter			The session filter used to query the event against.
@param InDatabase				The database to query data from.

@return True if the package event passes the filter, false otherwise.
```

<a id="sym-146164"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionFlags.h, строка 69 · prototype

```
ENUM_CLASS_FLAGS(EConcertSyncSessionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146165"></a>

## ActivitySummaryUtil::ToRichTextBold

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 17 · function

```
FText ActivitySummaryUtil::ToRichTextBold(const FText & InArgs,bool bToRichText)
```

AST · строки 17–20

```
19 Возвращает bToRichText ? FText::Format(BoldTextFormat, InArgs) : InArgs
```

<a id="sym-146166"></a>

## ActivitySummaryUtil::ToRichTextBold

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 22 · function

```
FText ActivitySummaryUtil::ToRichTextBold(const FString & InArgs,bool bToRichText)
```

AST · строки 22–25

```
24 Возвращает ToRichTextBold(FText::FromString(InArgs), bToRichText)
```

<a id="sym-146167"></a>

## ActivitySummaryUtil::ToRichTextBold

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 27 · function

```
FText ActivitySummaryUtil::ToRichTextBold(const FName & InArgs,bool bToRichText)
```

AST · строки 27–30

```
29 Возвращает ToRichTextBold(FText::FromName(InArgs), bToRichText)
```

<a id="sym-146168"></a>

## ActivitySummaryUtil::DebugPrintExportedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 32 · function

```
void ActivitySummaryUtil::DebugPrintExportedObject(const FConcertExportedObject & Object)
```

AST · строки 32–73

```
34 Вызывает UE_LOGF(LogConcert, Display, "==============================OBJECT===============================")
35 Вызывает UE_LOGF(LogConcert, Display, "Object ClassPath: %ls", *Object.ObjectId.ObjectClassPathName.ToString())
36 Вызывает UE_LOGF(LogConcert, Display, "Object Name: %ls", *Object.ObjectId.ObjectName.ToString())
37 Вызывает UE_LOGF(LogConcert, Display, "Object OuterPathName: %ls", *Object.ObjectId.ObjectOuterPathName.ToString())
38 Вызывает UE_LOGF(LogConcert, Display, "Object OwnerName: %ls", *FPackageName::ObjectPathToObjectName(Object.ObjectId.ObjectOuterPathName.ToString()))
39 Вызывает UE_LOGF(LogConcert, Display, "Package: %ls", *FPackageName::ObjectPathToPackageName(Object.ObjectId.ObjectOuterPathName.ToString()))
41 Если (Object.ObjectData.bAllowCreate)
43   Вызывает UE_LOGF(LogConcert, Display, "AllowCreate: Yes")
45 Если (Object.ObjectData.bIsPendingKill)
47   Вызывает UE_LOGF(LogConcert, Display, "PendingKill: Yes")
49 Если (!Object.ObjectData.NewPackageName.IsNone())
51   Вызывает UE_LOGF(LogConcert, Display, "NewName: %ls", *Object.ObjectData.NewPackageName.ToString())
53 Если (!Object.ObjectData.NewName.IsNone())
55   Вызывает UE_LOGF(LogConcert, Display, "NewName: %ls", *Object.ObjectData.NewName.ToString())
57 Если (!Object.ObjectData.NewOuterPathName.IsNone())
59   Вызывает UE_LOGF(LogConcert, Display, "NewOuterPathName: %ls", *Object.ObjectData.NewOuterPathName.ToString())
61 Если (!Object.ObjectData.NewExternalPackageName.IsNone())
63   Вызывает UE_LOGF(LogConcert, Display, "NewPackageName: %ls", *Object.ObjectData.NewExternalPackageName.ToString())
65 Если (Object.SerializedAnnotationData.Num())
67   Вызывает UE_LOGF(LogConcert, Display, "Has Annotation")
69 Перебор — for (const FConcertSerializedPropertyData& Prop : Object.PropertyDatas)
71   Вызывает UE_LOGF(LogConcert, Display, "Property: %ls", *Prop.PropertyName.ToString())
```

<a id="sym-146169"></a>

## ActivitySummaryUtil::DebugPrintExportedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 75 · function

```
void ActivitySummaryUtil::DebugPrintExportedObject(const FString & Pathname,const FConcertExportedObject * Objects)
```

AST · строки 75–89

```
77 Если (Objects->ObjectData.bAllowCreate)
79   Вызывает UE_LOGF(LogConcert, Display, "ObjectPathname: %ls, AllowCreate: Yes", *Pathname)
81 Иначе
81   Если (Objects->ObjectData.bIsPendingKill)
83     Вызывает UE_LOGF(LogConcert, Display, "ObjectPathname: %ls, PendingKill: Yes", *Pathname)
85   Иначе
87     Вызывает UE_LOGF(LogConcert, Display, "ObjectPathname: %ls", *Pathname)
```

<a id="sym-146170"></a>

## ActivitySummaryUtil::DebugPrintExportedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 91 · function

```
void ActivitySummaryUtil::DebugPrintExportedObjects(const FString::ElementType * Title,const TArray<TPair<const FString *,const FConcertExportedObject * >> & Objects)
```

AST · строки 91–101

```
93 Если (Objects.Num())
95   Вызывает UE_LOGF(LogConcert, Display, "========================== %ls ==========================", Title)
96   Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& Pair : Objects)
98     Вызывает DebugPrintExportedObject(*Pair.Key, Pair.Value)
```

<a id="sym-146171"></a>

## ActivitySummaryUtil::DebugPrintExportedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 103 · function

```
void ActivitySummaryUtil::DebugPrintExportedObjects(const FString::ElementType * Title,const TArray<TPair<FString,const FConcertExportedObject * >> & Objects)
```

AST · строки 103–113

```
105 Если (Objects.Num())
107   Вызывает UE_LOGF(LogConcert, Display, "========================== %ls ==========================", Title)
108   Перебор — for (const TPair<FString, const FConcertExportedObject*>& Pair : Objects)
110     Вызывает DebugPrintExportedObject(Pair.Key, Pair.Value)
```

<a id="sym-146172"></a>

## ActivitySummaryUtil::GetObjectDisplayName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 115 · function

```
FName ActivitySummaryUtil::GetObjectDisplayName(const FString & OuterPathName,const FName & ObjectName)
```

AST · строки 115–133

```
117 Объявляет — FName ObjectDisplayName;
120 Объявляет — FString ObjectOwnerName = FPackageName::ObjectPathToObjectName(OuterPathName);
121 Если (ObjectOwnerName.Len() && ObjectOwnerName != TEXT("PersistentLevel"))
124   Записывает в ObjectDisplayName значение *(ObjectOwnerName + TEXT(".") + ObjectName.ToString())
126 Иначе
129   Записывает в ObjectDisplayName значение ObjectName
132 Возвращает ObjectDisplayName
```

<a id="sym-146173"></a>

## ActivitySummaryUtil::GetObjectDisplayName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 135 · function

```
FName ActivitySummaryUtil::GetObjectDisplayName(const FString & ObjectPathName)
```

AST · строки 135–146

```
137 Объявляет — const FString ObjectName = FPackageName::ObjectPathToObjectName(ObjectPathName);
138 Если (!ObjectName.Len() || ObjectName == ObjectPathName)
141   Возвращает *ObjectPathName
144 Объявляет — const FString OuterPathName = ObjectPathName.LeftChop(ObjectName.Len() + 1);
145 Возвращает GetObjectDisplayName(OuterPathName, *ObjectName)
```

<a id="sym-146174"></a>

## FConcertSyncActivitySummary::ToDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 151 · function

```
FText FConcertSyncActivitySummary::ToDisplayText(const FText InUserDisplayName,const bool InUseRichText) const
```

AST · строки 151–156

```
153 Возвращает InUserDisplayName.IsEmpty() ? CreateDisplayText(InUseRichText) : CreateDisplayTextForUser(InUserDisplayName, InUseRichText)
```

<a id="sym-146175"></a>

## FConcertSyncActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 158 · function

```
FText FConcertSyncActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

Возвращает результат LOCTEXT с аргументами "CreateDisplayText_NotImplemented", "CreateDisplayText not implemented!". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LOCTEXT("CreateDisplayText_NotImplemented", "CreateDisplayText not implemented!")
```

<a id="sym-146176"></a>

## FConcertSyncActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 163 · function

```
FText FConcertSyncActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

Возвращает результат CreateDisplayText с аргументами InUseRichText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает CreateDisplayText(InUseRichText)
```

<a id="sym-146177"></a>

## FConcertSyncConnectionActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 169 · function

```
FConcertSyncConnectionActivitySummary FConcertSyncConnectionActivitySummary::CreateSummaryForEvent(const FConcertSyncConnectionEvent & InEvent)
```

AST · строки 169–174

```
171 Объявляет — FConcertSyncConnectionActivitySummary ActivitySummary;
172 Записывает в ActivitySummary.ConnectionEventType значение InEvent.ConnectionEventType
173 Возвращает ActivitySummary
```

<a id="sym-146178"></a>

## FConcertSyncConnectionActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 176 · function

```
FText FConcertSyncConnectionActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

AST · строки 176–192

```
178 Объявляет — FText FormatPattern;
179 Выбор ветви — switch (ConnectionEventType)
181   Ветка EConcertSyncConnectionEventType::Connected
182     Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Connection_Connected", "Joined the session.")
183     Выходит из ближайшего цикла или switch — break;
184   Ветка EConcertSyncConnectionEventType::Disconnected
185     Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Connection_Disconnected", "Left the session.")
186     Выходит из ближайшего цикла или switch — break;
187   Ветка default
188     Вызывает checkf(false, TEXT("Unhandled EConcertSyncConnectionEventType in FConcertSyncConnectionActivitySummary!"))
189     Выходит из ближайшего цикла или switch — break;
191 Возвращает FormatPattern
```

<a id="sym-146179"></a>

## FConcertSyncConnectionActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 194 · function

```
FText FConcertSyncConnectionActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

AST · строки 194–213

```
196 Объявляет — FText FormatPattern;
197 Выбор ветви — switch (ConnectionEventType)
199   Ветка EConcertSyncConnectionEventType::Connected
200     Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Connection_Connected", "{UserName} joined the session.")
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EConcertSyncConnectionEventType::Disconnected
203     Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Connection_Disconnected", "{UserName} left the session.")
204     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Вызывает checkf(false, TEXT("Unhandled EConcertSyncConnectionEventType in FConcertSyncConnectionActivitySummary!"))
207     Выходит из ближайшего цикла или switch — break;
210 Объявляет — FFormatNamedArguments Arguments;
211 Вызывает Arguments.Add(TEXT("UserName"), ActivitySummaryUtil::ToRichTextBold(InUserDisplayName, InUseRichText))
212 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146180"></a>

## FConcertSyncLockActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 215 · function

```
FConcertSyncLockActivitySummary FConcertSyncLockActivitySummary::CreateSummaryForEvent(const FConcertSyncLockEvent & InEvent)
```

AST · строки 215–225

```
217 Объявляет — const FString ResourceNameStr = InEvent.ResourceNames.Num() > 0 ? InEvent.ResourceNames[0].ToString() : FString();
219 Объявляет — FConcertSyncLockActivitySummary ActivitySummary;
220 Записывает в ActivitySummary.LockEventType значение InEvent.LockEventType
221 Записывает в ActivitySummary.PrimaryResourceName значение ActivitySummaryUtil::GetObjectDisplayName(ResourceNameStr)
222 Записывает в ActivitySummary.PrimaryPackageName значение *FPackageName::ObjectPathToPackageName(ResourceNameStr)
223 Записывает в ActivitySummary.NumResources значение InEvent.ResourceNames.Num()
224 Возвращает ActivitySummary
```

<a id="sym-146181"></a>

## FConcertSyncLockActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 227 · function

```
FText FConcertSyncLockActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

AST · строки 227–276

```
229 Объявляет — const bool bHasPackage = !PrimaryPackageName.IsNone() && PrimaryResourceName != PrimaryPackageName;
231 Объявляет — FText FormatPattern;
232 Если (NumResources == 1)
234   Выбор ветви — switch (LockEventType)
236     Ветка EConcertSyncLockEventType::Locked
237       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayText_Lock_LockedOneWithPackage", "Locked {PrimaryResourceName} in {PrimaryPackageName}.") : LOCTEXT("CreateDisplayText_Lock_LockedOne", "Locked {PrimaryResourceName}.")
240       Выходит из ближайшего цикла или switch — break;
241     Ветка EConcertSyncLockEventType::Unlocked
242       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayText_Lock_UnlockedOneWithPackage", "Unlocked {PrimaryResourceName} in {PrimaryPackageName}.") : LOCTEXT("CreateDisplayText_Lock_UnlockedOne", "Unlocked {PrimaryResourceName}.")
245       Выходит из ближайшего цикла или switch — break;
246     Ветка default
247       Вызывает checkf(false, TEXT("Unhandled EConcertSyncLockEventType in FConcertSyncLockActivitySummary!"))
248       Выходит из ближайшего цикла или switch — break;
251 Иначе
253   Выбор ветви — switch (LockEventType)
255     Ветка EConcertSyncLockEventType::Locked
256       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayText_Lock_LockedManyWithPackage", "Locked {PrimaryResourceName} in {PrimaryPackageName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).") : LOCTEXT("CreateDisplayText_Lock_LockedMany", "Locked {PrimaryResourceName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).")
259       Выходит из ближайшего цикла или switch — break;
260     Ветка EConcertSyncLockEventType::Unlocked
261       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayText_Lock_UnlockedManyWithPackage", "Unlocked {PrimaryResourceName} in {PrimaryPackageName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).") : LOCTEXT("CreateDisplayText_Lock_UnlockedMany", "Unlocked {PrimaryResourceName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).")
264       Выходит из ближайшего цикла или switch — break;
265     Ветка default
266       Вызывает checkf(false, TEXT("Unhandled EConcertSyncLockEventType in FConcertSyncLockActivitySummary!"))
267       Выходит из ближайшего цикла или switch — break;
271 Объявляет — FFormatNamedArguments Arguments;
272 Вызывает Arguments.Add(TEXT("PrimaryResourceName"), ActivitySummaryUtil::ToRichTextBold(PrimaryResourceName, InUseRichText))
273 Вызывает Arguments.Add(TEXT("PrimaryPackageName"), ActivitySummaryUtil::ToRichTextBold(PrimaryPackageName, InUseRichText))
274 Вызывает Arguments.Add(TEXT("NumOtherResources"), NumResources - 1)
275 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146182"></a>

## FConcertSyncLockActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 278 · function

```
FText FConcertSyncLockActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

AST · строки 278–328

```
280 Объявляет — const bool bHasPackage = !PrimaryPackageName.IsNone() && PrimaryResourceName != PrimaryPackageName;
282 Объявляет — FText FormatPattern;
283 Если (NumResources == 1)
285   Выбор ветви — switch (LockEventType)
287     Ветка EConcertSyncLockEventType::Locked
288       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayTextForUser_Lock_LockedOneWithPackage", "{UserName} locked {PrimaryResourceName} in {PrimaryPackageName}.") : LOCTEXT("CreateDisplayTextForUser_Lock_LockedOne", "{UserName} locked {PrimaryResourceName}.")
291       Выходит из ближайшего цикла или switch — break;
292     Ветка EConcertSyncLockEventType::Unlocked
293       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayTextForUser_Lock_UnlockedOneWithPackage", "{UserName} unlocked {PrimaryResourceName} in {PrimaryPackageName}.") : LOCTEXT("CreateDisplayTextForUser_Lock_UnlockedOne", "{UserName} unlocked {PrimaryResourceName}.")
296       Выходит из ближайшего цикла или switch — break;
297     Ветка default
298       Вызывает checkf(false, TEXT("Unhandled EConcertSyncLockEventType in FConcertSyncLockActivitySummary!"))
299       Выходит из ближайшего цикла или switch — break;
302 Иначе
304   Выбор ветви — switch (LockEventType)
306     Ветка EConcertSyncLockEventType::Locked
307       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayTextForUser_Lock_LockedManyWithPackage", "{UserName} locked {PrimaryResourceName} in {PrimaryPackageName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).") : LOCTEXT("CreateDisplayTextForUser_Lock_LockedMany", "{UserName} locked {PrimaryResourceName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).")
310       Выходит из ближайшего цикла или switch — break;
311     Ветка EConcertSyncLockEventType::Unlocked
312       Записывает в FormatPattern значение bHasPackage ? LOCTEXT("CreateDisplayTextForUser_Lock_UnlockedManyWithPackage", "{UserName} unlocked {PrimaryResourceName} in {PrimaryPackageName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).") : LOCTEXT("CreateDisplayTextForUser_Lock_UnlockedMany", "{UserName} unlocked {PrimaryResourceName}, plus {NumOtherResources} other {NumOtherResources}|plural(one=resource,other=resources).")
315       Выходит из ближайшего цикла или switch — break;
316     Ветка default
317       Вызывает checkf(false, TEXT("Unhandled EConcertSyncLockEventType in FConcertSyncLockActivitySummary!"))
318       Выходит из ближайшего цикла или switch — break;
322 Объявляет — FFormatNamedArguments Arguments;
323 Вызывает Arguments.Add(TEXT("UserName"), ActivitySummaryUtil::ToRichTextBold(InUserDisplayName, InUseRichText))
324 Вызывает Arguments.Add(TEXT("PrimaryResourceName"), ActivitySummaryUtil::ToRichTextBold(PrimaryResourceName, InUseRichText))
325 Вызывает Arguments.Add(TEXT("PrimaryPackageName"), ActivitySummaryUtil::ToRichTextBold(PrimaryPackageName, InUseRichText))
326 Вызывает Arguments.Add(TEXT("NumOtherResources"), NumResources - 1)
327 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146183"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 331 · function

```
FConcertSyncTransactionActivitySummary FConcertSyncTransactionActivitySummary::CreateSummaryForEvent(const FConcertSyncTransactionEvent & InEvent)
```

AST · строки 331–634

```
333 Объявляет — auto FillActivitySummary = [&InEvent](const EConcertSyncTransactionActivitySummaryType InTransactionSummaryType, const FName InPrimaryObjectName, const FName InPrimaryPackageName, const FName InNewObjectName, const int32 InNumActions, FConcertSyncTransactionActivitySummary& OutActivitySummary) { OutActivitySummary.TransactionSummaryType = InTransactionSummaryType; OutActivitySummary.TransactionTitle = InEvent.Transaction.Title; OutActivitySummary.PrimaryObjectName = InPrimaryObjectName; OutActivitySummary.PrimaryPackageName = InPrimaryPackageName; OutActivitySummary.NewObjectName = InNewObjectName; OutActivitySummary.NumActions = InNumActions; };
343 Объявляет — auto CalculateActivitySummary = [&InEvent, &FillActivitySummary](FConcertSyncTransactionActivitySummary& OutActivitySummary) { // The algorithm extracts the main stories from a transaction. Usually, the interesting parts of a transaction is when something are created, renamed, // deleted or modified. Multiple objects can be changed in the same transaction. While the algorithm below is good enough, it may not be perfect. Transactions // recorded for different type of objects have different exported object patterns and the algorithm relies on pattern to extract the most accurate stories. // This string is reused many times in the algorithm below. static const FString PersistentLevel(TEXT("PersistentLevel")); static const FName PersistentLevelFName(*PersistentLevel); // DEBUG: Uncomment to delimit the logs for this execution of the function. //UE_LOGF(LogConcert, Display, "==============================BEGIN TRANSACTION==============================="); // Keeps objects of interest. TArray<TPair<FString, const FConcertExportedObject*>> PotentialObjects; // Find objects that can be used to generate the story, eliminating those knowns to be irrelevant. for (const FConcertExportedObject& Object : InEvent.Transaction.ExportedObjects) { // DEBUG: Uncomment to see exported objects to debug when a transaction doesn't produce the expected story.
			//ActivitySummaryUtil::DebugPrintExportedObject(Object);

			if (Object.ObjectId.ObjectName == PersistentLevelFName)
			{
				continue; // Ignore changes on the 'PersistentLevel' itself because we want to tell how it changed instead.
			}
			else if (Object.ObjectId.ObjectClassPathName == TEXT("/Script/Engine.Model"))
			{
				continue; // Ignore changes to "Engine.Model" class of objects. From observation, it seems they never carry an interesting story by themselves. (Could be false in the future)
			}
			else if (!Object.ObjectData.NewOuterPathName.IsNone()) // Owner name changed?
			{
				// Happens when an object is renamed and a sub-component outer pathname is updated to reflect its owner new name.
				// This is a 'by product' effect of renaming an object. Top story will be the top object being renamed.
				continue;
			}
			else if (!Object.ObjectData.NewName.IsNone() && !Object.ObjectData.bAllowCreate) // Something was renamed, but not as part of the creation. (Some objects (ex: 'Cube') get renamed on creation)
			{
				// This transaction is a rename of an object.
				FString ObjectOuterPathname = Object.ObjectId.ObjectOuterPathName.ToString();
				FName PackageName(*FPackageName::ObjectPathToPackageName(ObjectOuterPathname));
				FName OldObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, Object.ObjectId.ObjectName);
				FName NewObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, Object.ObjectData.NewName);
				FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Renamed, OldObjectDisplayName, PackageName, NewObjectDisplayName, 1, OutActivitySummary);

				// Assuming it is not possible to get a 'rename' with other kind of transactions (delete, create, transform, etc), everything else in the transaction is not interesting or
				// linked to the object rename. Since we captured the story of the transaction and we don't expect to find any other, return. return; } // Some objects, for example the basic Cube, gets renamed on creation from a generic name like 'StaticMeshActor_1" to a more specific name like 'Cube_1".
			FName ObjectName = Object.ObjectData.NewName.IsNone() ? Object.ObjectId.ObjectName : Object.ObjectData.NewName;

			// Keep the selected object with 'pathname-like' name, analog to a file pathname, so that objects with the same outer get different 'pathname'. (Ex. /Game/Map.Map:PersistentLevel.Cube1, /Game/Map.Map:PersistentLevel.Sphere1)
			PotentialObjects.Emplace(Object.ObjectId.ObjectOuterPathName.ToString() + TEXT(".") + ObjectName.ToString(), &Object);
		}

		// Build object hierarchies, putting sub-object after their top level object. (ex: /Game/Map.Map:PersistentLevel.Cube1, /Game/Map.Map:PersistentLevel.Cube1.Audio, /Game/Map.Map:PersistentLevel.Cube1.StaticMesh, /Game/Map.Map:PersistentLevel.Sphere1, ...)
		PotentialObjects.Sort([](const TPair<FString, const FConcertExportedObject*>& Lhs, const TPair<FString, const FConcertExportedObject*>& Rhs) { return Lhs.Key < Rhs.Key; });

		// DEBUG: Print the potential objects once sorted.
		//ActivitySummaryUtil::DebugPrintExportedObjects(TEXT("Potential"), PotentialObjects);

		// Contains the object selected to generate a story. (Retaining sort order of PotentialObjects)
		TArray<TPair<const FString*, const FConcertExportedObject*>> DeletedObjects;
		TArray<TPair<const FString*, const FConcertExportedObject*>> CreatedObjects;
		TArray<TPair<const FString*, const FConcertExportedObject*>> ModifiedObjects;

		// Classify the objects by type of transaction.
		for (const TPair<FString, const FConcertExportedObject*>& PotentialPair : PotentialObjects)
		{
			if (PotentialPair.Value->ObjectData.bIsPendingKill) // Something was deleted?
			{
				DeletedObjects.Emplace(&PotentialPair.Key, PotentialPair.Value);
			}
			else if (PotentialPair.Value->ObjectData.bAllowCreate) // Something was created?
			{
				CreatedObjects.Emplace(&PotentialPair.Key, PotentialPair.Value);
			}
			else // Something was modified.
			{
				static const FString EngineTransient(TEXT("/Engine/Transient"));
				// If the modified object is the 'Level' itself, ignore it, we are more interested to say how it was modified.
				FString OuterPathname(PotentialPair.Value->ObjectId.ObjectOuterPathName.ToString());
				if (OuterPathname != EngineTransient && OuterPathname == FPackageName::ObjectPathToPackageName(OuterPathname))
				{
					continue; // Ex. /Game/Map == /Game/Map -> Skip
				}

				ModifiedObjects.Emplace(&PotentialPair.Key, PotentialPair.Value);
			}
		}

		// DEBUG: Print the classified objects.
		//ActivitySummaryUtil::DebugPrintExportedObjects(TEXT("Deleted"), DeletedObjects);
		//ActivitySummaryUtil::DebugPrintExportedObjects(TEXT("Created"), CreatedObjects);
		//ActivitySummaryUtil::DebugPrintExportedObjects(TEXT("Modified"), ModifiedObjects);

		// Contains selected objects to generate stories.
		TArray<TPair<const FString*, const FConcertExportedObject*>> StoryObjects;

		// This flag is set to true when a 'create' or 'delete' story is going to be published. In this case, all modified objects are assumed to be the sub-product of the 'create' or delete' story.
		bool bIgnoreModifiedObjects = false;

		// This is a special case -> See doc where used.
		auto ShouldIgnorePolyCreation = [](const TArray<TPair<const FString*, const FConcertExportedObject*>>& Objects) -> bool
		{
			for (const TPair<const FString*, const FConcertExportedObject*>& ObjectPair : Objects)
			{
				// If a 'geometry' like 'Linear Stair', 'Spiral Stair' is modified or deleted, one of the deleted/modified object will be a BrushComponent.
				if (ObjectPair.Value->ObjectId.ObjectClassPathName.ToString() == TEXT("/Script/Engine.BrushComponent"))
				{
					return true;
				}
			}
			return false;
		};

		if (DeletedObjects.Num()) // Object(s) were deleted.
		{
			const FString* TopLevelObjectPathname = nullptr;
			for (const TPair<const FString*, const FConcertExportedObject*>& PathnameObjectPair : DeletedObjects)
			{
				// Just keep top-level objects. Ignore sub-components of the top-level object.
				if (TopLevelObjectPathname == nullptr || !PathnameObjectPair.Key->StartsWith(*TopLevelObjectPathname)) // A sub-object pathname contains the parent pathname as prefix. (Like a file system)
				{
					TopLevelObjectPathname = PathnameObjectPair.Key;
					StoryObjects.Emplace(PathnameObjectPair);
					bIgnoreModifiedObjects = true; // All modified objects are assumed to be the sub-product of the 'delete'.
				}
			}
		}

		if (CreatedObjects.Num()) // Object(s) were created. (Note that converting an actor from one type to another use a delete/create sequence in the same transaction)
		{
			const FString* TopLevelObjectPathname = nullptr;
			for (const TPair<const FString*, const FConcertExportedObject*>& CreatedPair : CreatedObjects)
			{
				// Special case: Modifying or deleting a geometries like 'Linear Stair', 'Spiral Stair', 'Cone', 'Sphere', etc. creates a 'Polys' in the persistent level
				// as a side effect. Detect this case to ignore its creation and avoid creating an activity for it as the main story is the modification of the geometry.
				if (CreatedPair.Value->ObjectId.ObjectClassPathName.ToString() == TEXT("/Script/Engine.Polys"))
				{
					if (ShouldIgnorePolyCreation(ModifiedObjects) || ShouldIgnorePolyCreation(DeletedObjects))
					{
						continue;
					}
				}

				// Just keep top-level objects. Ignore sub-components of the top-level object.
				if (TopLevelObjectPathname == nullptr || !CreatedPair.Key->StartsWith(*TopLevelObjectPathname)) // A sub-object pathname contains the parent pathname as prefix. (Like a file system)
				{
					TopLevelObjectPathname = CreatedPair.Key;
					StoryObjects.Emplace(CreatedPair);
					bIgnoreModifiedObjects = true; // All modified objects are assumed to be the sub-product of the 'create'.
				}
			}
		}

		// If nothing was deleted or created, then something was modified.
		if (!bIgnoreModifiedObjects && ModifiedObjects.Num() > 0)
		{
			TArray<TPair<const FString*, const FConcertExportedObject*>> StandaloneObjects;

			// This function processes a set of object representing a hierarchy and determines which object should be used for a story and which for which the decision has to be postponed later.
			auto ProcessHierarchyGroup = [&StandaloneObjects, &StoryObjects](const TArray<TPair<const FString*, const FConcertExportedObject*>>& ObjectGroup)
			{
				if (ObjectGroup.Num() == 1) // The group only contains a potential top level. (No children)
				{
					StandaloneObjects.Emplace(ObjectGroup[0]); // Not clear yet the role of this object, need further analysis to decide. Keep it for later.
				}
				else if (ObjectGroup.Num() == 2) // The group contains a top level object + 1 sub-object
				{
					StoryObjects.Emplace(ObjectGroup[1]); // Keep the sub-object to display 'object.subObject was modified'.
				}
				else // The group contains a top level object + few sub-objects (more than 1)
				{
					StoryObjects.Emplace(ObjectGroup[0]); // Keep the top level object to display 'object was modified'.
				}
			};

			// Find object hierarchies. ex: /Game/Map.Map:PersistentLevel.Cube1, /Game/Map.Map:PersistentLevel.Cube1.Audio, /Game/Map.Map:PersistentLevel.Cube1.StaticMesh
			TArray<TPair<const FString*, const FConcertExportedObject*>> ObjectHierarchyGroup;
			for (const TPair<const FString*, const FConcertExportedObject*>& ModifiedPair : ModifiedObjects) // ModifiedObjects retained the sort order of PotentialObjects
			{
				if (ObjectHierarchyGroup.Num() == 0 || ModifiedPair.Key->StartsWith(*ObjectHierarchyGroup[0].Key)) // A top level object or a sub-object.
				{
					ObjectHierarchyGroup.Emplace(ModifiedPair);
				}
				else // End of the group, a new top level object was discovered.
				{
					ProcessHierarchyGroup(ObjectHierarchyGroup);

					// Start a new group with the new top level object.
					ObjectHierarchyGroup.Reset();
					ObjectHierarchyGroup.Add(ModifiedPair);
				}
			}

			// Ensure to deal with any left-over objects.
			if (ObjectHierarchyGroup.Num())
			{
				ProcessHierarchyGroup(ObjectHierarchyGroup);
			}

			// This function tries to select which sub-object name should be displayed in the story amongst a set of objects that are considered 'siblings' or at least
			// doesn't have a clear 'parent-children' relationship between themselves.
			auto SelectModifiedComponent = [](const TArray<TPair<const FString*, const FConcertExportedObject*>>& RelatedObjects)
			{
				// When multiple objects are related (part of the same object), try selecting the best sub-object for the story.
				for (const TPair<const FString*, const FConcertExportedObject*>& OwnerPair : RelatedObjects)
				{
					if (OwnerPair.Value->PropertyDatas.Num()) // Has property modified?
					{
						return OwnerPair; // This is a heuristic. Usually, if we have a modified properties, this is the interesting component.
					}
				}
				return RelatedObjects[0]; // Default: return the first.
			};

			// DEBUG: Print the remaining objects to process.
			//ActivitySummaryUtil::DebugPrintExportedObjects(TEXT("Standalone"), StandaloneObjects);

			// Walk the remaining objects, trying to find if they are related such as siblings.
			// Ex: /Game/Map.Map:PersistentLevel.LinearStairBrush_0.BrushComponent0, /Game/Map.Map:PersistentLevel.LinearStairBrush_0.LinearStairBuilder_0, /Game/New.New:PersistentLevel.LinearStairBrush_0.Model_0.Polys_0
			TArray<TPair<const FString*, const FConcertExportedObject*>> RelatedObjectGroup;
			for (const TPair<const FString*, const FConcertExportedObject*>& ModifiedPair : StandaloneObjects)
			{
				// Group related objects together if some relation can be found between them.
				if (RelatedObjectGroup.Num() == 0 ||
					FPackageName::ObjectPathToSubObjectPath(ModifiedPair.Value->ObjectId.ObjectOuterPathName.ToString()).StartsWith(FPackageName::ObjectPathToSubObjectPath(RelatedObjectGroup[0].Value->ObjectId.ObjectOuterPathName.ToString())))
				{
					RelatedObjectGroup.Emplace(ModifiedPair);
				}
				else if (RelatedObjectGroup.Num() == 1) // End of the group, the object is unrelated to others.
				{
					StoryObjects.Emplace(RelatedObjectGroup[0]); // Produce a story for object.
					RelatedObjectGroup[0] = ModifiedPair;
				}
				else // End of the group, multiple objects are related to each other, but not in a clear parent-child relationship.
				{
					// When multiple sub-objects have the same owner, try selecting the best one for the story.
					StoryObjects.Emplace(SelectModifiedComponent(RelatedObjectGroup));

					// Start a new group.
					RelatedObjectGroup.Reset();
					RelatedObjectGroup.Emplace(ModifiedPair);
				}
			}

			if (RelatedObjectGroup.Num()) // Ensure to deal with any left-over objects.
			{
				StoryObjects.Emplace(SelectModifiedComponent(RelatedObjectGroup));
			}
		}

		// DEBUG: Print the objects selected to create stories.
		//ActivitySummaryUtil::DebugPrintExportedObjects(TEXT("Stories"), StoryObjects);

		// Publish the primary story from the selected objects.
		if (StoryObjects.Num() > 0)
		{
			const TPair<const FString*, const FConcertExportedObject*>& StoryPair = StoryObjects[0];

			FString ObjectOuterPathname = StoryPair.Value->ObjectId.ObjectOuterPathName.ToString();
			FName PackageName(*FPackageName::ObjectPathToPackageName(ObjectOuterPathname));

			if (StoryPair.Value->ObjectData.bIsPendingKill) // Something was deleted?
			{
				FName ObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, StoryPair.Value->ObjectId.ObjectName);
				FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Deleted, ObjectDisplayName, PackageName, FName(), StoryObjects.Num(), OutActivitySummary);
			}
			else if (StoryPair.Value->ObjectData.bAllowCreate) // Something was created.
			{
				FName ObjectName = StoryPair.Value->ObjectData.NewName.IsNone() ? StoryPair.Value->ObjectId.ObjectName : StoryPair.Value->ObjectData.NewName;
				FName ObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, ObjectName);
				FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Added, ObjectDisplayName, PackageName, FName(), StoryObjects.Num(), OutActivitySummary);
			}
			else // Something was modified.
			{
				FName ObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, StoryPair.Value->ObjectId.ObjectName);
				FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Updated, ObjectDisplayName, PackageName, FName(), StoryObjects.Num(), OutActivitySummary);
			}
		}

		// DEBUG: Uncomment to delimit the logs for this execution of the function.
		//UE_LOGF(LogConcert, Display, "===============================END TRANSACTION================================"); };
631 Объявляет — FConcertSyncTransactionActivitySummary ActivitySummary;
632 Вызывает CalculateActivitySummary(ActivitySummary)
633 Возвращает ActivitySummary
```

<a id="sym-146184"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 334 · function

```
FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0102(const EConcertSyncTransactionActivitySummaryType InTransactionSummaryType, const FName InPrimaryObjectName, const FName InPrimaryPackageName, const FName InNewObjectName, const int32 InNumActions, FConcertSyncTransactionActivitySummary& OutActivitySummary)
```

Лямбда AST · строки 334–341

```
333 Захват лямбды — [&InEvent]
335 Записывает в OutActivitySummary.TransactionSummaryType значение InTransactionSummaryType
336 Записывает в OutActivitySummary.TransactionTitle значение InEvent.Transaction.Title
337 Записывает в OutActivitySummary.PrimaryObjectName значение InPrimaryObjectName
338 Записывает в OutActivitySummary.PrimaryPackageName значение InPrimaryPackageName
339 Записывает в OutActivitySummary.NewObjectName значение InNewObjectName
340 Записывает в OutActivitySummary.NumActions значение InNumActions
```

<a id="sym-146185"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 344 · function

```
FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202(FConcertSyncTransactionActivitySummary& OutActivitySummary)
```

Лямбда AST · строки 344–629

```
343 Захват лямбды — [&InEvent, &FillActivitySummary]
350 Объявляет — static const FString PersistentLevel(TEXT("PersistentLevel"));
351 Объявляет — static const FName PersistentLevelFName(*PersistentLevel);
357 Объявляет — TArray<TPair<FString, const FConcertExportedObject*>> PotentialObjects;
360 Перебор — for (const FConcertExportedObject& Object : InEvent.Transaction.ExportedObjects)
365   Если (Object.ObjectId.ObjectName == PersistentLevelFName)
367     Переходит к следующей итерации — continue;
369   Иначе
369     Если (Object.ObjectId.ObjectClassPathName == TEXT("/Script/Engine.Model"))
371       Переходит к следующей итерации — continue;
373     Иначе
373       Если (!Object.ObjectData.NewOuterPathName.IsNone())
377         Переходит к следующей итерации — continue;
379       Иначе
379         Если (!Object.ObjectData.NewName.IsNone() && !Object.ObjectData.bAllowCreate)
382           Объявляет — FString ObjectOuterPathname = Object.ObjectId.ObjectOuterPathName.ToString();
383           Объявляет — FName PackageName(*FPackageName::ObjectPathToPackageName(ObjectOuterPathname));
384           Объявляет — FName OldObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, Object.ObjectId.ObjectName);
385           Объявляет — FName NewObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, Object.ObjectData.NewName);
386           Вызывает FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Renamed, OldObjectDisplayName, PackageName, NewObjectDisplayName, 1, OutActivitySummary)
390           Завершает вызов без значения
394   Объявляет — FName ObjectName = Object.ObjectData.NewName.IsNone() ? Object.ObjectId.ObjectName : Object.ObjectData.NewName;
397   Вызывает PotentialObjects.Emplace(Object.ObjectId.ObjectOuterPathName.ToString() + TEXT(".") + ObjectName.ToString(), &Object)
401 Вызывает PotentialObjects.Sort([](const TPair<FString, const FConcertExportedObject*>& Lhs, const TPair<FString, const FConcertExportedObject*>& Rhs) { return Lhs.Key < Rhs.Key; })
407 Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> DeletedObjects;
408 Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> CreatedObjects;
409 Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> ModifiedObjects;
412 Перебор — for (const TPair<FString, const FConcertExportedObject*>& PotentialPair : PotentialObjects)
414   Если (PotentialPair.Value->ObjectData.bIsPendingKill)
416     Вызывает DeletedObjects.Emplace(&PotentialPair.Key, PotentialPair.Value)
418   Иначе
418     Если (PotentialPair.Value->ObjectData.bAllowCreate)
420       Вызывает CreatedObjects.Emplace(&PotentialPair.Key, PotentialPair.Value)
422     Иначе
424       Объявляет — static const FString EngineTransient(TEXT("/Engine/Transient"));
426       Объявляет — FString OuterPathname(PotentialPair.Value->ObjectId.ObjectOuterPathName.ToString());
427       Если (OuterPathname != EngineTransient && OuterPathname == FPackageName::ObjectPathToPackageName(OuterPathname))
429         Переходит к следующей итерации — continue;
432       Вызывает ModifiedObjects.Emplace(&PotentialPair.Key, PotentialPair.Value)
442 Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> StoryObjects;
445 Объявляет — bool bIgnoreModifiedObjects = false;
448 Объявляет — auto ShouldIgnorePolyCreation = [](const TArray<TPair<const FString*, const FConcertExportedObject*>>& Objects) -> bool { for (const TPair<const FString*, const FConcertExportedObject*>& ObjectPair : Objects) { // If a 'geometry' like 'Linear Stair', 'Spiral Stair' is modified or deleted, one of the deleted/modified object will be a BrushComponent. if (ObjectPair.Value->ObjectId.ObjectClassPathName.ToString() == TEXT("/Script/Engine.BrushComponent")) { return true; } } return false; };
461 Если (DeletedObjects.Num())
463   Объявляет — const FString* TopLevelObjectPathname = nullptr;
464   Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& PathnameObjectPair : DeletedObjects)
467     Если (TopLevelObjectPathname == nullptr || !PathnameObjectPair.Key->StartsWith(*TopLevelObjectPathname))
469       Записывает в TopLevelObjectPathname значение PathnameObjectPair.Key
470       Вызывает StoryObjects.Emplace(PathnameObjectPair)
471       Записывает в bIgnoreModifiedObjects значение true
476 Если (CreatedObjects.Num())
478   Объявляет — const FString* TopLevelObjectPathname = nullptr;
479   Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& CreatedPair : CreatedObjects)
483     Если (CreatedPair.Value->ObjectId.ObjectClassPathName.ToString() == TEXT("/Script/Engine.Polys"))
485       Если (ShouldIgnorePolyCreation(ModifiedObjects) || ShouldIgnorePolyCreation(DeletedObjects))
487         Переходит к следующей итерации — continue;
492     Если (TopLevelObjectPathname == nullptr || !CreatedPair.Key->StartsWith(*TopLevelObjectPathname))
494       Записывает в TopLevelObjectPathname значение CreatedPair.Key
495       Вызывает StoryObjects.Emplace(CreatedPair)
496       Записывает в bIgnoreModifiedObjects значение true
502 Если (!bIgnoreModifiedObjects && ModifiedObjects.Num() > 0)
504   Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> StandaloneObjects;
507   Объявляет — auto ProcessHierarchyGroup = [&StandaloneObjects, &StoryObjects](const TArray<TPair<const FString*, const FConcertExportedObject*>>& ObjectGroup) { if (ObjectGroup.Num() == 1) // The group only contains a potential top level. (No children) { StandaloneObjects.Emplace(ObjectGroup[0]); // Not clear yet the role of this object, need further analysis to decide. Keep it for later. } else if (ObjectGroup.Num() == 2) // The group contains a top level object + 1 sub-object { StoryObjects.Emplace(ObjectGroup[1]); // Keep the sub-object to display 'object.subObject was modified'. } else // The group contains a top level object + few sub-objects (more than 1) { StoryObjects.Emplace(ObjectGroup[0]); // Keep the top level object to display 'object was modified'. } };
524   Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> ObjectHierarchyGroup;
525   Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& ModifiedPair : ModifiedObjects) // ModifiedObjects retained the sort order of PotentialObjects
527     Если (ObjectHierarchyGroup.Num() == 0 || ModifiedPair.Key->StartsWith(*ObjectHierarchyGroup[0].Key))
529       Вызывает ObjectHierarchyGroup.Emplace(ModifiedPair)
531     Иначе
533       Вызывает ProcessHierarchyGroup(ObjectHierarchyGroup)
536       Вызывает ObjectHierarchyGroup.Reset()
537       Вызывает ObjectHierarchyGroup.Add(ModifiedPair)
542   Если (ObjectHierarchyGroup.Num())
544     Вызывает ProcessHierarchyGroup(ObjectHierarchyGroup)
549   Объявляет — auto SelectModifiedComponent = [](const TArray<TPair<const FString*, const FConcertExportedObject*>>& RelatedObjects) { // When multiple objects are related (part of the same object), try selecting the best sub-object for the story. for (const TPair<const FString*, const FConcertExportedObject*>& OwnerPair : RelatedObjects) { if (OwnerPair.Value->PropertyDatas.Num()) // Has property modified? { return OwnerPair; // This is a heuristic. Usually, if we have a modified properties, this is the interesting component. } } return RelatedObjects[0]; // Default: return the first. };
567   Объявляет — TArray<TPair<const FString*, const FConcertExportedObject*>> RelatedObjectGroup;
568   Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& ModifiedPair : StandaloneObjects)
571     Если (RelatedObjectGroup.Num() == 0 || FPackageName::ObjectPathToSubObjectPath(ModifiedPair.Value->ObjectId.ObjectOuterPathName.ToString()).StartsWith(FPackageName::ObjectPathToSubObjectPath(RelatedObjectGroup[0].Value->ObjectId.ObjectOuterPathName.ToString())))
574       Вызывает RelatedObjectGroup.Emplace(ModifiedPair)
576     Иначе
576       Если (RelatedObjectGroup.Num() == 1)
578         Вызывает StoryObjects.Emplace(RelatedObjectGroup[0])
579         Записывает в RelatedObjectGroup[0] значение ModifiedPair
581       Иначе
584         Вызывает StoryObjects.Emplace(SelectModifiedComponent(RelatedObjectGroup))
587         Вызывает RelatedObjectGroup.Reset()
588         Вызывает RelatedObjectGroup.Emplace(ModifiedPair)
592   Если (RelatedObjectGroup.Num())
594     Вызывает StoryObjects.Emplace(SelectModifiedComponent(RelatedObjectGroup))
602 Если (StoryObjects.Num() > 0)
604   Объявляет — const TPair<const FString*, const FConcertExportedObject*>& StoryPair = StoryObjects[0];
606   Объявляет — FString ObjectOuterPathname = StoryPair.Value->ObjectId.ObjectOuterPathName.ToString();
607   Объявляет — FName PackageName(*FPackageName::ObjectPathToPackageName(ObjectOuterPathname));
609   Если (StoryPair.Value->ObjectData.bIsPendingKill)
611     Объявляет — FName ObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, StoryPair.Value->ObjectId.ObjectName);
612     Вызывает FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Deleted, ObjectDisplayName, PackageName, FName(), StoryObjects.Num(), OutActivitySummary)
614   Иначе
614     Если (StoryPair.Value->ObjectData.bAllowCreate)
616       Объявляет — FName ObjectName = StoryPair.Value->ObjectData.NewName.IsNone() ? StoryPair.Value->ObjectId.ObjectName : StoryPair.Value->ObjectData.NewName;
617       Объявляет — FName ObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, ObjectName);
618       Вызывает FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Added, ObjectDisplayName, PackageName, FName(), StoryObjects.Num(), OutActivitySummary)
620     Иначе
622       Объявляет — FName ObjectDisplayName = ActivitySummaryUtil::GetObjectDisplayName(ObjectOuterPathname, StoryPair.Value->ObjectId.ObjectName);
623       Вызывает FillActivitySummary(EConcertSyncTransactionActivitySummaryType::Updated, ObjectDisplayName, PackageName, FName(), StoryObjects.Num(), OutActivitySummary)
```

<a id="sym-146186"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 401 · function

```
FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0302(const TPair<FString, const FConcertExportedObject*>& Lhs, const TPair<FString, const FConcertExportedObject*>& Rhs)
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — []
401 Возвращает Lhs.Key < Rhs.Key
```

<a id="sym-146187"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 449 · function

```
bool FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0402(const TArray<TPair<const FString*, const FConcertExportedObject*>>& Objects)
```

Лямбда AST · строки 449–459

```
448 Захват лямбды — []
450 Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& ObjectPair : Objects)
453   Если (ObjectPair.Value->ObjectId.ObjectClassPathName.ToString() == TEXT("/Script/Engine.BrushComponent"))
455     Возвращает true
458 Возвращает false
```

<a id="sym-146188"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 508 · function

```
FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0502(const TArray<TPair<const FString*, const FConcertExportedObject*>>& ObjectGroup)
```

Лямбда AST · строки 508–521

```
507 Захват лямбды — [&StandaloneObjects, &StoryObjects]
509 Если (ObjectGroup.Num() == 1)
511   Вызывает StandaloneObjects.Emplace(ObjectGroup[0])
513 Иначе
513   Если (ObjectGroup.Num() == 2)
515     Вызывает StoryObjects.Emplace(ObjectGroup[1])
517   Иначе
519     Вызывает StoryObjects.Emplace(ObjectGroup[0])
```

<a id="sym-146189"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 550 · function

```
FConcertSyncTransactionActivitySummary::CreateSummaryForEvent::__anon284e098b0202::__anon284e098b0602(const TArray<TPair<const FString*, const FConcertExportedObject*>>& RelatedObjects)
```

Лямбда AST · строки 550–560

```
549 Захват лямбды — []
552 Перебор — for (const TPair<const FString*, const FConcertExportedObject*>& OwnerPair : RelatedObjects)
554   Если (OwnerPair.Value->PropertyDatas.Num())
556     Возвращает OwnerPair
559 Возвращает RelatedObjects[0]
```

<a id="sym-146190"></a>

## FConcertSyncTransactionActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 636 · function

```
FText FConcertSyncTransactionActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

AST · строки 636–688

```
638 Объявляет — FText FormatPattern;
639 Если (NumActions == 1)
641   Выбор ветви — switch (TransactionSummaryType)
643     Ветка EConcertSyncTransactionActivitySummaryType::Added
644       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_AddedOne", "Created {PrimaryObjectName} in {PrimaryPackageName}.")
645       Выходит из ближайшего цикла или switch — break;
646     Ветка EConcertSyncTransactionActivitySummaryType::Updated
647       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_UpdatedOne", "Modified {PrimaryObjectName} in {PrimaryPackageName}.")
648       Выходит из ближайшего цикла или switch — break;
649     Ветка EConcertSyncTransactionActivitySummaryType::Renamed
650       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_RenamedOne", "Renamed {PrimaryObjectName} to {NewObjectName} in {PrimaryPackageName}.")
651       Выходит из ближайшего цикла или switch — break;
652     Ветка EConcertSyncTransactionActivitySummaryType::Deleted
653       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_DeletedOne", "Deleted {PrimaryObjectName} in {PrimaryPackageName}.")
654       Выходит из ближайшего цикла или switch — break;
655     Ветка default
656       Вызывает checkf(false, TEXT("Unhandled EConcertSyncTransactionActivitySummaryType in FConcertSyncTransactionActivitySummary!"))
657       Выходит из ближайшего цикла или switch — break;
660 Иначе
662   Выбор ветви — switch (TransactionSummaryType)
664     Ветка EConcertSyncTransactionActivitySummaryType::Added
665       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_AddedMany", "Created {PrimaryObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
666       Выходит из ближайшего цикла или switch — break;
667     Ветка EConcertSyncTransactionActivitySummaryType::Updated
668       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_UpdatedMany", "Modified {PrimaryObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
669       Выходит из ближайшего цикла или switch — break;
670     Ветка EConcertSyncTransactionActivitySummaryType::Renamed
671       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_RenamedMany", "Renamed {PrimaryObjectName} to {NewObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
672       Выходит из ближайшего цикла или switch — break;
673     Ветка EConcertSyncTransactionActivitySummaryType::Deleted
674       Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Transaction_DeletedMany", "Deleted {PrimaryObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
675       Выходит из ближайшего цикла или switch — break;
676     Ветка default
677       Вызывает checkf(false, TEXT("Unhandled EConcertSyncTransactionActivitySummaryType in FConcertSyncTransactionActivitySummary!"))
678       Выходит из ближайшего цикла или switch — break;
682 Объявляет — FFormatNamedArguments Arguments;
683 Вызывает Arguments.Add(TEXT("PrimaryObjectName"), ActivitySummaryUtil::ToRichTextBold(PrimaryObjectName, InUseRichText))
684 Вызывает Arguments.Add(TEXT("PrimaryPackageName"), ActivitySummaryUtil::ToRichTextBold(PrimaryPackageName, InUseRichText))
685 Вызывает Arguments.Add(TEXT("NewObjectName"), ActivitySummaryUtil::ToRichTextBold(NewObjectName, InUseRichText))
686 Вызывает Arguments.Add(TEXT("NumOtherActions"), NumActions - 1)
687 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146191"></a>

## FConcertSyncTransactionActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 690 · function

```
FText FConcertSyncTransactionActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

AST · строки 690–743

```
692 Объявляет — FText FormatPattern;
693 Если (NumActions == 1)
695   Выбор ветви — switch (TransactionSummaryType)
697     Ветка EConcertSyncTransactionActivitySummaryType::Added
698       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_AddedOne", "{UserName} created {PrimaryObjectName} in {PrimaryPackageName}.")
699       Выходит из ближайшего цикла или switch — break;
700     Ветка EConcertSyncTransactionActivitySummaryType::Updated
701       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_UpdatedOne", "{UserName} modified {PrimaryObjectName} in {PrimaryPackageName}.")
702       Выходит из ближайшего цикла или switch — break;
703     Ветка EConcertSyncTransactionActivitySummaryType::Renamed
704       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_RenamedOne", "{UserName} renamed {PrimaryObjectName} to {NewObjectName} in {PrimaryPackageName}.")
705       Выходит из ближайшего цикла или switch — break;
706     Ветка EConcertSyncTransactionActivitySummaryType::Deleted
707       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_DeletedOne", "{UserName} deleted {PrimaryObjectName} in {PrimaryPackageName}.")
708       Выходит из ближайшего цикла или switch — break;
709     Ветка default
710       Вызывает checkf(false, TEXT("Unhandled EConcertSyncTransactionActivitySummaryType in FConcertSyncTransactionActivitySummary!"))
711       Выходит из ближайшего цикла или switch — break;
714 Иначе
716   Выбор ветви — switch (TransactionSummaryType)
718     Ветка EConcertSyncTransactionActivitySummaryType::Added
719       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_AddedMany", "{UserName} created {PrimaryObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
720       Выходит из ближайшего цикла или switch — break;
721     Ветка EConcertSyncTransactionActivitySummaryType::Updated
722       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_UpdatedMany", "{UserName} modified {PrimaryObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
723       Выходит из ближайшего цикла или switch — break;
724     Ветка EConcertSyncTransactionActivitySummaryType::Renamed
725       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_RenamedMany", "{UserName} renamed {PrimaryObjectName} to {NewObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
726       Выходит из ближайшего цикла или switch — break;
727     Ветка EConcertSyncTransactionActivitySummaryType::Deleted
728       Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Transaction_DeletedMany", "{UserName} deleted {PrimaryObjectName} in {PrimaryPackageName}, plus {NumOtherActions} other {NumOtherActions}|plural(one=action,other=actions).")
729       Выходит из ближайшего цикла или switch — break;
730     Ветка default
731       Вызывает checkf(false, TEXT("Unhandled EConcertSyncTransactionActivitySummaryType in FConcertSyncTransactionActivitySummary!"))
732       Выходит из ближайшего цикла или switch — break;
736 Объявляет — FFormatNamedArguments Arguments;
737 Вызывает Arguments.Add(TEXT("UserName"), ActivitySummaryUtil::ToRichTextBold(InUserDisplayName, InUseRichText))
738 Вызывает Arguments.Add(TEXT("PrimaryObjectName"), ActivitySummaryUtil::ToRichTextBold(PrimaryObjectName, InUseRichText))
739 Вызывает Arguments.Add(TEXT("PrimaryPackageName"), ActivitySummaryUtil::ToRichTextBold(PrimaryPackageName, InUseRichText))
740 Вызывает Arguments.Add(TEXT("NewObjectName"), ActivitySummaryUtil::ToRichTextBold(NewObjectName, InUseRichText))
741 Вызывает Arguments.Add(TEXT("NumOtherActions"), NumActions - 1)
742 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146192"></a>

## FConcertSyncPackageActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 746 · function

```
FConcertSyncPackageActivitySummary FConcertSyncPackageActivitySummary::CreateSummaryForEvent(const FConcertPackageInfo & PackageInfo)
```

AST · строки 746–755

```
748 Объявляет — FConcertSyncPackageActivitySummary ActivitySummary;
749 Записывает в ActivitySummary.PackageName значение PackageInfo.PackageName
750 Записывает в ActivitySummary.NewPackageName значение PackageInfo.NewPackageName
751 Записывает в ActivitySummary.PackageUpdateType значение PackageInfo.PackageUpdateType
752 Записывает в ActivitySummary.bAutoSave значение PackageInfo.bAutoSave
753 Записывает в ActivitySummary.bPreSave значение PackageInfo.bPreSave
754 Возвращает ActivitySummary
```

<a id="sym-146193"></a>

## FConcertSyncPackageActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 757 · function

```
FText FConcertSyncPackageActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

AST · строки 757–797

```
759 Объявляет — FText FormatPattern;
760 Выбор ветви — switch (PackageUpdateType)
762   Ветка EConcertPackageUpdateType::Dummy
763     Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Package_Dummy", "Discarded changes to package {PackageName}.")
764     Выходит из ближайшего цикла или switch — break;
765   Ветка EConcertPackageUpdateType::Added
766     Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Package_Added", "Added package {PackageName}.")
767     Выходит из ближайшего цикла или switch — break;
768   Ветка EConcertPackageUpdateType::Saved
769     Если (bPreSave)
771       Записывает в FormatPattern значение bAutoSave ? LOCTEXT("CreateDisplayText_Package_PreAutoSaved", "Captured package {PackageName} original state.") : LOCTEXT("CreateDisplayText_Package_PreSaved", "Captured package {PackageName} original state.")
775     Иначе
777       Записывает в FormatPattern значение bAutoSave ? LOCTEXT("CreateDisplayText_Package_AutoSaved", "Auto-saved package {PackageName}.") : LOCTEXT("CreateDisplayText_Package_Saved", "Saved package {PackageName}.")
781     Выходит из ближайшего цикла или switch — break;
782   Ветка EConcertPackageUpdateType::Renamed
783     Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Package_Renamed", "Renamed package {PackageName} to {NewPackageName}.")
784     Выходит из ближайшего цикла или switch — break;
785   Ветка EConcertPackageUpdateType::Deleted
786     Записывает в FormatPattern значение LOCTEXT("CreateDisplayText_Package_Deleted", "Deleted package {PackageName}.")
787     Выходит из ближайшего цикла или switch — break;
788   Ветка default
789     Вызывает checkf(false, TEXT("Unhandled EConcertPackageUpdateType in FConcertSyncPackageActivitySummary!"))
790     Выходит из ближайшего цикла или switch — break;
793 Объявляет — FFormatNamedArguments Arguments;
794 Вызывает Arguments.Add(TEXT("PackageName"), ActivitySummaryUtil::ToRichTextBold(PackageName, InUseRichText))
795 Вызывает Arguments.Add(TEXT("NewPackageName"), ActivitySummaryUtil::ToRichTextBold(NewPackageName, InUseRichText))
796 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146194"></a>

## FConcertSyncPackageActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 799 · function

```
FText FConcertSyncPackageActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

AST · строки 799–831

```
801 Объявляет — FText FormatPattern;
802 Выбор ветви — switch (PackageUpdateType)
804   Ветка EConcertPackageUpdateType::Dummy
805     Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Package_Dummy", "{UserName} discarded changes to package {PackageName}.")
806     Выходит из ближайшего цикла или switch — break;
807   Ветка EConcertPackageUpdateType::Added
808     Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Package_Added", "{UserName} added package {PackageName}.")
809     Выходит из ближайшего цикла или switch — break;
810   Ветка EConcertPackageUpdateType::Saved
811     Записывает в FormatPattern значение bAutoSave ? LOCTEXT("CreateDisplayTextForUser_Package_AutoSaved", "{UserName} auto-saved package {PackageName}.") : LOCTEXT("CreateDisplayTextForUser_Package_Saved", "{UserName} saved package {PackageName}.")
814     Выходит из ближайшего цикла или switch — break;
815   Ветка EConcertPackageUpdateType::Renamed
816     Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Package_Renamed", "{UserName} renamed package {PackageName} to {NewPackageName}.")
817     Выходит из ближайшего цикла или switch — break;
818   Ветка EConcertPackageUpdateType::Deleted
819     Записывает в FormatPattern значение LOCTEXT("CreateDisplayTextForUser_Package_Deleted", "{UserName} deleted package {PackageName}.")
820     Выходит из ближайшего цикла или switch — break;
821   Ветка default
822     Вызывает checkf(false, TEXT("Unhandled EConcertPackageUpdateType in FConcertSyncPackageActivitySummary!"))
823     Выходит из ближайшего цикла или switch — break;
826 Объявляет — FFormatNamedArguments Arguments;
827 Вызывает Arguments.Add(TEXT("UserName"), ActivitySummaryUtil::ToRichTextBold(InUserDisplayName, InUseRichText))
828 Вызывает Arguments.Add(TEXT("PackageName"), ActivitySummaryUtil::ToRichTextBold(PackageName, InUseRichText))
829 Вызывает Arguments.Add(TEXT("NewPackageName"), ActivitySummaryUtil::ToRichTextBold(NewPackageName, InUseRichText))
830 Возвращает FText::Format(FormatPattern, Arguments)
```

<a id="sym-146195"></a>

## UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayText_LeaveReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 835 · function

```
FText UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayText_LeaveReplication(const FConcertSyncReplicationActivitySummary & Summary,const bool bInUseRichText)
```

AST · строки 835–847

```
837 Объявляет — FConcertSyncReplicationSummary_LeaveReplication Content;
838 Объявляет — const bool bRead = Summary.GetSummaryData(Content);
839 Если (!bRead)
841   Возвращает LOCTEXT("CreateDisplayText.LeftActivity.NoData", "No data.")
844 Объявляет — FFormatNamedArguments Arguments;
845 Вызывает Arguments.Add(TEXT("NumObjects"), ActivitySummaryUtil::ToRichTextBold(FText::AsNumber(Content.OwnedObjects.Num()), bInUseRichText))
846 Возвращает FText::Format(LOCTEXT("CreateDisplayText.LeftActivity.Fmt", "Stopped replicating {NumObjects} {NumObjects}|plural(one=object, other=objects)."), Arguments)
```

<a id="sym-146196"></a>

## UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayTextForUser_LeaveReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 848 · function

```
FText UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayTextForUser_LeaveReplication(const FConcertSyncReplicationActivitySummary & Summary,const FText InUserDisplayName,const bool InUseRichText)
```

AST · строки 848–861

```
850 Объявляет — FConcertSyncReplicationSummary_LeaveReplication Content;
851 Объявляет — const bool bRead = Summary.GetSummaryData(Content);
852 Если (!bRead)
854   Возвращает LOCTEXT("CreateDisplayTextForUser.LeftActivity.NoData", "No data.")
857 Объявляет — FFormatNamedArguments Arguments;
858 Вызывает Arguments.Add(TEXT("UserName"), ActivitySummaryUtil::ToRichTextBold(InUserDisplayName, InUseRichText))
859 Вызывает Arguments.Add(TEXT("NumObjects"), ActivitySummaryUtil::ToRichTextBold(FText::AsNumber(Content.OwnedObjects.Num()), InUseRichText))
860 Возвращает FText::Format(LOCTEXT("CreateDisplayTextForUser.LeftActivity.Fmt", "{UserName} stopped replicating {NumObjects} {NumObjects}|plural(one=object, other=objects)."), Arguments)
```

<a id="sym-146197"></a>

## UE::ConcertSyncCore::ActivitySummary::Private::SelectText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 863 · function

```
FText UE::ConcertSyncCore::ActivitySummary::Private::SelectText(bool bMuted,bool bUnmuted,const FText & MutedOnly,const FText & UnmutedOnly,const FText & MutedAndUnmuted)
```

AST · строки 863–881

```
865 Если (bMuted && bUnmuted)
867   Возвращает MutedAndUnmuted
870 Если (bMuted)
872   Возвращает MutedOnly
875 Если (bUnmuted)
877   Возвращает UnmutedOnly
880 Возвращает LOCTEXT("CreateDisplayText.Mute.None", "No changes")
```

<a id="sym-146198"></a>

## UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayText_Mute

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 883 · function

```
FText UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayText_Mute(const FConcertSyncReplicationActivitySummary & Summary,const bool bInUseRichText)
```

AST · строки 883–905

```
885 Объявляет — FConcertSyncReplicationSummary_Mute Content;
886 Объявляет — const bool bRead = Summary.GetSummaryData(Content);
887 Если (!bRead)
889   Возвращает LOCTEXT("CreateDisplayText.LeftActivity.NoData", "No data.")
891 Объявляет — const FConcertReplication_ChangeMuteState_Request& Request = Content.Request;
893 Объявляет — FFormatNamedArguments Arguments;
894 Вызывает Arguments.Add(TEXT("NumMuted"), ActivitySummaryUtil::ToRichTextBold(FText::AsNumber(Request.ObjectsToMute.Num()), bInUseRichText))
895 Вызывает Arguments.Add(TEXT("NumUnmuted"), ActivitySummaryUtil::ToRichTextBold(FText::AsNumber(Request.ObjectsToUnmute.Num()), bInUseRichText))
897 Объявляет — const FText TextToFormat = SelectText( !Request.ObjectsToMute.IsEmpty(), !Request.ObjectsToUnmute.IsEmpty(), LOCTEXT("CreateDisplayText.MutedOnly.Fmt", "Paused {NumMuted} {NumMuted}|plural(one=object, other=objects)."), LOCTEXT("CreateDisplayText.UnmutedOnly.Fmt", "Resumed {NumUnmuted} {NumUnmuted}|plural(one=object, other=objects)."), LOCTEXT("CreateDisplayText.MutedAndUnmuted.Fmt", "Paused {NumObjects} and resumed {NumUnmuted} objects.") );
904 Возвращает FText::Format(TextToFormat, Arguments)
```

<a id="sym-146199"></a>

## UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayTextForUser_Mute

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 906 · function

```
FText UE::ConcertSyncCore::ActivitySummary::Private::CreateDisplayTextForUser_Mute(const FConcertSyncReplicationActivitySummary & Summary,const FText InUserDisplayName,const bool bInUseRichText)
```

AST · строки 906–929

```
908 Объявляет — FConcertSyncReplicationSummary_Mute Content;
909 Объявляет — const bool bRead = Summary.GetSummaryData(Content);
910 Если (!bRead)
912   Возвращает LOCTEXT("CreateDisplayText.LeftActivity.NoData", "No data.")
914 Объявляет — const FConcertReplication_ChangeMuteState_Request& Request = Content.Request;
916 Объявляет — FFormatNamedArguments Arguments;
917 Вызывает Arguments.Add(TEXT("NumMuted"), ActivitySummaryUtil::ToRichTextBold(FText::AsNumber(Request.ObjectsToMute.Num()), bInUseRichText))
918 Вызывает Arguments.Add(TEXT("NumUnmuted"), ActivitySummaryUtil::ToRichTextBold(FText::AsNumber(Request.ObjectsToUnmute.Num()), bInUseRichText))
919 Вызывает Arguments.Add(TEXT("UserName"), ActivitySummaryUtil::ToRichTextBold(InUserDisplayName, bInUseRichText))
921 Объявляет — const FText TextToFormat = SelectText( !Request.ObjectsToMute.IsEmpty(), !Request.ObjectsToUnmute.IsEmpty(), LOCTEXT("CreateDisplayTextForUser.MutedOnly.Fmt", "{UserName} paused {NumMuted} {NumMuted}|plural(one=object, other=objects)."), LOCTEXT("CreateDisplayTextForUser.UnmutedOnly.Fmt", "{UserName} resumed {NumUnmuted} {NumUnmuted}|plural(one=object, other=objects)."), LOCTEXT("CreateDisplayTextForUser.MutedAndUnmuted.Fmt", "{UserName} paused {NumObjects} and resumed {NumUnmuted} objects.") );
928 Возвращает FText::Format(TextToFormat, Arguments)
```

<a id="sym-146200"></a>

## FConcertSyncReplicationActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 932 · function

```
FText FConcertSyncReplicationActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

AST · строки 932–944

```
934 Объявляет — using namespace UE::ConcertSyncCore::ActivitySummary::Private;
936 Операция — static_assert(static_cast<uint8>(EConcertSyncReplicationActivityType::Count) == 3, "If you added an EConcertSyncReplicationActivityType entry, update this switch");
937 Выбор ветви — switch (ActivityType)
939   Ветка EConcertSyncReplicationActivityType::LeaveReplication
939     Возвращает CreateDisplayText_LeaveReplication(*this, InUseRichText)
940   Ветка EConcertSyncReplicationActivityType::Mute
940     Возвращает CreateDisplayText_Mute(*this, InUseRichText)
941   Ветка EConcertSyncReplicationActivityType::None
941     Операция — [[fallthrough]];
942   Ветка default
942     Вызывает checkNoEntry()
942     Возвращает FConcertSyncActivitySummary::CreateDisplayText(InUseRichText)
```

<a id="sym-146201"></a>

## FConcertSyncReplicationActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.cpp, строка 946 · function

```
FText FConcertSyncReplicationActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

AST · строки 946–958

```
948 Объявляет — using namespace UE::ConcertSyncCore::ActivitySummary::Private;
950 Операция — static_assert(static_cast<uint8>(EConcertSyncReplicationActivityType::Count) == 3, "If you added an EConcertSyncReplicationActivityType entry, update this switch");
951 Выбор ветви — switch (ActivityType)
953   Ветка EConcertSyncReplicationActivityType::LeaveReplication
953     Возвращает CreateDisplayTextForUser_LeaveReplication(*this, InUserDisplayName, InUseRichText)
954   Ветка EConcertSyncReplicationActivityType::Mute
954     Возвращает CreateDisplayTextForUser_Mute(*this, InUserDisplayName, InUseRichText)
955   Ветка EConcertSyncReplicationActivityType::None
955     Операция — [[fallthrough]];
956   Ветка default
956     Вызывает checkNoEntry()
956     Возвращает FConcertSyncActivitySummary::CreateDisplayText(InUseRichText)
```

<a id="sym-146202"></a>

## FConcertSyncConnectionActivity::FConcertSyncConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 226 · function

```
FConcertSyncConnectionActivity::FConcertSyncConnectionActivity()
```

Выполняет присваивание EventType из EConcertSyncActivityEventType::Connection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в EventType значение EConcertSyncActivityEventType::Connection
```

<a id="sym-146203"></a>

## FConcertSyncLockActivity::FConcertSyncLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 242 · function

```
FConcertSyncLockActivity::FConcertSyncLockActivity()
```

Выполняет присваивание EventType из EConcertSyncActivityEventType::Lock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в EventType значение EConcertSyncActivityEventType::Lock
```

<a id="sym-146204"></a>

## FConcertSyncTransactionActivity::FConcertSyncTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 258 · function

```
FConcertSyncTransactionActivity::FConcertSyncTransactionActivity()
```

Выполняет присваивание EventType из EConcertSyncActivityEventType::Transaction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в EventType значение EConcertSyncActivityEventType::Transaction
```

<a id="sym-146205"></a>

## FConcertSyncPackageActivity::FConcertSyncPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 274 · function

```
FConcertSyncPackageActivity::FConcertSyncPackageActivity()
```

Выполняет присваивание EventType из EConcertSyncActivityEventType::Package. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в EventType значение EConcertSyncActivityEventType::Package
```

<a id="sym-146206"></a>

## FConcertSyncActivitySummary::~FConcertSyncActivitySummary

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 290 · prototype

```
FConcertSyncActivitySummary::~FConcertSyncActivitySummary()
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146207"></a>

## FConcertSyncActivitySummary::ToDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 299 · prototype

```
UE_API FText FConcertSyncActivitySummary::ToDisplayText(const FText InUserDisplayName,const bool InUseRichText=false) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146174)

Комментарий исходника

```
Get the display text of the activity summary.

@param InUserDisplayName		The display name of the user the activity belongs to, or an empty text to skip the user information.
@param InUseRichText			True if the output should be suitable for consumption as rich-text, or false for plain-text.
```

<a id="sym-146208"></a>

## FConcertSyncActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 302 · prototype

```
UE_API FText FConcertSyncActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146175)

<a id="sym-146209"></a>

## FConcertSyncActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 303 · prototype

```
UE_API FText FConcertSyncActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146176)

<a id="sym-146210"></a>

## FConcertSyncConnectionActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 317 · prototype

```
UE_API FConcertSyncConnectionActivitySummary FConcertSyncConnectionActivitySummary::CreateSummaryForEvent(const FConcertSyncConnectionEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146177)

Комментарий исходника

```
Create this summary from an connection event
```

<a id="sym-146211"></a>

## FConcertSyncConnectionActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 321 · prototype

```
UE_API FText FConcertSyncConnectionActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146178)

Комментарий исходника

```
~ FConcertSyncActivitySummary interface
```

<a id="sym-146212"></a>

## FConcertSyncConnectionActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 322 · prototype

```
UE_API FText FConcertSyncConnectionActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146179)

<a id="sym-146213"></a>

## FConcertSyncLockActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 348 · prototype

```
UE_API FConcertSyncLockActivitySummary FConcertSyncLockActivitySummary::CreateSummaryForEvent(const FConcertSyncLockEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146180)

Комментарий исходника

```
Create this summary from a lock event
```

<a id="sym-146214"></a>

## FConcertSyncLockActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 352 · prototype

```
UE_API FText FConcertSyncLockActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146181)

Комментарий исходника

```
~ FConcertSyncActivitySummary interface
```

<a id="sym-146215"></a>

## FConcertSyncLockActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 353 · prototype

```
UE_API FText FConcertSyncLockActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146182)

<a id="sym-146216"></a>

## FConcertSyncTransactionActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 387 · prototype

```
UE_API FConcertSyncTransactionActivitySummary FConcertSyncTransactionActivitySummary::CreateSummaryForEvent(const FConcertSyncTransactionEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146183)

Комментарий исходника

```
Create this summary from a transaction event
```

<a id="sym-146217"></a>

## FConcertSyncTransactionActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 391 · prototype

```
UE_API FText FConcertSyncTransactionActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146190)

Комментарий исходника

```
~ FConcertSyncActivitySummary interface
```

<a id="sym-146218"></a>

## FConcertSyncTransactionActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 392 · prototype

```
UE_API FText FConcertSyncTransactionActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146191)

<a id="sym-146219"></a>

## FConcertSyncPackageActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 422 · prototype

```
UE_API FConcertSyncPackageActivitySummary FConcertSyncPackageActivitySummary::CreateSummaryForEvent(const FConcertPackageInfo & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146192)

Комментарий исходника

```
Create this summary from a package event
```

<a id="sym-146220"></a>

## FConcertSyncPackageActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 426 · prototype

```
UE_API FText FConcertSyncPackageActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146193)

Комментарий исходника

```
~ FConcertSyncActivitySummary interface
```

<a id="sym-146221"></a>

## FConcertSyncPackageActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 427 · prototype

```
UE_API FText FConcertSyncPackageActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146194)

<a id="sym-146222"></a>

## FConcertSessionActivity::FConcertSessionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 432 · prototype

```
FConcertSessionActivity::FConcertSessionActivity()
```

Явное объявление · строки 432–432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146223"></a>

## FConcertSessionActivity::FConcertSessionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 434 · function

```
FConcertSessionActivity::FConcertSessionActivity(const FConcertSyncActivity & InActivity,const FStructOnScope & InActivitySummary,TUniquePtr<FConcertSessionSerializedPayload> OptionalEventPayload=nullptr)
```

AST · строки 434–439

```
435 Инициализирует — : Activity(InActivity) , EventPayload(MoveTemp(OptionalEventPayload))
438 Вызывает ActivitySummary.InitializeFromChecked(InActivitySummary)
```

<a id="sym-146224"></a>

## FConcertSessionActivity::FConcertSessionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSessionTypes.h, строка 441 · function

```
FConcertSessionActivity::FConcertSessionActivity(FConcertSyncActivity && InActivity,FStructOnScope && InActivitySummary,TUniquePtr<FConcertSessionSerializedPayload> OptionalEventPayload=nullptr)
```

AST · строки 441–446

```
442 Инициализирует — : Activity(MoveTemp(InActivity)) , EventPayload(MoveTemp(OptionalEventPayload))
445 Вызывает ActivitySummary.InitializeFromChecked(MoveTemp(InActivitySummary))
```

<a id="sym-146225"></a>

## UConcertSyncConfig::UConcertSyncConfig

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSettings.h, строка 65 · function

```
UConcertSyncConfig::UConcertSyncConfig()
```

AST · строки 65–70

```
66 Инициализирует — : bInteractiveHotReload(false) , bShowPresenceInPIE(true) , bIncludeAnnotationObjectChanges(true) , SnapshotTransactionsPerSecond(30.0f)
70 Пустое тело функции.
```

<a id="sym-146226"></a>

## UConcertSyncConfig::Get

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSyncSettings.h, строка 73 · function

```
UConcertSyncConfig * UConcertSyncConfig::Get()
```

AST · строки 73–73

```
73 Возвращает GetMutableDefault<UConcertSyncConfig>()
```

<a id="sym-146227"></a>

## FConcertObjectId::FConcertObjectId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 27 · prototype

```
FConcertObjectId::FConcertObjectId()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146228"></a>

## FConcertObjectId::FConcertObjectId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 29 · function

```
FConcertObjectId::FConcertObjectId(const UObject * InObject)
```

AST · строки 29–32

```
30 Инициализирует — : FConcertObjectId(FTransactionObjectId(InObject), InObject->GetFlags())
31 Пустое тело функции.
```

<a id="sym-146229"></a>

## FConcertObjectId::FConcertObjectId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 34 · function

```
FConcertObjectId::FConcertObjectId(const FTransactionObjectId & InObjectId,const uint32 InObjectFlags)
```

AST · строки 34–37

```
35 Инициализирует — : FConcertObjectId(InObjectId.ObjectClassPathName, InObjectId.ObjectPackageName, InObjectId.ObjectName, InObjectId.ObjectOuterPathName, InObjectId.ObjectExternalPackageName, InObjectFlags)
36 Пустое тело функции.
```

<a id="sym-146230"></a>

## FConcertObjectId::FConcertObjectId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 39 · function

```
FConcertObjectId::FConcertObjectId(const FName InObjectClassPathName,const FName InObjectPackageName,const FName InObjectName,const FName InObjectOuterPathName,const FName InObjectExternalPackageName,const uint32 InObjectFlags)
```

AST · строки 39–47

```
40 Инициализирует — : ObjectClassPathName(InObjectClassPathName) , ObjectPackageName(InObjectPackageName) , ObjectName(InObjectName) , ObjectOuterPathName(InObjectOuterPathName) , ObjectExternalPackageName(InObjectExternalPackageName) , ObjectPersistentFlags(InObjectFlags & RF_Load)
46 Пустое тело функции.
```

<a id="sym-146231"></a>

## FConcertObjectId::ToTransactionObjectId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 49 · function

```
FTransactionObjectId FConcertObjectId::ToTransactionObjectId() const
```

AST · строки 49–67

```
51 Объявляет — FNameBuilder ObjectPathName;
52 Вызывает ObjectOuterPathName.AppendString(ObjectPathName)
54 Объявляет — int32 Unused = 0;
55 Если (ObjectPathName.ToView().FindChar(TEXT('.'), Unused) && !ObjectPathName.ToView().FindChar(SUBOBJECT_DELIMITER_CHAR, Unused))
57   Вызывает ObjectPathName.AppendChar(SUBOBJECT_DELIMITER_CHAR)
59 Иначе
61   Вызывает ObjectPathName.AppendChar(TEXT('.'))
64 Вызывает ObjectName.AppendString(ObjectPathName)
66 Возвращает FTransactionObjectId(ObjectPackageName, ObjectName, ObjectPathName.ToString(), ObjectOuterPathName, ObjectExternalPackageName, ObjectClassPathName)
```

<a id="sym-146232"></a>

## FConcertObjectId::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 69 · function

```
bool FConcertObjectId::IsValid() const
```

AST · строки 69–72

```
71 Возвращает !ObjectName.IsNone() && !ObjectOuterPathName.IsNone()
```

<a id="sym-146233"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 93 · function

```
bool operator ==(const FConcertObjectId & A,const FConcertObjectId & B)
```

AST · строки 93–98

```
95 Возвращает A.ObjectClassPathName == B.ObjectClassPathName && A.ObjectOuterPathName == B.ObjectOuterPathName && A.ObjectName == B.ObjectName
```

<a id="sym-146234"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertTransactionEvents.h, строка 100 · function

```
uint32 GetTypeHash(const FConcertObjectId & ConcertObjectId)
```

AST · строки 100–103

```
102 Возвращает HashCombine(GetTypeHash(ConcertObjectId.ObjectName), GetTypeHash(ConcertObjectId.ObjectOuterPathName))
```

<a id="sym-146235"></a>

## FConcertPackage::HasPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertWorkspaceData.h, строка 91 · function

```
bool FConcertPackage::HasPackageData() const
```

AST · строки 91–94

```
93 Возвращает !FileId.IsEmpty() || PackageData.Bytes.Num() != 0
```

<a id="sym-146236"></a>

## FConcertPackage::ShouldEmbedPackageDataAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertWorkspaceData.h, строка 97 · function

```
bool FConcertPackage::ShouldEmbedPackageDataAsByteArray(uint64 PackageDataSize)
```

AST · строки 97–100

```
99 Возвращает PackageDataSize <= 2 * 1024 * 1024
```

<a id="sym-146237"></a>

## FConcertPackage::CanEmbedPackageDataAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertWorkspaceData.h, строка 103 · function

```
bool FConcertPackage::CanEmbedPackageDataAsByteArray(uint64 PackageDataSize)
```

AST · строки 103–106

```
105 Возвращает PackageDataSize <= GetMaxPackageDataSizeEmbeddableAsByteArray()
```

<a id="sym-146238"></a>

## FConcertPackage::GetMaxPackageDataSizeEmbeddableAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertWorkspaceData.h, строка 109 · function

```
uint64 FConcertPackage::GetMaxPackageDataSizeEmbeddableAsByteArray()
```

AST · строки 109–113

```
112 Возвращает (static_cast<uint64>(TNumericLimits<decltype(PackageData.Bytes)::SizeType>::Max()) * 8) / 10
```

<a id="sym-146239"></a>

## UE::ConcertSyncCore::LexToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 78 · prototype

```
FString UE::ConcertSyncCore::LexToString(EActivityDependencyReason Reason)
```

[Разбор связанной реализации](symbols-0146.md#sym-145651)

<a id="sym-146240"></a>

## UE::ConcertSyncCore::FActivityDependencyEdge::FActivityDependencyEdge

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 102 · function

```
UE::ConcertSyncCore::FActivityDependencyEdge::FActivityDependencyEdge(FActivityNodeID DependedOnActivityNode,EActivityDependencyReason DependencyReason,EDependencyStrength DependencyStrength)
```

AST · строки 102–106

```
103 Инициализирует — : Parent(DependedOnActivityNode) , DependencyReason(DependencyReason) , DependencyStrength(DependencyStrength)
106 Пустое тело функции.
```

<a id="sym-146241"></a>

## UE::ConcertSyncCore::FActivityDependencyEdge::GetDependedOnNodeID

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 108 · function

```
FActivityNodeID UE::ConcertSyncCore::FActivityDependencyEdge::GetDependedOnNodeID() const
```

AST · строки 108–108

```
108 Возвращает Parent
```

<a id="sym-146242"></a>

## UE::ConcertSyncCore::FActivityDependencyEdge::GetDependencyReason

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 109 · function

```
EActivityDependencyReason UE::ConcertSyncCore::FActivityDependencyEdge::GetDependencyReason() const
```

AST · строки 109–109

```
109 Возвращает DependencyReason
```

<a id="sym-146243"></a>

## UE::ConcertSyncCore::FActivityDependencyEdge::GetDependencyStrength

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 110 · function

```
EDependencyStrength UE::ConcertSyncCore::FActivityDependencyEdge::GetDependencyStrength() const
```

AST · строки 110–110

```
110 Возвращает DependencyStrength
```

<a id="sym-146244"></a>

## UE::ConcertSyncCore::operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 112 · function

```
bool UE::ConcertSyncCore::operator ==(const FActivityDependencyEdge & Left,const FActivityDependencyEdge & Right)
```

AST · строки 112–117

```
114 Возвращает Left.Parent == Right.Parent && Left.DependencyReason == Right.DependencyReason && Left.DependencyStrength == Right.DependencyStrength
```

<a id="sym-146245"></a>

## UE::ConcertSyncCore::operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyEdge.h, строка 118 · function

```
bool UE::ConcertSyncCore::operator !=(const FActivityDependencyEdge & Left,const FActivityDependencyEdge & Right)
```

AST · строки 118–121

```
120 Возвращает !(Left == Right)
```

<a id="sym-146246"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::AddActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyGraph.h, строка 67 · prototype

```
UE_API FActivityNodeID UE::ConcertSyncCore::FActivityDependencyGraph::AddActivity(int64 ActivityIndex,EActivityNodeFlags NodeFlags=EActivityNodeFlags::None)
```

[Разбор связанной реализации](symbols-0146.md#sym-145652)

Комментарий исходника

```
Adds a node. Invalidates the results of GetNodeById.
```

<a id="sym-146247"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::AddDependency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyGraph.h, строка 70 · prototype

```
UE_API bool UE::ConcertSyncCore::FActivityDependencyGraph::AddDependency(FActivityNodeID From,FActivityDependencyEdge To)
```

[Разбор связанной реализации](symbols-0146.md#sym-145653)

Комментарий исходника

```
Adds a dependency from an existing node to another existing node
```

<a id="sym-146248"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::FindNodeByActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyGraph.h, строка 73 · prototype

```
UE_API TOptional<FActivityNodeID> UE::ConcertSyncCore::FActivityDependencyGraph::FindNodeByActivity(int64 ActivityID) const
```

Комментарий исходника

```
Tries to find a corresponding node for an activity ID.
```

<a id="sym-146249"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeById

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyGraph.h, строка 76 · prototype

```
UE_API const FActivityNode & UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeById(FActivityNodeID ID) const
```

Комментарий исходника

```
Gets the node identified by the given ID, if it is valid. Only valid as long as no new node is added.
```

<a id="sym-146250"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::ForEachNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyGraph.h, строка 78 · prototype

```
UE_API void UE::ConcertSyncCore::FActivityDependencyGraph::ForEachNode(TFunctionRef<void (const FActivityNode &)> ConsumerFunc) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145657)

<a id="sym-146251"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeByIdInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityDependencyGraph.h, строка 84 · prototype

```
UE_API FActivityNode & UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeByIdInternal(FActivityNodeID ID)
```

[Разбор связанной реализации](symbols-0146.md#sym-145656)

<a id="sym-146252"></a>

## UE::ConcertSyncCore::FActivityNodeID::FActivityNodeID

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityGraphIDs.h, строка 16 · prototype

```
UE::ConcertSyncCore::FActivityNodeID::FActivityNodeID()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146253"></a>

## UE::ConcertSyncCore::FActivityNodeID::FActivityNodeID

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityGraphIDs.h, строка 19 · function

```
UE::ConcertSyncCore::FActivityNodeID::FActivityNodeID(T && ID)
```

AST · строки 19–21

```
20 Инициализирует — : ID(Forward<T>(ID))
21 Пустое тело функции.
```

<a id="sym-146254"></a>

## UE::ConcertSyncCore::FActivityNodeID::operator size_t

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityGraphIDs.h, строка 24 · function

```
UE::ConcertSyncCore::FActivityNodeID::operator size_t() const
```

Границы Ctags · строки 24–24

```
24 Возвращает ID
```

<a id="sym-146255"></a>

## UE::ConcertSyncCore::operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityGraphIDs.h, строка 26 · function

```
bool UE::ConcertSyncCore::operator ==(const FActivityNodeID & Left,const FActivityNodeID & Right)
```

Результат определяет оператор == для левого операнда Left.ID и правого операнда Right.ID.

AST · строки 26–29

```
28 Возвращает Left.ID == Right.ID
```

<a id="sym-146256"></a>

## UE::ConcertSyncCore::operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityGraphIDs.h, строка 31 · function

```
bool UE::ConcertSyncCore::operator !=(const FActivityNodeID & Left,const FActivityNodeID & Right)
```

AST · строки 31–34

```
33 Возвращает !(Left == Right)
```

<a id="sym-146257"></a>

## UE::ConcertSyncCore::GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityGraphIDs.h, строка 36 · function

```
uint32 UE::ConcertSyncCore::GetTypeHash(const FActivityNodeID & NodeID)
```

AST · строки 36–44

```
38 Ветка препроцессора — #if PLATFORM_MAC
40   Возвращает ::GetTypeHash(static_cast<uint64>(NodeID.ID))
41   Ветка препроцессора — #else
42     Возвращает ::GetTypeHash(NodeID.ID)
```

<a id="sym-146258"></a>

## UE::ConcertSyncCore::FActivityNode::FActivityNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 33 · function

```
UE::ConcertSyncCore::FActivityNode::FActivityNode(int64 ActivityId,FActivityNodeID NodeIndex,EActivityNodeFlags NodeFlags)
```

AST · строки 33–37

```
34 Инициализирует — : ActivityId(ActivityId) , NodeIndex(NodeIndex) , NodeFlags(NodeFlags)
37 Пустое тело функции.
```

<a id="sym-146259"></a>

## UE::ConcertSyncCore::FActivityNode::HasAnyDependency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 39 · function

```
bool UE::ConcertSyncCore::FActivityNode::HasAnyDependency() const
```

AST · строки 39–39

```
39 Возвращает Dependencies.Num() > 0
```

<a id="sym-146260"></a>

## UE::ConcertSyncCore::FActivityNode::DependsOnNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 40 · prototype

```
UE_API bool UE::ConcertSyncCore::FActivityNode::DependsOnNode(FActivityNodeID NodeId,TOptional<EActivityDependencyReason> WithReason={},TOptional<EDependencyStrength> WithStrength={}) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145658)

<a id="sym-146261"></a>

## UE::ConcertSyncCore::FActivityNode::DependsOnActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 41 · prototype

```
UE_API bool UE::ConcertSyncCore::FActivityNode::DependsOnActivity(int64 InActivityId,const FActivityDependencyGraph & Graph,TOptional<EActivityDependencyReason> WithReason={},TOptional<EDependencyStrength> WithStrength={}) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145660)

<a id="sym-146262"></a>

## UE::ConcertSyncCore::FActivityNode::AffectsAnyActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 43 · function

```
bool UE::ConcertSyncCore::FActivityNode::AffectsAnyActivity() const
```

AST · строки 43–43

```
43 Возвращает GetAffectedChildren().Num() > 0
```

<a id="sym-146263"></a>

## UE::ConcertSyncCore::FActivityNode::AffectsNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 44 · function

```
bool UE::ConcertSyncCore::FActivityNode::AffectsNode(FActivityNodeID NodeID) const
```

Возвращает результат AffectedChildren.Contains с аргументами NodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает AffectedChildren.Contains(NodeID)
```

<a id="sym-146264"></a>

## UE::ConcertSyncCore::FActivityNode::AffectsActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 45 · prototype

```
UE_API bool UE::ConcertSyncCore::FActivityNode::AffectsActivity(int64 InActivityId,const FActivityDependencyGraph & Graph) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145662)

<a id="sym-146265"></a>

## UE::ConcertSyncCore::FActivityNode::GetActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 47 · function

```
int64 UE::ConcertSyncCore::FActivityNode::GetActivityId() const
```

AST · строки 47–47

```
47 Возвращает ActivityId
```

<a id="sym-146266"></a>

## UE::ConcertSyncCore::FActivityNode::GetNodeIndex

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 48 · function

```
FActivityNodeID UE::ConcertSyncCore::FActivityNode::GetNodeIndex() const
```

AST · строки 48–48

```
48 Возвращает NodeIndex
```

<a id="sym-146267"></a>

## UE::ConcertSyncCore::FActivityNode::GetNodeFlags

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 49 · function

```
EActivityNodeFlags UE::ConcertSyncCore::FActivityNode::GetNodeFlags() const
```

AST · строки 49–49

```
49 Возвращает NodeFlags
```

<a id="sym-146268"></a>

## UE::ConcertSyncCore::FActivityNode::GetDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 50 · function

```
const TArray<FActivityDependencyEdge> & UE::ConcertSyncCore::FActivityNode::GetDependencies() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Dependencies
```

<a id="sym-146269"></a>

## UE::ConcertSyncCore::FActivityNode::GetAffectedChildren

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/ActivityNode.h, строка 51 · function

```
const TArray<FActivityNodeID> & UE::ConcertSyncCore::FActivityNode::GetAffectedChildren() const
```

Границы Ctags · строки 51–51

```
51 Возвращает AffectedChildren
```

<a id="sym-146270"></a>

## UE::ConcertSyncCore::Graphviz::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/DebugDependencyGraph.h, строка 49 · prototype

```
UE::ConcertSyncCore::Graphviz::ENUM_CLASS_FLAGS(ENodeTitleFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146271"></a>

## UE::ConcertSyncCore::Graphviz::GetNodeStyle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/DebugDependencyGraph.h, строка 54 · prototype

```
void UE::ConcertSyncCore::Graphviz::GetNodeStyle(FGraphStringBuilder & WriteTo,FActivityNodeID ToStringify,const FActivityDependencyGraph & Graph,const FConcertSyncSessionDatabase & SessionDatabase)
```

[Разбор связанной реализации](symbols-0146.md#sym-145665)

Комментарий исходника

```
Changes colour depending on activity type
```

<a id="sym-146272"></a>

## UE::ConcertSyncCore::Graphviz::GetEdgeStyle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/DebugDependencyGraph.h, строка 56 · prototype

```
void UE::ConcertSyncCore::Graphviz::GetEdgeStyle(FGraphStringBuilder & WriteTo,const FActivityDependencyEdge & ToStringify)
```

[Разбор связанной реализации](symbols-0146.md#sym-145667)

Комментарий исходника

```
Prints dependency reason and changes the arrow icon depending on dependency strength (half arrow for PossibleDependency, full arrow for HardDependency).
```

<a id="sym-146273"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/DebugDependencyGraph.h, строка 60 · prototype

```
FString UE::ConcertSyncCore::Graphviz::ExportToGraphviz(const FActivityDependencyGraph & Graph,const FConcertSyncSessionDatabase & SessionDatabase,ENodeTitleFlags NodeTitleFlags=ENodeTitleFlags::Default)
```

[Разбор связанной реализации](symbols-0146.md#sym-145668)

Комментарий исходника

```
Calls ExportToGraphviz with the default formatting functions defined above.
```

<a id="sym-146274"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/DebugDependencyGraph.h, строка 68 · prototype

```
FString UE::ConcertSyncCore::Graphviz::ExportToGraphviz(const FActivityDependencyGraph & Graph,FMakeNodeTitle MakeNodeTitleFunc,FGetNodeStyle GetNodeStyleFunc,FGetEdgeStyle GetEdgeStyleFunc)
```

[Разбор связанной реализации](symbols-0146.md#sym-145672)

Комментарий исходника

```
Exports the graph in a syntax that Graphviz (see:http://www.graphviz.org/) understands.

Several online editors exist and can be found by searching for "graphviz online", e.g.
- https://dreampuf.github.io/GraphvizOnline/
- http://magjac.com/graphviz-visual-editor/
```

<a id="sym-146275"></a>

## UE::ConcertSyncCore::BuildDependencyGraphFrom

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/DependencyGraphBuilder.h, строка 16 · prototype

```
FActivityDependencyGraph UE::ConcertSyncCore::BuildDependencyGraphFrom(const FConcertSyncSessionDatabase & SessionDatabase)
```

[Разбор связанной реализации](symbols-0146.md#sym-145691)

Комментарий исходника

```
Builds a dependency graph from the given session database.
```

<a id="sym-146276"></a>

## UE::ConcertSyncCore::FHistoryAnalysisResult::FHistoryAnalysisResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryAnalysis.h, строка 24 · function

```
UE::ConcertSyncCore::FHistoryAnalysisResult::FHistoryAnalysisResult(TSet<FActivityID> HardDependencies={},TSet<FActivityID> PossibleDependencies={})
```

Границы Ctags · строки 24–27

```
27 Пустое тело функции.
```

<a id="sym-146277"></a>

## UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryAnalysis.h, строка 31 · prototype

```
FHistoryAnalysisResult UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown(const TSet<FActivityID> & ActivitiesToDelete,const FConcertSyncSessionDatabase & Database,bool bAddActivitiesToDelete=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145713)

Комментарий исходника

```
Utility function for one-off operations: just computes the dependency graph before calling AnalyseActivityDeletion.
```

<a id="sym-146278"></a>

## UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryAnalysis.h, строка 43 · prototype

```
FHistoryAnalysisResult UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown(const TSet<FActivityID> & ActivitiesToEdit,const FActivityDependencyGraph & DependencyGraph,bool bAddEditedAsHardDependencies=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145715)

Комментарий исходника

```
Given a set of activities to be edited (e.g. deleted or muted), returns which activities 1. must be and 2. may want to be considered in addition.
This algorithm proceeds top-down meaning it will start at ActivitiesToEdit and recursively process child nodes that depend on it.
This approach is good for finding activities that depends on a set of activities, e.g. for deleting or muting ActivitiesToEdit.

@param ActivitiesToEdit The activities whose children to search
@param DependencyGraph The graph encoding the activity dependencies
@param bAddEditedAsHardDependencies Whether to add ActivitiesToEdit to the result's HardDependencies
@return The activities to consider as well if ActivitiesToEdit are edited; ActivitiesToEdit is included in HardDependencies if bAddActivitiesToDelete == true.
```

<a id="sym-146279"></a>

## UE::ConcertSyncCore::AnalyseActivityDependencies_BottomUp

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryAnalysis.h, строка 55 · prototype

```
FHistoryAnalysisResult UE::ConcertSyncCore::AnalyseActivityDependencies_BottomUp(const TSet<FActivityID> & ActivitiesToEdit,const FActivityDependencyGraph & DependencyGraph,bool bAddEditedAsHardDependencies=false)
```

[Разбор связанной реализации](symbols-0146.md#sym-145711)

Комментарий исходника

```
Given a set of activities to be edited (e.g. to be unmuted), returns which activities 1. must be and 2. may want to be considered in addition.
This algorithm proceeds bottom-up meaning it will start at ActivitiesToEdit and recursively process parent nodes it depends on.
This approach is good for finding the activities that are depended on by set of activities, e.g. unmuting ActivitiesToEdit.

@param ActivitiesToEdit The activities whose parents to search
@param DependencyGraph The graph encoding the activity dependencies
@param bAddEditedAsHardDependencies Whether to add ActivitiesToEdit to the result's HardDependencies
@return The activities to consider as well if ActivitiesToEdit are edited; ActivitiesToEdit is included in HardDependencies if bAddActivitiesToDelete == true.
```

<a id="sym-146280"></a>

## UE::ConcertSyncCore::FOperationErrorResult::FOperationErrorResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryEdition.h, строка 18 · function

```
UE::ConcertSyncCore::FOperationErrorResult::FOperationErrorResult(TOptional<FText> ErrorMessage={})
```

AST · строки 18–20

```
19 Инициализирует — : ErrorMessage(ErrorMessage)
20 Пустое тело функции.
```

<a id="sym-146281"></a>

## UE::ConcertSyncCore::FOperationErrorResult::MakeSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryEdition.h, строка 22 · function

```
FOperationErrorResult UE::ConcertSyncCore::FOperationErrorResult::MakeSuccess()
```

Возвращает результат FOperationErrorResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FOperationErrorResult()
```

<a id="sym-146282"></a>

## UE::ConcertSyncCore::FOperationErrorResult::MakeError

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryEdition.h, строка 23 · function

```
FOperationErrorResult UE::ConcertSyncCore::FOperationErrorResult::MakeError(FText Error)
```

AST · строки 23–23

```
23 Возвращает FOperationErrorResult(MoveTemp(Error))
```

<a id="sym-146283"></a>

## UE::ConcertSyncCore::FOperationErrorResult::WasSuccessful

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryEdition.h, строка 25 · function

```
bool UE::ConcertSyncCore::FOperationErrorResult::WasSuccessful() const
```

AST · строки 25–25

```
25 Возвращает !ErrorMessage.IsSet()
```

<a id="sym-146284"></a>

## UE::ConcertSyncCore::FOperationErrorResult::HadError

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryEdition.h, строка 26 · function

```
bool UE::ConcertSyncCore::FOperationErrorResult::HadError() const
```

AST · строки 26–26

```
26 Возвращает !WasSuccessful()
```

<a id="sym-146285"></a>

## UE::ConcertSyncCore::CombineRequirements

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/HistoryEdition/HistoryEdition.h, строка 30 · prototype

```
TSet<FActivityID> UE::ConcertSyncCore::CombineRequirements(const FHistoryAnalysisResult & ToDelete)
```

[Разбор связанной реализации](symbols-0146.md#sym-145712)

Комментарий исходника

```
Utility functions that converts FHistoryDeletionRequirements into a single TSet.
```

<a id="sym-146286"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::FObjectPathHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 60 · prototype

```
UE::ConcertSyncCore::FObjectPathHierarchy::FObjectPathHierarchy()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146287"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::FObjectPathHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 61 · prototype

```
UE_API UE::ConcertSyncCore::FObjectPathHierarchy::FObjectPathHierarchy(FObjectPathHierarchy && Other)
```

[Разбор связанной реализации](symbols-0146.md#sym-145720)

<a id="sym-146288"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 62 · prototype

```
UE_API FObjectPathHierarchy & UE::ConcertSyncCore::FObjectPathHierarchy::operator =(FObjectPathHierarchy && Other)
```

[Разбор связанной реализации](symbols-0146.md#sym-145721)

<a id="sym-146289"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottom

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 86 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottom(TFunctionRef<ETreeTraversalBehavior (const FChildRelation & Relation)> Callback,const FSoftObjectPath & Start={}) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145722)

Комментарий исходника

```
Traverses the hierarchy in pre-order (root first, then its children), starting at an optional parent object.

Example sequence of callback invocations:
1. (/Game/Maps.Map,							/Game/Maps.Map:PersistentLevel)
2. (/Game/Maps.Map:PersistentLevel,			/Game/Maps.Map:PersistentLevel.Cube)
3. (/Game/Maps.Map:PersistentLevel.Cube,		/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent0)
4. (/Game/Maps.Map:PersistentLevel.Cube,		/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent1)
5. (/Game/Maps.Map:PersistentLevel,			/Game/Maps.Map:PersistentLevel.Sphere)
6. (/Game/Maps.Map:PersistentLevel.Sphere,	/Game/Maps.Map:PersistentLevel.Sphere.StaticMeshComponent0)

@important This lists implicit parents.
For example, if you called AddObject(/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent0), then its outers will be implicitly
considered part of the hierarchy (i.e. /Game/Maps.Map:PersistentLevel.Cube, /Game/Maps.Map:PersistentLevel, /Game/Maps.Map).
Use the FChildRelation to determine whether an object is part of the hiearchy implicitly or explicitly.

Assets without subobjects are not listed.
For example, if you called AddObject(/Game/Maps.Map) and the hierarchy was otherwise empty, Callback would not be invoked.

@param Callback The callback to invoke 
@param Start The object at which to start walking down the hierarchy
```

<a id="sym-146290"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTop

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 110 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTop(TFunctionRef<EBreakBehavior (const FChildRelation & Relation)> Callback,const FSoftObjectPath & Start={}) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145723)

Комментарий исходника

```
Traverses the hierarchy in post-order (children first, then the root), starting at an optional parent object.

Example sequence of callback invocations:
1. (/Game/Maps.Map:PersistentLevel.Cube,		/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent0)
2. (/Game/Maps.Map:PersistentLevel.Cube,		/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent1)
3. (/Game/Maps.Map:PersistentLevel,			/Game/Maps.Map:PersistentLevel.Cube)
4. (/Game/Maps.Map:PersistentLevel.Sphere,	/Game/Maps.Map:PersistentLevel.Sphere.StaticMeshComponent0)
5. (/Game/Maps.Map:PersistentLevel,			/Game/Maps.Map:PersistentLevel.Sphere)
6. (/Game/Maps.Map,							/Game/Maps.Map:PersistentLevel)

@important This lists implicit parents.
For example, if you called AddObject(/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent0), then its outers will be implicitly
considered part of the hierarchy (i.e. /Game/Maps.Map:PersistentLevel.Cube, /Game/Maps.Map:PersistentLevel, /Game/Maps.Map).
Use the FChildRelation to determine whether an object is part of the hiearchy implicitly or explicitly.

Assets without children are not listed.
For example, if you called AddObject(/Game/Maps.Map) and the hierarchy was otherwise empty, Callback would not be invoked.

@param Callback The callback to invoke 
@param Start The object at which to start walking up the hierarchy
```

<a id="sym-146291"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::IsInHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 113 · prototype

```
UE_API TOptional<EHierarchyObjectType> UE::ConcertSyncCore::FObjectPathHierarchy::IsInHierarchy(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145724)

Комментарий исходника

```
@return A valid TOptional if the object is in the hierarchy with the value indicating whether implicitly or explicitly. Unset if the object does not appear in the hierarchy.
```

<a id="sym-146292"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::HasChildren

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 115 · prototype

```
UE_API bool UE::ConcertSyncCore::FObjectPathHierarchy::HasChildren(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145725)

Комментарий исходника

```
@return Whether Object has any subobjects in the hierarchy.
```

<a id="sym-146293"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::IsAssetInHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 117 · prototype

```
UE_API bool UE::ConcertSyncCore::FObjectPathHierarchy::IsAssetInHierarchy(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145726)

Комментарий исходника

```
@return Whether Object is an asset, i.e. a top-level asset that has never have any parents.
```

<a id="sym-146294"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 120 · function

```
bool UE::ConcertSyncCore::FObjectPathHierarchy::IsEmpty() const
```

Возвращает результат AssetNodes.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает AssetNodes.IsEmpty()
```

<a id="sym-146295"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::AddObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 127 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectPathHierarchy::AddObject(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0146.md#sym-145728)

Комментарий исходника

```
Adds Object to the hierarchy. 
Henceforth, the object shall be tracked as EHierarchyObjectType::Explicit.
Calling this more than once has no effect.
```

<a id="sym-146296"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::RemoveObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 135 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectPathHierarchy::RemoveObject(const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-0146.md#sym-145729)

Комментарий исходника

```
Removes Object from the hierarchy.

If the object has no children, the object is removed entirely.
If the object has children, it shall henceforth be tacked as EHierarchyObjectType::Implicit.
```

<a id="sym-146297"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::Clear

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 138 · function

```
void UE::ConcertSyncCore::FObjectPathHierarchy::Clear()
```

AST · строки 138–138

```
138 Вызывает AssetNodes.Reset()
138 Вызывает CachedNodes.Reset()
```

<a id="sym-146298"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::FTreeNode::FTreeNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 148 · function

```
UE::ConcertSyncCore::FObjectPathHierarchy::FTreeNode::FTreeNode(FObjectHierarchyInfo Data)
```

AST · строки 148–150

```
149 Инициализирует — : Data(MoveTemp(Data))
150 Пустое тело функции.
```

<a id="sym-146299"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::FTreeNode::IsAssetNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 151 · function

```
bool UE::ConcertSyncCore::FObjectPathHierarchy::FTreeNode::IsAssetNode() const
```

Результат определяет оператор == для левого операнда Parent и правого операнда nullptr.

AST · строки 151–151

```
151 Возвращает Parent == nullptr
```

<a id="sym-146300"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottomInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 164 · prototype

```
UE_API ETreeTraversalBehavior UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottomInternal(const FObjectHierarchyInfo & Owner,const TArray<TUniquePtr<FTreeNode>> & Nodes,TFunctionRef<ETreeTraversalBehavior (const FChildRelation & Relation)> Callback)
```

[Разбор связанной реализации](symbols-0146.md#sym-145730)

<a id="sym-146301"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTopInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathHierarchy.h, строка 169 · prototype

```
UE_API EBreakBehavior UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTopInternal(const FObjectHierarchyInfo & Owner,const TArray<TUniquePtr<FTreeNode>> & Nodes,TFunctionRef<EBreakBehavior (const FChildRelation & Relation)> Callback)
```

[Разбор связанной реализации](symbols-0146.md#sym-145731)

<a id="sym-146302"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::FObjectPathOuterIterator

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 33 · function

```
UE::ConcertSyncCore::FObjectPathOuterIterator::FObjectPathOuterIterator(const FSoftObjectPath & Start)
```

AST · строки 33–37

```
34 Инициализирует — : Current(Start)
36 Вызывает Advance()
```

<a id="sym-146303"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator ++

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 39 · function

```
void UE::ConcertSyncCore::FObjectPathOuterIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает Advance()
```

<a id="sym-146304"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator bool

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 41 · function

```
UE::ConcertSyncCore::FObjectPathOuterIterator::operator bool() const
```

Возвращает результат Current.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает Current.IsSet()
```

<a id="sym-146305"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator !

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 42 · function

```
bool UE::ConcertSyncCore::FObjectPathOuterIterator::operator !() const
```

AST · строки 42–42

```
42 Возвращает !static_cast<bool>(*this)
```

<a id="sym-146306"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator *

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 44 · function

```
const FSoftObjectPath & UE::ConcertSyncCore::FObjectPathOuterIterator::operator *() const
```

Границы Ctags · строки 44–44

```
44 Вызывает check(Current)
44 Возвращает *Current
```

<a id="sym-146307"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator ->

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 45 · function

```
const FSoftObjectPath * UE::ConcertSyncCore::FObjectPathOuterIterator::operator ->() const
```

Возвращает результат Current.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Current.GetPtrOrNull()
```

<a id="sym-146308"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 47 · function

```
bool UE::ConcertSyncCore::FObjectPathOuterIterator::operator ==(const FObjectPathOuterIterator & Right) const
```

Результат определяет оператор == для левого операнда Current и правого операнда Right.Current.

AST · строки 47–47

```
47 Возвращает Current == Right.Current
```

<a id="sym-146309"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 48 · function

```
bool UE::ConcertSyncCore::FObjectPathOuterIterator::operator !=(const FObjectPathOuterIterator & Right) const
```

Результат определяет оператор != для левого операнда Current и правого операнда Right.Current.

AST · строки 48–48

```
48 Возвращает Current != Right.Current
```

<a id="sym-146310"></a>

## UE::ConcertSyncCore::FObjectPathOuterIterator::Advance

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathOuterIterator.h, строка 54 · function

```
void UE::ConcertSyncCore::FObjectPathOuterIterator::Advance()
```

AST · строки 54–60

```
56 Если (Current)
58   Записывает в Current значение GetOuterPath(*Current)
```

<a id="sym-146311"></a>

## UE::ConcertSyncCore::GetOuterPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathUtils.h, строка 23 · prototype

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::GetOuterPath(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0147.md#sym-146312)

Комментарий исходника

```
Gets the outer of ObjectPath.

Examples:
- GetOuterPath(/Game/Map.Map:PersistentLevel.Actor.Component)	= /Game/Map.Map:PersistentLevel.Actor
- GetOuterPath(/Game/Map.Map:PersistentLevel.Actor)				= /Game/Map.Map:PersistentLevel
- GetOuterPath(/Game/Map.Map:PersistentLevel)					= /Game/Map.Map
- GetOuterPath(/Game/Map.Map)									= unset optional
- GetOuterPath({})												= unset optional

@return The outer of ObjectPath, if there is one. Unset if ObjectPath points to a package.
```

<a id="sym-146312"></a>

## UE::ConcertSyncCore::GetOuterPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectPathUtils.h, строка 28 · function

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::GetOuterPath(const FSoftObjectPath & ObjectPath)
```

AST · строки 28–46

```
30 Если (ObjectPath.IsNull() || !ObjectPath.IsSubobject())
32   Возвращает {}
35 Объявляет — FUtf8String SubPathString = ObjectPath.GetSubPathUtf8String();
36 Объявляет — const int32 CurrentIndex = SubPathString.Find(".", ESearchCase::CaseSensitive, ESearchDir::FromEnd);
37 Если (SubPathString.IsValidIndex(CurrentIndex))
39   Вызывает SubPathString.LeftInline(CurrentIndex)
40   Возвращает FSoftObjectPath{ ObjectPath.GetAssetPath(), *SubPathString }
42 Иначе
44   Возвращает FSoftObjectPath{ ObjectPath.GetAssetPath(), {} }
```

<a id="sym-146313"></a>

## UE::ConcertSyncCore::IsActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectUtils.h, строка 11 · prototype

```
bool UE::ConcertSyncCore::IsActor(const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-0146.md#sym-145732)

Комментарий исходника

```
@return Checks whether the given object is an actor.
```

<a id="sym-146314"></a>

## UE::ConcertSyncCore::GetActorOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectUtils.h, строка 14 · prototype

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::GetActorOf(const FSoftObjectPath & Subobject)
```

[Разбор связанной реализации](symbols-0146.md#sym-145733)

Комментарий исходника

```
@return Get the owning actor of Subobject. If Subobject is an actor, then this returns unset.
```

<a id="sym-146315"></a>

## UE::ConcertSyncCore::GetActorPathIn

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectUtils.h, строка 16 · function

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::GetActorPathIn(const FSoftObjectPath & Path)
```

AST · строки 16–16

```
16 Возвращает IsActor(Path) ? TOptional(Path) : GetActorOf(Path)
```

<a id="sym-146316"></a>

## UE::ConcertSyncCore::ExtractObjectNameFromPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectUtils.h, строка 19 · prototype

```
FUtf8String UE::ConcertSyncCore::ExtractObjectNameFromPath(const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-0146.md#sym-145734)

Комментарий исходника

```
@return Gets the last object name in the subpath.
```

<a id="sym-146317"></a>

## UE::ConcertSyncCore::ReplaceActorInPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Misc/ObjectUtils.h, строка 42 · prototype

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::ReplaceActorInPath(const FSoftObjectPath & OldPath,const FSoftObjectPath & NewActor)
```

[Разбор связанной реализации](symbols-0146.md#sym-145735)

Комментарий исходника

```
Replaces the package path and actor name from NewActor witht that of NewActor.

Valid example 1:
- OldPath:		/Game/OldMap.OldMap:PersistentLevel.OldActor.Subobject
- NewActor:		/Game/NewMap.NewMap:PersistentLevel.NewActor
- Result:		/Game/NewMap.NewMap:PersistentLevel.NewActor.Subobject

Invalid examples:
- Missing actor path:
- OldPath:		/Game/Map.Map.Actor,	NewPath: /Game/Map.Map
- OldPath:		/Game/Map.Map,			NewPath: /Game/Map.Map.Actor
- Subobject in NewActor are not allowed:
- OldPath:		/Game/Map.Map:PersistentLevel.OldActor.Subobject
- NewActor:		/Game/Map.Map:PersistentLevel.NewActor.Subobject

@param OldPath A path to an object in a UWorld in which the actor is supposed to be replaced
@param NewActor A path to an actor

@return The replaced object paths. Unset if the arguments were invalid.
```

<a id="sym-146318"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::__anonf2275db80102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/AuthorityConflictSharedUtils.h, строка 48 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::__anonf2275db80102(const FGuid&, const FGuid&, const FConcertPropertyChain&)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает EBreakBehavior::Break
```

<a id="sym-146319"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/AuthorityConflictSharedUtils.h, строка 43 · prototype

```
EAuthorityConflict UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts(const FGuid & ClientId,const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & OverwriteProperties,const IReplicationGroundTruth & GroundTruth,FProcessAuthorityConflict ProcessConflict=[](const FGuid &,const FGuid &,const FConcertPropertyChain &){})
```

[Разбор связанной реализации](symbols-0146.md#sym-145739)

Комментарий исходника

```
Enumerates all authority conflicts, if any, that would occur if Object were to be replicated with the given Properties.

@param ClientId The client that wants to take authority 
@param Object Describes the object, the client, and the stream to be replicated.
@param OverwriteProperties The properties that will be registered with the object (i.e. not what IClientInfoSource reports currently)
@param GroundTruth Provides information about clients. On the server, it is the definite state whereas on client machines it would be
what the local client thinks what the server state is.
@param ProcessConflict Callback to be called for each permutation of conflicting client, stream and property.

@return Whether there were any conflicts
```

<a id="sym-146320"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/AuthorityConflictSharedUtils.h, строка 59 · prototype

```
void UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest(FConcertReplication_ChangeAuthority_Request & Request,const FGuid & SendingClient,const IReplicationGroundTruth & GroundTruth)
```

[Разбор связанной реализации](symbols-0146.md#sym-145742)

Комментарий исходника

```
Removes entries from Request that would generate conflicts.

@param Request The request to clense
@param SendingClient The client that will send the request
@param GroundTruth Provides information about clients. On the server, it is the definite state whereas on client machines it would be
what the local client thinks what the server state is.
```

<a id="sym-146321"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/AuthorityConflictSharedUtils.h, строка 69 · prototype

```
void UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest(FConcertReplication_ChangeStream_Request & Request,const FGuid & SendingClient,const IReplicationGroundTruth & GroundTruth)
```

[Разбор связанной реализации](symbols-0146.md#sym-145744)

Комментарий исходника

```
Removes entries from Request that would generate conflicts.

@param Request The request to clense
@param SendingClient The client that will send the request
@param GroundTruth Provides information about clients. On the server, it is the definite state whereas on client machines it would be
what the local client thinks what the server state is.
```

<a id="sym-146322"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachRemovedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 29 · prototype

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachRemovedObject(const FConcertReplication_ChangeStream_Request & Request,const TArray<FConcertReplicationStream> & ExistingStreams,TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID &)> Callback)
```

[Разбор связанной реализации](symbols-0146.md#sym-145746)

Комментарий исходника

```
Iterates through all objects that are removed and therefore the requesting client would lose authority over.
This function assumes that Request was validated.

@param Request The request to parse
@param ExistingStreams The streams the request would be applied to
@param Callback The callback to process the objects
```

<a id="sym-146323"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachAddedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 43 · prototype

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachAddedObject(const FConcertReplication_ChangeStream_Request & Request,const TArray<FConcertReplicationStream> & ExistingStreams,TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID &)> Callback)
```

[Разбор связанной реализации](symbols-0146.md#sym-145747)

Комментарий исходника

```
Iterates through all objects that are added by Request but not yet in ExistingStreams.
This function assumes that Request was validated.

@param Request The request to parse
@param ExistingStreams The streams the request would be applied to
@param Callback The callback to process the objects
```

<a id="sym-146324"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 54 · prototype

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedRequest(const FConcertReplication_ChangeStream_Request & Request,IN OUT TArray<FConcertReplicationStream> & StreamsToModify)
```

Комментарий исходника

```
Modifies RegisteredStreams as described by the request without validating that the Request is valid to apply.
@param Request The request to parse
@param StreamsToModify The streams to apply the request to
```

<a id="sym-146325"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedFrequencyChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 68 · prototype

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedFrequencyChanges(const FConcertReplication_ChangeStream_Frequency & Request,FConcertStreamFrequencySettings & SettingsToModify)
```

[Разбор связанной реализации](symbols-0146.md#sym-145750)

Комментарий исходника

```
Modifies StreamToModify as described by the request.

Validate the request before calling.
This function does use ensure conditions where it makes sense but it does not check all failure cases.

@param Request The request to parse
@param SettingsToModify The streams to apply the request to
```

<a id="sym-146326"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ValidateFrequencyChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 81 · prototype

```
bool UE::ConcertSyncCore::Replication::ChangeStreamUtils::ValidateFrequencyChanges(const FConcertReplication_ChangeStream_Request & Request,const TConstArrayView<FConcertReplicationStream> & Streams,OUT FConcertReplication_ChangeStream_FrequencyResponse * OptionalErrors=nullptr)
```

Комментарий исходника

```
Validates a FConcertReplication_ChangeStream_Request and optionally outputs the errors into OptionalErrors if set.

@param Request The request to validate. Note that the full request is needed (if an object is added through this
@param Streams The streams array Request would be run on
@param OptionalErrors Errors are written into this struct if set

@return Whether Request is valid to apply to Streams
```

<a id="sym-146327"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::IterateInvalidEntries

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 88 · prototype

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::IterateInvalidEntries(const FConcertObjectReplicationMap & ReplicationMap,TFunctionRef<EBreakBehavior (const FSoftObjectPath &,const FConcertReplicatedObjectInfo &)> Callback)
```

[Разбор связанной реализации](symbols-0146.md#sym-145756)

Комментарий исходника

```
Iterates entries with incomplete data, which are entries for which IsValidForSendingToServer returns false.
```

<a id="sym-146328"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::BuildRequestFromDiff

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ChangeStreamSharedUtils.h, строка 103 · prototype

```
FConcertReplication_ChangeStream_Request UE::ConcertSyncCore::Replication::ChangeStreamUtils::BuildRequestFromDiff(const FGuid & StreamId,const FConcertObjectReplicationMap & Base,const FConcertObjectReplicationMap & Desired)
```

[Разбор связанной реализации](symbols-0146.md#sym-145759)

Комментарий исходника

```
Builds PutObject and RemoveObject requests that would transform Base to Desired.

The state of an object in a replication map is only valid if all its members have values:
that means the class is non-null and not the property selection is non-empty.
This function enforces (and ensure()s) that the Base and Desired states are valid.
The changes are validated using FConcertChangeStream_PutObject's factories MakeFromInfo and MakeFromChange.

@param StreamId The ID of the changed stream: it is inserted into the request
@param Base The base stream
@param Desired The state the stream should end up in 
@return A semantically correct FConcertChangeStream_Request which Base to Desired (note is can be rejected due to authority conflicts).
```

<a id="sym-146329"></a>

## FConcertAuthorityConflictArray::FindOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/AuthorityConflict.h, строка 34 · function

```
FConcertAuthorityConflict & FConcertAuthorityConflictArray::FindOrAdd(const FConcertObjectInStreamID & AttemptedObject)
```

Границы Ctags · строки 34–47

```
36 Объявляет — FConcertAuthorityConflict* Result = Conflicts.FindByPredicate([&AttemptedObject](const FConcertAuthorityConflict& Conflict) { return Conflict.AttemptedObject == AttemptedObject; });
40 Если (Result)
42   Возвращает *Result
45 Объявляет — const int32 Index = Conflicts.Add({ AttemptedObject });
46 Возвращает Conflicts[Index]
```

<a id="sym-146330"></a>

## FConcertAuthorityConflictArray::FindOrAdd::__anon3f710ff90102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/AuthorityConflict.h, строка 37 · function

```
FConcertAuthorityConflictArray::FindOrAdd::__anon3f710ff90102(const FConcertAuthorityConflict& Conflict)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&AttemptedObject]
38 Возвращает Conflict.AttemptedObject == AttemptedObject
```

<a id="sym-146331"></a>

## FConcertQueriedClientInfo::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ClientQueriedInfo.h, строка 51 · function

```
bool FConcertQueriedClientInfo::IsEmpty() const
```

AST · строки 51–51

```
51 Возвращает Streams.IsEmpty() && Authority.IsEmpty()
```

<a id="sym-146332"></a>

## FConcertQueriedClientInfo::HasAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ClientQueriedInfo.h, строка 54 · function

```
bool FConcertQueriedClientInfo::HasAuthority(const FConcertObjectInStreamID & Object) const
```

AST · строки 54–58

```
56 Объявляет — const FConcertAuthorityClientInfo* Info = Authority.FindByPredicate([StreamId = Object.StreamId](const FConcertAuthorityClientInfo& Info){ return Info.StreamId == StreamId; });
57 Возвращает Info && Info->AuthoredObjects.Contains(Object.Object)
```

<a id="sym-146333"></a>

## FConcertQueriedClientInfo::HasAuthority::__anonbfe05d580102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ClientQueriedInfo.h, строка 56 · function

```
FConcertQueriedClientInfo::HasAuthority::__anonbfe05d580102(const FConcertAuthorityClientInfo& Info)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [StreamId = Object.StreamId]
56 Возвращает Info.StreamId == StreamId
```

<a id="sym-146334"></a>

## FConcertPropertyChain::CreateFromPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 23 · prototype

```
UE_API TOptional<FConcertPropertyChain> FConcertPropertyChain::CreateFromPath(const UStruct & Class,const TArray<FName> & NamePath)
```

[Разбор связанной реализации](symbols-0146.md#sym-145760)

Комментарий исходника

```
Constructs a FConcertPropertyChain from a path if it is valid. If you need to create many paths in one go, use PropertyUtils::BulkConstructConcertChainsFromPaths instead.
```

<a id="sym-146335"></a>

## FConcertPropertyChain::FConcertPropertyChain

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 25 · prototype

```
FConcertPropertyChain::FConcertPropertyChain()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146336"></a>

## FConcertPropertyChain::FConcertPropertyChain

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 30 · prototype

```
UE_API FConcertPropertyChain::FConcertPropertyChain(const FArchiveSerializedPropertyChain * OptionalChain,const FProperty & LeafProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145762)

Комментарий исходника

```
@param OptionalChain The chain leading up to LeafProperty. If it is a root property it can either be empty or nullptr. This mimics the behaviours of FArchive.
@param LeafProperty The property the chain leads to. It will be the last property in PathToProperty. This can be the inner property of a container but ONLY for primitive types (float, etc.) or structs with a custom Serialize function.
```

<a id="sym-146337"></a>

## FConcertPropertyChain::GetLeafProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 33 · function

```
FName FConcertPropertyChain::GetLeafProperty() const
```

AST · строки 33–33

```
33 Возвращает IsEmpty() ? NAME_None : PathToProperty[PathToProperty.Num() - 1]
```

<a id="sym-146338"></a>

## FConcertPropertyChain::GetRootProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 34 · function

```
FName FConcertPropertyChain::GetRootProperty() const
```

AST · строки 34–34

```
34 Возвращает IsEmpty() ? NAME_None : PathToProperty[0]
```

<a id="sym-146339"></a>

## FConcertPropertyChain::IsRootProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 35 · function

```
bool FConcertPropertyChain::IsRootProperty() const
```

AST · строки 35–35

```
35 Возвращает PathToProperty.Num() == 1
```

<a id="sym-146340"></a>

## FConcertPropertyChain::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 36 · function

```
bool FConcertPropertyChain::IsEmpty() const
```

Возвращает результат PathToProperty.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает PathToProperty.IsEmpty()
```

<a id="sym-146341"></a>

## FConcertPropertyChain::IsParentOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 39 · function

```
bool FConcertPropertyChain::IsParentOf(const FConcertPropertyChain & ChildToCheck) const
```

Возвращает результат ChildToCheck.IsChildOf с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ChildToCheck.IsChildOf(*this)
```

<a id="sym-146342"></a>

## FConcertPropertyChain::IsChildOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 42 · prototype

```
UE_API bool FConcertPropertyChain::IsChildOf(const FConcertPropertyChain & ParentToCheck) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145763)

Комментарий исходника

```
@return Whether the leaf property is a child of the given property chain.
```

<a id="sym-146343"></a>

## FConcertPropertyChain::IsDirectChildOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 44 · prototype

```
UE_API bool FConcertPropertyChain::IsDirectChildOf(const FConcertPropertyChain & ParentToCheck) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145764)

Комментарий исходника

```
@return Whether the leaf property is a direct child of the given property chain.
```

<a id="sym-146344"></a>

## FConcertPropertyChain::MatchesExactly

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 52 · prototype

```
UE_API bool FConcertPropertyChain::MatchesExactly(const FArchiveSerializedPropertyChain * OptionalChain,const FProperty & LeafProperty) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145765)

Комментарий исходника

```
Utility for checking whether this path corresponds to OptionalChain leading to LeafProperty.

@param OptionalChain Contains all properties leading up to the LeafProperty. You can skip inner container properties.
@param LeafProperty The last property
@return Whether OptionalChain and LeafProperty correspond to this path.
```

<a id="sym-146345"></a>

## FConcertPropertyChain::ResolveProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 55 · prototype

```
UE_API FProperty * FConcertPropertyChain::ResolveProperty(const UStruct & Class,bool bLogOnFail=true) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145766)

Комментарий исходника

```
@return Attempts to resolve this property given the class
```

<a id="sym-146346"></a>

## FConcertPropertyChain::GetParent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 58 · prototype

```
UE_API FConcertPropertyChain FConcertPropertyChain::GetParent() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145767)

Комментарий исходника

```
@return The property immediately before the current one in the chain
```

<a id="sym-146347"></a>

## FConcertPropertyChain::GetRootParent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 60 · prototype

```
UE_API FConcertPropertyChain FConcertPropertyChain::GetRootParent() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145768)

Комментарий исходника

```
@return The root-most parent in the chain.
```

<a id="sym-146348"></a>

## FConcertPropertyChain::GetPathToProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 62 · function

```
const TArray<FName> & FConcertPropertyChain::GetPathToProperty() const
```

Границы Ctags · строки 62–62

```
62 Возвращает PathToProperty
```

<a id="sym-146349"></a>

## FConcertPropertyChain::ToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 69 · prototype

```
UE_API FString FConcertPropertyChain::ToString(EToStringMethod Method=EToStringMethod::Path) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145769)

<a id="sym-146350"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 71 · function

```
bool operator ==(const FConcertPropertyChain & Left,const FConcertPropertyChain & Right)
```

Результат определяет оператор == для левого операнда Left.PathToProperty и правого операнда Right.PathToProperty.

AST · строки 71–71

```
71 Возвращает Left.PathToProperty == Right.PathToProperty
```

<a id="sym-146351"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 72 · function

```
bool operator !=(const FConcertPropertyChain & Left,const FConcertPropertyChain & Right)
```

AST · строки 72–72

```
72 Возвращает !(Left == Right)
```

<a id="sym-146352"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 74 · function

```
bool operator ==(const FConcertPropertyChain & Left,const TArray<FName> & Path)
```

Результат определяет оператор == для левого операнда Left.PathToProperty и правого операнда Path.

AST · строки 74–74

```
74 Возвращает Left.PathToProperty == Path
```

<a id="sym-146353"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 75 · function

```
bool operator !=(const FConcertPropertyChain & Left,const TArray<FName> & Path)
```

Результат определяет оператор != для левого операнда Left.PathToProperty и правого операнда Path.

AST · строки 75–75

```
75 Возвращает Left.PathToProperty != Path
```

<a id="sym-146354"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 77 · function

```
bool operator ==(const TArray<FName> & Path,const FConcertPropertyChain & Left)
```

Результат определяет оператор == для левого операнда Left.PathToProperty и правого операнда Path.

AST · строки 77–77

```
77 Возвращает Left.PathToProperty == Path
```

<a id="sym-146355"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 78 · function

```
bool operator !=(const TArray<FName> & Path,const FConcertPropertyChain & Left)
```

Результат определяет оператор != для левого операнда Left.PathToProperty и правого операнда Path.

AST · строки 78–78

```
78 Возвращает Left.PathToProperty != Path
```

<a id="sym-146356"></a>

## FConcertPropertySelection::OverlapsWith

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 142 · function

```
bool FConcertPropertySelection::OverlapsWith(const FConcertPropertySelection & Other) const
```

Возвращает результат EnumeratePropertyOverlaps с аргументами ReplicatedProperties, Other.ReplicatedProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает EnumeratePropertyOverlaps(ReplicatedProperties, Other.ReplicatedProperties)
```

<a id="sym-146357"></a>

## FConcertPropertySelection::Includes

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 145 · function

```
bool FConcertPropertySelection::Includes(const FConcertPropertySelection & Other) const
```

Возвращает результат ReplicatedProperties.Includes с аргументами Other.ReplicatedProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает ReplicatedProperties.Includes(Other.ReplicatedProperties)
```

<a id="sym-146358"></a>

## FConcertPropertySelection::DiscoverAndAddImplicitParentProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 153 · prototype

```
UE_API void FConcertPropertySelection::DiscoverAndAddImplicitParentProperties()
```

[Разбор связанной реализации](symbols-0146.md#sym-145771)

Комментарий исходника

```
Adds all parent properties if they are missing.

Suppose ReplicatedProperties = { ["Vector", "X"] }.
After execution, it would be { ["Vector", "X"], ["Vector"] }
```

<a id="sym-146359"></a>

## FConcertPropertySelection::__anon11f442370102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 164 · function

```
FConcertPropertySelection::__anon11f442370102(const FConcertPropertyChain&)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает EBreakBehavior::Break
```

<a id="sym-146360"></a>

## FConcertPropertySelection::EnumeratePropertyOverlaps

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 161 · prototype

```
UE_API bool FConcertPropertySelection::EnumeratePropertyOverlaps(const TSet<FConcertPropertyChain> & First,const TSet<FConcertPropertyChain> & Second,TFunctionRef<EBreakBehavior (const FConcertPropertyChain &)> Callback=[](const FConcertPropertyChain &){})
```

[Разбор связанной реализации](symbols-0146.md#sym-145772)

Комментарий исходника

```
Determines all properties that overlap.
This algorithm is strictly O(n^2) but runs O(n) on average.

@return Whether there were any property overlaps.
```

<a id="sym-146361"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 167 · function

```
bool operator ==(const FConcertPropertySelection & Left,const FConcertPropertySelection & Right)
```

AST · строки 167–170

```
169 Возвращает Left.ReplicatedProperties.Num() == Right.ReplicatedProperties.Num() && Left.Includes(Right)
```

<a id="sym-146362"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 171 · function

```
bool operator !=(const FConcertPropertySelection & Left,const FConcertPropertySelection & Right)
```

AST · строки 171–174

```
173 Возвращает !(Left == Right)
```

<a id="sym-146363"></a>

## UE::ConcertSyncCore::ComputeHashForPropertyChainContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 183 · prototype

```
uint32 UE::ConcertSyncCore::ComputeHashForPropertyChainContent(const TArray<FName> & PropertyChain)
```

[Разбор связанной реализации](symbols-0146.md#sym-145773)

Комментарий исходника

```
Implementation of hashing FConcertPropertyChain. Allows you to use TSet::ContainsByHash without constructing a FConcertPropertyChain, which is expensive because it searches the property tree.
You can rely on the fact that this function is either updated or deprecated when the hasing algorithm for FConcertPropertyChain is changed.
```

<a id="sym-146364"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ConcertPropertySelection.h, строка 185 · function

```
uint32 GetTypeHash(const FConcertPropertyChain & Chain)
```

AST · строки 185–189

```
188 Возвращает UE::ConcertSyncCore::ComputeHashForPropertyChainContent(Chain.GetPathToProperty())
```

<a id="sym-146365"></a>

## FConcertObjectInStreamID::ToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 22 · function

```
FString FConcertObjectInStreamID::ToString() const
```

AST · строки 22–22

```
22 Возвращает FString::Printf(TEXT("StreamId: %s, Object: %s"), *StreamId.ToString(), *Object.ToString())
```

<a id="sym-146366"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 24 · function

```
bool operator ==(const FConcertObjectInStreamID & Left,const FConcertObjectInStreamID & Right)
```

AST · строки 24–27

```
26 Возвращает Left.StreamId == Right.StreamId && Left.Object == Right.Object
```

<a id="sym-146367"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 29 · function

```
bool operator !=(const FConcertObjectInStreamID & Left,const FConcertObjectInStreamID & Right)
```

AST · строки 29–32

```
31 Возвращает !(Left == Right)
```

<a id="sym-146368"></a>

## FConcertReplicatedObjectId::ToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 44 · function

```
FString FConcertReplicatedObjectId::ToString() const
```

AST · строки 44–44

```
44 Возвращает FString::Printf(TEXT("StreamId: %s, Object: %s, Sender: %s"), *StreamId.ToString(), *Object.ToString(), *SenderEndpointId.ToString())
```

<a id="sym-146369"></a>

## FConcertReplicatedObjectId::ToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 45 · function

```
FString FConcertReplicatedObjectId::ToString(const FString & ClientName) const
```

AST · строки 45–45

```
45 Возвращает FString::Printf(TEXT("StreamId: %s, Object: %s, Sender: %s"), *StreamId.ToString(), *Object.ToString(), *ClientName)
```

<a id="sym-146370"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 47 · function

```
bool operator ==(const FConcertReplicatedObjectId & Left,const FConcertReplicatedObjectId & Right)
```

AST · строки 47–51

```
49 Возвращает Left.SenderEndpointId == Right.SenderEndpointId && static_cast<const FConcertObjectInStreamID&>(Left) == static_cast<const FConcertObjectInStreamID&>(Right)
```

<a id="sym-146371"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 53 · function

```
bool operator !=(const FConcertReplicatedObjectId & Left,const FConcertReplicatedObjectId & Right)
```

AST · строки 53–56

```
55 Возвращает !(Left == Right)
```

<a id="sym-146372"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 68 · prototype

```
uint32 GetTypeHash(const FConcertObjectInStreamID & StreamObject)
```

[Разбор связанной реализации](symbols-0146.md#sym-145774)

<a id="sym-146373"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectIds.h, строка 69 · prototype

```
uint32 GetTypeHash(const FConcertReplicatedObjectId & StreamObject)
```

[Разбор связанной реализации](symbols-0146.md#sym-145775)

<a id="sym-146374"></a>

## FConcertReplicatedObjectInfo::Make

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 23 · function

```
FConcertReplicatedObjectInfo FConcertReplicatedObjectInfo::Make(const UObject & Object)
```

AST · строки 23–26

```
25 Возвращает { Object.GetClass() }
```

<a id="sym-146375"></a>

## FConcertReplicatedObjectInfo::IsValidForSendingToServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 29 · function

```
bool FConcertReplicatedObjectInfo::IsValidForSendingToServer() const
```

AST · строки 29–33

```
31 Возвращает ClassPath.IsValid() && !PropertySelection.ReplicatedProperties.IsEmpty()
```

<a id="sym-146376"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 35 · function

```
bool operator ==(const FConcertReplicatedObjectInfo & Left,const FConcertReplicatedObjectInfo & Right)
```

AST · строки 35–39

```
37 Возвращает Left.ClassPath == Right.ClassPath && Left.PropertySelection == Right.PropertySelection
```

<a id="sym-146377"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 40 · function

```
bool operator !=(const FConcertReplicatedObjectInfo & Left,const FConcertReplicatedObjectInfo & Right)
```

AST · строки 40–43

```
42 Возвращает !(Left == Right)
```

<a id="sym-146378"></a>

## FConcertObjectReplicationMap::HasProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 62 · function

```
bool FConcertObjectReplicationMap::HasProperties(const FSoftObjectPath & ObjectPath) const
```

AST · строки 62–66

```
64 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = ReplicatedObjects.Find(ObjectPath);
65 Возвращает ObjectInfo && !ObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty()
```

<a id="sym-146379"></a>

## FConcertObjectReplicationMap::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 69 · function

```
bool FConcertObjectReplicationMap::IsEmpty() const
```

Возвращает результат ReplicatedObjects.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает ReplicatedObjects.IsEmpty()
```

<a id="sym-146380"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 74 · function

```
bool operator ==(const FConcertObjectReplicationMap & Left,const FConcertObjectReplicationMap & Right)
```

Возвращает результат Left.ReplicatedObjects.OrderIndependentCompareEqual с аргументами Right.ReplicatedObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Left.ReplicatedObjects.OrderIndependentCompareEqual(Right.ReplicatedObjects)
```

<a id="sym-146381"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ObjectReplicationMap.h, строка 78 · function

```
bool operator !=(const FConcertObjectReplicationMap & Left,const FConcertObjectReplicationMap & Right)
```

AST · строки 78–81

```
80 Возвращает !(Left == Right)
```

<a id="sym-146382"></a>

## FConcertObjectReplicationSettings::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 52 · function

```
bool FConcertObjectReplicationSettings::IsValid() const
```

AST · строки 52–52

```
52 Возвращает ReplicationMode == EConcertObjectReplicationMode::Realtime || ReplicationRate > 0
```

<a id="sym-146383"></a>

## FConcertObjectReplicationSettings::CanProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 59 · function

```
UE::ConcertSyncCore::ECanProcessObject FConcertObjectReplicationSettings::CanProcessObject(const double LastTimeProcessed,const double Now=FPlatformTime::Seconds ()) const
```

AST · строки 59–73

```
61 Выбор ветви — switch (ReplicationMode)
63   Ветка EConcertObjectReplicationMode::SpecifiedRate
64     Возвращает LastTimeProcessed + GetUpdateIntervalInSeconds() <= Now ? UE::ConcertSyncCore::ECanProcessObject::CanProcess : UE::ConcertSyncCore::ECanProcessObject::TooEarly
68   Ветка EConcertObjectReplicationMode::Realtime
68     Возвращает UE::ConcertSyncCore::ECanProcessObject::CanProcess
69   Ветка default
70     Вызывает checkNoEntry()
71     Возвращает UE::ConcertSyncCore::ECanProcessObject::CanProcess
```

<a id="sym-146384"></a>

## FConcertObjectReplicationSettings::GetUpdateIntervalInSeconds

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 76 · function

```
double FConcertObjectReplicationSettings::GetUpdateIntervalInSeconds() const
```

AST · строки 76–81

```
78 Возвращает ReplicationMode == EConcertObjectReplicationMode::Realtime ? 0.0 : 1.0 / static_cast<double>(ReplicationRate)
```

<a id="sym-146385"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 83 · function

```
bool operator ==(const FConcertObjectReplicationSettings & Left,const FConcertObjectReplicationSettings & Right)
```

AST · строки 83–87

```
85 Возвращает Left.ReplicationMode == Right.ReplicationMode && Left.ReplicationRate == Right.ReplicationRate
```

<a id="sym-146386"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 88 · function

```
bool operator !=(const FConcertObjectReplicationSettings & Left,const FConcertObjectReplicationSettings & Right)
```

AST · строки 88–91

```
90 Возвращает !(Left == Right)
```

<a id="sym-146387"></a>

## operator <

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 94 · function

```
bool operator <(const FConcertObjectReplicationSettings & Left,const FConcertObjectReplicationSettings & Right)
```

AST · строки 94–103

```
96 Объявляет — const bool bLeftIsRealtime = Left.ReplicationMode == EConcertObjectReplicationMode::Realtime;
97 Объявляет — const bool bRightIsRealtime = Right.ReplicationMode == EConcertObjectReplicationMode::Realtime;
98 Если (bLeftIsRealtime || bRightIsRealtime)
100   Возвращает !bLeftIsRealtime && bRightIsRealtime
102 Возвращает Left.ReplicationRate < Right.ReplicationRate
```

<a id="sym-146388"></a>

## operator <=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 105 · function

```
bool operator <=(const FConcertObjectReplicationSettings & Left,const FConcertObjectReplicationSettings & Right)
```

AST · строки 105–114

```
107 Объявляет — const bool bLeftIsRealtime = Left.ReplicationMode == EConcertObjectReplicationMode::Realtime;
108 Объявляет — const bool bRightIsRealtime = Right.ReplicationMode == EConcertObjectReplicationMode::Realtime;
109 Если (bLeftIsRealtime || bRightIsRealtime)
111   Возвращает bRightIsRealtime
113 Возвращает Left.ReplicationRate <= Right.ReplicationRate
```

<a id="sym-146389"></a>

## FConcertStreamFrequencySettings::GetSettingsFor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 135 · function

```
const FConcertObjectReplicationSettings & FConcertStreamFrequencySettings::GetSettingsFor(const FSoftObjectPath & Object) const
```

Границы Ctags · строки 135–139

```
137 Объявляет — const FConcertObjectReplicationSettings* Settings = ObjectOverrides.Find(Object);
138 Возвращает Settings ? *Settings : Defaults
```

<a id="sym-146390"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 141 · function

```
bool operator ==(const FConcertStreamFrequencySettings & Left,const FConcertStreamFrequencySettings & Right)
```

AST · строки 141–145

```
143 Возвращает Left.Defaults == Right.Defaults && Left.ObjectOverrides.OrderIndependentCompareEqual(Right.ObjectOverrides)
```

<a id="sym-146391"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationFrequencySettings.h, строка 146 · function

```
bool operator !=(const FConcertStreamFrequencySettings & Left,const FConcertStreamFrequencySettings & Right)
```

AST · строки 146–149

```
148 Возвращает !(Left == Right)
```

<a id="sym-146392"></a>

## FConcertBaseStreamInfo::Clone

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationStream.h, строка 61 · prototype

```
FConcertBaseStreamInfo FConcertBaseStreamInfo::Clone(UE::ConcertSyncCore::EReplicationStreamCloneFlags Flags=UE::ConcertSyncCore::EReplicationStreamCloneFlags::None) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146397)

Комментарий исходника

```
Util for efficiently cloning stream info and optionally skipping some info.
```

<a id="sym-146393"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationStream.h, строка 63 · function

```
bool operator ==(const FConcertBaseStreamInfo & Left,const FConcertBaseStreamInfo & Right)
```

AST · строки 63–68

```
65 Возвращает Left.Identifier == Right.Identifier && Left.ReplicationMap == Right.ReplicationMap && Left.FrequencySettings == Right.FrequencySettings
```

<a id="sym-146394"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationStream.h, строка 69 · function

```
bool operator !=(const FConcertBaseStreamInfo & Left,const FConcertBaseStreamInfo & Right)
```

AST · строки 69–72

```
71 Возвращает !(Left == Right)
```

<a id="sym-146395"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationStream.h, строка 101 · function

```
bool operator ==(const FConcertReplicationStream & Left,const FConcertReplicationStream & Right)
```

Результат определяет оператор == для левого операнда Left.BaseDescription и правого операнда Right.BaseDescription.

AST · строки 101–104

```
103 Возвращает Left.BaseDescription == Right.BaseDescription
```

<a id="sym-146396"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationStream.h, строка 105 · function

```
bool operator !=(const FConcertReplicationStream & Left,const FConcertReplicationStream & Right)
```

AST · строки 105–108

```
107 Возвращает !(Left == Right)
```

<a id="sym-146397"></a>

## FConcertBaseStreamInfo::Clone

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Data/ReplicationStream.h, строка 111 · function

```
FConcertBaseStreamInfo FConcertBaseStreamInfo::Clone(UE::ConcertSyncCore::EReplicationStreamCloneFlags Flags) const
```

AST · строки 111–137

```
113 Объявляет — using namespace UE::ConcertSyncCore;
114 Объявляет — FConcertBaseStreamInfo Result { Identifier };
116 Объявляет — const TMap<FSoftObjectPath, FConcertReplicatedObjectInfo>& ReplicatedObjects = ReplicationMap.ReplicatedObjects;
117 Если (EnumHasAnyFlags(Flags, EReplicationStreamCloneFlags::SkipProperties) && !ReplicationMap.IsEmpty())
120   Вызывает Result.ReplicationMap.ReplicatedObjects.Reserve(ReplicatedObjects.Num())
121   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ObjectInfo : ReplicatedObjects)
123     Вызывает Result.ReplicationMap.ReplicatedObjects.Add(ObjectInfo.Key, { ObjectInfo.Value.ClassPath })
126 Иначе
128   Записывает в Result.ReplicationMap значение ReplicationMap
131 Если (!EnumHasAnyFlags(Flags, EReplicationStreamCloneFlags::SkipFrequency))
133   Записывает в Result.FrequencySettings значение FrequencySettings
136 Возвращает Result
```

<a id="sym-146398"></a>

## UE::ConcertSyncCore::FFullObjectFormat::CreateReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/FullObjectFormat.h, строка 27 · prototype

```
UE_API TOptional<FConcertSessionSerializedPayload> UE::ConcertSyncCore::FFullObjectFormat::CreateReplicationEvent(UObject & Object,FAllowPropertyFunc IsPropertyAllowedFunc)
```

[Разбор связанной реализации](symbols-0146.md#sym-145781)

Комментарий исходника

```
~ Begin FFullObjectFormat Interface
```

<a id="sym-146399"></a>

## UE::ConcertSyncCore::FFullObjectFormat::ClearInternalCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/FullObjectFormat.h, строка 28 · function

```
void UE::ConcertSyncCore::FFullObjectFormat::ClearInternalCache(TArrayView<UObject> ObjectsToClear)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-146400"></a>

## UE::ConcertSyncCore::FFullObjectFormat::CombineReplicationEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/FullObjectFormat.h, строка 29 · prototype

```
UE_API void UE::ConcertSyncCore::FFullObjectFormat::CombineReplicationEvents(FConcertSessionSerializedPayload & Base,const FConcertSessionSerializedPayload & Newer)
```

[Разбор связанной реализации](symbols-0146.md#sym-145782)

<a id="sym-146401"></a>

## UE::ConcertSyncCore::FFullObjectFormat::ApplyReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/FullObjectFormat.h, строка 30 · prototype

```
UE_API void UE::ConcertSyncCore::FFullObjectFormat::ApplyReplicationEvent(UObject & Object,const FConcertSessionSerializedPayload & Payload,const FOnPropertyVisitedFunc & OnPrePropertySerialized)
```

[Разбор связанной реализации](symbols-0146.md#sym-145783)

<a id="sym-146402"></a>

## UE::ConcertSyncCore::IObjectReplicationFormat::CreateReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/IObjectReplicationFormat.h, строка 46 · prototype

```
TOptional<FConcertSessionSerializedPayload> UE::ConcertSyncCore::IObjectReplicationFormat::CreateReplicationEvent(UObject & Object,FAllowPropertyFunc IsPropertyAllowedFunc)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146403"></a>

## UE::ConcertSyncCore::IObjectReplicationFormat::ClearInternalCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/IObjectReplicationFormat.h, строка 52 · prototype

```
void UE::ConcertSyncCore::IObjectReplicationFormat::ClearInternalCache(TArrayView<UObject> ObjectsToClear)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146404"></a>

## UE::ConcertSyncCore::IObjectReplicationFormat::CombineReplicationEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/IObjectReplicationFormat.h, строка 61 · prototype

```
void UE::ConcertSyncCore::IObjectReplicationFormat::CombineReplicationEvents(FConcertSessionSerializedPayload & Base,const FConcertSessionSerializedPayload & Newer)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146405"></a>

## UE::ConcertSyncCore::IObjectReplicationFormat::__anonf1f678230102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/IObjectReplicationFormat.h, строка 70 · function

```
UE::ConcertSyncCore::IObjectReplicationFormat::__anonf1f678230102(const FArchiveSerializedPropertyChain&, FProperty&)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — []
70 Пустое тело функции.
```

<a id="sym-146406"></a>

## UE::ConcertSyncCore::IObjectReplicationFormat::ApplyReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/IObjectReplicationFormat.h, строка 69 · prototype

```
void UE::ConcertSyncCore::IObjectReplicationFormat::ApplyReplicationEvent(UObject & Object,const FConcertSessionSerializedPayload & Payload,const FOnPropertyVisitedFunc & OnPrePropertySerialized=[](const FArchiveSerializedPropertyChain &,FProperty &){})
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146407"></a>

## UE::ConcertSyncCore::IObjectReplicationFormat::~IObjectReplicationFormat

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Formats/IObjectReplicationFormat.h, строка 73 · prototype

```
UE::ConcertSyncCore::IObjectReplicationFormat::~IObjectReplicationFormat()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146408"></a>

## FConcertReplication_ChangeAuthority_Request::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeAuthority.h, строка 49 · function

```
bool FConcertReplication_ChangeAuthority_Request::IsEmpty() const
```

AST · строки 49–49

```
49 Возвращает TakeAuthority.IsEmpty() && ReleaseAuthority.IsEmpty()
```

<a id="sym-146409"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 44 · function

```
bool operator ==(const FConcertReplication_ChangeStream_PutObject & Left,const FConcertReplication_ChangeStream_PutObject & Right)
```

AST · строки 44–47

```
46 Возвращает Left.Properties == Right.Properties && Left.ClassPath == Right.ClassPath
```

<a id="sym-146410"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 49 · function

```
bool operator !=(const FConcertReplication_ChangeStream_PutObject & Left,const FConcertReplication_ChangeStream_PutObject & Right)
```

AST · строки 49–52

```
51 Возвращает !(Left == Right)
```

<a id="sym-146411"></a>

## FConcertReplication_ChangeStream_PutObject::MakeFromInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 58 · prototype

```
TOptional<FConcertReplication_ChangeStream_PutObject> FConcertReplication_ChangeStream_PutObject::MakeFromInfo(const FConcertReplicatedObjectInfo & New)
```

[Разбор связанной реализации](symbols-0146.md#sym-145784)

Комментарий исходника

```
@return The PutObject request if New contained sufficient info - empty otherwise
```

<a id="sym-146412"></a>

## FConcertReplication_ChangeStream_PutObject::MakeFromChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 60 · prototype

```
TOptional<FConcertReplication_ChangeStream_PutObject> FConcertReplication_ChangeStream_PutObject::MakeFromChange(const FConcertReplicatedObjectInfo & Base,const FConcertReplicatedObjectInfo & Desired)
```

[Разбор связанной реализации](symbols-0146.md#sym-145785)

Комментарий исходника

```
@return The PutObject request if changing Base to Desired contained sufficient info - empty otherwise
```

<a id="sym-146413"></a>

## FConcertReplication_ChangeStream_PutObject::MakeObjectInfoIfValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 63 · prototype

```
TOptional<FConcertReplicatedObjectInfo> FConcertReplication_ChangeStream_PutObject::MakeObjectInfoIfValid() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145786)

Комментарий исходника

```
Creates a new object info if there is sufficient data (all fields must be set for this).
```

<a id="sym-146414"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 73 · prototype

```
ENUM_CLASS_FLAGS(EConcertReplicationChangeFrequencyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146415"></a>

## FConcertReplication_ChangeStream_Request::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 190 · function

```
bool FConcertReplication_ChangeStream_Request::IsEmpty() const
```

AST · строки 190–190

```
190 Возвращает ObjectsToRemove.IsEmpty() && ObjectsToPut.IsEmpty() && FrequencyChanges.IsEmpty() && StreamsToAdd.IsEmpty() && StreamsToRemove.IsEmpty()
```

<a id="sym-146416"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 192 · function

```
bool operator ==(const FConcertReplication_ChangeStream_Request & Left,const FConcertReplication_ChangeStream_Request & Right)
```

AST · строки 192–199

```
194 Объявляет — const auto OrderIndependentEquals = [](const auto& Left, const auto& Right){ return Left.Num() == Right.Num() && Left.Includes(Right); };
195 Возвращает OrderIndependentEquals(Left.ObjectsToRemove, Right.ObjectsToRemove) && OrderIndependentEquals(Left.StreamsToRemove, Right.StreamsToRemove) && Left.ObjectsToPut.OrderIndependentCompareEqual(Right.ObjectsToPut) && Left.StreamsToAdd == Right.StreamsToAdd
```

<a id="sym-146417"></a>

## FConcertReplication_ChangeStream_Request::operator ==::__anon21b9b7ee0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 194 · function

```
FConcertReplication_ChangeStream_Request::operator ==::__anon21b9b7ee0102(const auto& Left, const auto& Right)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Возвращает Left.Num() == Right.Num() && Left.Includes(Right)
```

<a id="sym-146418"></a>

## operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 200 · function

```
bool operator !=(const FConcertReplication_ChangeStream_Request & Lhs,const FConcertReplication_ChangeStream_Request & RHS)
```

AST · строки 200–203

```
202 Возвращает !(Lhs == RHS)
```

<a id="sym-146419"></a>

## FConcertReplication_ChangeStream_FrequencyResponse::IsSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 258 · function

```
bool FConcertReplication_ChangeStream_FrequencyResponse::IsSuccess() const
```

AST · строки 258–258

```
258 Возвращает OverrideFailures.IsEmpty() && DefaultFailures.IsEmpty()
```

<a id="sym-146420"></a>

## FConcertReplication_ChangeStream_FrequencyResponse::IsFailure

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 259 · function

```
bool FConcertReplication_ChangeStream_FrequencyResponse::IsFailure() const
```

AST · строки 259–259

```
259 Возвращает !IsSuccess()
```

<a id="sym-146421"></a>

## FConcertReplication_ChangeStream_Response::IsSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 305 · function

```
bool FConcertReplication_ChangeStream_Response::IsSuccess() const
```

AST · строки 305–312

```
307 Возвращает ErrorCode == EReplicationResponseErrorCode::Handled && AuthorityConflicts.IsEmpty() && ObjectsToPutSemanticErrors.IsEmpty() && FailedStreamCreation.IsEmpty() && FrequencyErrors.IsSuccess()
```

<a id="sym-146422"></a>

## FConcertReplication_ChangeStream_Response::IsFailure

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 313 · function

```
bool FConcertReplication_ChangeStream_Response::IsFailure() const
```

AST · строки 313–313

```
313 Возвращает !IsSuccess()
```

<a id="sym-146423"></a>

## FConcertReplication_ChangeStream_Response::WasObjectPutSuccessful

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ChangeStream.h, строка 315 · function

```
bool FConcertReplication_ChangeStream_Response::WasObjectPutSuccessful(const FConcertObjectInStreamID & Object) const
```

AST · строки 315–315

```
315 Возвращает !AuthorityConflicts.Contains(Object) && !ObjectsToPutSemanticErrors.Contains(Object)
```

<a id="sym-146424"></a>

## UE::ConcertSyncCore::Replication::LexJoinErrorCode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Handshake.h, строка 51 · prototype

```
FString UE::ConcertSyncCore::Replication::LexJoinErrorCode(EJoinReplicationErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-0146.md#sym-145787)

<a id="sym-146425"></a>

## UE::ConcertSyncCore::AffectSubobjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 24 · function

```
bool UE::ConcertSyncCore::AffectSubobjects(EConcertReplicationMuteOption Option)
```

Результат определяет оператор == для левого операнда Option и правого операнда EConcertReplicationMuteOption::ObjectAndSubobjects.

AST · строки 24–24

```
24 Возвращает Option == EConcertReplicationMuteOption::ObjectAndSubobjects
```

<a id="sym-146426"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 48 · prototype

```
ENUM_CLASS_FLAGS(EConcertReplicationMuteRequestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146427"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 102 · function

```
bool operator ==(const FConcertReplication_ChangeMuteState_Request & Left,const FConcertReplication_ChangeMuteState_Request & Right)
```

AST · строки 102–105

```
104 Возвращает Left.ObjectsToMute.OrderIndependentCompareEqual(Right.ObjectsToMute) && Left.ObjectsToUnmute.OrderIndependentCompareEqual(Right.ObjectsToUnmute)
```

<a id="sym-146428"></a>

## FConcertReplication_ChangeMuteState_Request::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 109 · function

```
bool FConcertReplication_ChangeMuteState_Request::IsEmpty() const
```

AST · строки 109–109

```
109 Возвращает ObjectsToMute.IsEmpty() && ObjectsToUnmute.IsEmpty()
```

<a id="sym-146429"></a>

## FConcertReplication_ChangeMuteState_Response::IsSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 151 · function

```
bool FConcertReplication_ChangeMuteState_Response::IsSuccess() const
```

AST · строки 151–151

```
151 Возвращает ErrorCode == EConcertReplicationMuteErrorCode::Accepted && ensure(RejectionReasons.IsEmpty())
```

<a id="sym-146430"></a>

## FConcertReplication_ChangeMuteState_Response::IsFailure

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 152 · function

```
bool FConcertReplication_ChangeMuteState_Response::IsFailure() const
```

AST · строки 152–152

```
152 Возвращает !IsSuccess()
```

<a id="sym-146431"></a>

## FConcertReplication_QueryMuteState_Request::WantsAllObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 165 · function

```
bool FConcertReplication_QueryMuteState_Request::WantsAllObjects() const
```

Возвращает результат QueriedObjects.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает QueriedObjects.IsEmpty()
```

<a id="sym-146432"></a>

## FConcertReplication_QueryMuteState_Response::IsSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 199 · function

```
bool FConcertReplication_QueryMuteState_Response::IsSuccess() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда EReplicationResponseErrorCode::Handled.

AST · строки 199–199

```
199 Возвращает ErrorCode == EReplicationResponseErrorCode::Handled
```

<a id="sym-146433"></a>

## FConcertReplication_QueryMuteState_Response::IsFailure

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 200 · function

```
bool FConcertReplication_QueryMuteState_Response::IsFailure() const
```

AST · строки 200–200

```
200 Возвращает !IsSuccess()
```

<a id="sym-146434"></a>

## FConcertReplication_QueryMuteState_Response::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/Muting.h, строка 201 · function

```
bool FConcertReplication_QueryMuteState_Response::IsEmpty() const
```

AST · строки 201–201

```
201 Возвращает ExplicitlyMutedObjects.IsEmpty() && ExplicitlyUnmutedObjects.IsEmpty() && ImplicitlyMutedObjects.IsEmpty()
```

<a id="sym-146435"></a>

## FConcertReplication_StreamReplicationEvent::FConcertReplication_StreamReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ObjectReplication.h, строка 47 · prototype

```
FConcertReplication_StreamReplicationEvent::FConcertReplication_StreamReplicationEvent()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146436"></a>

## FConcertReplication_StreamReplicationEvent::FConcertReplication_StreamReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ObjectReplication.h, строка 48 · function

```
FConcertReplication_StreamReplicationEvent::FConcertReplication_StreamReplicationEvent(const FGuid & StreamId)
```

AST · строки 48–50

```
49 Инициализирует — : StreamId(StreamId)
50 Пустое тело функции.
```

<a id="sym-146437"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/PutState.h, строка 20 · prototype

```
ENUM_CLASS_FLAGS(EConcertReplicationPutStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146438"></a>

## FConcertReplication_PutState_Response::IsSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/PutState.h, строка 148 · function

```
bool FConcertReplication_PutState_Response::IsSuccess() const
```

Результат определяет оператор == для левого операнда ResponseCode и правого операнда EConcertReplicationPutStateResponseCode::Success.

AST · строки 148–148

```
148 Возвращает ResponseCode == EConcertReplicationPutStateResponseCode::Success
```

<a id="sym-146439"></a>

## FConcertSyncReplicationSummary_LeaveReplication::FConcertSyncReplicationSummary_LeaveReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 59 · prototype

```
FConcertSyncReplicationSummary_LeaveReplication::FConcertSyncReplicationSummary_LeaveReplication()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146440"></a>

## FConcertSyncReplicationSummary_LeaveReplication::FConcertSyncReplicationSummary_LeaveReplication

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 60 · function

```
FConcertSyncReplicationSummary_LeaveReplication::FConcertSyncReplicationSummary_LeaveReplication(const FConcertSyncReplicationPayload_LeaveReplication & Event)
```

AST · строки 60–62

```
61 Инициализирует — : OwnedObjects(Event.OwnedObjects)
62 Пустое тело функции.
```

<a id="sym-146441"></a>

## FConcertSyncReplicationSummary_Mute::FConcertSyncReplicationSummary_Mute

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 89 · prototype

```
FConcertSyncReplicationSummary_Mute::FConcertSyncReplicationSummary_Mute()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146442"></a>

## FConcertSyncReplicationSummary_Mute::FConcertSyncReplicationSummary_Mute

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 90 · function

```
FConcertSyncReplicationSummary_Mute::FConcertSyncReplicationSummary_Mute(const FConcertSyncReplicationPayload_Mute & Event)
```

AST · строки 90–92

```
91 Инициализирует — : Request(Event.Request)
92 Пустое тело функции.
```

<a id="sym-146443"></a>

## UE::ConcertSyncCore::GetReplicationActivityPayloadTypePathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 101 · function

```
FString UE::ConcertSyncCore::GetReplicationActivityPayloadTypePathName(EConcertSyncReplicationActivityType Type)
```

AST · строки 101–110

```
103 Операция — static_assert(static_cast<int32>(EConcertSyncReplicationActivityType::Count) == 3, "If you added an EConcertSyncReplicationActivityType entry, update this switch");
104 Выбор ветви — switch (Type)
106   Ветка EConcertSyncReplicationActivityType::LeaveReplication
106     Возвращает FConcertSyncReplicationPayload_LeaveReplication::StaticStruct()->GetPathName()
107   Ветка EConcertSyncReplicationActivityType::Mute
107     Возвращает FConcertSyncReplicationPayload_Mute::StaticStruct()->GetPathName()
108   Ветка default
108     Вызывает ensureMsgf(false, TEXT("Unknown replication activity type (%u)"), static_cast<uint8>(Type))
108     Возвращает TEXT("")
```

<a id="sym-146444"></a>

## FConcertSyncReplicationEvent::FConcertSyncReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 134 · prototype

```
FConcertSyncReplicationEvent::FConcertSyncReplicationEvent()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146445"></a>

## FConcertSyncReplicationEvent::FConcertSyncReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 136 · function

```
FConcertSyncReplicationEvent::FConcertSyncReplicationEvent(const TPayload & Data)
```

Передаёт управление SetPayload с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает SetPayload(Data)
```

<a id="sym-146446"></a>

## FConcertSyncReplicationEvent::SetPayload

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 141 · function

```
void FConcertSyncReplicationEvent::SetPayload(const FConcertSyncReplicationPayload_LeaveReplication & Data)
```

AST · строки 141–145

```
143 Записывает в ActivityType значение EConcertSyncReplicationActivityType::LeaveReplication
144 Вызывает Payload.SetTypedPayload(Data)
```

<a id="sym-146447"></a>

## FConcertSyncReplicationEvent::SetPayload

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 146 · function

```
void FConcertSyncReplicationEvent::SetPayload(const FConcertSyncReplicationPayload_Mute & Data)
```

AST · строки 146–150

```
148 Записывает в ActivityType значение EConcertSyncReplicationActivityType::Mute
149 Вызывает Payload.SetTypedPayload(Data)
```

<a id="sym-146448"></a>

## FConcertSyncReplicationEvent::GetPayload

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 152 · function

```
bool FConcertSyncReplicationEvent::GetPayload(FConcertSyncReplicationPayload_LeaveReplication & Result) const
```

AST · строки 152–156

```
154 Вызывает check(ActivityType == EConcertSyncReplicationActivityType::LeaveReplication)
155 Возвращает Payload.GetTypedPayload(Result)
```

<a id="sym-146449"></a>

## FConcertSyncReplicationEvent::GetPayload

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 157 · function

```
bool FConcertSyncReplicationEvent::GetPayload(FConcertSyncReplicationPayload_Mute & Result) const
```

AST · строки 157–161

```
159 Вызывает check(ActivityType == EConcertSyncReplicationActivityType::Mute)
160 Возвращает Payload.GetTypedPayload(Result)
```

<a id="sym-146450"></a>

## FConcertSyncReplicationActivity::FConcertSyncReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 173 · function

```
FConcertSyncReplicationActivity::FConcertSyncReplicationActivity()
```

Выполняет присваивание EventType из EConcertSyncActivityEventType::Replication. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в EventType значение EConcertSyncActivityEventType::Replication
```

<a id="sym-146451"></a>

## FConcertSyncReplicationActivity::FConcertSyncReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 179 · function

```
FConcertSyncReplicationActivity::FConcertSyncReplicationActivity(const TPayload & PayloadData)
```

AST · строки 179–183

```
180 Инициализирует — : EventData(PayloadData)
182 Записывает в EventType значение EConcertSyncActivityEventType::Replication
```

<a id="sym-146452"></a>

## FConcertSyncReplicationActivitySummary::GetSummaryData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 204 · function

```
bool FConcertSyncReplicationActivitySummary::GetSummaryData(FConcertSyncReplicationSummary_LeaveReplication & Data) const
```

AST · строки 204–208

```
206 Вызывает check(ActivityType == EConcertSyncReplicationActivityType::LeaveReplication)
207 Возвращает Payload.GetTypedPayload(Data)
```

<a id="sym-146453"></a>

## FConcertSyncReplicationActivitySummary::GetSummaryData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 209 · function

```
bool FConcertSyncReplicationActivitySummary::GetSummaryData(FConcertSyncReplicationSummary_Mute & Data) const
```

AST · строки 209–213

```
211 Вызывает check(ActivityType == EConcertSyncReplicationActivityType::Mute)
212 Возвращает Payload.GetTypedPayload(Data)
```

<a id="sym-146454"></a>

## FConcertSyncReplicationActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 216 · prototype

```
UE_API FConcertSyncReplicationActivitySummary FConcertSyncReplicationActivitySummary::CreateSummaryForEvent(const FConcertSyncReplicationEvent & InEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145795)

Комментарий исходника

```
Create this summary from a replication event
```

<a id="sym-146455"></a>

## FConcertSyncReplicationActivitySummary::ToDisplayTitle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 219 · prototype

```
UE_API FText FConcertSyncReplicationActivitySummary::ToDisplayTitle() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145796)

Комментарий исходника

```
Gets the title for this summary
```

<a id="sym-146456"></a>

## FConcertSyncReplicationActivitySummary::CreateDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 224 · prototype

```
UE_API FText FConcertSyncReplicationActivitySummary::CreateDisplayText(const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146200)

Комментарий исходника

```
~ Begin FConcertSyncActivitySummary Interface
```

<a id="sym-146457"></a>

## FConcertSyncReplicationActivitySummary::CreateDisplayTextForUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/ReplicationActivity.h, строка 225 · prototype

```
UE_API FText FConcertSyncReplicationActivitySummary::CreateDisplayTextForUser(const FText InUserDisplayName,const bool InUseRichText) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146201)

<a id="sym-146458"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/RestoreContent.h, строка 37 · prototype

```
ENUM_CLASS_FLAGS(EConcertReplicationRestoreContentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146459"></a>

## UE::ConcertSyncCore::LexToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/RestoreContent.h, строка 116 · function

```
FString UE::ConcertSyncCore::LexToString(EConcertReplicationRestoreErrorCode ErrorCode)
```

AST · строки 116–129

```
118 Выбор ветви — switch (ErrorCode)
120   Ветка EConcertReplicationRestoreErrorCode::Timeout
120     Возвращает TEXT("Timeout")
121   Ветка EConcertReplicationRestoreErrorCode::Success
121     Возвращает TEXT("Success")
122   Ветка EConcertReplicationRestoreErrorCode::Invalid
122     Возвращает TEXT("Invalid")
123   Ветка EConcertReplicationRestoreErrorCode::NotSupported
123     Возвращает TEXT("NotSupported")
124   Ветка EConcertReplicationRestoreErrorCode::NoSuchActivity
124     Возвращает TEXT("NotSupported")
125   Ветка EConcertReplicationRestoreErrorCode::NameConflict
125     Возвращает TEXT("NameConflict")
126   Ветка EConcertReplicationRestoreErrorCode::AuthorityConflict
126     Возвращает TEXT("AuthorityConflict")
127   Ветка default
127     Вызывает checkNoEntry()
127     Возвращает TEXT("Unknown")
```

<a id="sym-146460"></a>

## FConcertReplication_RestoreContent_Response::IsSuccess

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/RestoreContent.h, строка 155 · function

```
bool FConcertReplication_RestoreContent_Response::IsSuccess() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда EConcertReplicationRestoreErrorCode::Success.

AST · строки 155–155

```
155 Возвращает ErrorCode == EConcertReplicationRestoreErrorCode::Success
```

<a id="sym-146461"></a>

## FConcertReplication_ChangeSyncControl::IsEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/SyncControl.h, строка 44 · function

```
bool FConcertReplication_ChangeSyncControl::IsEmpty() const
```

Возвращает результат NewControlStates.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает NewControlStates.IsEmpty()
```

<a id="sym-146462"></a>

## FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectGainSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/SyncControl.h, строка 46 · function

```
bool FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectGainSyncControl() const
```

AST · строки 46–46

```
46 Возвращает Algo::AnyOf(NewControlStates, [](const TPair<FConcertObjectInStreamID, bool>& Pair){ return Pair.Value; })
```

<a id="sym-146463"></a>

## FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectGainSyncControl::__anona8d519da0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/SyncControl.h, строка 46 · function

```
FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectGainSyncControl::__anona8d519da0102(const TPair<FConcertObjectInStreamID, bool>& Pair)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает Pair.Value
```

<a id="sym-146464"></a>

## FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectLoseSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/SyncControl.h, строка 47 · function

```
bool FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectLoseSyncControl() const
```

AST · строки 47–47

```
47 Возвращает Algo::AnyOf(NewControlStates, [](const TPair<FConcertObjectInStreamID, bool>& Pair){ return !Pair.Value; })
```

<a id="sym-146465"></a>

## FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectLoseSyncControl::__anona8d519da0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Messages/SyncControl.h, строка 47 · function

```
FConcertReplication_ChangeSyncControl::DoesAtLeastOneObjectLoseSyncControl::__anona8d519da0202(const TPair<FConcertObjectInStreamID, bool>& Pair)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает !Pair.Value
```

<a id="sym-146466"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 30 · prototype

```
void UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin,TGetObjectLabel && GetLabelFunc,TGetObjectClass && GetClassFunc,FConcertReplicationRemappingData & Result)
```

[Разбор связанной реализации](symbols-0147.md#sym-146473)

Комментарий исходника

```
Creates the remapping data for a replication map.
@param Origin The replication map to generate the remapping data for
@param GetLabelFunc Gets the label of an object
@param GetClassFunc Gets the class of an object
@return The remapping data you can use to remap Origin to.
```

<a id="sym-146467"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 38 · function

```
FConcertReplicationRemappingData UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin,TGetObjectLabel && GetLabelFunc,TGetObjectClass && GetClassFunc)
```

AST · строки 38–47

```
44 Объявляет — FConcertReplicationRemappingData Result;
45 Вызывает GenerateRemappingData(Origin, GetLabelFunc, GetClassFunc, Result)
46 Возвращает Result
```

<a id="sym-146468"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 69 · function

```
void UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,TIsRemappingCompatible && IsRemappingCompatibleFunc,TForEachObjectWithLabel && ForEachObjectWithLabelFunc,TGetObjectLabel && GetLabelFunc,TProcessRemapping && ProcessRemapping)
```

AST · строки 69–83

```
78 Вызывает Private::TRemapAlgorithm(Origin, RemappingData, IsRemappingCompatibleFunc, ForEachObjectWithLabelFunc, GetLabelFunc) .Run([&ProcessRemapping](const FSoftObjectPath& Original, const FSoftObjectPath& Target) { ProcessRemapping(Original, Target); })
```

<a id="sym-146469"></a>

## UE::ConcertSyncCore::RemapReplicationMap::__anonc4de6dd50102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 80 · function

```
UE::ConcertSyncCore::RemapReplicationMap::__anonc4de6dd50102(const FSoftObjectPath& Original, const FSoftObjectPath& Target)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [&ProcessRemapping]
81 Вызывает ProcessRemapping(Original, Target)
```

<a id="sym-146470"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 86 · function

```
void UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,TIsRemappingCompatible && IsRemappingCompatibleFunc,TForEachObjectWithLabel && ForEachObjectWithLabelFunc,TGetObjectLabel && GetLabelFunc,FConcertObjectReplicationMap & OutTargetMap)
```

AST · строки 86–100

```
95 Вызывает Private::TRemapAlgorithm(Origin, RemappingData, IsRemappingCompatibleFunc, ForEachObjectWithLabelFunc, GetLabelFunc) .Run([&Origin, &OutTargetMap](const FSoftObjectPath& Original, const FSoftObjectPath& Target) { OutTargetMap.ReplicatedObjects.Add(Target, Origin.ReplicatedObjects[Original]); })
```

<a id="sym-146471"></a>

## UE::ConcertSyncCore::RemapReplicationMap::__anonc4de6dd50202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 97 · function

```
UE::ConcertSyncCore::RemapReplicationMap::__anonc4de6dd50202(const FSoftObjectPath& Original, const FSoftObjectPath& Target)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&Origin, &OutTargetMap]
98 Вызывает OutTargetMap.ReplicatedObjects.Add(Target, Origin.ReplicatedObjects[Original])
```

<a id="sym-146472"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 103 · function

```
FConcertObjectReplicationMap UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,TIsRemappingCompatible && IsRemappingCompatibleFunc,TForEachObjectWithLabel && ForEachObjectWithLabelFunc,TGetObjectLabel && GetLabelFunc)
```

AST · строки 103–114

```
111 Объявляет — FConcertObjectReplicationMap Result;
112 Вызывает RemapReplicationMap(Origin, RemappingData, IsRemappingCompatibleFunc, ForEachObjectWithLabelFunc, GetLabelFunc, Result)
113 Возвращает Result
```

<a id="sym-146473"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingCore.h, строка 120 · function

```
void UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin,TGetObjectLabel && GetLabelFunc,TGetObjectClass && GetClassFunc,FConcertReplicationRemappingData & Result)
```

AST · строки 120–148

```
127 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : Origin.ReplicatedObjects)
129   Объявляет — const FSoftObjectPath& ObjectPath = Pair.Key;
130   Объявляет — const TOptional<FSoftObjectPath> OwningActorPath = GetActorPathIn(ObjectPath);
131   Если (!OwningActorPath || Result.ActorData.Contains(*OwningActorPath))
133     Переходит к следующей итерации — continue;
138   Объявляет — const FSoftObjectPtr OwningActorPtr{ *OwningActorPath };
139   Объявляет — const TOptional<FString> Label = GetLabelFunc(OwningActorPtr);
140   Объявляет — const FSoftClassPath Class = GetClassFunc(OwningActorPtr);
141   Если (Label && !Class.IsNull())
143     Объявляет — FConcertReplicationRemappingData_Actor& ActorData = Result.ActorData.Add(*OwningActorPath);
144     Записывает в ActorData.Label значение *Label
145     Записывает в ActorData.Class значение Class
```

<a id="sym-146474"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 19 · prototype

```
void UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin,FConcertReplicationRemappingData & Result)
```

[Разбор связанной реализации](symbols-0147.md#sym-146479)

Комментарий исходника

```
This version of GenerateRemappingData uses AActor::ActorLabel.
```

<a id="sym-146475"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 24 · prototype

```
FConcertReplicationRemappingData UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin)
```

[Разбор связанной реализации](symbols-0147.md#sym-146482)

Комментарий исходника

```
Util version that creates a new replication mapping.
```

<a id="sym-146476"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 28 · prototype

```
void UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld,TProcessRemapping && ProcessRemapping)
```

[Разбор связанной реализации](symbols-0147.md#sym-146483)

Комментарий исходника

```
This version of RemapReplicationMap uses AActor::ActorLabel and tries to remap to actors in TargetWorld.
```

<a id="sym-146477"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 35 · prototype

```
void UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld,FConcertObjectReplicationMap & OutTargetMap)
```

[Разбор связанной реализации](symbols-0147.md#sym-146484)

Комментарий исходника

```
Alternate version that directly writes into OutTargetMap.
```

<a id="sym-146478"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 42 · prototype

```
FConcertObjectReplicationMap UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld)
```

[Разбор связанной реализации](symbols-0147.md#sym-146485)

Комментарий исходника

```
Util version that creates a new replication mapping.
```

<a id="sym-146479"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 51 · function

```
void UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin,FConcertReplicationRemappingData & Result)
```

AST · строки 51–62

```
56 Вызывает GenerateRemappingData( Origin, [](const FSoftObjectPtr& Object){ return Private::GetActorLabel(Object); }, [](const FSoftObjectPtr& Object) { return Private::GetClassPath(Object); }, Result )
```

<a id="sym-146480"></a>

## UE::ConcertSyncCore::GenerateRemappingData::__anonec291bf30102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 58 · function

```
UE::ConcertSyncCore::GenerateRemappingData::__anonec291bf30102(const FSoftObjectPtr& Object)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает Private::GetActorLabel(Object)
```

<a id="sym-146481"></a>

## UE::ConcertSyncCore::GenerateRemappingData::__anonec291bf30202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 59 · function

```
UE::ConcertSyncCore::GenerateRemappingData::__anonec291bf30202(const FSoftObjectPtr& Object)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает Private::GetClassPath(Object)
```

<a id="sym-146482"></a>

## UE::ConcertSyncCore::GenerateRemappingData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 64 · function

```
FConcertReplicationRemappingData UE::ConcertSyncCore::GenerateRemappingData(const FConcertObjectReplicationMap & Origin)
```

AST · строки 64–69

```
66 Объявляет — FConcertReplicationRemappingData Result;
67 Вызывает GenerateRemappingData(Origin, Result)
68 Возвращает Result
```

<a id="sym-146483"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 72 · function

```
void UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld,TProcessRemapping && ProcessRemapping)
```

Передаёт управление Private::GenericRemapReplicationMap с аргументами Origin, RemappingData, TargetWorld, ProcessRemapping. Сам вызов записан как отдельная инструкция.

AST · строки 72–79

```
78 Вызывает Private::GenericRemapReplicationMap(Origin, RemappingData, TargetWorld, ProcessRemapping)
```

<a id="sym-146484"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 81 · function

```
void UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld,FConcertObjectReplicationMap & OutTargetMap)
```

Передаёт управление Private::GenericRemapReplicationMap с аргументами Origin, RemappingData, TargetWorld, OutTargetMap. Сам вызов записан как отдельная инструкция.

AST · строки 81–89

```
88 Вызывает Private::GenericRemapReplicationMap(Origin, RemappingData, TargetWorld, OutTargetMap)
```

<a id="sym-146485"></a>

## UE::ConcertSyncCore::RemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ActorLabelRemappingEditor.h, строка 91 · function

```
FConcertObjectReplicationMap UE::ConcertSyncCore::RemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld)
```

AST · строки 91–100

```
97 Объявляет — FConcertObjectReplicationMap Result;
98 Вызывает RemapReplicationMap(Origin, RemappingData, TargetWorld, Result)
99 Возвращает Result
```

<a id="sym-146486"></a>

## UE::ConcertSyncCore::Replication::IReplicationGroundTruth::ForEachStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/IReplicationGroundTruth.h, строка 20 · prototype

```
void UE::ConcertSyncCore::Replication::IReplicationGroundTruth::ForEachStream(const FGuid & ClientEndpointId,TFunctionRef<EBreakBehavior (const FGuid & StreamId,const FConcertObjectReplicationMap & ReplicationMap)> Callback) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146487"></a>

## UE::ConcertSyncCore::Replication::IReplicationGroundTruth::ForEachClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/IReplicationGroundTruth.h, строка 23 · prototype

```
void UE::ConcertSyncCore::Replication::IReplicationGroundTruth::ForEachClient(TFunctionRef<EBreakBehavior (const FGuid & ClientEndpointId)> Callback) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146488"></a>

## UE::ConcertSyncCore::Replication::IReplicationGroundTruth::HasAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/IReplicationGroundTruth.h, строка 26 · prototype

```
bool UE::ConcertSyncCore::Replication::IReplicationGroundTruth::HasAuthority(const FGuid & ClientId,const FGuid & StreamId,const FSoftObjectPath & ObjectPath) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146489"></a>

## UE::ConcertSyncCore::Replication::IReplicationGroundTruth::~IReplicationGroundTruth

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/IReplicationGroundTruth.h, строка 28 · prototype

```
UE::ConcertSyncCore::Replication::IReplicationGroundTruth::~IReplicationGroundTruth()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146490"></a>

## UE::ConcertSyncCore::Private::GetActorLabel

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 22 · function

```
TOptional<FString> UE::ConcertSyncCore::Private::GetActorLabel(const FSoftObjectPtr & Object)
```

AST · строки 22–28

```
24 Объявляет — const UObject* ResolvedObject = Object.Get();
25 Объявляет — const AActor* Actor = Cast<AActor>(ResolvedObject);
26 Объявляет — const FString Label = Actor ? Actor->GetActorLabel(bCreateActorLabelDuringRead) : FString{};
27 Возвращает Label.IsEmpty() ? TOptional<FString>{} : Label
```

<a id="sym-146491"></a>

## UE::ConcertSyncCore::Private::GetClassPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 30 · function

```
FSoftClassPath UE::ConcertSyncCore::Private::GetClassPath(const FSoftObjectPtr & Object)
```

AST · строки 30–34

```
32 Объявляет — const UObject* ResolvedObject = Object.Get();
33 Возвращает ResolvedObject ? ResolvedObject->GetClass() : FSoftClassPath{}
```

<a id="sym-146492"></a>

## UE::ConcertSyncCore::Private::CacheByActorLabel

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 36 · function

```
TMap<FString,TArray<FSoftObjectPtr>> UE::ConcertSyncCore::Private::CacheByActorLabel(const UWorld & World)
```

AST · строки 36–50

```
38 Объявляет — TMap<FString, TArray<FSoftObjectPtr>> LabelsToInfo;
39 Цикл — for (TActorIterator<AActor> ActorIt(&World); ActorIt; ++ActorIt)
41   Объявляет — const FString Label = ActorIt->GetActorLabel(bCreateActorLabelDuringRead);
42   Если (Label.IsEmpty())
44     Переходит к следующей итерации — continue;
44     Операция — ;
47   Вызывает LabelsToInfo.FindOrAdd(Label).Emplace(*ActorIt)
49 Возвращает LabelsToInfo
```

<a id="sym-146493"></a>

## UE::ConcertSyncCore::Private::GenericRemapReplicationMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 54 · function

```
void UE::ConcertSyncCore::Private::GenericRemapReplicationMap(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const UWorld & TargetWorld,TFinalArg && Argument)
```

AST · строки 54–108

```
61 Объявляет — const auto IsRemappingCompatibleFunc = []( const FSoftObjectPath&, const FSoftClassPath& OriginClass, const FSoftObjectPtr&, const FSoftObjectPath& PossibleTarget ) { UObject* Object = PossibleTarget.ResolveObject(); if (!Object) { return false; } const bool bAreClassesSame = FSoftClassPath(Object->GetClass()) == OriginClass; return bAreClassesSame; };
78 Объявляет — using namespace Private;
79 Объявляет — const TMap<FString, TArray<FSoftObjectPtr>> LabelCache = CacheByActorLabel(TargetWorld);
80 Объявляет — const auto ForEachObjectWithLabel = [&LabelCache]( const FString& Label, TFunctionRef<EBreakBehavior(const FSoftObjectPtr& Actor)> Consumer ) { const TArray<FSoftObjectPtr>* ActorsWithlabel = LabelCache.Find(Label); if (!ActorsWithlabel) { return; } for (const FSoftObjectPtr& Actor : *ActorsWithlabel) { if (Consumer(Actor) == EBreakBehavior::Break) { break; } } };
100 Вызывает RemapReplicationMap( Origin, RemappingData, IsRemappingCompatibleFunc, ForEachObjectWithLabel, [](const FSoftObjectPtr& Object){ return GetActorLabel(Object); }, Argument )
```

<a id="sym-146494"></a>

## UE::ConcertSyncCore::Private::GenericRemapReplicationMap::__anon214f09b50102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 67 · function

```
UE::ConcertSyncCore::Private::GenericRemapReplicationMap::__anon214f09b50102( const FSoftObjectPath&, const FSoftClassPath& OriginClass, const FSoftObjectPtr&, const FSoftObjectPath& PossibleTarget )
```

Лямбда AST · строки 67–76

```
61 Захват лямбды — []
68 Объявляет — UObject* Object = PossibleTarget.ResolveObject();
69 Если (!Object)
71   Возвращает false
74 Объявляет — const bool bAreClassesSame = FSoftClassPath(Object->GetClass()) == OriginClass;
75 Возвращает bAreClassesSame
```

<a id="sym-146495"></a>

## UE::ConcertSyncCore::Private::GenericRemapReplicationMap::__anon214f09b50202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 84 · function

```
UE::ConcertSyncCore::Private::GenericRemapReplicationMap::__anon214f09b50202( const FString& Label, TFunctionRef<EBreakBehavior(const FSoftObjectPtr& Actor)> Consumer )
```

Лямбда AST · строки 84–98

```
80 Захват лямбды — [&LabelCache]
85 Объявляет — const TArray<FSoftObjectPtr>* ActorsWithlabel = LabelCache.Find(Label);
86 Если (!ActorsWithlabel)
88   Завершает вызов без значения
91 Перебор — for (const FSoftObjectPtr& Actor : *ActorsWithlabel)
93   Если (Consumer(Actor) == EBreakBehavior::Break)
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-146496"></a>

## UE::ConcertSyncCore::Private::GenericRemapReplicationMap::__anon214f09b50302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/EditorRemappingUtils.h, строка 105 · function

```
UE::ConcertSyncCore::Private::GenericRemapReplicationMap::__anon214f09b50302(const FSoftObjectPtr& Object)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает GetActorLabel(Object)
```

<a id="sym-146497"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::TRemapAlgorithm

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 26 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::TRemapAlgorithm(const FConcertObjectReplicationMap & Origin,const FConcertReplicationRemappingData & RemappingData,const TIsRemappingCompatible & ForEachObjectWithOuterFunc,const TForEachObjectWithLabel & ForEachObjectWithLabelFunc,const TGetObjectLabel & GetLabelFunc)
```

AST · строки 26–38

```
33 Инициализирует — : Origin(Origin) , RemappingData(RemappingData) , IsRemappingCompatibleFunc(ForEachObjectWithOuterFunc) , ForEachObjectWithLabelFunc(ForEachObjectWithLabelFunc) , GetLabelFunc(GetLabelFunc)
38 Пустое тело функции.
```

<a id="sym-146498"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::Run

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 41 · function

```
void UE::ConcertSyncCore::Private::TRemapAlgorithm::Run(TProcessRemappingLambda && ProcessRemapping)
```

AST · строки 41–51

```
44 Вызывает BuildOriginObjectHierarchyAndActorsNeedingRemapping()
47 Вызывает ComputeRemappingCandidates()
50 Вызывает RemapActors(ProcessRemapping)
```

<a id="sym-146499"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::FActorAndClassPair::FActorAndClassPair

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 71 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::FActorAndClassPair::FActorAndClassPair(FSoftObjectPath OriginActor,const FSoftClassPath & Class)
```

AST · строки 71–74

```
72 Инициализирует — : OriginActor(MoveTemp(OriginActor)) , Class(Class)
74 Пустое тело функции.
```

<a id="sym-146500"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::BuildOriginObjectHierarchyAndActorsNeedingRemapping

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 88 · function

```
void UE::ConcertSyncCore::Private::TRemapAlgorithm::BuildOriginObjectHierarchyAndActorsNeedingRemapping()
```

AST · строки 88–116

```
90 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : Origin.ReplicatedObjects)
92   Объявляет — const FSoftObjectPath& ObjectPath = Pair.Key;
93   Вызывает ObjectPathHierarchy.AddObject(ObjectPath)
97   Объявляет — const TOptional<FSoftObjectPath> OwningActorPath = GetActorPathIn(ObjectPath);
98   Объявляет — const FConcertReplicationRemappingData_Actor* ActorData = OwningActorPath ? RemappingData.ActorData.Find(*OwningActorPath) : nullptr;
99   Если (!ActorData)
101     Переходит к следующей итерации — continue;
104   Объявляет — TArray<FActorAndClassPair>& Actors = LabelsToPendingActors.FindOrAdd(ActorData->Label);
105   Объявляет — const bool bAlreadyContainsActor = Actors.ContainsByPredicate([&OwningActorPath](const FActorAndClassPair& Pair) { return Pair.OriginActor == *OwningActorPath; });
110   Если (!bAlreadyContainsActor)
112     Операция — ++ExpectedNumberRemappedActors
113     Вызывает Actors.Emplace(*OwningActorPath, ActorData->Class)
```

<a id="sym-146501"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::BuildOriginObjectHierarchyAndActorsNeedingRemapping::__anon7fca94d60102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 106 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::BuildOriginObjectHierarchyAndActorsNeedingRemapping::__anon7fca94d60102(const FActorAndClassPair& Pair)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [&OwningActorPath]
107 Возвращает Pair.OriginActor == *OwningActorPath
```

<a id="sym-146502"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::FActorWithSolutions::FActorWithSolutions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 139 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::FActorWithSolutions::FActorWithSolutions(const FSoftObjectPath & OriginActor)
```

AST · строки 139–141

```
140 Инициализирует — : OriginActor(OriginActor)
141 Пустое тело функции.
```

<a id="sym-146503"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 151 · function

```
void UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates()
```

AST · строки 151–182

```
153 Если (ExpectedNumberRemappedActors == 0)
155   Завершает вызов без значения
158 Вызывает ObjectsWithSolutions.Reserve(ExpectedNumberRemappedActors)
159 Перебор — for (TPair<FString, TArray<FActorAndClassPair>>& Pair : LabelsToPendingActors)
162   Объявляет — TArray<FActorAndClassPair>& PendingActors = Pair.Value;
163   Объявляет — const int32 StartIndex = ObjectsWithSolutions.Num();
164   Вызывает Algo::Transform(PendingActors, ObjectsWithSolutions, [](const FActorAndClassPair& Pending) { return FActorWithSolutions{ Pending.OriginActor }; })
168   Объявляет — const auto GetSolutionData = [this, StartIndex](int32 ActorIndex) -> FActorWithSolutions& { const int32 SolutionIdx = StartIndex + ActorIndex; return ObjectsWithSolutions[SolutionIdx]; };
174   Вызывает ForEachObjectWithLabelFunc(Pair.Key, [this, &PendingActors, &GetSolutionData](const FSoftObjectPtr& TargetCandidate) { FindSolutionsIn(PendingActors, TargetCandidate, GetSolutionData); // In theory, no further processing is needed once every remapped actor has PendingActors.Num() solutions in PossibleSolutions. // In practice, we don't expect that many actors with the label in the level to warrant the implementation. return EBreakBehavior::Continue; })
```

<a id="sym-146504"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates::__anon7fca94d60302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 165 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates::__anon7fca94d60302(const FActorAndClassPair& Pending)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Возвращает FActorWithSolutions{ Pending.OriginActor }
```

<a id="sym-146505"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates::__anon7fca94d60402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 169 · function

```
FActorWithSolutions & UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates::__anon7fca94d60402(int32 ActorIndex)
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [this, StartIndex]
170 Объявляет — const int32 SolutionIdx = StartIndex + ActorIndex;
171 Возвращает ObjectsWithSolutions[SolutionIdx]
```

<a id="sym-146506"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates::__anon7fca94d60502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 175 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::ComputeRemappingCandidates::__anon7fca94d60502(const FSoftObjectPtr& TargetCandidate)
```

Лямбда AST · строки 175–180

```
174 Захват лямбды — [this, &PendingActors, &GetSolutionData]
176 Вызывает FindSolutionsIn(PendingActors, TargetCandidate, GetSolutionData)
179 Возвращает EBreakBehavior::Continue
```

<a id="sym-146507"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::FindSolutionsIn

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 187 · function

```
requires std::is_invocable_r_v<FActorWithSolutions &,TGetActorSolutionData,int32> void UE::ConcertSyncCore::Private::TRemapAlgorithm::FindSolutionsIn(const TArray<FActorAndClassPair> & PendingActors,const FSoftObjectPtr & TargetCandidate,TGetActorSolutionData && GetSolutionData)
```

AST · строки 187–206

```
193 Цикл — for (int32 ActorIdx = 0; ActorIdx < PendingActors.Num(); ++ActorIdx)
195   Объявляет — const FActorAndClassPair& PendingActor = PendingActors[ActorIdx];
196   Объявляет — const FSoftObjectPath& OriginalActor = PendingActor.OriginActor;
197   Объявляет — const bool bIsActorObjectCompatible = IsRemappingCompatibleFunc( OriginalActor, PendingActor.Class, TargetCandidate, TargetCandidate.ToSoftObjectPath() );
200   Если (bIsActorObjectCompatible && IsHierarchyCompatible(OriginalActor, TargetCandidate))
202     Объявляет — FActorWithSolutions& SolutionData = GetSolutionData(ActorIdx);
203     Вызывает SolutionData.PossibleSolutions.Add(TargetCandidate.ToSoftObjectPath())
```

<a id="sym-146508"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::IsHierarchyCompatible

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 209 · function

```
bool UE::ConcertSyncCore::Private::TRemapAlgorithm::IsHierarchyCompatible(const FSoftObjectPath & OriginalActor,const FSoftObjectPtr & TargetCandidate) const
```

AST · строки 209–242

```
211 Объявляет — bool bIsHierarchyCompatible = true;
213 Вызывает ObjectPathHierarchy.TraverseTopToBottom([this, &TargetCandidate, &bIsHierarchyCompatible](const FChildRelation& Relation) { // E.g. hierarchy "Actor", "Actor.Foo", "Actor.Foo.Bar" where replication only maps "Actor" and "Actor.Foo.Bar". // Then "Actor" and "Actor.Foo.Bar" are explicit, and "Actor.Foo" is implicit (needing no validation). const bool bIsReplicated = Relation.Child.Type == EHierarchyObjectType::Explicit; if (!bIsReplicated) { return ETreeTraversalBehavior::Continue; } const FSoftObjectPath& OriginalObject = Relation.Child.Object; const TOptional<FSoftObjectPath> TargetPath = ReplaceActorInPath(OriginalObject, TargetCandidate.ToSoftObjectPath()); if (!ensure(TargetPath.IsSet())) { // We don't expect this case to occur - so log it. UE_LOGF(LogConcert, Warning, "Remapping: OriginalObject %ls is no world object, or PossibleTargetActor %ls is not an actor", *OriginalObject.ToString(), *TargetCandidate.ToString() ); return ETreeTraversalBehavior::Continue; } const FConcertReplicatedObjectInfo& ReplicationInfo = Origin.ReplicatedObjects[OriginalObject]; bIsHierarchyCompatible &= IsRemappingCompatibleFunc(OriginalObject, ReplicationInfo.ClassPath, TargetCandidate, *TargetPath); return bIsHierarchyCompatible ? ETreeTraversalBehavior::Continue : ETreeTraversalBehavior::Break; }, OriginalActor)
241 Возвращает bIsHierarchyCompatible
```

<a id="sym-146509"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::IsHierarchyCompatible::__anon7fca94d60602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 214 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::IsHierarchyCompatible::__anon7fca94d60602(const FChildRelation& Relation)
```

Лямбда AST · строки 214–239

```
213 Захват лямбды — [this, &TargetCandidate, &bIsHierarchyCompatible]
217 Объявляет — const bool bIsReplicated = Relation.Child.Type == EHierarchyObjectType::Explicit;
218 Если (!bIsReplicated)
220   Возвращает ETreeTraversalBehavior::Continue
223 Объявляет — const FSoftObjectPath& OriginalObject = Relation.Child.Object;
224 Объявляет — const TOptional<FSoftObjectPath> TargetPath = ReplaceActorInPath(OriginalObject, TargetCandidate.ToSoftObjectPath());
225 Если (!ensure(TargetPath.IsSet()))
228   Вызывает UE_LOGF(LogConcert, Warning, "Remapping: OriginalObject %ls is no world object, or PossibleTargetActor %ls is not an actor", *OriginalObject.ToString(), *TargetCandidate.ToString() )
233   Возвращает ETreeTraversalBehavior::Continue
235 Объявляет — const FConcertReplicatedObjectInfo& ReplicationInfo = Origin.ReplicatedObjects[OriginalObject];
236 Обновляет bIsHierarchyCompatible операцией &= с IsRemappingCompatibleFunc(OriginalObject, ReplicationInfo.ClassPath, TargetCandidate, *TargetPath)
238 Возвращает bIsHierarchyCompatible ? ETreeTraversalBehavior::Continue : ETreeTraversalBehavior::Break
```

<a id="sym-146510"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::RemapActors

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 253 · function

```
void UE::ConcertSyncCore::Private::TRemapAlgorithm::RemapActors(TProcessRemappingLambda && ProcessRemapping)
```

AST · строки 253–273

```
255 Цикл с условием — while (!ObjectsWithSolutions.IsEmpty())
262   Объявляет — const int32 NextIndex = GetMostConstrainedIndex();
264   Объявляет — const FActorWithSolutions& ObjectRemapData = ObjectsWithSolutions[NextIndex];
265   Объявляет — const FSoftObjectPath RemappedToActor = PickSolutionAndRemap(ObjectRemapData, ProcessRemapping);
266   Вызывает ObjectsWithSolutions.RemoveAtSwap(NextIndex, EAllowShrinking::No)
268   Если (!RemappedToActor.IsNull())
270     Вызывает RemoveFromSolutionSpace(RemappedToActor)
```

<a id="sym-146511"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::GetMostConstrainedIndex

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 276 · function

```
int32 UE::ConcertSyncCore::Private::TRemapAlgorithm::GetMostConstrainedIndex() const
```

AST · строки 276–294

```
278 Объявляет — int32 CurrentLowest = TNumericLimits<int32>::Max();
279 Объявляет — int32 Result = 0;
280 Цикл — for (int32 i = 0; i < ObjectsWithSolutions.Num(); ++i)
282   Объявляет — const int32 NumRemaining = ObjectsWithSolutions[i].PossibleSolutions.Num();
283   Если (NumRemaining == 1)
285     Возвращает i
287   Если (NumRemaining < CurrentLowest)
289     Записывает в CurrentLowest значение NumRemaining
290     Записывает в Result значение i
293 Возвращает Result
```

<a id="sym-146512"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::RemoveFromSolutionSpace

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 297 · function

```
void UE::ConcertSyncCore::Private::TRemapAlgorithm::RemoveFromSolutionSpace(const FSoftObjectPath & TargetActor)
```

AST · строки 297–316

```
299 Цикл — for (int32 i = 0; i < ObjectsWithSolutions.Num(); ++i)
301   Объявляет — TSmallInlineArray<FSoftObjectPath>& PossibleSolutions = ObjectsWithSolutions[i].PossibleSolutions;
302   Если (!PossibleSolutions.Contains(TargetActor))
304     Переходит к следующей итерации — continue;
307   Если (PossibleSolutions.Num() == 1)
309     Вызывает ObjectsWithSolutions.RemoveAtSwap(i)
311   Иначе
313     Вызывает PossibleSolutions.RemoveSingle(TargetActor)
```

<a id="sym-146513"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::PickSolutionAndRemap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 323 · function

```
FSoftObjectPath UE::ConcertSyncCore::Private::TRemapAlgorithm::PickSolutionAndRemap(const FActorWithSolutions & ObjectRemapData,TProcessRemappingLambda && ProcessRemapping) const
```

AST · строки 323–344

```
325 Если (ObjectRemapData.PossibleSolutions.IsEmpty())
327   Возвращает {}
330 Объявляет — const FSoftObjectPath& OriginActor = ObjectRemapData.OriginActor;
331 Объявляет — const FSoftObjectPath& PickedSolution = ObjectRemapData.PossibleSolutions[0];
334 Объявляет — const TOptional<EHierarchyObjectType> Hierarchy = ObjectPathHierarchy.IsInHierarchy(ObjectRemapData.OriginActor);
335 Объявляет — const bool bIsReplicated = Hierarchy && *Hierarchy == EHierarchyObjectType::Explicit;
336 Если (bIsReplicated)
338   Вызывает ProcessRemapping(OriginActor, PickedSolution)
341 Вызывает RemapActorHierarchy(OriginActor, PickedSolution, ProcessRemapping)
343 Возвращает PickedSolution
```

<a id="sym-146514"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::RemapActorHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 348 · function

```
void UE::ConcertSyncCore::Private::TRemapAlgorithm::RemapActorHierarchy(const FSoftObjectPath & OriginActor,const FSoftObjectPath & PickedSolution,TProcessRemappingLambda && ProcessRemapping) const
```

AST · строки 348–369

```
354 Вызывает ObjectPathHierarchy.TraverseTopToBottom([this, &ProcessRemapping, &PickedSolution](const FChildRelation& Relation) { const FSoftObjectPath& OriginalSubobject = Relation.Child.Object; // BuildOriginObjectHierarchyAndActorsNeedingRemapping added all replicated objects explicitly hence if an object is implicit, skip. const bool bNeedsRemapping = Relation.Child.Type == EHierarchyObjectType::Explicit; const TOptional<FSoftObjectPath> RemappedSubobjectPath = bNeedsRemapping ? ReplaceActorInPath(OriginalSubobject, PickedSolution) : TOptional<FSoftObjectPath>{}; if (RemappedSubobjectPath) { ProcessRemapping(OriginalSubobject, *RemappedSubobjectPath); } return ETreeTraversalBehavior::Continue; }, OriginActor)
```

<a id="sym-146515"></a>

## UE::ConcertSyncCore::Private::TRemapAlgorithm::RemapActorHierarchy::__anon7fca94d60702

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/Private/RemapAlgorithm.h, строка 355 · function

```
UE::ConcertSyncCore::Private::TRemapAlgorithm::RemapActorHierarchy::__anon7fca94d60702(const FChildRelation& Relation)
```

Лямбда AST · строки 355–368

```
354 Захват лямбды — [this, &ProcessRemapping, &PickedSolution]
356 Объявляет — const FSoftObjectPath& OriginalSubobject = Relation.Child.Object;
358 Объявляет — const bool bNeedsRemapping = Relation.Child.Type == EHierarchyObjectType::Explicit;
359 Объявляет — const TOptional<FSoftObjectPath> RemappedSubobjectPath = bNeedsRemapping ? ReplaceActorInPath(OriginalSubobject, PickedSolution) : TOptional<FSoftObjectPath>{};
362 Если (RemappedSubobjectPath)
364   Вызывает ProcessRemapping(OriginalSubobject, *RemappedSubobjectPath)
367 Возвращает ETreeTraversalBehavior::Continue
```

<a id="sym-146516"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::Clear

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 36 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::Clear()
```

[Разбор связанной реализации](symbols-0146.md#sym-145797)

Комментарий исходника

```
Removes all saved state.
```

<a id="sym-146517"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::IsObjectReferencedDirectly

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 47 · prototype

```
UE_API bool UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::IsObjectReferencedDirectly(const FSoftObjectPath & ObjectPath,TConstArrayView<FGuid> IgnoredClients={}) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145798)

Комментарий исходника

```
Checks whether the object is registered by any client (except for this in IgnoredClients).

This function ignores implicit knowledge of the hierarchy.
For example if you register ONLY /Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent0, then
- IsObjectReferencedDirectly(/Game/Maps.Map:PersistentLevel.Cube.StaticMeshComponent0) == true,
- IsObjectReferencedDirectly(/Game/Maps.Map:PersistentLevel.Cube) == false
but e.g. TraverseTopToBottom would list both paths.
```

<a id="sym-146518"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 50 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnJoin(const FGuid & ClientId,const FConcertReplication_Join_Request & Request)
```

[Разбор связанной реализации](symbols-0146.md#sym-145800)

Комментарий исходника

```
Validated network events that modify the known hierarchy of objects.
```

<a id="sym-146519"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnPostClientLeft

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 51 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnPostClientLeft(const FGuid & ClientId,TConstArrayView<FConcertReplicationStream> Streams)
```

[Разбор связанной реализации](symbols-0146.md#sym-145801)

<a id="sym-146520"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnChangeStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 52 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnChangeStreams(const FGuid & ClientId,TConstArrayView<FConcertObjectInStreamID> AddedObjects,TConstArrayView<FConcertObjectInStreamID> RemovedObjects)
```

[Разбор связанной реализации](symbols-0146.md#sym-145802)

<a id="sym-146521"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 61 · function

```
bool UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::operator ==(const FStreamReferencer & Left,const FStreamReferencer & Right)
```

AST · строки 61–61

```
61 Возвращает Left.ClientId == Right.ClientId && Left.StreamId == Right.StreamId
```

<a id="sym-146522"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 62 · function

```
bool UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::operator !=(const FStreamReferencer & Left,const FStreamReferencer & Right)
```

AST · строки 62–62

```
62 Возвращает !(Left == Right)
```

<a id="sym-146523"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::AddObjectInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 73 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::AddObjectInternal(const FConcertReplicatedObjectId & ObjectInfo)
```

[Разбор связанной реализации](symbols-0146.md#sym-145803)

<a id="sym-146524"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveObjectInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 74 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveObjectInternal(const FConcertReplicatedObjectId & Object)
```

[Разбор связанной реализации](symbols-0146.md#sym-145804)

<a id="sym-146525"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveMetaData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicatedObjectHierarchyCache.h, строка 75 · prototype

```
UE_API bool UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveMetaData(const FConcertReplicatedObjectId & Object)
```

[Разбор связанной реализации](symbols-0146.md#sym-145805)

<a id="sym-146526"></a>

## UE::ConcertSyncCore::FindStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 19 · prototype

```
const FConcertReplicationStream * UE::ConcertSyncCore::FindStream(const TConstArrayView<FConcertReplicationStream> Streams,const FGuid & StreamId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146535)

Комментарий исходника

```
Util for finding a stream in an array of streams by id.
```

<a id="sym-146527"></a>

## UE::ConcertSyncCore::FindStreamEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 21 · prototype

```
FConcertReplicationStream * UE::ConcertSyncCore::FindStreamEditable(const TArrayView<FConcertReplicationStream> Streams,const FGuid & StreamId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146537)

Комментарий исходника

```
Util for finding a stream in an array of streams by id.
```

<a id="sym-146528"></a>

## UE::ConcertSyncCore::FindObjectInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 24 · prototype

```
const FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfo(const TConstArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146539)

Комментарий исходника

```
Util for finding an object in an array of streams.
```

<a id="sym-146529"></a>

## UE::ConcertSyncCore::FindObjectInfoEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 26 · prototype

```
FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfoEditable(const TArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146540)

Комментарий исходника

```
Util for finding an object an array of streams.
```

<a id="sym-146530"></a>

## UE::ConcertSyncCore::FindObjectInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 29 · prototype

```
const FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfo(const FConcertReplicationStream & Stream,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0147.md#sym-146541)

Комментарий исходника

```
Util for finding an object in a stream.
```

<a id="sym-146531"></a>

## UE::ConcertSyncCore::FindObjectInfoEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 31 · prototype

```
FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfoEditable(FConcertReplicationStream & Stream,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0147.md#sym-146542)

Комментарий исходника

```
Util for finding an object in a stream.
```

<a id="sym-146532"></a>

## UE::ConcertSyncCore::FindObjectFrequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 34 · prototype

```
const FConcertObjectReplicationSettings * UE::ConcertSyncCore::FindObjectFrequency(const TConstArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146543)

Комментарий исходника

```
Util for finding an object's frequency override settings in a stream in an array of streams.
```

<a id="sym-146533"></a>

## UE::ConcertSyncCore::FindObjectFrequencyEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 36 · prototype

```
FConcertObjectReplicationSettings * UE::ConcertSyncCore::FindObjectFrequencyEditable(const TArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146544)

Комментарий исходника

```
Util for finding an object's frequency override settings in a stream in an array of streams.
```

<a id="sym-146534"></a>

## UE::ConcertSyncCore::IsObjectOrChildReferenced

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 39 · prototype

```
bool UE::ConcertSyncCore::IsObjectOrChildReferenced(const TConstArrayView<FConcertReplicationStream> Streams,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0147.md#sym-146545)

Комментарий исходника

```
@return Whether ObjectPath or any its child objects, i.e. any object that ObjectPath is an indirect or direct outer of, are referenced by Streams.
```

<a id="sym-146535"></a>

## UE::ConcertSyncCore::FindStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 44 · function

```
const FConcertReplicationStream * UE::ConcertSyncCore::FindStream(const TConstArrayView<FConcertReplicationStream> Streams,const FGuid & StreamId)
```

AST · строки 44–47

```
46 Возвращает Streams.FindByPredicate([&StreamId](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.Identifier == StreamId; })
```

<a id="sym-146536"></a>

## UE::ConcertSyncCore::FindStream::__anonc3301dc70102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 46 · function

```
UE::ConcertSyncCore::FindStream::__anonc3301dc70102(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [&StreamId]
46 Возвращает Stream.BaseDescription.Identifier == StreamId
```

<a id="sym-146537"></a>

## UE::ConcertSyncCore::FindStreamEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 48 · function

```
FConcertReplicationStream * UE::ConcertSyncCore::FindStreamEditable(const TArrayView<FConcertReplicationStream> Streams,const FGuid & StreamId)
```

AST · строки 48–51

```
50 Возвращает Streams.FindByPredicate([&StreamId](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.Identifier == StreamId; })
```

<a id="sym-146538"></a>

## UE::ConcertSyncCore::FindStreamEditable::__anonc3301dc70202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 50 · function

```
UE::ConcertSyncCore::FindStreamEditable::__anonc3301dc70202(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [&StreamId]
50 Возвращает Stream.BaseDescription.Identifier == StreamId
```

<a id="sym-146539"></a>

## UE::ConcertSyncCore::FindObjectInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 53 · function

```
const FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfo(const TConstArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

AST · строки 53–57

```
55 Объявляет — const FConcertReplicationStream* Stream = FindStream(Streams, ObjectId.StreamId);
56 Возвращает Stream ? Stream->BaseDescription.ReplicationMap.ReplicatedObjects.Find(ObjectId.Object) : nullptr
```

<a id="sym-146540"></a>

## UE::ConcertSyncCore::FindObjectInfoEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 58 · function

```
FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfoEditable(const TArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

AST · строки 58–62

```
60 Объявляет — FConcertReplicationStream* Stream = FindStreamEditable(Streams, ObjectId.StreamId);
61 Возвращает Stream ? Stream->BaseDescription.ReplicationMap.ReplicatedObjects.Find(ObjectId.Object) : nullptr
```

<a id="sym-146541"></a>

## UE::ConcertSyncCore::FindObjectInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 64 · function

```
const FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfo(const FConcertReplicationStream & Stream,const FSoftObjectPath & ObjectPath)
```

Возвращает результат Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Find с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Find(ObjectPath)
```

<a id="sym-146542"></a>

## UE::ConcertSyncCore::FindObjectInfoEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 68 · function

```
FConcertReplicatedObjectInfo * UE::ConcertSyncCore::FindObjectInfoEditable(FConcertReplicationStream & Stream,const FSoftObjectPath & ObjectPath)
```

Возвращает результат Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Find с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Find(ObjectPath)
```

<a id="sym-146543"></a>

## UE::ConcertSyncCore::FindObjectFrequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 73 · function

```
const FConcertObjectReplicationSettings * UE::ConcertSyncCore::FindObjectFrequency(const TConstArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

AST · строки 73–77

```
75 Объявляет — const FConcertReplicationStream* Stream = FindStream(Streams, ObjectId.StreamId);
76 Возвращает Stream ? Stream->BaseDescription.FrequencySettings.ObjectOverrides.Find(ObjectId.Object) : nullptr
```

<a id="sym-146544"></a>

## UE::ConcertSyncCore::FindObjectFrequencyEditable

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 78 · function

```
FConcertObjectReplicationSettings * UE::ConcertSyncCore::FindObjectFrequencyEditable(const TArrayView<FConcertReplicationStream> Streams,const FConcertObjectInStreamID & ObjectId)
```

AST · строки 78–82

```
80 Объявляет — FConcertReplicationStream* Stream = FindStreamEditable(Streams, ObjectId.StreamId);
81 Возвращает Stream ? Stream->BaseDescription.FrequencySettings.ObjectOverrides.Find(ObjectId.Object) : nullptr
```

<a id="sym-146545"></a>

## UE::ConcertSyncCore::IsObjectOrChildReferenced

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/ReplicationStreamUtils.h, строка 84 · function

```
bool UE::ConcertSyncCore::IsObjectOrChildReferenced(const TConstArrayView<FConcertReplicationStream> Streams,const FSoftObjectPath & ObjectPath)
```

AST · строки 84–100

```
86 Перебор — for (const FConcertReplicationStream& Stream : Streams)
88   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : Stream.BaseDescription.ReplicationMap.ReplicatedObjects)
90     Цикл — for (FObjectPathOuterIterator It(Pair.Key); It; ++It)
92       Если (*It == ObjectPath)
94         Возвращает true
99 Возвращает false
```

<a id="sym-146546"></a>

## UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/StreamAndAuthorityPredictionUtils.h, строка 42 · prototype

```
TOptional<int64> UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent(TConstArrayView<FConcertSyncActivity> Activities,TFunctionRef<bool (const FGuid & EndpointId)> IsTargetEndpointFunc,FExtractReplicationEventFunc GetReplicationEventFunc,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority)
```

[Разбор связанной реализации](symbols-0146.md#sym-145812)

Комментарий исходника

```
Walks back the activity history and finds the latest activity that sets the target client's state.

For now, the state is only determined by EConcertSyncReplicationActivityType::LeaveReplication replication activities.
In the future, additional types may also affect it, e.g. PutState, may then each in turn produce activities.

@param Activities The activities to analyze
@param IsTargetEndpointFunc Returns whether the endpoint ID corresponds to the client to which we want to get the state.
Usually when restoring, you'll want to match the client's DisplayName and DeviceName to that in an activity.
@param GetReplicationEventFunc Gets the replication event for the given EventId. This is called when iterating Activities.
@param OutStreams The streams the client had, if successful
@param OutAuthority The authority the client had, if successful

@return The activity ID that contained the state. Unset if not found.
```

<a id="sym-146547"></a>

## UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/StreamAndAuthorityPredictionUtils.h, строка 50 · prototype

```
TOptional<int64> UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent(TConstArrayView<FConcertSessionActivity> Activities,TFunctionRef<bool (const FGuid & EndpointId)> IsTargetEndpointFunc,FExtractReplicationEventFunc GetReplicationEventFunc,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority)
```

[Разбор связанной реализации](symbols-0146.md#sym-145814)

Комментарий исходника

```
Equivalent version that accepts FConcertSessionActivity instead. This is useful if your activities come from IConcertClientWorkspace::GetActivities.
```

<a id="sym-146548"></a>

## UE::ConcertSyncCore::Replication::AreLogicallySameClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/StreamAndAuthorityPredictionUtils.h, строка 66 · prototype

```
bool UE::ConcertSyncCore::Replication::AreLogicallySameClients(const FConcertClientInfo & First,const FConcertClientInfo & Second)
```

[Разбор связанной реализации](symbols-0146.md#sym-145816)

Комментарий исходника

```
Decides whether First and Second should be considered to represent the same user across several Concert sessions.

Every time a user joins a Concert session, a new endpoint ID is generated for that user and saved in the database.
Even though the endpoint ID is different, we can associate the same user across the IDs by using the DisplayName and DeviceName.

@return Whether First and Second logically describe the same client (i.e. DisplayName and DeviceName of both clients are equal).
```

<a id="sym-146549"></a>

## UE::ConcertSyncCore::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/SyncControlUtils.h, строка 19 · prototype

```
UE::ConcertSyncCore::ENUM_CLASS_FLAGS(EAppendSyncControlFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146550"></a>

## UE::ConcertSyncCore::AppendSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/SyncControlUtils.h, строка 22 · prototype

```
void UE::ConcertSyncCore::AppendSyncControl(FConcertReplication_ChangeSyncControl & SyncControlToUpdate,const FConcertReplication_ChangeSyncControl & AppendedSyncControl,EAppendSyncControlFlags Flags=EAppendSyncControlFlags::None)
```

[Разбор связанной реализации](symbols-0147.md#sym-146551)

Комментарий исходника

```
Appends AppendedSyncControl to SyncControlToUpdate overriding old entries.
```

<a id="sym-146551"></a>

## UE::ConcertSyncCore::AppendSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Misc/SyncControlUtils.h, строка 27 · function

```
void UE::ConcertSyncCore::AppendSyncControl(FConcertReplication_ChangeSyncControl & SyncControlToUpdate,const FConcertReplication_ChangeSyncControl & AppendedSyncControl,EAppendSyncControlFlags Flags)
```

AST · строки 27–41

```
29 Объявляет — const bool bShouldSkipLostControl = EnumHasAnyFlags(Flags, EAppendSyncControlFlags::SkipLostControl);
30 Перебор — for (const TPair<FConcertObjectInStreamID, bool>& Change : AppendedSyncControl.NewControlStates)
32   Если (bShouldSkipLostControl && !Change.Value)
35     Вызывает SyncControlToUpdate.NewControlStates.Remove(Change.Key)
36     Переходит к следующей итерации — continue;
39   Вызывает SyncControlToUpdate.NewControlStates.Add(Change.Key, Change.Value)
```

<a id="sym-146552"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::GetMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/MuteUtils.h, строка 31 · prototype

```
EMuteState UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::GetMuteState(const FSoftObjectPath & Object) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146553"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::GetExplicitSetting

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/MuteUtils.h, строка 34 · prototype

```
TOptional<FConcertReplication_ObjectMuteSetting> UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::GetExplicitSetting(const FSoftObjectPath & Object) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146554"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::IsObjectKnown

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/MuteUtils.h, строка 46 · prototype

```
bool UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::IsObjectKnown(const FSoftObjectPath & Object) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146555"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::~IMuteStateGroundTruth

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/MuteUtils.h, строка 48 · prototype

```
UE::ConcertSyncCore::Replication::MuteUtils::IMuteStateGroundTruth::~IMuteStateGroundTruth()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146556"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::CombineMuteRequests

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/MuteUtils.h, строка 61 · prototype

```
void UE::ConcertSyncCore::Replication::MuteUtils::CombineMuteRequests(FConcertReplication_ChangeMuteState_Request & InOutBase,const FConcertReplication_ChangeMuteState_Request & InRequestToMerge,const IMuteStateGroundTruth & InGroundTruth)
```

[Разбор связанной реализации](symbols-0146.md#sym-145819)

Комментарий исходника

```
Adds a request into a base request, which gets its data overriden accordingly.

This is useful for replaying mute requests.
For example, suppose the base request mutes Foo and InRequestToMerge unmutes it, the final result would be that Foo is not muted.

@param InOutBase The result will be combined into this request.
@param InRequestToMerge The request to add onto InOutBase.
@param InGroundTruth Used for determining whether an object can be muted.
```

<a id="sym-146557"></a>

## UE::ConcertSyncCore::FReplicationActionArgs::FReplicationActionArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ConcertReplicationAction.h, строка 20 · function

```
UE::ConcertSyncCore::FReplicationActionArgs::FReplicationActionArgs(const FConcertReplicatedObjectId & InObjectId,TNotNull<UObject * > InObject)
```

AST · строки 20–23

```
21 Инициализирует — : ObjectId(InObjectId) , Object(InObject)
23 Пустое тело функции.
```

<a id="sym-146558"></a>

## FConcertReplicationAction::~FConcertReplicationAction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ConcertReplicationAction.h, строка 39 · prototype

```
FConcertReplicationAction::~FConcertReplicationAction()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146559"></a>

## FConcertReplicationAction::Apply

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ConcertReplicationAction.h, строка 40 · function

```
void FConcertReplicationAction::Apply(const UE::ConcertSyncCore::FReplicationActionArgs & InArgs) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает checkNoEntry()
```

<a id="sym-146560"></a>

## FConcertReplicationAction_MarkRenderStateDirty::Apply

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ConcertReplicationAction_MarkRenderStateDirty.h, строка 17 · function

```
void FConcertReplicationAction_MarkRenderStateDirty::Apply(const UE::ConcertSyncCore::FReplicationActionArgs & InArgs) const
```

AST · строки 17–25

```
19 Ветка препроцессора — #if WITH_ENGINE
20   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InArgs.Object))
22     Вызывает SceneComponent->MarkRenderStateDirty()
```

<a id="sym-146561"></a>

## FConcertReplicationAction_PostEditChange::Apply

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ConcertReplicationAction_PostEditChange.h, строка 15 · function

```
void FConcertReplicationAction_PostEditChange::Apply(const UE::ConcertSyncCore::FReplicationActionArgs & InArgs) const
```

AST · строки 15–20

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Вызывает InArgs.Object->PostEditChange()
```

<a id="sym-146562"></a>

## FConcertReplicationAction_UpdateComponentToWorld::Apply

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ConcertReplicationAction_UpdateComponentToWorld.h, строка 17 · function

```
void FConcertReplicationAction_UpdateComponentToWorld::Apply(const UE::ConcertSyncCore::FReplicationActionArgs & InArgs) const
```

AST · строки 17–25

```
19 Ветка препроцессора — #if WITH_ENGINE
20   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InArgs.Object))
22     Вызывает SceneComponent->UpdateComponentToWorld()
```

<a id="sym-146563"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::FReplicationActionDispatcher

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ReplicationActionDispatcher.h, строка 20 · prototype

```
UE_API UE::ConcertSyncCore::FReplicationActionDispatcher::FReplicationActionDispatcher(const TArray<FConcertReplicationActionEntry> & InActions UE_LIFETIMEBOUND,bool bDebugActions=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-146564"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::OnReplicateProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ReplicationActionDispatcher.h, строка 23 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicationActionDispatcher::OnReplicateProperty(const FProperty & InProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145821)

Комментарий исходника

```
Checks whether InProperty should trigger actions.
```

<a id="sym-146565"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::ExecuteActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Actions/ReplicationActionDispatcher.h, строка 26 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicationActionDispatcher::ExecuteActions(const FReplicationActionArgs & InArgs)
```

[Разбор связанной реализации](symbols-0146.md#sym-145823)

Комментарий исходника

```
Call all properties have been processed using OnReplicateProperty. Triggers the actions that need to triggered.
```

<a id="sym-146566"></a>

## UE::ConcertSyncCore::IReplicationDataItem::ExtractReplicationDataForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataItem.h, строка 25 · prototype

```
void UE::ConcertSyncCore::IReplicationDataItem::ExtractReplicationDataForObject(TFunctionRef<void (const FConcertSessionSerializedPayload & Payload)> ProcessCopyable,TFunctionRef<void (FConcertSessionSerializedPayload && Payload)> ProcessMoveable)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146567"></a>

## UE::ConcertSyncCore::IReplicationDataItem::ExtractReplicationDataForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataItem.h, строка 31 · function

```
void UE::ConcertSyncCore::IReplicationDataItem::ExtractReplicationDataForObject(TFunctionRef<void (const FConcertSessionSerializedPayload & Payload)> ProcessCopyable)
```

AST · строки 31–34

```
33 Вызывает ExtractReplicationDataForObject(ProcessCopyable, [&ProcessCopyable](FConcertSessionSerializedPayload&& Payload){ ProcessCopyable(Payload); })
```

<a id="sym-146568"></a>

## UE::ConcertSyncCore::IReplicationDataItem::ExtractReplicationDataForObject::__anona310564d0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataItem.h, строка 33 · function

```
UE::ConcertSyncCore::IReplicationDataItem::ExtractReplicationDataForObject::__anona310564d0102(FConcertSessionSerializedPayload&& Payload)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [&ProcessCopyable]
33 Вызывает ProcessCopyable(Payload)
```

<a id="sym-146569"></a>

## UE::ConcertSyncCore::IReplicationDataItem::~IReplicationDataItem

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataItem.h, строка 36 · prototype

```
UE::ConcertSyncCore::IReplicationDataItem::~IReplicationDataItem()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146570"></a>

## UE::ConcertSyncCore::IReplicationDataSource::ConsumePendingObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataSource.h, строка 45 · prototype

```
void UE::ConcertSyncCore::IReplicationDataSource::ConsumePendingObjects(TFunctionRef<void (const FPendingObjectReplicationInfo & Info,IReplicationDataItem & Item)> InProcess)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146571"></a>

## UE::ConcertSyncCore::IReplicationDataSource::ForEachPendingObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataSource.h, строка 49 · function

```
void UE::ConcertSyncCore::IReplicationDataSource::ForEachPendingObject(TFunctionRef<void (const FPendingObjectReplicationInfo &)> ProcessItemFunc) const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-146572"></a>

## UE::ConcertSyncCore::IReplicationDataSource::NumObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataSource.h, строка 53 · function

```
int32 UE::ConcertSyncCore::IReplicationDataSource::NumObjects() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-146573"></a>

## UE::ConcertSyncCore::IReplicationDataSource::ExtractReplicationDataForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataSource.h, строка 69 · function

```
bool UE::ConcertSyncCore::IReplicationDataSource::ExtractReplicationDataForObject(const FConcertReplicatedObjectId & Object,TFunctionRef<void (const FConcertSessionSerializedPayload & Payload)> ProcessCopyable,TFunctionRef<void (FConcertSessionSerializedPayload && Payload)> ProcessMoveable)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–76

```
75 Возвращает false
```

<a id="sym-146574"></a>

## UE::ConcertSyncCore::IReplicationDataSource::ExtractReplicationDataForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataSource.h, строка 80 · function

```
bool UE::ConcertSyncCore::IReplicationDataSource::ExtractReplicationDataForObject(const FConcertReplicatedObjectId & Object,TFunctionRef<void (const FConcertSessionSerializedPayload & Payload)> ProcessCopyable)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-146575"></a>

## UE::ConcertSyncCore::IReplicationDataSource::~IReplicationDataSource

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/IReplicationDataSource.h, строка 85 · prototype

```
UE::ConcertSyncCore::IReplicationDataSource::~IReplicationDataSource()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146576"></a>

## UE::ConcertSyncCore::IReplicationCacheUser::WantsToAcceptObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 32 · prototype

```
bool UE::ConcertSyncCore::IReplicationCacheUser::WantsToAcceptObject(const FConcertReplicatedObjectId & Object) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146577"></a>

## UE::ConcertSyncCore::IReplicationCacheUser::OnDataCached

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 40 · prototype

```
void UE::ConcertSyncCore::IReplicationCacheUser::OnDataCached(const FConcertReplicatedObjectId & Object,FSequenceId SequenceId,TSharedRef<const FConcertReplication_ObjectReplicationEvent> Data)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146578"></a>

## UE::ConcertSyncCore::IReplicationCacheUser::OnCachedDataUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 47 · function

```
void UE::ConcertSyncCore::IReplicationCacheUser::OnCachedDataUpdated(const FConcertReplicatedObjectId & Object,FSequenceId SequenceId)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-146579"></a>

## UE::ConcertSyncCore::IReplicationCacheUser::~IReplicationCacheUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 49 · prototype

```
UE::ConcertSyncCore::IReplicationCacheUser::~IReplicationCacheUser()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146580"></a>

## UE::ConcertSyncCore::FCacheStoreStats::NoChangesMade

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 57 · function

```
bool UE::ConcertSyncCore::FCacheStoreStats::NoChangesMade() const
```

AST · строки 57–57

```
57 Возвращает NumInsertions == 0 && NumCacheUpdates == 0
```

<a id="sym-146581"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::FObjectReplicationCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 76 · prototype

```
UE_API UE::ConcertSyncCore::FObjectReplicationCache::FObjectReplicationCache(IObjectReplicationFormat & ReplicationFormat UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-146582"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::StoreUntilConsumed

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 86 · prototype

```
UE_API FCacheStoreStats UE::ConcertSyncCore::FObjectReplicationCache::StoreUntilConsumed(const FGuid & SendingEndpointId,const FGuid & OriginStreamId,const FSequenceId SequenceId,const FConcertReplication_ObjectReplicationEvent & ObjectReplicationEvent)
```

[Разбор связанной реализации](symbols-0146.md#sym-145825)

Комментарий исходника

```
Called when new data is received for an object and shares it with any IObjectCacheUser that is possibly interested in it.
@param SendingEndpointId The ID of the client endpoint that sent this data
@param OriginStreamId The stream from which the object was replicated
@param SequenceId The ID of the change. Used primarily for performance tracing.
@param ObjectReplicationEvent The data that was replicated
@return The number of cache users that accepted this event.
```

<a id="sym-146583"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::RegisterDataCacheUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 89 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationCache::RegisterDataCacheUser(TSharedRef<IReplicationCacheUser> User)
```

[Разбор связанной реализации](symbols-0146.md#sym-145827)

Комментарий исходника

```
Registers a new user, which will start receiving data for any new data received from now on.
```

<a id="sym-146584"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::UnregisterDataCacheUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 90 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationCache::UnregisterDataCacheUser(const TSharedRef<IReplicationCacheUser> & User)
```

[Разбор связанной реализации](symbols-0146.md#sym-145828)

<a id="sym-146585"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::CombineCachedDataWithNewData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationCache.h, строка 121 · prototype

```
UE_API uint32 UE::ConcertSyncCore::FObjectReplicationCache::CombineCachedDataWithNewData(const FConcertReplicatedObjectId & ObjectId,FSequenceId NewSequenceId,const FConcertReplication_ObjectReplicationEvent & NewData,const FObjectCache & ObjectCacheBeforeAddition) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145829)

Комментарий исходника

```
Combines old data that cache users may have associated for ObjectId with the NewData and notifies the users with OnCachedDataUpdated.
@return Number of cache users that were updated
```

<a id="sym-146586"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::FObjectReplicationProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationProcessor.h, строка 48 · prototype

```
UE_API UE::ConcertSyncCore::FObjectReplicationProcessor::FObjectReplicationProcessor(IReplicationDataSource & DataSource UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param DataSource Source of the data that is to be sent
```

<a id="sym-146587"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::~FObjectReplicationProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationProcessor.h, строка 49 · prototype

```
UE::ConcertSyncCore::FObjectReplicationProcessor::~FObjectReplicationProcessor()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146588"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationProcessor.h, строка 51 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObjects(const FProcessObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0146.md#sym-145831)

<a id="sym-146589"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::FObjectProcessArgs::FObjectProcessArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationProcessor.h, строка 63 · function

```
UE::ConcertSyncCore::FObjectReplicationProcessor::FObjectProcessArgs::FObjectProcessArgs(FPendingObjectReplicationInfo InObjectInfo,IReplicationDataItem & InItem)
```

AST · строки 63–65

```
64 Инициализирует — : ObjectInfo(MoveTemp(InObjectInfo)) , Item(InItem)
65 Пустое тело функции.
```

<a id="sym-146590"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::GetDataSource

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationProcessor.h, строка 68 · function

```
IReplicationDataSource & UE::ConcertSyncCore::FObjectReplicationProcessor::GetDataSource() const
```

Границы Ctags · строки 68–68

```
68 Возвращает DataSource
```

<a id="sym-146591"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationProcessor.h, строка 71 · prototype

```
void UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObject(const FObjectProcessArgs & Args)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-146592"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::FObjectReplicationReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationReceiver.h, строка 24 · prototype

```
UE_API UE::ConcertSyncCore::FObjectReplicationReceiver::FObjectReplicationReceiver(IConcertSession & Session UE_LIFETIMEBOUND,FObjectReplicationCache & ReplicationCache UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-146593"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::~FObjectReplicationReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationReceiver.h, строка 25 · prototype

```
UE_API UE::ConcertSyncCore::FObjectReplicationReceiver::~FObjectReplicationReceiver()
```

[Разбор связанной реализации](symbols-0146.md#sym-145835)

<a id="sym-146594"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::ShouldAcceptObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationReceiver.h, строка 30 · function

```
bool UE::ConcertSyncCore::FObjectReplicationReceiver::ShouldAcceptObject(const FConcertSessionContext & SessionContext,const FConcertReplication_StreamReplicationEvent & StreamEvent,const FConcertReplication_ObjectReplicationEvent & ObjectEvent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-146595"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::HandleBatchReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationReceiver.h, строка 39 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationReceiver::HandleBatchReplicationEvent(const FConcertSessionContext & SessionContext,const FConcertReplication_BatchReplicationEvent & Event)
```

[Разбор связанной реализации](symbols-0146.md#sym-145836)

<a id="sym-146596"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::FObjectReplicationSender

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationSender.h, строка 27 · prototype

```
UE_API UE::ConcertSyncCore::FObjectReplicationSender::FObjectReplicationSender(const FGuid & TargetEndpointId,IConcertSession & Session UE_LIFETIMEBOUND,IReplicationDataSource & DataSource UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param TargetEndpointId The endpoints to send to
@param Session The session to use for sending
@param DataSource Source of the data that is to be sent
```

<a id="sym-146597"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::ProcessObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationSender.h, строка 34 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationSender::ProcessObjects(const FProcessObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0146.md#sym-145838)

Комментарий исходника

```
~ Begin FObjectReplicationProcessor Interface
```

<a id="sym-146598"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationSender.h, строка 40 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationSender::ProcessObject(const FObjectProcessArgs & Args)
```

[Разбор связанной реализации](symbols-0146.md#sym-145840)

Комментарий исходника

```
~ Begin FObjectReplicationProcessor Interface
```

<a id="sym-146599"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::MarkObjectForTrace

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationSender.h, строка 59 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationSender::MarkObjectForTrace(const FConcertReplicatedObjectId & Object,FSequenceId Id)
```

[Разбор связанной реализации](symbols-0146.md#sym-145842)

<a id="sym-146600"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::TraceStartSendingMarkedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ObjectReplicationSender.h, строка 60 · prototype

```
UE_API void UE::ConcertSyncCore::FObjectReplicationSender::TraceStartSendingMarkedObjects()
```

[Разбор связанной реализации](symbols-0146.md#sym-145843)

<a id="sym-146601"></a>

## UE::ConcertSyncCore::FFrequencyTracker::TrackAndCheckObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/FrequencyTracker.h, строка 46 · prototype

```
UE_API ECanProcessObject UE::ConcertSyncCore::FFrequencyTracker::TrackAndCheckObject(const FConcertObjectInStreamID & ObjectPath,const FConcertObjectReplicationSettings & ReplicationSettings,const FPlatformSecondsTimestamp NowAsPlatformSeconds=FPlatformTime::Seconds ())
```

[Разбор связанной реализации](symbols-0146.md#sym-145844)

Комментарий исходника

```
Ensures ObjectPath is tracked in the cache and returns whether it can be processed now given its frequency settings.

Note that multiple streams may be replicating the object and each stream has a different frequency settings for an object, e.g.
object StaticMeshActor in stream A may be replicating RelativeLocation at 60 FPS and in stream B may be replicating RelativeRotation at 30 FPS (contrived example).

The object can send immediately when it is first added, i.e. TrackAndCheckObject returns ECanProcessObject::CanProcess if the object was not yet registered.

@param ObjectPath The object that should be processed
@param ReplicationSettings The frequency settings for the object.
@param NowAsPlatformSeconds The current time - result of FPlatformTime::Seconds(). Pass this in to avoid excessive time spent on timing.

@return Whether the object can be processed now
```

<a id="sym-146602"></a>

## UE::ConcertSyncCore::FFrequencyTracker::OnProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/FrequencyTracker.h, строка 59 · prototype

```
UE_API void UE::ConcertSyncCore::FFrequencyTracker::OnProcessObject(const FConcertObjectInStreamID & Object,const FPlatformSecondsTimestamp NowAsPlatformSeconds=FPlatformTime::Seconds ())
```

[Разбор связанной реализации](symbols-0146.md#sym-145845)

Комментарий исходника

```
Called when an object is processed.
This is allowed to be called even if TrackAndCheckObject reported it being too early to process the object.

@param Object The object that was processed
@param NowAsPlatformSeconds The current time - result of FPlatformTime::Seconds(). Pass this in to avoid excessive time spent on timing.
```

<a id="sym-146603"></a>

## UE::ConcertSyncCore::FFrequencyTracker::CleanseOutdatedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/FrequencyTracker.h, строка 65 · prototype

```
UE_API void UE::ConcertSyncCore::FFrequencyTracker::CleanseOutdatedObjects(const FPlatformSecondsTimestamp CutoffTime)
```

[Разбор связанной реализации](symbols-0146.md#sym-145846)

Комментарий исходника

```
Removes all tracked objects were last processed before CutoffTime.
@param CutoffTime A past value of FPlatformTime::Seconds()
```

<a id="sym-146604"></a>

## UE::ConcertSyncCore::FFrequencyTracker::GetObjectsToLastProcessed

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/FrequencyTracker.h, строка 70 · function

```
const TMap<FConcertObjectInStreamID,FPlatformSecondsTimestamp> & UE::ConcertSyncCore::FFrequencyTracker::GetObjectsToLastProcessed() const
```

Границы Ctags · строки 70–70

```
70 Возвращает ObjectsToLastProcessed
```

<a id="sym-146605"></a>

## UE::ConcertSyncCore::FFrequencyTracker_CleanByTick::FFrequencyTracker_CleanByTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/FrequencyTracker.h, строка 83 · function

```
UE::ConcertSyncCore::FFrequencyTracker_CleanByTick::FFrequencyTracker_CleanByTick(const double InCleanUpInterval=5.0)
```

AST · строки 83–85

```
84 Инициализирует — : CleanUpIntervalSeconds(InCleanUpInterval)
85 Пустое тело функции.
```

<a id="sym-146606"></a>

## UE::ConcertSyncCore::FFrequencyTracker_CleanByTick::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/FrequencyTracker.h, строка 87 · prototype

```
UE_API void UE::ConcertSyncCore::FFrequencyTracker_CleanByTick::Tick(float DeltaTime,const FPlatformSecondsTimestamp NowAsPlatformSeconds=FPlatformTime::Seconds ())
```

[Разбор связанной реализации](symbols-0146.md#sym-145847)

<a id="sym-146607"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy::TObjectProcessorProxy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy.h, строка 30 · function

```
UE::ConcertSyncCore::TObjectProcessorProxy::TObjectProcessorProxy(TArg &&...Arg)
```

AST · строки 30–32

```
31 Инициализирует — : TRealProcessorImpl(Forward<TArg>(Arg)...)
32 Пустое тело функции.
```

<a id="sym-146608"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy::GetInnerProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy.h, строка 36 · function

```
const TRealProcessorImpl & UE::ConcertSyncCore::TObjectProcessorProxy::GetInnerProcessor() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 36–36

```
36 Возвращает *this
```

<a id="sym-146609"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy::GetInnerProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy.h, строка 37 · function

```
TRealProcessorImpl & UE::ConcertSyncCore::TObjectProcessorProxy::GetInnerProcessor()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 37–37

```
37 Возвращает *this
```

<a id="sym-146610"></a>

## UE::ConcertSyncCore::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 14 · prototype

```
UE::ConcertSyncCore::DECLARE_DELEGATE_RetVal_OneParam(FConcertObjectReplicationSettings,FGetObjectFrequencySettings,const FConcertReplicatedObjectId & Object)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FConcertObjectReplicationSettings,FGetObjectFrequencySettings,const FConcertReplicatedObjectId & Object). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-146611"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::TObjectProcessorProxy_Frequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 30 · function

```
UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::TObjectProcessorProxy_Frequency(FGetObjectFrequencySettings GetObjectFrequencySettingsDelegate,TArg &&...Arg)
```

AST · строки 30–33

```
31 Инициализирует — : TObjectProcessorProxy<TRealProcessorImpl>(Forward<TArg>(Arg)...) , GetObjectFrequencySettingsDelegate(MoveTemp(GetObjectFrequencySettingsDelegate))
33 Пустое тело функции.
```

<a id="sym-146612"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::TObjectProcessorProxy_Frequency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 41 · function

```
UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::TObjectProcessorProxy_Frequency(FGetObjectFrequencySettings GetObjectFrequencySettingsDelegate,const float ObjectCacheRetentionSeconds,TArg &&...Arg)
```

AST · строки 41–45

```
42 Инициализирует — : TObjectProcessorProxy<TRealProcessorImpl>(Forward<TArg>(Arg)...) , GetObjectFrequencySettingsDelegate(MoveTemp(GetObjectFrequencySettingsDelegate)) , FrequencyTracker(ObjectCacheRetentionSeconds)
45 Пустое тело функции.
```

<a id="sym-146613"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 48 · prototype

```
void UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObjects(const FProcessObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0147.md#sym-146615)

Комментарий исходника

```
~ Begin FObjectReplicationProcessor Interface
```

<a id="sym-146614"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 54 · prototype

```
void UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObject(const FObjectReplicationProcessor::FObjectProcessArgs & Args)
```

[Разбор связанной реализации](symbols-0147.md#sym-146616)

Комментарий исходника

```
~ Begin FObjectReplicationProcessor Interface
```

<a id="sym-146615"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 73 · function

```
void UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObjects(const FProcessObjectsParams & Params)
```

AST · строки 73–81

```
75 Записывает в CurrentProcessingTime значение FPlatformTime::Seconds()
77 Вызывает TRealProcessorImpl::ProcessObjects(Params)
80 Вызывает FrequencyTracker.Tick(Params.DeltaTime)
```

<a id="sym-146616"></a>

## UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/Proxy/ObjectProcessorProxy_Frequency.h, строка 84 · function

```
void UE::ConcertSyncCore::TObjectProcessorProxy_Frequency::ProcessObject(const FObjectReplicationProcessor::FObjectProcessArgs & Args)
```

AST · строки 84–97

```
86 Объявляет — const FConcertReplicatedObjectId& Object = Args.ObjectInfo.ObjectId;
87 Объявляет — const FConcertObjectReplicationSettings FrequencySettings = GetObjectFrequencySettingsDelegate.Execute(Object);
90 Если (FrequencyTracker.TrackAndCheckObject(Object, FrequencySettings, CurrentProcessingTime) == ECanProcessObject::CanProcess)
92   Вызывает FrequencyTracker.OnProcessObject(Object, CurrentProcessingTime)
95   Вызывает TRealProcessorImpl::ProcessObject(Args)
```

<a id="sym-146617"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::ConsumePendingObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ReplicationDataQueuer.h, строка 30 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicationDataQueuer::ConsumePendingObjects(TFunctionRef<void (const FPendingObjectReplicationInfo & Info,IReplicationDataItem & Item)> InProcess)
```

[Разбор связанной реализации](symbols-0146.md#sym-145850)

Комментарий исходника

```
~ Begin IReplicationDataSource Interface
```

<a id="sym-146618"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::OnDataCached

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ReplicationDataQueuer.h, строка 34 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicationDataQueuer::OnDataCached(const FConcertReplicatedObjectId & Object,FSequenceId SequenceId,TSharedRef<const FConcertReplication_ObjectReplicationEvent> Data)
```

[Разбор связанной реализации](symbols-0146.md#sym-145852)

Комментарий исходника

```
~ Begin IReplicationCacheUser Interface
```

<a id="sym-146619"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::OnCachedDataUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ReplicationDataQueuer.h, строка 35 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicationDataQueuer::OnCachedDataUpdated(const FConcertReplicatedObjectId & Object,FSequenceId SequenceId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145853)

<a id="sym-146620"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::BindToCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/Processing/ReplicationDataQueuer.h, строка 44 · prototype

```
UE_API void UE::ConcertSyncCore::FReplicationDataQueuer::BindToCache(FObjectReplicationCache & InReplicationCache)
```

[Разбор связанной реализации](symbols-0146.md#sym-145854)

Комментарий исходника

```
Called by subclass factory functions.
@param InReplicationCache The cache that the data is sent to. The caller ensures it outlives the lifetime of the widget.
```

<a id="sym-146621"></a>

## UE::ConcertSyncCore::PropertyChain::ResolveProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 16 · prototype

```
FProperty * UE::ConcertSyncCore::PropertyChain::ResolveProperty(const UStruct & Class,const FConcertPropertyChain & ChainToResolve,bool bLogOnFail=true)
```

[Разбор связанной реализации](symbols-0146.md#sym-145859)

Комментарий исходника

```
Tries to find the property referenced by the Chain.
```

<a id="sym-146622"></a>

## UE::ConcertSyncCore::PropertyChain::ForEachReplicatableProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 28 · prototype

```
void UE::ConcertSyncCore::PropertyChain::ForEachReplicatableProperty(const UStruct & Class,TFunctionRef<EBreakBehavior (const FArchiveSerializedPropertyChain & Chain,FProperty & LeafProperty)> ProcessProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145861)

Комментарий исходника

```
Iterates all properties that are supported for replication.

This iterates every property as described by FConcertPropertyChain::PathToProperty, which means inner properties
of containers, like TArray, TSet, and TMap, are skipped.

@param Class The class whose properties to look at
@param ProcessProperty Callback
@param OnlyChildrenOf Instead of iterating all properties, you can restrict to only receive the child properties of OnlyChildrenOf.
```

<a id="sym-146623"></a>

## UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 43 · prototype

```
void UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(const UStruct & Class,TFunctionRef<EBreakBehavior (FConcertPropertyChain && PropertyChain)> ProcessProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145862)

Комментарий исходника

```
Iterates all properties that are supported for replication and converts them to FConcertPropertyChain.

This iterates every property as described by FConcertPropertyChain::PathToProperty, which means inner properties
of containers, like TArray, TSet, and TMap, are skipped.

@param Class The class whose properties to look at
@param ProcessProperty Callback
@param OnlyChildrenOf Instead of iterating all properties, you can restrict to only receive the child properties of OnlyChildrenOf.
```

<a id="sym-146624"></a>

## UE::ConcertSyncCore::PropertyChain::BulkConstructConcertChainsFromPaths

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 56 · prototype

```
void UE::ConcertSyncCore::PropertyChain::BulkConstructConcertChainsFromPaths(const UStruct & Class,uint32 NumPaths,TFunctionRef<bool (const FArchiveSerializedPropertyChain & Chain,FProperty & LeafProperty)> MatchesPath)
```

[Разбор связанной реализации](symbols-0146.md#sym-145864)

Комментарий исходника

```
Efficiently create a batch of paths from the same class hierarchy.

@param Class The class for which the paths are created
@param NumPaths The number of paths we're looking to create. Once MatchesPath has returned true NumPaths times, this function terminates.
@param MatchesPath Determines whether you are interested in this path. If so, do something with it and return true.
```

<a id="sym-146625"></a>

## UE::ConcertSyncCore::PropertyChain::DoPathAndChainsMatch

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 63 · prototype

```
bool UE::ConcertSyncCore::PropertyChain::DoPathAndChainsMatch(const TArray<FName> & Path,const FArchiveSerializedPropertyChain & Chain,const FProperty & LeafProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145866)

Комментарий исходника

```
Util that can be used with BulkConstructConcertChainsFromPaths. Checks whether Path coincides with Chain & LeafProperty.
```

<a id="sym-146626"></a>

## UE::ConcertSyncCore::PropertyChain::IsReplicatableProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 70 · prototype

```
bool UE::ConcertSyncCore::PropertyChain::IsReplicatableProperty(const FProperty & LeafProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145867)

Комментарий исходника

```
Decides whether the property is allowed for replication.
@param LeafProperty The property being considered.
```

<a id="sym-146627"></a>

## UE::ConcertSyncCore::PropertyChain::IsInnerContainerProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 73 · prototype

```
bool UE::ConcertSyncCore::PropertyChain::IsInnerContainerProperty(const FProperty & Property)
```

[Разбор связанной реализации](symbols-0146.md#sym-145868)

Комментарий исходника

```
Util for determining whether this property is the inner property of a container.
```

<a id="sym-146628"></a>

## UE::ConcertSyncCore::PropertyChain::IsPrimitiveProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 79 · prototype

```
bool UE::ConcertSyncCore::PropertyChain::IsPrimitiveProperty(const FProperty & Property)
```

[Разбор связанной реализации](symbols-0146.md#sym-145870)

Комментарий исходника

```
Util for determining whether this property is considered primitive (numeric, bool, enum).
Primitive properties in containers are indicated as FConcertPropertyChain::InternalContainerPropertyValueName, which is "Value".
```

<a id="sym-146629"></a>

## UE::ConcertSyncCore::PropertyChain::IsNativeStructProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyChainUtils.h, строка 84 · prototype

```
bool UE::ConcertSyncCore::PropertyChain::IsNativeStructProperty(const FProperty & Property)
```

[Разбор связанной реализации](symbols-0146.md#sym-145871)

Комментарий исходника

```
Util for determining whether this struct is considered native.
Native struct properties in containers are indicated as FConcertPropertyChain::InternalContainerPropertyValueName, which is "Value".
```

<a id="sym-146630"></a>

## UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::ResolveAndCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyResolutionCache.h, строка 25 · prototype

```
UE_API FProperty * UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::ResolveAndCache(const UStruct & Struct,const FConcertPropertyChain & Chain)
```

[Разбор связанной реализации](symbols-0146.md#sym-145872)

Комментарий исходника

```
Resolves the property chain and caches the result;
```

<a id="sym-146631"></a>

## UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::Invalidate

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyResolutionCache.h, строка 28 · function

```
void UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::Invalidate(const UStruct & Struct)
```

Передаёт управление CachedProperties.Remove с аргументами &Struct. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает CachedProperties.Remove(&Struct)
```

<a id="sym-146632"></a>

## UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::Clear

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/PropertyResolutionCache.h, строка 30 · function

```
void UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::Clear(int32 ExpectedNumElements=0)
```

Передаёт управление CachedProperties.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает CachedProperties.Empty(ExpectedNumElements)
```

<a id="sym-146633"></a>

## UE::ConcertSyncCore::FReplicationPropertyFilter::FReplicationPropertyFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ReplicationPropertyFilter.h, строка 43 · prototype

```
UE_API UE::ConcertSyncCore::FReplicationPropertyFilter::FReplicationPropertyFilter(const FConcertPropertySelection & PropertySelection)
```

[Разбор связанной реализации](symbols-0146.md#sym-145873)

<a id="sym-146634"></a>

## UE::ConcertSyncCore::FReplicationPropertyFilter::ShouldSerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/ReplicationPropertyFilter.h, строка 50 · prototype

```
UE_API bool UE::ConcertSyncCore::FReplicationPropertyFilter::ShouldSerializeProperty(const FArchiveSerializedPropertyChain * Chain,const FProperty & Property) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145874)

Комментарий исходника

```
@param Chain Can be nullptr or non-null and empty - both imply the Property is a root property.
@param Property The property that Chain leads to
@return Whether Property is in PropertySelection.
```

<a id="sym-146635"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::FSyncControlState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 40 · prototype

```
UE::ConcertSyncCore::Replication::FSyncControlState::FSyncControlState()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-146636"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::FSyncControlState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 43 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::FSyncControlState(TSet<FConcertObjectInStreamID> && AllowedObjects)
```

AST · строки 43–45

```
44 Инициализирует — : AllowedObjects(MoveTemp(AllowedObjects))
45 Пустое тело функции.
```

<a id="sym-146637"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::FSyncControlState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 46 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::FSyncControlState(const TSet<FConcertObjectInStreamID> & AllowedObjects)
```

AST · строки 46–48

```
47 Инициализирует — : AllowedObjects(AllowedObjects)
48 Пустое тело функции.
```

<a id="sym-146638"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::IsObjectAllowed

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 51 · function

```
bool UE::ConcertSyncCore::Replication::FSyncControlState::IsObjectAllowed(const FConcertObjectInStreamID & Object) const
```

Возвращает результат AllowedObjects.Contains с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает AllowedObjects.Contains(Object)
```

<a id="sym-146639"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::Num

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 53 · function

```
uint32 UE::ConcertSyncCore::Replication::FSyncControlState::Num() const
```

Возвращает результат AllowedObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает AllowedObjects.Num()
```

<a id="sym-146640"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateAllowedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 57 · prototype

```
bool UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateAllowedObjects(TProcessObject Callback) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146656)

Комментарий исходника

```
Enumerates all sync controlled objects.
```

<a id="sym-146641"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 61 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateChanges(const FConcertReplication_ChangeSyncControl & Event,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146657)

Комментарий исходника

```
Enumerates the changes that would be made by applying this event.
```

<a id="sym-146642"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 65 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges(const FConcertReplication_ChangeSyncControl & Event,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146658)

Комментарий исходника

```
Combines past state with an incoming sync control event.
```

<a id="sym-146643"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 66 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges(const FConcertReplication_ChangeSyncControl & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146661)

<a id="sym-146644"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 70 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const FConcertReplication_ChangeSyncControl & Response,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146664)

Комментарий исходника

```
Combines implicit and explicit sync control changes caused by authority changes.
```

<a id="sym-146645"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 71 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const FConcertReplication_ChangeSyncControl & Response)
```

[Разбор связанной реализации](symbols-0147.md#sym-146665)

<a id="sym-146646"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 75 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange(const FConcertReplication_ChangeStream_Request & Request,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146668)

Комментарий исходника

```
Combines implicit sync control changes caused by stream change.
```

<a id="sym-146647"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 76 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange(const FConcertReplication_ChangeStream_Request & Request)
```

[Разбор связанной реализации](symbols-0147.md#sym-146669)

<a id="sym-146648"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 83 · prototype

```
FPredictedObjectRemoval UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges(const FConcertReplication_ChangeMuteState_Request & Request,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146671)

Комментарий исходника

```
Combines implicit sync control changes caused by the local client sending a mute event.
@return The objects that were predictively removed by the request. Pass this back into AppendChanges once you get the response.
```

<a id="sym-146649"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 84 · prototype

```
FPredictedObjectRemoval UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges(const FConcertReplication_ChangeMuteState_Request & Request)
```

[Разбор связанной реализации](symbols-0147.md#sym-146673)

<a id="sym-146650"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 91 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse(const FPredictedObjectRemoval & ObjectsRemovedInRequest,const FConcertReplication_ChangeMuteState_Response & Response,TOnAllowed && OnAllowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146675)

Комментарий исходника

```
Looks at the response:
- if the change failed, reverts the predictively removed sync control
- if the change succeeded, appends the contained sync control
```

<a id="sym-146651"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 92 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse(const FPredictedObjectRemoval & ObjectsRemovedInRequest,const FConcertReplication_ChangeMuteState_Response & Response)
```

[Разбор связанной реализации](symbols-0147.md#sym-146677)

<a id="sym-146652"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyRestoreContentChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 99 · prototype

```
FPredictedObjectRemoval UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyRestoreContentChanges(const FConcertReplication_RestoreContent_Request & Request,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146679)

Комментарий исходника

```
If the request replaces the content, removes sync control for all objects.
@return The objects that were predictively removed by the request. Pass this back into AppendChanges once you get the response.
```

<a id="sym-146653"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertRestoreContentResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 106 · prototype

```
void UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertRestoreContentResponse(const FPredictedObjectRemoval & ObjectsRemovedInRequest,const FConcertReplication_RestoreContent_Response & Response,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

[Разбор связанной реализации](symbols-0147.md#sym-146680)

Комментарий исходника

```
Looks at the response
- if the change failed, reverts the predictively removed sync control.
- if the change succeeded, appends the contained sync control.
```

<a id="sym-146654"></a>

## UE::ConcertSyncCore::Replication::operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 108 · function

```
bool UE::ConcertSyncCore::Replication::operator ==(const FSyncControlState & Left,const FSyncControlState & Right)
```

AST · строки 108–111

```
110 Возвращает Left.AllowedObjects.Num() == Right.AllowedObjects.Num() && Left.AllowedObjects.Includes(Right.AllowedObjects)
```

<a id="sym-146655"></a>

## UE::ConcertSyncCore::Replication::operator !=

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 112 · function

```
bool UE::ConcertSyncCore::Replication::operator !=(const FSyncControlState & Left,const FSyncControlState & Right)
```

AST · строки 112–112

```
112 Возвращает !(Left == Right)
```

<a id="sym-146656"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateAllowedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 121 · function

```
bool UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateAllowedObjects(TProcessObject Callback) const
```

AST · строки 121–132

```
123 Перебор — for (const FConcertObjectInStreamID& Object : AllowedObjects)
125   Если (Callback(Object) == EBreakBehavior::Break)
127     Выходит из ближайшего цикла или switch — break;
131 Возвращает AllowedObjects.Num() > 0
```

<a id="sym-146657"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 135 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::EnumerateChanges(const FConcertReplication_ChangeSyncControl & Event,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

AST · строки 135–149

```
137 Перебор — for (const TPair<FConcertObjectInStreamID, bool>& NewControlState : Event.NewControlStates)
139   Объявляет — const FConcertObjectInStreamID& Object = NewControlState.Key;
140   Если (NewControlState.Value)
142     Вызывает OnAllowed(Object)
144   Иначе
146     Вызывает OnDisallowed(Object)
```

<a id="sym-146658"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 152 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges(const FConcertReplication_ChangeSyncControl & Event,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

AST · строки 152–158

```
154 Вызывает EnumerateChanges(Event, [this, &OnAllowed](const FConcertObjectInStreamID& Object){ AllowedObjects.Add(Object); OnAllowed(Object); }, [this, &OnDisallowed](const FConcertObjectInStreamID& Object){ AllowedObjects.Remove(Object); OnDisallowed(Object); } )
```

<a id="sym-146659"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 155 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140102(const FConcertObjectInStreamID& Object)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this, &OnAllowed]
155 Вызывает AllowedObjects.Add(Object)
155 Вызывает OnAllowed(Object)
```

<a id="sym-146660"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 156 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140202(const FConcertObjectInStreamID& Object)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this, &OnDisallowed]
156 Вызывает AllowedObjects.Remove(Object)
156 Вызывает OnDisallowed(Object)
```

<a id="sym-146661"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 160 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges(const FConcertReplication_ChangeSyncControl & Event)
```

AST · строки 160–163

```
162 Вызывает AppendChanges(Event, [](const FConcertObjectInStreamID&){}, [](const FConcertObjectInStreamID&){})
```

<a id="sym-146662"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 162 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140302(const FConcertObjectInStreamID&)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-146662)

<a id="sym-146663"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 162 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendChanges::__anonf91c72140402(const FConcertObjectInStreamID&)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-146663)

<a id="sym-146664"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 166 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const FConcertReplication_ChangeSyncControl & Response,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

AST · строки 166–183

```
168 Перебор — for (const TPair<FSoftObjectPath, FConcertStreamArray>& ImplicitChange : Request.ReleaseAuthority)
170   Перебор — for (const FGuid& StreamId : ImplicitChange.Value.StreamIds)
172     Объявляет — const FConcertObjectInStreamID ImplicitlyRemoved { StreamId, ImplicitChange.Key };
174     Объявляет — const int32 NumRemoved = AllowedObjects.Remove(ImplicitlyRemoved);
175     Если (NumRemoved > 0)
177       Вызывает OnDisallowed(ImplicitlyRemoved)
182 Вызывает AppendChanges(Response, MoveTemp(OnAllowed), MoveTemp(OnDisallowed))
```

<a id="sym-146665"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 185 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const FConcertReplication_ChangeSyncControl & Response)
```

AST · строки 185–188

```
187 Вызывает AppendAuthorityChange(Request, Response, [](const FConcertObjectInStreamID&){}, [](const FConcertObjectInStreamID&){})
```

<a id="sym-146666"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange::__anonf91c72140502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 187 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange::__anonf91c72140502(const FConcertObjectInStreamID&)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-146666)

<a id="sym-146667"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange::__anonf91c72140602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 187 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendAuthorityChange::__anonf91c72140602(const FConcertObjectInStreamID&)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-146667)

<a id="sym-146668"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 191 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange(const FConcertReplication_ChangeStream_Request & Request,TOnDisallowed && OnDisallowed)
```

AST · строки 191–221

```
193 Цикл — for (auto It = AllowedObjects.CreateIterator(); It; ++It)
195   Если (Request.StreamsToRemove.Contains(It->StreamId))
197     Объявляет — const FConcertObjectInStreamID StreamId = *It;
198     Вызывает It.RemoveCurrent()
199     Вызывает OnDisallowed(StreamId)
203 Если (AllowedObjects.IsEmpty())
205   Завершает вызов без значения
208 Перебор — for (const FConcertObjectInStreamID& RemovedObject : Request.ObjectsToRemove)
210   Если (IsObjectAllowed(RemovedObject))
212     Вызывает AllowedObjects.Remove(RemovedObject)
213     Вызывает OnDisallowed(RemovedObject)
215     Если (AllowedObjects.IsEmpty())
217       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-146669"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 223 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange(const FConcertReplication_ChangeStream_Request & Request)
```

AST · строки 223–226

```
225 Вызывает AppendStreamChange(Request, [](const FConcertObjectInStreamID&){})
```

<a id="sym-146670"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange::__anonf91c72140702

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 225 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::AppendStreamChange::__anonf91c72140702(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Пустое тело функции.
```

<a id="sym-146671"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 229 · function

```
FSyncControlState::FPredictedObjectRemoval UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges(const FConcertReplication_ChangeMuteState_Request & Request,TOnDisallowed && OnDisallowed)
```

AST · строки 229–270

```
231 Объявляет — FPredictedObjectRemoval RemovedObjects;
232 Объявляет — const auto Remove = [&OnDisallowed, &RemovedObjects](TSet<FConcertObjectInStreamID>::TIterator& It) { const FConcertObjectInStreamID Object = *It; It.RemoveCurrent(); RemovedObjects.Objects.Add(Object); OnDisallowed(Object); };
241 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& ObjectInfo : Request.ObjectsToMute)
243   Объявляет — const FSoftObjectPath& MutedObject = ObjectInfo.Key;
244   Объявляет — const EConcertReplicationMuteOption MuteOption = ObjectInfo.Value.Flags;
246   Если (AffectSubobjects(MuteOption))
248     Объявляет — const FString MutedAsString = MutedObject.ToString();
249     Цикл — for (auto It = AllowedObjects.CreateIterator(); It; ++It)
251       Объявляет — const bool bRemove = It->Object.ToString().Contains(MutedObject.ToString());
252       Если (bRemove)
254         Вызывает Remove(It)
258   Иначе
260     Цикл — for (auto It = AllowedObjects.CreateIterator(); It; ++It)
262       Если (It->Object == MutedObject)
264         Вызывает Remove(It)
269 Возвращает RemovedObjects
```

<a id="sym-146672"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges::__anonf91c72140802

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 233 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges::__anonf91c72140802(TSet<FConcertObjectInStreamID>::TIterator& It)
```

Лямбда AST · строки 233–239

```
232 Захват лямбды — [&OnDisallowed, &RemovedObjects]
234 Объявляет — const FConcertObjectInStreamID Object = *It;
235 Вызывает It.RemoveCurrent()
237 Вызывает RemovedObjects.Objects.Add(Object)
238 Вызывает OnDisallowed(Object)
```

<a id="sym-146673"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 272 · function

```
FSyncControlState::FPredictedObjectRemoval UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges(const FConcertReplication_ChangeMuteState_Request & Request)
```

AST · строки 272–275

```
274 Возвращает PredictAndApplyMuteChanges(Request, [](const FConcertObjectInStreamID&){})
```

<a id="sym-146674"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges::__anonf91c72140902

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 274 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyMuteChanges::__anonf91c72140902(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — []
274 Пустое тело функции.
```

<a id="sym-146675"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 278 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse(const FPredictedObjectRemoval & ObjectsRemovedInRequest,const FConcertReplication_ChangeMuteState_Response & Response,TOnAllowed && OnAllowed)
```

AST · строки 278–293

```
280 Если (Response.IsSuccess())
282   Вызывает AppendChanges(Response.SyncControl, OnAllowed, [](const FConcertObjectInStreamID&) { ensureAlwaysMsgf(false, TEXT("By contract, objects losing sync control are not supposed to be listed here. FConcertReplication_ChangeMuteState_Response::SyncControl documentation.")); })
289 Иначе
291   Вызывает AllowedObjects.Append(ObjectsRemovedInRequest.Objects)
```

<a id="sym-146676"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse::__anonf91c72140a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 285 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse::__anonf91c72140a02(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — []
286 Вызывает ensureAlwaysMsgf(false, TEXT("By contract, objects losing sync control are not supposed to be listed here. FConcertReplication_ChangeMuteState_Response::SyncControl documentation."))
```

<a id="sym-146677"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 295 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse(const FPredictedObjectRemoval & ObjectsRemovedInRequest,const FConcertReplication_ChangeMuteState_Response & Response)
```

AST · строки 295–298

```
297 Вызывает ApplyOrRevertMuteResponse(ObjectsRemovedInRequest, Response, [](const FConcertObjectInStreamID&){})
```

<a id="sym-146678"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse::__anonf91c72140b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 297 · function

```
UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertMuteResponse::__anonf91c72140b02(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — []
297 Пустое тело функции.
```

<a id="sym-146679"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyRestoreContentChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 301 · function

```
FSyncControlState::FPredictedObjectRemoval UE::ConcertSyncCore::Replication::FSyncControlState::PredictAndApplyRestoreContentChanges(const FConcertReplication_RestoreContent_Request & Request,TOnDisallowed && OnDisallowed)
```

AST · строки 301–320

```
306 Объявляет — FPredictedObjectRemoval PredictedRemoval;
307 Если (EnumHasAnyFlags(Request.Flags, EConcertReplicationRestoreContentFlags::RestoreOnTop))
309   Возвращает PredictedRemoval
313 Перебор — for (const FConcertObjectInStreamID& Object : AllowedObjects)
315   Вызывает OnDisallowed(Object)
317 Записывает в PredictedRemoval.Objects значение MoveTemp(AllowedObjects)
319 Возвращает PredictedRemoval
```

<a id="sym-146680"></a>

## UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertRestoreContentResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/Replication/SyncControlState.h, строка 323 · function

```
void UE::ConcertSyncCore::Replication::FSyncControlState::ApplyOrRevertRestoreContentResponse(const FPredictedObjectRemoval & ObjectsRemovedInRequest,const FConcertReplication_RestoreContent_Response & Response,TOnAllowed && OnAllowed,TOnDisallowed && OnDisallowed)
```

AST · строки 323–339

```
330 Если (Response.IsSuccess())
332   Вызывает AppendChanges(Response.SyncControl, OnAllowed, OnDisallowed)
334 Иначе
337   Вызывает AllowedObjects.Append(ObjectsRemovedInRequest.Objects)
```

<a id="sym-146681"></a>

## FConcertServerDataStore::FConcertServerDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 10 · function

```
FConcertServerDataStore::FConcertServerDataStore(TSharedRef<FConcertSyncServerLiveSession> InLiveSession,bool bIsContentReplicationEnabled)
```

AST · строки 10–25

```
11 Инициализирует — : DataStore(FConcertDataStore::EUpdatePolicy::Overwrite) , LiveSession(MoveTemp(InLiveSession)) , bContentReplicationEnabled(bIsContentReplicationEnabled)
15 Вызывает check(LiveSession->IsValidSession())
18 Вызывает LiveSession->GetSession().RegisterCustomRequestHandler<FConcertDataStore_FetchOrAddRequest, FConcertDataStore_Response, FConcertServerDataStore>(this, &FConcertServerDataStore::OnFetchOrAdd)
19 Вызывает LiveSession->GetSession().RegisterCustomRequestHandler<FConcertDataStore_CompareExchangeRequest, FConcertDataStore_Response, FConcertServerDataStore>(this, &FConcertServerDataStore::OnCompareExchange)
21 Если (bContentReplicationEnabled)
23   Вызывает LiveSession->GetSession().OnSessionClientChanged().AddRaw(this, &FConcertServerDataStore::OnSessionClientChanged)
```

<a id="sym-146682"></a>

## FConcertServerDataStore::~FConcertServerDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 27 · function

```
FConcertServerDataStore::~FConcertServerDataStore()
```

AST · строки 27–32

```
30 Вызывает LiveSession->GetSession().UnregisterCustomRequestHandler<FConcertDataStore_FetchOrAddRequest>()
31 Вызывает LiveSession->GetSession().UnregisterCustomRequestHandler<FConcertDataStore_CompareExchangeRequest>()
```

<a id="sym-146683"></a>

## FConcertServerDataStore::OnFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 34 · function

```
EConcertSessionResponseCode FConcertServerDataStore::OnFetchOrAdd(const FConcertSessionContext & Context,const FConcertDataStore_FetchOrAddRequest & Request,FConcertDataStore_Response & Response)
```

AST · строки 34–53

```
37 Объявляет — FConcertDataStoreResult Result = DataStore.FetchOrAdd(Request.Key, Request.TypeName, Request.SerializedValue);
40 Записывает в Response.ResultCode значение Result.Code
41 Если (Result.Code == EConcertDataStoreResultCode::Fetched)
43   Записывает в Response.Value значение *Result.Value
45 Иначе
45   Если (Result.Code == EConcertDataStoreResultCode::Added)
48     Вызывает FireContentReplicationEvent(Context.SourceEndpointId, Request.Key, *Result.Value)
52 Возвращает EConcertSessionResponseCode::Success
```

<a id="sym-146684"></a>

## FConcertServerDataStore::OnCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 55 · function

```
EConcertSessionResponseCode FConcertServerDataStore::OnCompareExchange(const FConcertSessionContext & Context,const FConcertDataStore_CompareExchangeRequest & Request,FConcertDataStore_Response & Response)
```

AST · строки 55–106

```
57 Вызывает SCOPED_CONCERT_TRACE(FConcertServerDataStore_OnCompareExchange)
59 Вызывает check((Request.ExpectedVersion != 0 && Request.Expected.PayloadSize == 0) || (Request.ExpectedVersion == 0 && Request.Expected.PayloadSize != 0))
62 Объявляет — FConcertDataStoreResult Result = DataStore.Fetch(Request.Key, Request.TypeName);
65 Если (Result.Code == EConcertDataStoreResultCode::Fetched)
68   Если ((Request.ExpectedVersion != 0 && Request.ExpectedVersion == Result.Value->Version) || (Request.ExpectedVersion == 0 && Result.Value->SerializedValue.PayloadCompressionMethod == Request.Expected.PayloadCompressionMethod && Result.Value->SerializedValue.PayloadCompressionBias == Request.Expected.PayloadCompressionBias && Result.Value->SerializedValue.PayloadSize == Request.Expected.PayloadSize && Result.Value->SerializedValue.PayloadBytes.Bytes == Request.Expected.PayloadBytes.Bytes))
76     Записывает в Result значение DataStore.Store(Request.Key, Result.Value->TypeName, Request.Desired)
77     Вызывает check(Result.Code == EConcertDataStoreResultCode::Exchanged && Result.Value)
83     Записывает в Response.Value.Version значение Result.Value->Version
86     Вызывает FireContentReplicationEvent(Context.SourceEndpointId, Request.Key, *Result.Value)
88   Иначе
90     Вызывает check(Result.Code == EConcertDataStoreResultCode::Fetched && Result.Value)
91     Записывает в Response.Value значение *Result.Value
95   Записывает в Response.ResultCode значение Result.Code
97 Иначе
100   Вызывает check(Result.Code == EConcertDataStoreResultCode::NotFound || Result.Code == EConcertDataStoreResultCode::TypeMismatch)
101   Записывает в Response.ResultCode значение Result.Code
105 Возвращает EConcertSessionResponseCode::Success
```

<a id="sym-146685"></a>

## FConcertServerDataStore::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 108 · function

```
void FConcertServerDataStore::OnSessionClientChanged(IConcertServerSession & InSession,EConcertClientStatus Status,const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 108–124

```
110 Вызывает check(&LiveSession->GetSession() == &InSession)
112 Если (Status == EConcertClientStatus::Connected && DataStore.GetSize() > 0)
115   Объявляет — FConcertDataStore_ReplicateEvent ReplicateEvent;
116   Вызывает DataStore.Visit([&ReplicateEvent](const FName& Key, const FConcertDataStore_StoreValue& Value) { ReplicateEvent.Values.Add(FConcertDataStore_KeyValuePair{Key, Value}); })
122   Вызывает LiveSession->GetSession().SendCustomEvent(ReplicateEvent, ClientInfo.ClientEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146686"></a>

## FConcertServerDataStore::OnSessionClientChanged::__anon6595dacb0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 117 · function

```
FConcertServerDataStore::OnSessionClientChanged::__anon6595dacb0102(const FName& Key, const FConcertDataStore_StoreValue& Value)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&ReplicateEvent]
118 Вызывает ReplicateEvent.Values.Add(FConcertDataStore_KeyValuePair{Key, Value})
```

<a id="sym-146687"></a>

## FConcertServerDataStore::FireContentReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 126 · function

```
void FConcertServerDataStore::FireContentReplicationEvent(const FGuid & InstigatorEndpointId,const FName & Key,const FConcertDataStore_StoreValue & Value)
```

AST · строки 126–138

```
128 Если (bContentReplicationEnabled)
130   Объявляет — FConcertDataStore_ReplicateEvent ReplicateChangeEvent;
131   Вызывает ReplicateChangeEvent.Values.Add(FConcertDataStore_KeyValuePair{Key, Value})
134   Объявляет — TArray<FGuid> ClientEndpointIds = LiveSession->GetSession().GetSessionClientEndpointIds();
135   Вызывает ClientEndpointIds.Remove(InstigatorEndpointId)
136   Вызывает LiveSession->GetSession().SendCustomEvent(ReplicateChangeEvent, ClientEndpointIds, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146688"></a>

## UE::ConcertSyncTests::DatastoreTests::MakeConcerteServerDataStoreForTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.cpp, строка 147 · function

```
TSharedPtr<void> UE::ConcertSyncTests::DatastoreTests::MakeConcerteServerDataStoreForTest(TSharedRef<IConcertServerSession> Session,bool bEnableContentReplication)
```

AST · строки 147–150

```
149 Возвращает MakeShared<FConcertServerDataStore>(MakeShared<FConcertSyncServerLiveSession>(MoveTemp(Session), EConcertSyncSessionFlags::None), bEnableContentReplication)
```

<a id="sym-146689"></a>

## FConcertServerDataStore::FConcertServerDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.h, строка 39 · prototype

```
FConcertServerDataStore::FConcertServerDataStore(TSharedRef<FConcertSyncServerLiveSession> LiveSession,bool bIsContentReplicationEnabled=true)
```

[Разбор связанной реализации](symbols-0147.md#sym-146681)

Комментарий исходника

```
Constructs a server-side data store.

@param LiveSession
    The session owning the data store.

@param bIsContentReplicationEnabled
    If true, the servers will pushes the entire store content to newly connected clients
    and continue updating each of them as keys get added or updated. In normal utilization
    this is expected to be true, but for unit tests, it is useful to be able to turn this
    feature off.
```

<a id="sym-146690"></a>

## FConcertServerDataStore::~FConcertServerDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.h, строка 40 · prototype

```
FConcertServerDataStore::~FConcertServerDataStore()
```

[Разбор связанной реализации](symbols-0147.md#sym-146682)

<a id="sym-146691"></a>

## FConcertServerDataStore::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.h, строка 43 · prototype

```
void FConcertServerDataStore::OnSessionClientChanged(IConcertServerSession &,EConcertClientStatus,const FConcertSessionClientInfo &)
```

[Разбор связанной реализации](symbols-0147.md#sym-146685)

<a id="sym-146692"></a>

## FConcertServerDataStore::OnFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.h, строка 44 · prototype

```
EConcertSessionResponseCode FConcertServerDataStore::OnFetchOrAdd(const FConcertSessionContext & Context,const FConcertDataStore_FetchOrAddRequest & Request,FConcertDataStore_Response & Response)
```

[Разбор связанной реализации](symbols-0147.md#sym-146683)

<a id="sym-146693"></a>

## FConcertServerDataStore::OnCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.h, строка 45 · prototype

```
EConcertSessionResponseCode FConcertServerDataStore::OnCompareExchange(const FConcertSessionContext & Context,const FConcertDataStore_CompareExchangeRequest & Request,FConcertDataStore_Response & Response)
```

[Разбор связанной реализации](symbols-0147.md#sym-146684)

<a id="sym-146694"></a>

## FConcertServerDataStore::FireContentReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerDataStore.h, строка 46 · prototype

```
void FConcertServerDataStore::FireContentReplicationEvent(const FGuid & SourceEndPoint,const FName & Key,const FConcertDataStore_StoreValue & Value)
```

[Разбор связанной реализации](symbols-0147.md#sym-146687)

<a id="sym-146695"></a>

## TConcertServerEventForwardingSink::This

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 17 · function

```
TDerived * TConcertServerEventForwardingSink::This()
```

AST · строки 17–17

```
17 Возвращает static_cast<TDerived*>(this)
```

<a id="sym-146696"></a>

## TConcertServerEventForwardingSink::This

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 18 · function

```
const TDerived * TConcertServerEventForwardingSink::This() const
```

AST · строки 18–18

```
18 Возвращает static_cast<TDerived*>(this)
```

<a id="sym-146697"></a>

## TConcertServerEventForwardingSink::GetSessionsFromPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 22 · function

```
void TConcertServerEventForwardingSink::GetSessionsFromPath(const IConcertServer & InServer,const FString & InPath,TArray<FConcertSessionInfo> & OutSessionInfos,TArray<FDateTime> * OutSessionCreationTimes=nullptr)
```

AST · строки 22–25

```
24 Вызывает This()->GetSessionsFromPathImpl(InServer, InPath, OutSessionInfos, OutSessionCreationTimes)
```

<a id="sym-146698"></a>

## TConcertServerEventForwardingSink::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 27 · function

```
bool TConcertServerEventForwardingSink::OnLiveSessionCreated(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FInternalLiveSessionCreationParams & AdditionalParams)
```

AST · строки 27–33

```
29 Объявляет — const bool bSuccess = This()->OnLiveSessionCreatedImpl(InServer, InLiveSession, AdditionalParams);
31 Вызывает ConcertServerEvents::OnLiveSessionCreated().Broadcast(bSuccess, InServer, InLiveSession)
32 Возвращает bSuccess
```

<a id="sym-146699"></a>

## TConcertServerEventForwardingSink::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 35 · function

```
void TConcertServerEventForwardingSink::OnLiveSessionDestroyed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

AST · строки 35–39

```
37 Вызывает This()->OnLiveSessionDestroyedImpl(InServer, InLiveSession)
38 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().Broadcast(InServer, InLiveSession)
```

<a id="sym-146700"></a>

## TConcertServerEventForwardingSink::OnArchivedSessionCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 41 · function

```
bool TConcertServerEventForwardingSink::OnArchivedSessionCreated(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

AST · строки 41–46

```
43 Объявляет — const bool bSuccess = This()->OnArchivedSessionCreatedImpl(InServer, InArchivedSessionRoot, InArchivedSessionInfo);
44 Вызывает ConcertServerEvents::OnArchivedSessionCreated().Broadcast(bSuccess, InServer, InArchivedSessionRoot, InArchivedSessionInfo)
45 Возвращает bSuccess
```

<a id="sym-146701"></a>

## TConcertServerEventForwardingSink::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 48 · function

```
void TConcertServerEventForwardingSink::OnArchivedSessionDestroyed(const IConcertServer & InServer,const FGuid & InArchivedSessionId)
```

AST · строки 48–52

```
50 Вызывает This()->OnArchivedSessionDestroyedImpl(InServer, InArchivedSessionId)
51 Вызывает ConcertServerEvents::OnArchivedSessionDestroyed().Broadcast(InServer, InArchivedSessionId)
```

<a id="sym-146702"></a>

## TConcertServerEventForwardingSink::ArchiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 54 · function

```
bool TConcertServerEventForwardingSink::ArchiveSession(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 54–59

```
56 Объявляет — const bool bSuccess = This()->ArchiveSessionImpl(InServer, InLiveSession, InArchivedSessionRoot, InArchivedSessionInfo, InSessionFilter);
57 Вызывает ConcertServerEvents::ArchiveSession_WithSession().Broadcast(bSuccess, InServer, InLiveSession, InArchivedSessionRoot, InArchivedSessionInfo, InSessionFilter)
58 Возвращает bSuccess
```

<a id="sym-146703"></a>

## TConcertServerEventForwardingSink::ArchiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 61 · function

```
bool TConcertServerEventForwardingSink::ArchiveSession(const IConcertServer & InServer,const FString & InLiveSessionWorkingDir,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 61–66

```
63 Объявляет — const bool bSuccess = This()->ArchiveSessionImpl(InServer, InLiveSessionWorkingDir, InArchivedSessionRoot, InArchivedSessionInfo, InSessionFilter);
64 Вызывает ConcertServerEvents::ArchiveSession_WithWorkingDir().Broadcast(bSuccess, InServer, InLiveSessionWorkingDir, InArchivedSessionRoot, InArchivedSessionInfo, InSessionFilter)
65 Возвращает bSuccess
```

<a id="sym-146704"></a>

## TConcertServerEventForwardingSink::CopySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 68 · function

```
bool TConcertServerEventForwardingSink::CopySession(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & NewSessionRoot,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 68–73

```
70 Объявляет — const bool bSuccess = This()->CopySessionImpl(InServer, InLiveSession, NewSessionRoot, InSessionFilter);
71 Вызывает ConcertServerEvents::CopySession().Broadcast(bSuccess, InServer, InLiveSession, NewSessionRoot, InSessionFilter)
72 Возвращает bSuccess
```

<a id="sym-146705"></a>

## TConcertServerEventForwardingSink::ExportSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 75 · function

```
bool TConcertServerEventForwardingSink::ExportSession(const IConcertServer & InServer,const FGuid & InSessionId,const FString & DestDir,const FConcertSessionFilter & InSessionFilter,bool bAnonymizeData)
```

AST · строки 75–80

```
77 Объявляет — const bool bSuccess = This()->ExportSessionImpl(InServer, InSessionId, DestDir, InSessionFilter, bAnonymizeData);
78 Вызывает ConcertServerEvents::ExportSession().Broadcast(bSuccess, InServer, InSessionId, DestDir, InSessionFilter, bAnonymizeData)
79 Возвращает bSuccess
```

<a id="sym-146706"></a>

## TConcertServerEventForwardingSink::RestoreSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 82 · function

```
bool TConcertServerEventForwardingSink::RestoreSession(const IConcertServer & InServer,const FGuid & InArchivedSessionId,const FString & InLiveSessionRoot,const FConcertSessionInfo & InLiveSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 82–87

```
84 Объявляет — const bool bSuccess = This()->RestoreSessionImpl(InServer, InArchivedSessionId, InLiveSessionRoot, InLiveSessionInfo, InSessionFilter);
85 Вызывает ConcertServerEvents::RestoreSession().Broadcast(bSuccess, InServer, InArchivedSessionId, InLiveSessionRoot, InLiveSessionInfo, InSessionFilter)
86 Возвращает bSuccess
```

<a id="sym-146707"></a>

## TConcertServerEventForwardingSink::GetUnmutedSessionActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 89 · function

```
bool TConcertServerEventForwardingSink::GetUnmutedSessionActivities(const IConcertServer & InServer,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,TArray<FConcertSessionSerializedPayload> & OutActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,bool bIncludeDetails)
```

AST · строки 89–92

```
91 Возвращает This()->GetSessionActivitiesImpl(InServer, SessionId, FromActivityId, ActivityCount, OutActivities, OutEndpointClientInfoMap, bIncludeDetails)
```

<a id="sym-146708"></a>

## TConcertServerEventForwardingSink::OnLiveSessionRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 94 · function

```
void TConcertServerEventForwardingSink::OnLiveSessionRenamed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

AST · строки 94–98

```
96 Вызывает This()->OnLiveSessionRenamedImpl(InServer, InLiveSession)
97 Вызывает ConcertServerEvents::OnLiveSessionRenamed().Broadcast(InServer, InLiveSession)
```

<a id="sym-146709"></a>

## TConcertServerEventForwardingSink::OnArchivedSessionRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerEventForwardingSink.h, строка 100 · function

```
void TConcertServerEventForwardingSink::OnArchivedSessionRenamed(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

AST · строки 100–104

```
102 Вызывает This()->OnArchivedSessionRenamedImpl(InServer, InArchivedSessionRoot, InArchivedSessionInfo)
103 Вызывает ConcertServerEvents::OnArchivedSessionRenamed().Broadcast(InServer, InArchivedSessionRoot, InArchivedSessionInfo)
```

<a id="sym-146710"></a>

## FConcertServerSequencerManager::FConcertServerSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 11 · function

```
FConcertServerSequencerManager::FConcertServerSequencerManager(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

Передаёт управление BindSession с аргументами InLiveSession. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает BindSession(InLiveSession)
```

<a id="sym-146711"></a>

## FConcertServerSequencerManager::~FConcertServerSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 16 · function

```
FConcertServerSequencerManager::~FConcertServerSequencerManager()
```

Передаёт управление UnbindSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает UnbindSession()
```

<a id="sym-146712"></a>

## FConcertServerSequencerManager::BindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 21 · function

```
void FConcertServerSequencerManager::BindSession(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

AST · строки 21–37

```
23 Вызывает check(InLiveSession->IsValidSession())
25 Вызывает UnbindSession()
26 Записывает в LiveSession значение InLiveSession
28 Вызывает LiveSession->GetSession().OnSessionClientChanged().AddRaw(this, &FConcertServerSequencerManager::HandleSessionClientChanged)
29 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertSequencerCloseEvent>(this, &FConcertServerSequencerManager::HandleSequencerCloseEvent)
30 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertSequencerStateEvent>(this, &FConcertServerSequencerManager::HandleSequencerStateEvent)
31 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertSequencerOpenEvent>(this, &FConcertServerSequencerManager::HandleSequencerOpenEvent)
32 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertSequencerTimeAdjustmentEvent>(this, &FConcertServerSequencerManager::HandleSequencerTimeAdjustmentEvent)
33 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertWorkspaceSyncAndFinalizeCompletedEvent>(this, &FConcertServerSequencerManager::HandleWorkspaceSyncAndFinalizeCompletedEvent)
35 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertSequencerPreloadRequest>(this, &FConcertServerSequencerManager::HandleSequencerPreloadRequestEvent)
36 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertSequencerPreloadAssetStatusMap>(this, &FConcertServerSequencerManager::HandleSequencerPreloadStatusEvent)
```

<a id="sym-146713"></a>

## FConcertServerSequencerManager::UnbindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 39 · function

```
void FConcertServerSequencerManager::UnbindSession()
```

AST · строки 39–55

```
41 Если (LiveSession)
43   Вызывает LiveSession->GetSession().OnSessionClientChanged().RemoveAll(this)
44   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertSequencerCloseEvent>(this)
45   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertSequencerStateEvent>(this)
46   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertSequencerOpenEvent>(this)
47   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertSequencerTimeAdjustmentEvent>(this)
48   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertWorkspaceSyncAndFinalizeCompletedEvent>(this)
50   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertSequencerPreloadRequest>(this)
51   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertSequencerPreloadAssetStatusMap>(this)
53   Вызывает LiveSession.Reset()
```

<a id="sym-146714"></a>

## FConcertServerSequencerManager::HandleSequencerStateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 57 · function

```
void FConcertServerSequencerManager::HandleSequencerStateEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerStateEvent & InEvent)
```

AST · строки 57–68

```
60 Объявляет — FConcertOpenSequencerState& SequencerState = SequencerStates.FindOrAdd(*InEvent.State.SequenceObjectPath);
61 Вызывает SequencerState.ClientEndpointIds.AddUnique(InEventContext.SourceEndpointId)
62 Записывает в SequencerState.State значение InEvent.State
65 Объявляет — TArray<FGuid> ClientIds = LiveSession->GetSession().GetSessionClientEndpointIds();
66 Вызывает ClientIds.Remove(InEventContext.SourceEndpointId)
67 Вызывает LiveSession->GetSession().SendCustomEvent(InEvent, ClientIds, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146715"></a>

## FConcertServerSequencerManager::HandleSequencerOpenEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 70 · function

```
void FConcertServerSequencerManager::HandleSequencerOpenEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerOpenEvent & InEvent)
```

AST · строки 70–82

```
73 Объявляет — FConcertOpenSequencerState& SequencerState = SequencerStates.FindOrAdd(*InEvent.SequenceObjectPath);
74 Вызывает SequencerState.ClientEndpointIds.AddUnique(InEventContext.SourceEndpointId)
75 Записывает в SequencerState.State.SequenceObjectPath значение InEvent.SequenceObjectPath
76 Записывает в SequencerState.TakeData значение InEvent.TakeData.Bytes.Num() > 0 ? InEvent.TakeData : SequencerState.TakeData
79 Объявляет — TArray<FGuid> ClientIds = LiveSession->GetSession().GetSessionClientEndpointIds();
80 Вызывает ClientIds.Remove(InEventContext.SourceEndpointId)
81 Вызывает LiveSession->GetSession().SendCustomEvent(InEvent, ClientIds, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146716"></a>

## FConcertServerSequencerManager::HandleSequencerTimeAdjustmentEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 84 · function

```
void FConcertServerSequencerManager::HandleSequencerTimeAdjustmentEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerTimeAdjustmentEvent & InEvent)
```

AST · строки 84–96

```
88 Объявляет — FConcertOpenSequencerState* SequencerState = SequencerStates.Find(*InEvent.SequenceObjectPath);
89 Если (SequencerState)
92   Объявляет — TArray<FGuid> ClientIds = LiveSession->GetSession().GetSessionClientEndpointIds();
93   Вызывает ClientIds.Remove(InEventContext.SourceEndpointId)
94   Вызывает LiveSession->GetSession().SendCustomEvent(InEvent, ClientIds, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146717"></a>

## FConcertServerSequencerManager::HandleSequencerCloseEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 98 · function

```
void FConcertServerSequencerManager::HandleSequencerCloseEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerCloseEvent & InEvent)
```

AST · строки 98–116

```
100 Объявляет — FConcertOpenSequencerState* SequencerState = SequencerStates.Find(*InEvent.SequenceObjectPath);
101 Если (SequencerState)
103   Вызывает SequencerState->ClientEndpointIds.Remove(InEventContext.SourceEndpointId)
105   Объявляет — const int32 NumOpen = SequencerState->ClientEndpointIds.Num();
106   Объявляет — FConcertSequencerCloseEvent CloseEvent;
107   Записывает в CloseEvent.bControllerClose значение NumOpen != 0 && InEvent.bControllerClose
108   Записывает в CloseEvent.EditorsWithSequencerOpened значение NumOpen
109   Записывает в CloseEvent.SequenceObjectPath значение InEvent.SequenceObjectPath
110   Вызывает LiveSession->GetSession().SendCustomEvent(CloseEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
111   Если (NumOpen == 0)
113     Вызывает SequencerStates.Remove(*InEvent.SequenceObjectPath)
```

<a id="sym-146718"></a>

## FConcertServerSequencerManager::HandleSequencerPreloadRequestEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 118 · function

```
void FConcertServerSequencerManager::HandleSequencerPreloadRequestEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadRequest & InEvent)
```

AST · строки 118–167

```
120 Объявляет — const FGuid& RequestClient = InEventContext.SourceEndpointId;
121 Объявляет — const bool bClientWantsPreloaded = InEvent.bShouldBePreloaded;
123 Вызывает UE_LOGFMT(LogConcert, Verbose, "FConcertServerSequencerManager: Preload request from client {Client} to {AddOrRemove} {NumSequences} sequences", *RequestClient.ToString(), bClientWantsPreloaded ? TEXT("add") : TEXT("remove"), InEvent.SequenceObjectPaths.Num())
131 Объявляет — FConcertSequencerPreloadRequest OutChanges;
132 Записывает в OutChanges.bShouldBePreloaded значение bClientWantsPreloaded
134 Перебор — for (const FTopLevelAssetPath& SequenceObjectPath : InEvent.SequenceObjectPaths)
136   Если (bClientWantsPreloaded)
138     Объявляет — const bool bAddedFirstReferencer = AddSequencePreloadForClient(RequestClient, SequenceObjectPath);
139     Если (bAddedFirstReferencer)
141       Вызывает OutChanges.SequenceObjectPaths.Add(SequenceObjectPath)
144   Иначе
146     Объявляет — const bool bRemovedLastReferencer = RemoveSequencePreloadForClient(RequestClient, SequenceObjectPath);
147     Если (bRemovedLastReferencer)
149       Вызывает OutChanges.SequenceObjectPaths.Add(SequenceObjectPath)
150       Вызывает ClientPreloadStatuses.Remove(SequenceObjectPath)
155 Если (OutChanges.SequenceObjectPaths.Num() > 0)
157   Перебор — for (const FTopLevelAssetPath& SequenceObjectPath : OutChanges.SequenceObjectPaths)
159     Вызывает UE_LOGFMT(LogConcert, Verbose, "FConcertServerSequencerManager: Sequence {Path} {AddedOrRemoved} preload set", SequenceObjectPath.ToString(), bClientWantsPreloaded ? TEXT("added to") : TEXT("removed from"))
165   Вызывает LiveSession->GetSession().SendCustomEvent(OutChanges, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146719"></a>

## FConcertServerSequencerManager::HandleSequencerPreloadStatusEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 169 · function

```
void FConcertServerSequencerManager::HandleSequencerPreloadStatusEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadAssetStatusMap & InEvent)
```

AST · строки 169–180

```
172 Объявляет — const FGuid& Sender = InEventContext.SourceEndpointId;
173 Вызывает ClientPreloadStatuses.UpdateFrom(Sender, InEvent)
175 Объявляет — FConcertSequencerPreloadClientStatusMap ForwardEvent;
176 Вызывает ForwardEvent.UpdateFrom(Sender, InEvent)
177 Объявляет — TArray<FGuid> ForwardRecipients = LiveSession->GetSession().GetSessionClientEndpointIds();
178 Вызывает ForwardRecipients.RemoveSingle(InEventContext.SourceEndpointId)
179 Вызывает LiveSession->GetSession().SendCustomEvent(ForwardEvent, ForwardRecipients, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146720"></a>

## FConcertServerSequencerManager::HandleWorkspaceSyncAndFinalizeCompletedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 182 · function

```
void FConcertServerSequencerManager::HandleWorkspaceSyncAndFinalizeCompletedEvent(const FConcertSessionContext & InEventContext,const FConcertWorkspaceSyncAndFinalizeCompletedEvent & InEvent)
```

AST · строки 182–193

```
184 Объявляет — FConcertSequencerStateSyncEvent SequencerStateSyncEvent;
185 Перебор — for (const auto& Pair : SequencerStates)
187   Объявляет — FConcertSequencerState OutState = Pair.Value.State;
188   Записывает в OutState.TakeData значение Pair.Value.TakeData
189   Вызывает SequencerStateSyncEvent.SequencerStates.Emplace(MoveTemp(OutState))
192 Вызывает LiveSession->GetSession().SendCustomEvent(SequencerStateSyncEvent, InEventContext.SourceEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146721"></a>

## FConcertServerSequencerManager::HandleSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 195 · function

```
void FConcertServerSequencerManager::HandleSessionClientChanged(IConcertServerSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

AST · строки 195–284

```
197 Вызывает check(&InSession == &LiveSession->GetSession())
200 Если (InClientStatus == EConcertClientStatus::Disconnected)
202   Цикл — for (auto It = SequencerStates.CreateIterator(); It; ++It)
204     Вызывает It->Value.ClientEndpointIds.Remove(InClientInfo.ClientEndpointId)
205     Объявляет — const int32 NumOpen = It->Value.ClientEndpointIds.Num();
207     Объявляет — FConcertSequencerCloseEvent CloseEvent;
208     Записывает в CloseEvent.EditorsWithSequencerOpened значение NumOpen
209     Записывает в CloseEvent.SequenceObjectPath значение It->Key.ToString()
210     Вызывает LiveSession->GetSession().SendCustomEvent(CloseEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered|EConcertMessageFlags::UniqueId)
212     Если (NumOpen == 0)
214       Вызывает It.RemoveCurrent()
221 Если (InClientStatus == EConcertClientStatus::Connected || InClientStatus == EConcertClientStatus::Disconnected)
224   Объявляет — FConcertSequencerPreloadRequest PreloadRequest;
225   Объявляет — TArray<FGuid> EventRecipients;
227   Если (InClientStatus == EConcertClientStatus::Connected)
229     Записывает в PreloadRequest.bShouldBePreloaded значение true
230     Вызывает EventRecipients.Add(InClientInfo.ClientEndpointId)
232   Иначе
234     Записывает в PreloadRequest.bShouldBePreloaded значение false
235     Записывает в EventRecipients значение LiveSession->GetSession().GetSessionClientEndpointIds()
238   Цикл — for (TMap<FTopLevelAssetPath, TSet<FGuid>>::TIterator It = PreloadRequesters.CreateIterator(); It; ++It)
240     Если (InClientStatus == EConcertClientStatus::Connected)
242       Вызывает ensure(It->Value.Num() > 0)
243       Вызывает PreloadRequest.SequenceObjectPaths.Add(It->Key)
245     Иначе
247       Если (It->Value.Remove(InClientInfo.ClientEndpointId))
249         Если (It->Value.Num() == 0)
251           Вызывает PreloadRequest.SequenceObjectPaths.Add(It->Key)
252           Вызывает It.RemoveCurrent()
258   Если (PreloadRequest.SequenceObjectPaths.Num() > 0)
260     Перебор — for (const FTopLevelAssetPath& SequenceObjectPath : PreloadRequest.SequenceObjectPaths)
262       Если (InClientStatus == EConcertClientStatus::Connected)
264         Вызывает UE_LOGFMT(LogConcert, Verbose, "FConcertServerSequencerManager: Client connected; notifying preload set contains sequence '{Path}'", SequenceObjectPath.ToString())
268       Иначе
270         Вызывает UE_LOGFMT(LogConcert, Verbose, "FConcertServerSequencerManager: Client disconnected; last reference to '{Path}' was released, removed from preload set", SequenceObjectPath.ToString())
276     Вызывает LiveSession->GetSession().SendCustomEvent(PreloadRequest, EventRecipients, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146722"></a>

## FConcertServerSequencerManager::AddSequencePreloadForClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 286 · function

```
bool FConcertServerSequencerManager::AddSequencePreloadForClient(const FGuid & RequestClient,const FTopLevelAssetPath & SequenceObjectPath)
```

AST · строки 286–307

```
288 Объявляет — bool bAddedFirstReferencer = false;
290 Объявляет — TSet<FGuid>& Requesters = PreloadRequesters.FindOrAdd(SequenceObjectPath);
291 Объявляет — bool bAlreadyInSet = false;
292 Вызывает Requesters.Add(RequestClient, &bAlreadyInSet)
293 Если (!bAlreadyInSet)
295   Если (Requesters.Num() == 1)
297     Записывает в bAddedFirstReferencer значение true
300 Иначе
302   Вызывает UE_LOGFMT(LogConcert, Warning, "FConcertServerSequencerManager: Client {Client} requested redundant add preload for sequence {Path}", RequestClient.ToString(), SequenceObjectPath.ToString())
306 Возвращает bAddedFirstReferencer
```

<a id="sym-146723"></a>

## FConcertServerSequencerManager::RemoveSequencePreloadForClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.cpp, строка 309 · function

```
bool FConcertServerSequencerManager::RemoveSequencePreloadForClient(const FGuid & RequestClient,const FTopLevelAssetPath & SequenceObjectPath)
```

AST · строки 309–331

```
311 Объявляет — bool bRemovedLastReferencer = false;
313 Объявляет — TSet<FGuid>* MaybeRequesters = PreloadRequesters.Find(SequenceObjectPath);
314 Если (MaybeRequesters && MaybeRequesters->Remove(RequestClient))
316   Если (MaybeRequesters->Num() == 0)
319     Записывает в MaybeRequesters значение nullptr
320     Вызывает PreloadRequesters.Remove(SequenceObjectPath)
321     Записывает в bRemovedLastReferencer значение true
324 Иначе
326   Вызывает UE_LOGFMT(LogConcert, Warning, "FConcertServerSequencerManager: Client {Client} attempted invalid release preload for sequence {Path}", RequestClient.ToString(), SequenceObjectPath.ToString())
330 Возвращает bRemovedLastReferencer
```

<a id="sym-146724"></a>

## FConcertServerSequencerManager::FConcertServerSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 17 · prototype

```
FConcertServerSequencerManager::FConcertServerSequencerManager(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146710)

<a id="sym-146725"></a>

## FConcertServerSequencerManager::~FConcertServerSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 18 · prototype

```
FConcertServerSequencerManager::~FConcertServerSequencerManager()
```

[Разбор связанной реализации](symbols-0147.md#sym-146711)

<a id="sym-146726"></a>

## FConcertServerSequencerManager::BindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 21 · prototype

```
void FConcertServerSequencerManager::BindSession(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146712)

Комментарий исходника

```
Bind this manager to the server session.
```

<a id="sym-146727"></a>

## FConcertServerSequencerManager::UnbindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 24 · prototype

```
void FConcertServerSequencerManager::UnbindSession()
```

[Разбор связанной реализации](symbols-0147.md#sym-146713)

Комментарий исходника

```
Unbind the manager from its currently bound session.
```

<a id="sym-146728"></a>

## FConcertServerSequencerManager::HandleSequencerStateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 28 · prototype

```
void FConcertServerSequencerManager::HandleSequencerStateEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerStateEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146714)

Комментарий исходника

```
Handler for the sequencer state updated event.
```

<a id="sym-146729"></a>

## FConcertServerSequencerManager::HandleSequencerOpenEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 31 · prototype

```
void FConcertServerSequencerManager::HandleSequencerOpenEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerOpenEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146715)

Комментарий исходника

```
Handler for the sequencer open event.
```

<a id="sym-146730"></a>

## FConcertServerSequencerManager::HandleSequencerCloseEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 34 · prototype

```
void FConcertServerSequencerManager::HandleSequencerCloseEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerCloseEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146717)

Комментарий исходника

```
Handler for the sequencer close event.
```

<a id="sym-146731"></a>

## FConcertServerSequencerManager::HandleSequencerTimeAdjustmentEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 37 · prototype

```
void FConcertServerSequencerManager::HandleSequencerTimeAdjustmentEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerTimeAdjustmentEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146716)

Комментарий исходника

```
Handler for the sequencer time adjustment event.
```

<a id="sym-146732"></a>

## FConcertServerSequencerManager::HandleSequencerPreloadRequestEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 40 · prototype

```
void FConcertServerSequencerManager::HandleSequencerPreloadRequestEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadRequest & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146718)

Комментарий исходника

```
Handler for sequence preloading requests.
```

<a id="sym-146733"></a>

## FConcertServerSequencerManager::HandleSequencerPreloadStatusEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 43 · prototype

```
void FConcertServerSequencerManager::HandleSequencerPreloadStatusEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadAssetStatusMap & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146719)

Комментарий исходника

```
Handler for sequence preloading status updates.
```

<a id="sym-146734"></a>

## FConcertServerSequencerManager::HandleWorkspaceSyncAndFinalizeCompletedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 46 · prototype

```
void FConcertServerSequencerManager::HandleWorkspaceSyncAndFinalizeCompletedEvent(const FConcertSessionContext & InEventContext,const FConcertWorkspaceSyncAndFinalizeCompletedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146720)

Комментарий исходника

```
Handler for the workspace sync and finalize completed event.
```

<a id="sym-146735"></a>

## FConcertServerSequencerManager::HandleSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 49 · prototype

```
void FConcertServerSequencerManager::HandleSessionClientChanged(IConcertServerSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

[Разбор связанной реализации](symbols-0147.md#sym-146721)

Комментарий исходника

```
Handler for the session clients changed event.
```

<a id="sym-146736"></a>

## FConcertServerSequencerManager::AddSequencePreloadForClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 53 · prototype

```
bool FConcertServerSequencerManager::AddSequencePreloadForClient(const FGuid & RequestClient,const FTopLevelAssetPath & SequenceObjectPath)
```

[Разбор связанной реализации](symbols-0147.md#sym-146722)

Комментарий исходника

```
Adds the specified client endpoint as a referencer for the specified sequence, and returns true if that was the first reference for that sequence.
```

<a id="sym-146737"></a>

## FConcertServerSequencerManager::RemoveSequencePreloadForClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSequencerManager.h, строка 56 · prototype

```
bool FConcertServerSequencerManager::RemoveSequencePreloadForClient(const FGuid & RequestClient,const FTopLevelAssetPath & SequenceObjectPath)
```

[Разбор связанной реализации](symbols-0147.md#sym-146723)

Комментарий исходника

```
Adds the specified client endpoint as a referencer for the specified sequence, and returns true if that was the last remaining reference for that sequence.
```

<a id="sym-146738"></a>

## FConcertServerSyncCommandQueue::FConcertServerSyncCommandQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 7 · function

```
FConcertServerSyncCommandQueue::FConcertServerSyncCommandQueue()
```

Передаёт управление RegisterEndpoint с аргументами GlobalGuid. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает RegisterEndpoint(GlobalGuid)
```

<a id="sym-146739"></a>

## FConcertServerSyncCommandQueue::RegisterEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 12 · function

```
void FConcertServerSyncCommandQueue::RegisterEndpoint(const FGuid & InEndpointId)
```

Передаёт управление QueuedSyncCommands.FindOrAdd с аргументами InEndpointId. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает QueuedSyncCommands.FindOrAdd(InEndpointId)
```

<a id="sym-146740"></a>

## FConcertServerSyncCommandQueue::UnregisterEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 17 · function

```
void FConcertServerSyncCommandQueue::UnregisterEndpoint(const FGuid & InEndpointId)
```

Передаёт управление QueuedSyncCommands.Remove с аргументами InEndpointId. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает QueuedSyncCommands.Remove(InEndpointId)
```

<a id="sym-146741"></a>

## FConcertServerSyncCommandQueue::SetCommandProcessingMethod

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 22 · function

```
void FConcertServerSyncCommandQueue::SetCommandProcessingMethod(const FGuid & InEndpointId,const ESyncCommandProcessingMethod InProcessingMethod)
```

AST · строки 22–26

```
24 Объявляет — FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommands.FindChecked(InEndpointId);
25 Записывает в EndpointSyncQueue.ProcessingMethod значение InProcessingMethod
```

<a id="sym-146742"></a>

## FConcertServerSyncCommandQueue::QueueCommand

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 28 · function

```
void FConcertServerSyncCommandQueue::QueueCommand(const FSyncCommand & InCommand)
```

AST · строки 28–31

```
30 Вызывает QueueCommand(TArrayView<const FGuid>(&GlobalGuid, 1), InCommand)
```

<a id="sym-146743"></a>

## FConcertServerSyncCommandQueue::QueueCommand

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 33 · function

```
void FConcertServerSyncCommandQueue::QueueCommand(const FGuid & InEndpointId,const FSyncCommand & InCommand)
```

AST · строки 33–36

```
35 Вызывает QueueCommand(TArrayView<const FGuid>(&InEndpointId, 1), InCommand)
```

<a id="sym-146744"></a>

## FConcertServerSyncCommandQueue::QueueCommand

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 38 · function

```
void FConcertServerSyncCommandQueue::QueueCommand(TArrayView<const FGuid> InEndpointIds,const FSyncCommand & InCommand)
```

AST · строки 38–45

```
40 Перебор — for (const FGuid& EndpointId : InEndpointIds)
42   Объявляет — FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommands.FindChecked(EndpointId);
43   Вызывает EndpointSyncQueue.CommandQueue.Add(InCommand)
```

<a id="sym-146745"></a>

## FConcertServerSyncCommandQueue::ProcessQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 47 · function

```
void FConcertServerSyncCommandQueue::ProcessQueue(const double InTimeLimitSeconds)
```

AST · строки 47–103

```
49 Вызывает SCOPED_CONCERT_TRACE(FConcertServerSyncCommandQueue_ProcessQueue)
50 Объявляет — TArray<FGuid> TimeSlicedEndpointIds;
52 Объявляет — double ProcessStartTimeSeconds = FPlatformTime::Seconds();
55 Перебор — for (auto& QueuedSyncCommandsPair : QueuedSyncCommands)
57   Объявляет — const FGuid& EndpointId = QueuedSyncCommandsPair.Key;
58   Объявляет — FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommandsPair.Value;
60   Если (EndpointSyncQueue.ProcessingMethod == ESyncCommandProcessingMethod::ProcessTimeSliced)
63     Если (EndpointSyncQueue.CommandQueue.Num() > 0)
65       Вызывает TimeSlicedEndpointIds.Add(EndpointId)
67     Переходит к следующей итерации — continue;
70   Вызывает check(EndpointSyncQueue.ProcessingMethod == ESyncCommandProcessingMethod::ProcessAll)
73   Цикл — for (int32 CommandIndex = 0; CommandIndex < EndpointSyncQueue.CommandQueue.Num(); ++CommandIndex)
75     Вызывает EndpointSyncQueue.CommandQueue[CommandIndex](FSyncCommandContext{CommandIndex, EndpointSyncQueue.CommandQueue.Num()}, EndpointId)
77   Вызывает EndpointSyncQueue.CommandQueue.Reset()
81 Цикл с условием — while (TimeSlicedEndpointIds.Num() > 0)
83   Цикл — for (auto TimeSlicedEndpointIdIter = TimeSlicedEndpointIds.CreateIterator(); TimeSlicedEndpointIdIter; ++TimeSlicedEndpointIdIter)
85     Объявляет — FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommands.FindChecked(*TimeSlicedEndpointIdIter);
86     Вызывает check(EndpointSyncQueue.CommandQueue.Num() > 0)
88     Вызывает EndpointSyncQueue.CommandQueue[0](FSyncCommandContext{0, EndpointSyncQueue.CommandQueue.Num()}, *TimeSlicedEndpointIdIter)
89     Вызывает EndpointSyncQueue.CommandQueue.RemoveAt(0, EAllowShrinking::No)
90     Если (EndpointSyncQueue.CommandQueue.Num() == 0)
92       Вызывает TimeSlicedEndpointIdIter.RemoveCurrent()
96   Объявляет — const double ProcessingTimeSeconds = FPlatformTime::Seconds() - ProcessStartTimeSeconds;
97   Если (ProcessingTimeSeconds > InTimeLimitSeconds)
100     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-146746"></a>

## FConcertServerSyncCommandQueue::IsQueueEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 105 · function

```
bool FConcertServerSyncCommandQueue::IsQueueEmpty(const FGuid & InEndpointId) const
```

AST · строки 105–109

```
107 Объявляет — const FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommands.FindChecked(InEndpointId);
108 Возвращает EndpointSyncQueue.CommandQueue.Num() == 0
```

<a id="sym-146747"></a>

## FConcertServerSyncCommandQueue::ClearQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 111 · function

```
void FConcertServerSyncCommandQueue::ClearQueue(const FGuid & InEndpointId)
```

AST · строки 111–115

```
113 Объявляет — FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommands.FindChecked(InEndpointId);
114 Вызывает EndpointSyncQueue.CommandQueue.Reset()
```

<a id="sym-146748"></a>

## FConcertServerSyncCommandQueue::ClearQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 117 · function

```
void FConcertServerSyncCommandQueue::ClearQueue()
```

AST · строки 117–124

```
119 Перебор — for (auto& QueuedSyncCommandsPair : QueuedSyncCommands)
121   Объявляет — FEndpointSyncCommandQueue& EndpointSyncQueue = QueuedSyncCommandsPair.Value;
122   Вызывает EndpointSyncQueue.CommandQueue.Reset()
```

<a id="sym-146749"></a>

## FConcertServerSyncCommandQueue::ResetQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.cpp, строка 126 · function

```
void FConcertServerSyncCommandQueue::ResetQueue()
```

Передаёт управление QueuedSyncCommands.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает QueuedSyncCommands.Reset()
```

<a id="sym-146750"></a>

## FConcertServerSyncCommandQueue::FSyncCommandContext::GetNumRemainingCommands

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 38 · function

```
int32 FConcertServerSyncCommandQueue::FSyncCommandContext::GetNumRemainingCommands() const
```

AST · строки 38–41

```
40 Возвращает NumCommands - CommandIndex - 1
```

<a id="sym-146751"></a>

## FConcertServerSyncCommandQueue::FConcertServerSyncCommandQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 53 · prototype

```
FConcertServerSyncCommandQueue::FConcertServerSyncCommandQueue()
```

[Разбор связанной реализации](symbols-0147.md#sym-146738)

Комментарий исходника

```
Constructor
```

<a id="sym-146752"></a>

## FConcertServerSyncCommandQueue::FConcertServerSyncCommandQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 58 · prototype

```
FConcertServerSyncCommandQueue::FConcertServerSyncCommandQueue(const FConcertServerSyncCommandQueue &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-146753"></a>

## FConcertServerSyncCommandQueue::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 59 · prototype

```
FConcertServerSyncCommandQueue & FConcertServerSyncCommandQueue::operator =(const FConcertServerSyncCommandQueue &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-146754"></a>

## FConcertServerSyncCommandQueue::RegisterEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 65 · prototype

```
void FConcertServerSyncCommandQueue::RegisterEndpoint(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146739)

Комментарий исходника

```
Register this endpoint with the queue.
@note This must be called before assigning work or properties to the endpoint.
```

<a id="sym-146755"></a>

## FConcertServerSyncCommandQueue::UnregisterEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 70 · prototype

```
void FConcertServerSyncCommandQueue::UnregisterEndpoint(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146740)

Комментарий исходника

```
Unregister this endpoint from the queue.
```

<a id="sym-146756"></a>

## FConcertServerSyncCommandQueue::SetCommandProcessingMethod

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 75 · prototype

```
void FConcertServerSyncCommandQueue::SetCommandProcessingMethod(const FGuid & InEndpointId,const ESyncCommandProcessingMethod InProcessingMethod)
```

[Разбор связанной реализации](symbols-0147.md#sym-146741)

Комментарий исходника

```
Set the command processing method for the given endpoint.
```

<a id="sym-146757"></a>

## FConcertServerSyncCommandQueue::QueueCommand

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 81 · prototype

```
void FConcertServerSyncCommandQueue::QueueCommand(const FSyncCommand & InCommand)
```

[Разбор связанной реализации](symbols-0147.md#sym-146742)

Комментарий исходника

```
Queue a command to be run that is not attached to any particular endpoint.
the endpoint is handled within the FSyncCommand.
```

<a id="sym-146758"></a>

## FConcertServerSyncCommandQueue::QueueCommand

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 86 · prototype

```
void FConcertServerSyncCommandQueue::QueueCommand(const FGuid & InEndpointId,const FSyncCommand & InCommand)
```

[Разбор связанной реализации](symbols-0147.md#sym-146743)

Комментарий исходника

```
Queue a command to process for the given endpoint.
```

<a id="sym-146759"></a>

## FConcertServerSyncCommandQueue::QueueCommand

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 91 · prototype

```
void FConcertServerSyncCommandQueue::QueueCommand(TArrayView<const FGuid> InEndpointIds,const FSyncCommand & InCommand)
```

[Разбор связанной реализации](symbols-0147.md#sym-146744)

Комментарий исходника

```
Queue a command to process for the given endpoints.
```

<a id="sym-146760"></a>

## FConcertServerSyncCommandQueue::ProcessQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 97 · prototype

```
void FConcertServerSyncCommandQueue::ProcessQueue(const double InTimeLimitSeconds=0.0)
```

[Разбор связанной реализации](symbols-0147.md#sym-146745)

Комментарий исходника

```
Process the queue, attempting to limit time-sliced endpoints to the given time limit.
@note Will always process at least one command for each time-sliced endpoint.
```

<a id="sym-146761"></a>

## FConcertServerSyncCommandQueue::IsQueueEmpty

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 102 · prototype

```
bool FConcertServerSyncCommandQueue::IsQueueEmpty(const FGuid & InEndpointId) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146746)

Комментарий исходника

```
Check whether the queue for the given endpoint is empty.
```

<a id="sym-146762"></a>

## FConcertServerSyncCommandQueue::ClearQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 107 · prototype

```
void FConcertServerSyncCommandQueue::ClearQueue(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146747)

Комментарий исходника

```
Clear the queue for the given endpoint.
```

<a id="sym-146763"></a>

## FConcertServerSyncCommandQueue::ClearQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 112 · prototype

```
void FConcertServerSyncCommandQueue::ClearQueue()
```

[Разбор связанной реализации](symbols-0147.md#sym-146748)

Комментарий исходника

```
Clear the queue for all endpoints.
```

<a id="sym-146764"></a>

## FConcertServerSyncCommandQueue::ResetQueue

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerSyncCommandQueue.h, строка 117 · prototype

```
void FConcertServerSyncCommandQueue::ResetQueue()
```

[Разбор связанной реализации](symbols-0147.md#sym-146749)

Комментарий исходника

```
Reset the queue back to its empty state with no endpoints registered.
```

<a id="sym-146765"></a>

## __anon9a7d04130102

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 26 · function

```
__anon9a7d04130102(const FGuid& EndpointId)
```

Лямбда AST · строки 26–29

```
25 Захват лямбды — [this]
27 Объявляет — FConcertSessionClientInfo Info;
28 Возвращает LiveSession->GetSession().FindSessionClient(EndpointId, Info) ? Info : TOptional<FConcertSessionClientInfo>{}
```

<a id="sym-146766"></a>

## FConcertServerWorkspace::FConcertServerWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 21 · function

```
FConcertServerWorkspace::FConcertServerWorkspace(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession,TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

AST · строки 21–36

```
22 Инициализирует — : FileSharingService(InFileSharingService ? InFileSharingService->Clone() : nullptr) , ReplicationWorkspace( InLiveSession->GetSessionDatabase(), UE::ConcertSyncServer::FFindSessionClient::CreateLambda([this](const FGuid& EndpointId) { FConcertSessionClientInfo Info; return LiveSession->GetSession().FindSessionClient(EndpointId, Info) ? Info : TOptional<FConcertSessionClientInfo>{}; }), UE::ConcertSyncServer::FShouldIgnoreClientActivityOnRestore::CreateRaw(this, &FConcertServerWorkspace::ShouldIgnoreClientActivityOnRestore) )
33 Вызывает BindSession(InLiveSession)
35 Вызывает ReplicationWorkspace.OnAddReplicationActivity().AddRaw(this, &FConcertServerWorkspace::OnAddReplicationActivity)
```

<a id="sym-146767"></a>

## FConcertServerWorkspace::~FConcertServerWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 38 · function

```
FConcertServerWorkspace::~FConcertServerWorkspace()
```

Передаёт управление UnbindSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает UnbindSession()
```

<a id="sym-146768"></a>

## FConcertServerWorkspace::BindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 43 · function

```
void FConcertServerWorkspace::BindSession(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

AST · строки 43–90

```
45 Вызывает check(InLiveSession->IsValidSession())
47 Вызывает UnbindSession()
48 Записывает в LiveSession значение InLiveSession
51 Записывает в SyncCommandQueue значение MakeShared<FConcertServerSyncCommandQueue>()
54 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableLocking))
56   Записывает в LockedResources значение MakeUnique<FLockedResources>()
60 Записывает в DataStore значение MakeUnique<FConcertServerDataStore>(LiveSession.ToSharedRef())
63 Вызывает LiveSession->GetSession().OnTick().AddRaw(this, &FConcertServerWorkspace::HandleTick)
66 Вызывает LiveSession->GetSession().OnSessionClientChanged().AddRaw(this, &FConcertServerWorkspace::HandleSessionClientChanged)
68 Вызывает LiveSession->GetSession().OnConcertMessageAcknowledgementReceived().AddRaw(this, &FConcertServerWorkspace::HandleSessionAcknowledgementReceived)
70 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertWorkspaceSyncRequestedEvent>(this, &FConcertServerWorkspace::HandleSyncRequestedEvent)
72 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertPackageTransmissionStartEvent>(this, &FConcertServerWorkspace::HandlePackageTransmissionStartEvent)
73 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertPackageUpdateEvent>(this, &FConcertServerWorkspace::HandlePackageUpdateEvent)
74 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertPlaySessionEvent>(this, &FConcertServerWorkspace::HandlePlaySessionEvent)
76 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertTransactionFinalizedEvent>(this, &FConcertServerWorkspace::HandleTransactionFinalizedEvent)
77 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertTransactionSnapshotEvent>(this, &FConcertServerWorkspace::HandleTransactionSnapshotEvent)
79 Вызывает LiveSession->GetSession().RegisterCustomRequestHandler<FConcertResourceLockRequest, FConcertResourceLockResponse>(this, &FConcertServerWorkspace::HandleResourceLockRequest)
80 Вызывает LiveSession->GetSession().RegisterCustomRequestHandler<FConcertSyncEventRequest, FConcertSyncEventResponse>(this, &FConcertServerWorkspace::HandleSyncEventRequest)
81 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertIgnoreActivityStateChangedEvent>(this, &FConcertServerWorkspace::HandleIgnoredActivityStateChanged)
82 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertServerLogging>(this, &FConcertServerWorkspace::HandleServerLoggingEvent)
84 Если (FileSharingService)
86   Объявляет — FString BasePath = FileSharingService->GetPath();
87   Объявляет — FString FullPath = BasePath / LiveSession->GetSession().GetName() / TEXT("Server") / LiveSession->GetSession().GetId().ToString();
88   Вызывает FileSharingService->SetPath(FullPath)
```

<a id="sym-146769"></a>

## FConcertServerWorkspace::UnbindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 92 · function

```
void FConcertServerWorkspace::UnbindSession()
```

AST · строки 92–130

```
94 Если (LiveSession.IsValid())
96   Если (FileSharingService)
98     Вызывает FileSharingService->Delete(FileSharingService->GetPath())
102   Вызывает SyncCommandQueue.Reset()
105   Вызывает LockedResources.Reset()
108   Вызывает DataStore.Reset()
111   Вызывает LiveSession->GetSession().OnTick().RemoveAll(this)
114   Вызывает LiveSession->GetSession().OnSessionClientChanged().RemoveAll(this)
116   Вызывает LiveSession->GetSession().OnConcertMessageAcknowledgementReceived().RemoveAll(this)
118   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertWorkspaceSyncRequestedEvent>(this)
120   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertPackageTransmissionStartEvent>(this)
121   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertPackageUpdateEvent>(this)
122   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertPlaySessionEvent>(this)
124   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertTransactionFinalizedEvent>(this)
125   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertTransactionSnapshotEvent>(this)
127   Вызывает LiveSession->GetSession().UnregisterCustomRequestHandler<FConcertResourceLockRequest>()
128   Вызывает LiveSession.Reset()
```

<a id="sym-146770"></a>

## FConcertServerWorkspace::HandleTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 132 · function

```
void FConcertServerWorkspace::HandleTick(IConcertServerSession & InSession,float InDeltaTime)
```

AST · строки 132–151

```
134 Вызывает SCOPED_CONCERT_TRACE(FConcertServerWorkspace_HandleTick)
135 Вызывает check(&LiveSession->GetSession() == &InSession)
137 Объявляет — static const double SyncFrameLimitSeconds = 1.0 / 60;
138 Вызывает SyncCommandQueue->ProcessQueue(SyncFrameLimitSeconds)
140 Цикл — for (auto ManualSyncEndpointIter = ManualSyncEndpoints.CreateIterator(); ManualSyncEndpointIter; ++ManualSyncEndpointIter)
142   Если (SyncCommandQueue->IsQueueEmpty(*ManualSyncEndpointIter))
144     Вызывает LiveSession->GetSession().SendCustomEvent(FConcertWorkspaceSyncCompletedEvent(), *ManualSyncEndpointIter, EConcertMessageFlags::ReliableOrdered)
145     Вызывает SyncCommandQueue->SetCommandProcessingMethod(*ManualSyncEndpointIter, FConcertServerSyncCommandQueue::ESyncCommandProcessingMethod::ProcessAll)
146     Вызывает ManualSyncEndpointIter.RemoveCurrent()
150 Вызывает LiveSession->GetSessionDatabase().UpdateAsynchronousTasks()
```

<a id="sym-146771"></a>

## FConcertServerWorkspace::HandleServerLoggingEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 154 · function

```
void FConcertServerWorkspace::HandleServerLoggingEvent(const FConcertSessionContext & Context,const FConcertServerLogging & InEvent)
```

Передаёт управление ConcertUtil::SetVerboseLogging с аргументами InEvent.bLoggingEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает ConcertUtil::SetVerboseLogging(InEvent.bLoggingEnabled)
```

<a id="sym-146772"></a>

## FConcertServerWorkspace::HandleSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 159 · function

```
void FConcertServerWorkspace::HandleSessionClientChanged(IConcertServerSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

AST · строки 159–207

```
161 Вызывает check(&LiveSession->GetSession() == &InSession)
163 Если (InClientStatus == EConcertClientStatus::Connected || InClientStatus == EConcertClientStatus::Updated)
165   Объявляет — FConcertSyncEndpointData SyncEndpointData;
166   Записывает в SyncEndpointData.ClientInfo значение InClientInfo.ClientInfo
167   Вызывает SetEndpoint(InClientInfo.ClientEndpointId, SyncEndpointData)
170 Если (InClientStatus == EConcertClientStatus::Connected)
172   Вызывает SyncCommandQueue->RegisterEndpoint(InClientInfo.ClientEndpointId)
175   Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableConnectionHistory))
177     Объявляет — FConcertSyncConnectionActivity ConnectionActivity;
178     Записывает в ConnectionActivity.EndpointId значение InClientInfo.ClientEndpointId
179     Записывает в ConnectionActivity.EventData.ConnectionEventType значение EConcertSyncConnectionEventType::Connected
180     Вызывает ConnectionActivity.EventSummary.SetTypedPayload(FConcertSyncConnectionActivitySummary::CreateSummaryForEvent(ConnectionActivity.EventData))
181     Записывает в ConnectionActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InClientInfo.ClientEndpointId)
182     Вызывает AddConnectionActivity(ConnectionActivity)
185 Иначе
185   Если (InClientStatus == EConcertClientStatus::Disconnected)
187     Вызывает UnlockAllWorkspaceResources(InClientInfo.ClientEndpointId)
188     Вызывает HandleEndPlaySessions(InClientInfo.ClientEndpointId)
191     Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableConnectionHistory))
193       Объявляет — FConcertSyncConnectionActivity ConnectionActivity;
194       Записывает в ConnectionActivity.EndpointId значение InClientInfo.ClientEndpointId
195       Записывает в ConnectionActivity.EventData.ConnectionEventType значение EConcertSyncConnectionEventType::Disconnected
196       Вызывает ConnectionActivity.EventSummary.SetTypedPayload(FConcertSyncConnectionActivitySummary::CreateSummaryForEvent(ConnectionActivity.EventData))
197       Записывает в ConnectionActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InClientInfo.ClientEndpointId)
198       Вызывает AddConnectionActivity(ConnectionActivity)
201     Вызывает LiveSyncEndpoints.Remove(InClientInfo.ClientEndpointId)
202     Вызывает ManualSyncEndpoints.Remove(InClientInfo.ClientEndpointId)
203     Вызывает SyncCommandQueue->UnregisterEndpoint(InClientInfo.ClientEndpointId)
205     Вызывает IgnoredActivityClients.Remove(InClientInfo.ClientEndpointId)
```

<a id="sym-146773"></a>

## UE::ConcertSyncServer::Private::ExtractSyncActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 212 · function

```
void UE::ConcertSyncServer::Private::ExtractSyncActivity(const TSharedRef<IConcertMessage> & AckedMessage,TFunctionRef<void (const TSyncActivityType & Activity)> Callback)
```

AST · строки 212–229

```
214 Если (AckedMessage->GetMessageType() == FConcertSession_CustomEvent::StaticStruct())
216   Объявляет — const FConcertSession_CustomEvent* CustomEvent = reinterpret_cast<const FConcertSession_CustomEvent*>(AckedMessage->ConstructMessage());
217   Если (CustomEvent->SerializedPayload.IsTypeChildOf<FConcertWorkspaceSyncActivityEvent>())
219     Объявляет — FConcertWorkspaceSyncActivityEvent SyncActivity;
220     Вызывает CustomEvent->SerializedPayload.GetTypedPayload(SyncActivity)
221     Если (SyncActivity.Activity.IsTypeChildOf(TBaseStructure<TSyncActivityType>::Get()))
223       Объявляет — TSyncActivityType Result;
224       Вызывает SyncActivity.Activity.GetTypedPayload(Result)
225       Вызывает Callback(Result)
```

<a id="sym-146774"></a>

## FConcertServerWorkspace::HandleSessionAcknowledgementReceived

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 232 · function

```
void FConcertServerWorkspace::HandleSessionAcknowledgementReceived(const FConcertEndpointContext & LocalEndpoint,const FConcertEndpointContext & RemoteEndpoint,const TSharedRef<IConcertMessage> & AckedMessage,const FConcertMessageContext & MessageContext) const
```

AST · строки 232–242

```
234 Вызывает UE::ConcertSyncServer::Private::ExtractSyncActivity<FConcertSyncPackageActivity>(AckedMessage, [&RemoteEndpoint, &AckedMessage](const FConcertSyncPackageActivity& PackageActivity) { if (PackageActivity.EventData.Package.HasPackageData()) { const FGuid TransmissionId = HashEndpointIdAndActivityId(RemoteEndpoint.EndpointId, PackageActivity.ActivityId); UE::ConcertSyncCore::ConcertPackageEvents::OnLocalFinishSendPackage().Broadcast({ { TransmissionId, PackageActivity.EventData.Package.Info, RemoteEndpoint.EndpointId }, AckedMessage->GetMessageId() }); } })
```

<a id="sym-146775"></a>

## FConcertServerWorkspace::HandleSessionAcknowledgementReceived::__anon9a7d04130202

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 235 · function

```
FConcertServerWorkspace::HandleSessionAcknowledgementReceived::__anon9a7d04130202(const FConcertSyncPackageActivity& PackageActivity)
```

Лямбда AST · строки 235–241

```
234 Захват лямбды — [&RemoteEndpoint, &AckedMessage]
236 Если (PackageActivity.EventData.Package.HasPackageData())
238   Объявляет — const FGuid TransmissionId = HashEndpointIdAndActivityId(RemoteEndpoint.EndpointId, PackageActivity.ActivityId);
239   Вызывает UE::ConcertSyncCore::ConcertPackageEvents::OnLocalFinishSendPackage().Broadcast({ { TransmissionId, PackageActivity.EventData.Package.Info, RemoteEndpoint.EndpointId }, AckedMessage->GetMessageId() })
```

<a id="sym-146776"></a>

## FConcertServerWorkspace::HandleIgnoredActivityStateChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 244 · function

```
void FConcertServerWorkspace::HandleIgnoredActivityStateChanged(const FConcertSessionContext & Context,const FConcertIgnoreActivityStateChangedEvent & Event)
```

AST · строки 244–254

```
246 Если (Event.bIgnore)
248   Вызывает IgnoredActivityClients.Add(Event.EndpointId)
250 Иначе
252   Вызывает IgnoredActivityClients.Remove(Event.EndpointId)
```

<a id="sym-146777"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 256 · function

```
void FConcertServerWorkspace::HandleSyncRequestedEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncRequestedEvent & Event)
```

AST · строки 256–369

```
258 Если (Event.bEnableLiveSync)
260   Вызывает LiveSyncEndpoints.AddUnique(Context.SourceEndpointId)
262 Иначе
264   Вызывает LiveSyncEndpoints.Remove(Context.SourceEndpointId)
268 Объявляет — int64 FirstActivityIdToSync = 0;
269 Объявляет — int64 NumActivitiesToSync = 0;
271 Объявляет — int64 ActivityMaxId = 0;
272 Вызывает LiveSession->GetSessionDatabase().GetActivityMaxId(ActivityMaxId)
273 Если (!Event.bEnableLiveSync)
275   Записывает в ActivityMaxId значение FMath::Min<int64>(ActivityMaxId, Event.LastActivityIdToSync)
278 Записывает в FirstActivityIdToSync значение FMath::Max<int64>(1, Event.FirstActivityIdToSync)
279 Записывает в NumActivitiesToSync значение FMath::Max<int64>(0, (ActivityMaxId - FirstActivityIdToSync) + 1)
283 Вызывает ManualSyncEndpoints.AddUnique(Context.SourceEndpointId)
284 Вызывает SyncCommandQueue->SetCommandProcessingMethod(Context.SourceEndpointId, FConcertServerSyncCommandQueue::ESyncCommandProcessingMethod::ProcessTimeSliced)
287 Вызывает LiveSession->GetSessionDatabase().EnumerateEndpointIds([this, &Context](FGuid InEndpointId) { SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this, SyncEndpointId = InEndpointId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { SendSyncEndpointEvent(InEndpointId, SyncEndpointId, InSyncCommandContext.GetNumRemainingCommands()); }); return true; })
297 Вызывает LiveSession->GetSessionDatabase().EnumerateActivityIdsWithEventTypesAndFlagsInRange(FirstActivityIdToSync, NumActivitiesToSync, [this, &Context](const int64 InActivityId, const EConcertSyncActivityEventType InEventType, const EConcertSyncActivityFlags InFlags) { if ((InFlags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None) { return true; } SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this, SyncActivityId = InActivityId, SyncEventType = InEventType](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { static_assert(static_cast<uint8>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, update this switch"); switch (SyncEventType) { case EConcertSyncActivityEventType::Connection: SendSyncConnectionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; case EConcertSyncActivityEventType::Lock: SendSyncLockActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; case EConcertSyncActivityEventType::Transaction: SendSyncTransactionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; case EConcertSyncActivityEventType::Package: { TOptional<FConcertWorkspaceSyncActivityEvent> SyncEvent = MakeSyncActivityEvent(SyncActivityId); if(SyncEvent) { SyncEvent->NumRemainingSyncEvents = InSyncCommandContext.GetNumRemainingCommands(); SendSyncPackageActivityEvent(SyncEvent.GetValue(), InEndpointId); } break; } case EConcertSyncActivityEventType::Replication: SendSyncReplicationActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; default: checkf(false, TEXT("Unhandled EConcertSyncActivityEventType when syncing session activity")); break; } }); return true; })
344 Если (LockedResources)
346   Вызывает SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { FConcertWorkspaceSyncLockEvent SyncEvent; SyncEvent.NumRemainingSyncEvents = InSyncCommandContext.GetNumRemainingCommands(); Algo::Transform(*LockedResources, SyncEvent.LockedResources, [](const TPair<FName, FLockOwner>& Pair) { return TPair<FName, FGuid>{ Pair.Key, Pair.Value.EndpointId }; }); LiveSession->GetSession().SendCustomEvent(SyncEvent, InEndpointId, EConcertMessageFlags::ReliableOrdered); })
359 Вызывает SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { for (const TPair<FName, TArray<FPlaySessionInfo>>& PlayInfoPair : ActivePlaySessions) { for (const FPlaySessionInfo& PlayInfo : PlayInfoPair.Value) { LiveSession->GetSession().SendCustomEvent(FConcertPlaySessionEvent{ EConcertPlaySessionEventType::BeginPlay, PlayInfo.EndpointId, PlayInfoPair.Key, PlayInfo.bIsSimulating }, InEndpointId, EConcertMessageFlags::ReliableOrdered); } } })
```

<a id="sym-146778"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130302

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 288 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130302(FGuid InEndpointId)
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [this, &Context]
289 Вызывает SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this, SyncEndpointId = InEndpointId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { SendSyncEndpointEvent(InEndpointId, SyncEndpointId, InSyncCommandContext.GetNumRemainingCommands()); })
293 Возвращает true
```

<a id="sym-146779"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130302::__anon9a7d04130402

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 290 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130302::__anon9a7d04130402(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this, SyncEndpointId = InEndpointId]
291 Вызывает SendSyncEndpointEvent(InEndpointId, SyncEndpointId, InSyncCommandContext.GetNumRemainingCommands())
```

<a id="sym-146780"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130502

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 298 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130502(const int64 InActivityId, const EConcertSyncActivityEventType InEventType, const EConcertSyncActivityFlags InFlags)
```

Лямбда AST · строки 298–341

```
297 Захват лямбды — [this, &Context]
299 Если ((InFlags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None)
301   Возвращает true
304 Вызывает SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this, SyncActivityId = InActivityId, SyncEventType = InEventType](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { static_assert(static_cast<uint8>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, update this switch"); switch (SyncEventType) { case EConcertSyncActivityEventType::Connection: SendSyncConnectionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; case EConcertSyncActivityEventType::Lock: SendSyncLockActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; case EConcertSyncActivityEventType::Transaction: SendSyncTransactionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; case EConcertSyncActivityEventType::Package: { TOptional<FConcertWorkspaceSyncActivityEvent> SyncEvent = MakeSyncActivityEvent(SyncActivityId); if(SyncEvent) { SyncEvent->NumRemainingSyncEvents = InSyncCommandContext.GetNumRemainingCommands(); SendSyncPackageActivityEvent(SyncEvent.GetValue(), InEndpointId); } break; } case EConcertSyncActivityEventType::Replication: SendSyncReplicationActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); break; default: checkf(false, TEXT("Unhandled EConcertSyncActivityEventType when syncing session activity")); break; } })
340 Возвращает true
```

<a id="sym-146781"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130502::__anon9a7d04130602

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 305 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130502::__anon9a7d04130602(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 305–338

```
304 Захват лямбды — [this, SyncActivityId = InActivityId, SyncEventType = InEventType]
306 Операция — static_assert(static_cast<uint8>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, update this switch");
307 Выбор ветви — switch (SyncEventType)
309   Ветка EConcertSyncActivityEventType::Connection
310     Вызывает SendSyncConnectionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
311     Выходит из ближайшего цикла или switch — break;
313   Ветка EConcertSyncActivityEventType::Lock
314     Вызывает SendSyncLockActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
315     Выходит из ближайшего цикла или switch — break;
317   Ветка EConcertSyncActivityEventType::Transaction
318     Вызывает SendSyncTransactionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
319     Выходит из ближайшего цикла или switch — break;
321   Ветка EConcertSyncActivityEventType::Package
323     Объявляет — TOptional<FConcertWorkspaceSyncActivityEvent> SyncEvent = MakeSyncActivityEvent(SyncActivityId);
324     Если (SyncEvent)
326       Записывает в SyncEvent->NumRemainingSyncEvents значение InSyncCommandContext.GetNumRemainingCommands()
327       Вызывает SendSyncPackageActivityEvent(SyncEvent.GetValue(), InEndpointId)
329     Выходит из ближайшего цикла или switch — break;
331   Ветка EConcertSyncActivityEventType::Replication
332     Вызывает SendSyncReplicationActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
333     Выходит из ближайшего цикла или switch — break;
334   Ветка default
335     Вызывает checkf(false, TEXT("Unhandled EConcertSyncActivityEventType when syncing session activity"))
336     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-146782"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130702

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 347 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130702(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 347–355

```
346 Захват лямбды — [this]
348 Объявляет — FConcertWorkspaceSyncLockEvent SyncEvent;
349 Записывает в SyncEvent.NumRemainingSyncEvents значение InSyncCommandContext.GetNumRemainingCommands()
350 Вызывает Algo::Transform(*LockedResources, SyncEvent.LockedResources, [](const TPair<FName, FLockOwner>& Pair) { return TPair<FName, FGuid>{ Pair.Key, Pair.Value.EndpointId }; })
354 Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent, InEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146783"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130702::__anon9a7d04130802

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 351 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130702::__anon9a7d04130802(const TPair<FName, FLockOwner>& Pair)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — []
352 Возвращает TPair<FName, FGuid>{ Pair.Key, Pair.Value.EndpointId }
```

<a id="sym-146784"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130902

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 360 · function

```
FConcertServerWorkspace::HandleSyncRequestedEvent::__anon9a7d04130902(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 360–368

```
359 Захват лямбды — [this]
361 Перебор — for (const TPair<FName, TArray<FPlaySessionInfo>>& PlayInfoPair : ActivePlaySessions)
363   Перебор — for (const FPlaySessionInfo& PlayInfo : PlayInfoPair.Value)
365     Вызывает LiveSession->GetSession().SendCustomEvent(FConcertPlaySessionEvent{ EConcertPlaySessionEventType::BeginPlay, PlayInfo.EndpointId, PlayInfoPair.Key, PlayInfo.bIsSimulating }, InEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146785"></a>

## FConcertServerWorkspace::HandlePackageTransmissionStartEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 371 · function

```
void FConcertServerWorkspace::HandlePackageTransmissionStartEvent(const FConcertSessionContext & Context,const FConcertPackageTransmissionStartEvent & Event)
```

AST · строки 371–379

```
373 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnablePackages) && ensureMsgf(Event.PackageNumBytes > 0, TEXT("Client sent invalid message")))
377   Вызывает UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteBeginSendPackage().Broadcast({ { Event.TransmissionId, Event.PackageInfo, Context.SourceEndpointId }, Event.PackageNumBytes })
```

<a id="sym-146786"></a>

## FConcertServerWorkspace::HandlePackageUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 381 · function

```
void FConcertServerWorkspace::HandlePackageUpdateEvent(const FConcertSessionContext & Context,const FConcertPackageUpdateEvent & Event)
```

AST · строки 381–464

```
383 Если (!EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnablePackages))
385   Завершает вызов без значения
389 Объявляет — const bool bLockOwned = LockWorkspaceResource(Event.Package.Info.PackageName, Context.SourceEndpointId, EConcertLockFlags::Temporary);
390 Если (bLockOwned)
394   Объявляет — bool bActivityAdded = false;
397   Объявляет — FConcertSyncPackageActivity PackageActivityBasePart;
398   Записывает в PackageActivityBasePart.EndpointId значение Context.SourceEndpointId
399   Вызывает PackageActivityBasePart.EventSummary.SetTypedPayload(FConcertSyncPackageActivitySummary::CreateSummaryForEvent(Event.Package.Info))
400   Записывает в PackageActivityBasePart.bIgnored значение ShouldIgnoreClientActivityOnRestore(Context.SourceEndpointId)
403   Объявляет — FConcertPackage Package;
404   Записывает в Package.Info значение Event.Package.Info
406   Если (Event.Package.Info.PackageUpdateType == EConcertPackageUpdateType::Dummy)
409     Если (!EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableLiveSync))
411       Вызывает LiveSession->GetSessionDatabase().GetTransactionMaxEventId(Package.Info.TransactionEventIdAtSave)
414     Если (!Event.Package.HasPackageData())
417       Вызывает LiveSession->GetSessionDatabase().GetPackageDataForRevision(Package.Info.PackageName, [this, &bActivityAdded, &Package, &PackageActivityBasePart](const FConcertPackageInfo& InHeadPackageInfo, FConcertPackageDataStream& InHeadPackageDataStream) { // Add the new package activity with the head revision data. Package.Info.PackageFileExtension = InHeadPackageInfo.PackageFileExtension; AddPackageActivity(PackageActivityBasePart, Package.Info, InHeadPackageDataStream); bActivityAdded = true; })
427   Если (!bActivityAdded)
429     Объявляет — TSharedPtr<FArchive> PackageDataAr = GetPackageDataStream(Event.Package);
430     Объявляет — FConcertPackageDataStream PackageDataStream { PackageDataAr.Get(), PackageDataAr ? PackageDataAr->TotalSize() : 0, Event.Package.PackageData.Bytes.Num() ? &Event.Package.PackageData.Bytes : nullptr };
436     Вызывает AddPackageActivity(PackageActivityBasePart, Package.Info, PackageDataStream)
440   Если (Event.Package.HasPackageData())
442     Вызывает UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteFinishSendPackage().Broadcast({ { Event.TransmissionId, Event.Package.Info, Context.SourceEndpointId }, Context.MessageId })
446   Вызывает UnlockWorkspaceResource(Event.Package.Info.PackageName, Context.SourceEndpointId, EConcertLockFlags::Explicit)
448 Иначе
450   Если (Event.Package.HasPackageData())
452     Объявляет — const UE::ConcertSyncCore::ConcertPackageEvents::FConcertRejectSendPackageParams Params {{{ Event.TransmissionId, Event.Package.Info, Context.SourceEndpointId }, Context.MessageId}};
453     Вызывает UE::ConcertSyncCore::ConcertPackageEvents::OnRejectRemoteSendPackage().Broadcast(Params)
457   Вызывает SyncCommandQueue->QueueCommand(Context.SourceEndpointId, [this, PackageName = Event.Package.Info.PackageName](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { FConcertPackageRejectedEvent PackageRejectedEvent; PackageRejectedEvent.PackageName = PackageName; LiveSession->GetSession().SendCustomEvent(PackageRejectedEvent, InEndpointId, EConcertMessageFlags::ReliableOrdered); })
```

<a id="sym-146787"></a>

## FConcertServerWorkspace::HandlePackageUpdateEvent::__anon9a7d04130a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 418 · function

```
FConcertServerWorkspace::HandlePackageUpdateEvent::__anon9a7d04130a02(const FConcertPackageInfo& InHeadPackageInfo, FConcertPackageDataStream& InHeadPackageDataStream)
```

Лямбда AST · строки 418–423

```
417 Захват лямбды — [this, &bActivityAdded, &Package, &PackageActivityBasePart]
420 Записывает в Package.Info.PackageFileExtension значение InHeadPackageInfo.PackageFileExtension
421 Вызывает AddPackageActivity(PackageActivityBasePart, Package.Info, InHeadPackageDataStream)
422 Записывает в bActivityAdded значение true
```

<a id="sym-146788"></a>

## FConcertServerWorkspace::HandlePackageUpdateEvent::__anon9a7d04130b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 458 · function

```
FConcertServerWorkspace::HandlePackageUpdateEvent::__anon9a7d04130b02(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 458–462

```
457 Захват лямбды — [this, PackageName = Event.Package.Info.PackageName]
459 Объявляет — FConcertPackageRejectedEvent PackageRejectedEvent;
460 Записывает в PackageRejectedEvent.PackageName значение PackageName
461 Вызывает LiveSession->GetSession().SendCustomEvent(PackageRejectedEvent, InEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146789"></a>

## FConcertServerWorkspace::HandleTransactionFinalizedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 466 · function

```
void FConcertServerWorkspace::HandleTransactionFinalizedEvent(const FConcertSessionContext & InEventContext,const FConcertTransactionFinalizedEvent & InEvent)
```

AST · строки 466–505

```
468 Если (!EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableTransactions))
470   Завершает вызов без значения
474 Объявляет — TArray<FName> ResourceNames;
475 Вызывает Algo::Transform(InEvent.ExportedObjects, ResourceNames, [](const FConcertExportedObject& InObject) { // TODO: This isn't always the correct way to build the object path (re: SUBOBJECT_DELIMITER) return FName(*FString::Printf(TEXT("%s.%s"), *InObject.ObjectId.ObjectOuterPathName.ToString(), *InObject.ObjectId.ObjectName.ToString())); })
481 Объявляет — const bool bLockOwned = LockWorkspaceResources(ResourceNames, InEventContext.SourceEndpointId, EConcertLockFlags::Temporary);
482 Если (bLockOwned)
486   Объявляет — FConcertSyncTransactionActivity TransactionActivity;
487   Записывает в TransactionActivity.EndpointId значение InEventContext.SourceEndpointId
488   Записывает в TransactionActivity.EventData.Transaction значение InEvent
489   Вызывает TransactionActivity.EventSummary.SetTypedPayload(FConcertSyncTransactionActivitySummary::CreateSummaryForEvent(TransactionActivity.EventData))
490   Записывает в TransactionActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InEventContext.SourceEndpointId)
491   Вызывает AddTransactionActivity(TransactionActivity)
495   Объявляет — bool bUnlocked = UnlockWorkspaceResources(ResourceNames, InEventContext.SourceEndpointId, EConcertLockFlags::None);
496   Вызывает check(bUnlocked)
498 Иначе
501   Объявляет — FConcertTransactionRejectedEvent TransactionRejectedEvent;
502   Записывает в TransactionRejectedEvent.TransactionId значение InEvent.TransactionId
503   Вызывает LiveSession->GetSession().SendCustomEvent(TransactionRejectedEvent, InEventContext.SourceEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146790"></a>

## FConcertServerWorkspace::HandleTransactionFinalizedEvent::__anon9a7d04130c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 476 · function

```
FConcertServerWorkspace::HandleTransactionFinalizedEvent::__anon9a7d04130c02(const FConcertExportedObject& InObject)
```

Лямбда AST · строки 476–479

```
475 Захват лямбды — []
478 Возвращает FName(*FString::Printf(TEXT("%s.%s"), *InObject.ObjectId.ObjectOuterPathName.ToString(), *InObject.ObjectId.ObjectName.ToString()))
```

<a id="sym-146791"></a>

## FConcertServerWorkspace::HandleTransactionSnapshotEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 507 · function

```
void FConcertServerWorkspace::HandleTransactionSnapshotEvent(const FConcertSessionContext & InEventContext,const FConcertTransactionSnapshotEvent & InEvent)
```

AST · строки 507–531

```
509 Если (!EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableTransactions))
511   Завершает вызов без значения
515 Объявляет — TArray<FName> ResourceNames;
516 Вызывает Algo::Transform(InEvent.ExportedObjects, ResourceNames, [](const FConcertExportedObject& InObject) { // TODO: This isn't always the correct way to build the object path (re: SUBOBJECT_DELIMITER) return FName(*FString::Printf(TEXT("%s.%s"), *InObject.ObjectId.ObjectOuterPathName.ToString(), *InObject.ObjectId.ObjectName.ToString())); })
522 Объявляет — const bool bLockOwned = LockWorkspaceResources(ResourceNames, InEventContext.SourceEndpointId, EConcertLockFlags::None);
523 Если (bLockOwned)
526   Объявляет — TArray<FGuid> QueueClientEndpointIds = LiveSession->GetSession().GetSessionClientEndpointIds();
527   Вызывает QueueClientEndpointIds.Remove(InEventContext.SourceEndpointId)
528   Вызывает LiveSession->GetSession().SendCustomEvent(InEvent, QueueClientEndpointIds, EConcertMessageFlags::UniqueId)
```

<a id="sym-146792"></a>

## FConcertServerWorkspace::HandleTransactionSnapshotEvent::__anon9a7d04130d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 517 · function

```
FConcertServerWorkspace::HandleTransactionSnapshotEvent::__anon9a7d04130d02(const FConcertExportedObject& InObject)
```

Лямбда AST · строки 517–520

```
516 Захват лямбды — []
519 Возвращает FName(*FString::Printf(TEXT("%s.%s"), *InObject.ObjectId.ObjectOuterPathName.ToString(), *InObject.ObjectId.ObjectName.ToString()))
```

<a id="sym-146793"></a>

## FConcertServerWorkspace::HandlePlaySessionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 533 · function

```
void FConcertServerWorkspace::HandlePlaySessionEvent(const FConcertSessionContext & Context,const FConcertPlaySessionEvent & Event)
```

AST · строки 533–555

```
537 Объявляет — TArray<FGuid> NotifyEndpointIds = LiveSession->GetSession().GetSessionClientEndpointIds();
538 Вызывает NotifyEndpointIds.Remove(Context.SourceEndpointId)
539 Вызывает LiveSession->GetSession().SendCustomEvent(Event, NotifyEndpointIds, EConcertMessageFlags::ReliableOrdered)
542 Если (Event.EventType == EConcertPlaySessionEventType::BeginPlay)
544   Вызывает HandleBeginPlaySession(Event.PlayPackageName, Event.PlayEndpointId, Event.bIsSimulating)
546 Иначе
546   Если (Event.EventType == EConcertPlaySessionEventType::EndPlay)
548     Вызывает HandleEndPlaySession(Event.PlayPackageName, Event.PlayEndpointId)
550   Иначе
552     Вызывает check(Event.EventType == EConcertPlaySessionEventType::SwitchPlay)
553     Вызывает HandleSwitchPlaySession(Event.PlayPackageName, Event.PlayEndpointId)
```

<a id="sym-146794"></a>

## FConcertServerWorkspace::HandleResourceLockRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 557 · function

```
EConcertSessionResponseCode FConcertServerWorkspace::HandleResourceLockRequest(const FConcertSessionContext & Context,const FConcertResourceLockRequest & Request,FConcertResourceLockResponse & Response)
```

AST · строки 557–574

```
559 Вызывает check(Context.SourceEndpointId == Request.ClientId)
560 Записывает в Response.LockType значение Request.LockType
562 Выбор ветви — switch (Response.LockType)
564   Ветка EConcertResourceLockType::Lock
565     Вызывает LockWorkspaceResources(Request.ResourceNames, Request.ClientId, EConcertLockFlags::Explicit, &Response.FailedResources)
566     Выходит из ближайшего цикла или switch — break;
567   Ветка EConcertResourceLockType::Unlock
568     Вызывает UnlockWorkspaceResources(Request.ResourceNames, Request.ClientId, EConcertLockFlags::Explicit, &Response.FailedResources)
569     Выходит из ближайшего цикла или switch — break;
570   Ветка default
571     Возвращает EConcertSessionResponseCode::InvalidRequest
573 Возвращает EConcertSessionResponseCode::Success
```

<a id="sym-146795"></a>

## FConcertServerWorkspace::HandleSyncEventRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 576 · function

```
EConcertSessionResponseCode FConcertServerWorkspace::HandleSyncEventRequest(const FConcertSessionContext & Context,const FConcertSyncEventRequest & Request,FConcertSyncEventResponse & Response)
```

AST · строки 576–590

```
578 Если (Request.EventType == EConcertSyncActivityEventType::Transaction)
580   Объявляет — FConcertSyncTransactionEvent TransactionEvent;
581   Если (LiveSession->GetSessionDatabase().GetTransactionEvent(Request.EventId, TransactionEvent, /*bMetaDataOnly*/false))
583     Вызывает Response.Event.SetTypedPayload(TransactionEvent)
584     Возвращает EConcertSessionResponseCode::Success
589 Возвращает EConcertSessionResponseCode::Failed
```

<a id="sym-146796"></a>

## FConcertServerWorkspace::HandleBeginPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 592 · function

```
void FConcertServerWorkspace::HandleBeginPlaySession(const FName InPlayPackageName,const FGuid & InEndpointId,bool bIsSimulating)
```

AST · строки 592–596

```
594 Объявляет — TArray<FPlaySessionInfo>& PlaySessionEndpoints = ActivePlaySessions.FindOrAdd(InPlayPackageName);
595 Вызывает PlaySessionEndpoints.AddUnique({InEndpointId, bIsSimulating})
```

<a id="sym-146797"></a>

## FConcertServerWorkspace::HandleSwitchPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 598 · function

```
void FConcertServerWorkspace::HandleSwitchPlaySession(const FName InPlayPackageName,const FGuid & InEndpointId)
```

AST · строки 598–608

```
601 Если (TArray<FPlaySessionInfo>* PlaySessionInfo = ActivePlaySessions.Find(InPlayPackageName))
603   Если (FPlaySessionInfo* PlayInfo = PlaySessionInfo->FindByPredicate([InEndpointId](const FPlaySessionInfo& Info) { return InEndpointId == Info.EndpointId; }))
605     Записывает в PlayInfo->bIsSimulating значение !PlayInfo->bIsSimulating
```

<a id="sym-146798"></a>

## FConcertServerWorkspace::HandleSwitchPlaySession::__anon9a7d04130e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 603 · function

```
FConcertServerWorkspace::HandleSwitchPlaySession::__anon9a7d04130e02(const FPlaySessionInfo& Info)
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — [InEndpointId]
603 Возвращает InEndpointId == Info.EndpointId
```

<a id="sym-146799"></a>

## FConcertServerWorkspace::HandleEndPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 610 · function

```
void FConcertServerWorkspace::HandleEndPlaySession(const FName InPlayPackageName,const FGuid & InEndpointId)
```

AST · строки 610–638

```
612 Объявляет — bool bDiscardPackage = false;
613 Если (TArray<FPlaySessionInfo>* PlaySessionInfo = ActivePlaySessions.Find(InPlayPackageName))
615   Вызывает PlaySessionInfo->RemoveAll([InEndpointId](const FPlaySessionInfo& Info) {return Info.EndpointId == InEndpointId; })
616   Если (PlaySessionInfo->Num() == 0)
618     Записывает в bDiscardPackage значение true
619     Вызывает ActivePlaySessions.Remove(InPlayPackageName)
623 Если (bDiscardPackage)
627   Объявляет — FConcertSyncActivity DummyPackageActivity;
628   Объявляет — FConcertPackageInfo DummyPackageInfo;
629   Объявляет — FConcertPackageDataStream DummyPackageStream;
630   Записывает в DummyPackageActivity.EndpointId значение InEndpointId
631   Записывает в DummyPackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Dummy
632   Записывает в DummyPackageInfo.PackageName значение InPlayPackageName
633   Вызывает LiveSession->GetSessionDatabase().GetTransactionMaxEventId(DummyPackageInfo.TransactionEventIdAtSave)
634   Вызывает DummyPackageActivity.EventSummary.SetTypedPayload(FConcertSyncPackageActivitySummary::CreateSummaryForEvent(DummyPackageInfo))
635   Записывает в DummyPackageActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InEndpointId)
636   Вызывает AddPackageActivity(DummyPackageActivity, DummyPackageInfo, DummyPackageStream)
```

<a id="sym-146800"></a>

## FConcertServerWorkspace::HandleEndPlaySession::__anon9a7d04130f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 615 · function

```
FConcertServerWorkspace::HandleEndPlaySession::__anon9a7d04130f02(const FPlaySessionInfo& Info)
```

Лямбда AST · строки 615–615

```
615 Захват лямбды — [InEndpointId]
615 Возвращает Info.EndpointId == InEndpointId
```

<a id="sym-146801"></a>

## FConcertServerWorkspace::HandleEndPlaySessions

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 640 · function

```
void FConcertServerWorkspace::HandleEndPlaySessions(const FGuid & InEndpointId)
```

AST · строки 640–653

```
642 Объявляет — FName PlayPackageName = FindPlaySession(InEndpointId);
643 Если (!PlayPackageName.IsNone())
645   Вызывает HandleEndPlaySession(PlayPackageName, InEndpointId)
647   Ветка препроцессора — #if DO_CHECK
649     Записывает в PlayPackageName значение FindPlaySession(InEndpointId)
650     Вызывает ensureAlwaysMsgf(PlayPackageName.IsNone(), TEXT("Endpoint '%s' has in multiple play sessions!"), *InEndpointId.ToString())
```

<a id="sym-146802"></a>

## FConcertServerWorkspace::FindPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 655 · function

```
FName FConcertServerWorkspace::FindPlaySession(const FGuid & InEndpointId)
```

AST · строки 655–665

```
657 Перебор — for (const auto& ActivePlaySessionPair : ActivePlaySessions)
659   Если (ActivePlaySessionPair.Value.ContainsByPredicate([InEndpointId](const FPlaySessionInfo& Info){ return Info.EndpointId == InEndpointId; }))
661     Возвращает ActivePlaySessionPair.Key
664 Возвращает FName()
```

<a id="sym-146803"></a>

## FConcertServerWorkspace::FindPlaySession::__anon9a7d04131002

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 659 · function

```
FConcertServerWorkspace::FindPlaySession::__anon9a7d04131002(const FPlaySessionInfo& Info)
```

Лямбда AST · строки 659–659

```
659 Захват лямбды — [InEndpointId]
659 Возвращает Info.EndpointId == InEndpointId
```

<a id="sym-146804"></a>

## FConcertServerWorkspace::LockWorkspaceResource

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 667 · function

```
bool FConcertServerWorkspace::LockWorkspaceResource(const FName InResourceName,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags)
```

AST · строки 667–697

```
669 Если (!LockedResources)
671   Возвращает true
674 Объявляет — FLockOwner& Owner = LockedResources->FindOrAdd(InResourceName);
675 Если (!Owner.EndpointId.IsValid() || EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Force))
677   Записывает в Owner.EndpointId значение InLockEndpointId
678   Записывает в Owner.bExplicit значение EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Explicit)
679   Записывает в Owner.bTemporary значение EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Temporary)
682   Если (!Owner.bTemporary)
684     Объявляет — FConcertSyncLockActivity LockActivity;
685     Записывает в LockActivity.EndpointId значение InLockEndpointId
686     Записывает в LockActivity.EventData.LockEventType значение EConcertSyncLockEventType::Locked
687     Вызывает LockActivity.EventData.ResourceNames.Add(InResourceName)
688     Вызывает LockActivity.EventSummary.SetTypedPayload(FConcertSyncLockActivitySummary::CreateSummaryForEvent(LockActivity.EventData))
689     Записывает в LockActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InLockEndpointId)
690     Вызывает AddLockActivity(LockActivity)
692     Объявляет — FConcertResourceLockEvent LockEvent{ InLockEndpointId, {InResourceName}, EConcertResourceLockType::Lock };
693     Вызывает LiveSession->GetSession().SendCustomEvent(LockEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
696 Возвращает Owner.EndpointId == InLockEndpointId
```

<a id="sym-146805"></a>

## FConcertServerWorkspace::LockWorkspaceResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 699 · function

```
bool FConcertServerWorkspace::LockWorkspaceResources(const TArray<FName> & InResourceNames,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags,TMap<FName,FGuid> * OutFailedRessources)
```

AST · строки 699–755

```
701 Если (!LockedResources)
703   Возвращает true
706 Объявляет — const bool bForce = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Force);
707 Объявляет — const bool bExplicit = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Explicit);
708 Объявляет — const bool bTemporary = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Temporary);
710 Объявляет — int32 AcquiredLockCount = 0;
711 Объявляет — FConcertResourceLockEvent LockEvent{ InLockEndpointId, {}, EConcertResourceLockType::Lock };
712 Перебор — for (const FName& ResourceName : InResourceNames)
714   Объявляет — FLockOwner* Owner = LockedResources->Find(ResourceName);
715   Если (Owner == nullptr || bForce)
717     Вызывает LockEvent.ResourceNames.Add(ResourceName)
718     Операция — ++AcquiredLockCount
720   Иначе
720     Если (Owner->EndpointId == InLockEndpointId)
722       Операция — ++AcquiredLockCount
724     Иначе
724       Если (OutFailedRessources != nullptr)
726         Вызывает OutFailedRessources->Add(ResourceName, Owner->EndpointId)
731 Объявляет — const bool bSuccess = AcquiredLockCount == InResourceNames.Num();
732 Если (bSuccess && LockEvent.ResourceNames.Num() > 0)
734   Перебор — for (const FName& ResourceName : LockEvent.ResourceNames)
736     Вызывает LockedResources->Add(ResourceName, { InLockEndpointId, bExplicit, bTemporary })
740   Если (!bTemporary)
742     Объявляет — FConcertSyncLockActivity LockActivity;
743     Записывает в LockActivity.EndpointId значение InLockEndpointId
744     Записывает в LockActivity.EventData.LockEventType значение EConcertSyncLockEventType::Locked
745     Записывает в LockActivity.EventData.ResourceNames значение LockEvent.ResourceNames
746     Вызывает LockActivity.EventSummary.SetTypedPayload(FConcertSyncLockActivitySummary::CreateSummaryForEvent(LockActivity.EventData))
747     Записывает в LockActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InLockEndpointId)
748     Вызывает AddLockActivity(LockActivity)
750     Вызывает LiveSession->GetSession().SendCustomEvent(LockEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
754 Возвращает bSuccess
```

<a id="sym-146806"></a>

## FConcertServerWorkspace::UnlockWorkspaceResource

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 757 · function

```
bool FConcertServerWorkspace::UnlockWorkspaceResource(const FName InResourceName,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags)
```

AST · строки 757–797

```
759 Если (!LockedResources)
761   Возвращает true
764 Объявляет — const bool bForce = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Force);
765 Объявляет — const bool bExplicit = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Explicit);
767 Если (const FLockOwner* Owner = LockedResources->Find(InResourceName))
769   Если (Owner->EndpointId == InLockEndpointId || bForce)
771     Если (!Owner->bExplicit || bExplicit || bForce)
773       Объявляет — const bool bWasTemporary = Owner->bTemporary;
774       Вызывает LockedResources->Remove(InResourceName)
775       Записывает в Owner значение nullptr
778       Если (!bWasTemporary)
780         Объявляет — FConcertSyncLockActivity LockActivity;
781         Записывает в LockActivity.EndpointId значение InLockEndpointId
782         Записывает в LockActivity.EventData.LockEventType значение EConcertSyncLockEventType::Unlocked
783         Вызывает LockActivity.EventData.ResourceNames.Add(InResourceName)
784         Вызывает LockActivity.EventSummary.SetTypedPayload(FConcertSyncLockActivitySummary::CreateSummaryForEvent(LockActivity.EventData))
785         Записывает в LockActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InLockEndpointId)
786         Вызывает AddLockActivity(LockActivity)
788         Объявляет — FConcertResourceLockEvent LockEvent{ InLockEndpointId, {InResourceName}, EConcertResourceLockType::Unlock };
789         Вызывает LiveSession->GetSession().SendCustomEvent(LockEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
792     Возвращает true
796 Возвращает false
```

<a id="sym-146807"></a>

## FConcertServerWorkspace::UnlockWorkspaceResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 799 · function

```
bool FConcertServerWorkspace::UnlockWorkspaceResources(const TArray<FName> & InResourceNames,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags,TMap<FName,FGuid> * OutFailedRessources)
```

AST · строки 799–853

```
801 Если (!LockedResources)
803   Возвращает true
806 Объявляет — const bool bForce = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Force);
807 Объявляет — const bool bExplicit = EnumHasAnyFlags(InLockFlags, EConcertLockFlags::Explicit);
809 Объявляет — int32 ReleasedLockCount = 0;
810 Объявляет — FConcertResourceLockEvent LockEvent{ InLockEndpointId, {}, EConcertResourceLockType::Unlock };
811 Объявляет — TArray<FName> ToRemove;
812 Перебор — for (const FName& ResourceName : InResourceNames)
814   Объявляет — const FLockOwner Owner = LockedResources->FindRef(ResourceName);
815   Если (Owner.EndpointId == InLockEndpointId || bForce)
817     Если (Owner.bExplicit == bExplicit || bForce)
819       Если (!Owner.bTemporary)
821         Вызывает LockEvent.ResourceNames.Add(ResourceName)
823       Вызывает ToRemove.AddUnique(ResourceName)
825     Операция — ++ReleasedLockCount
827   Иначе
827     Если (OutFailedRessources != nullptr)
829       Вызывает OutFailedRessources->Add(ResourceName, Owner.EndpointId)
833 Перебор — for (const FName& ResourceName : ToRemove)
835   Вызывает LockedResources->Remove(ResourceName)
839 Если (LockEvent.ResourceNames.Num() > 0)
841   Объявляет — FConcertSyncLockActivity LockActivity;
842   Записывает в LockActivity.EndpointId значение InLockEndpointId
843   Записывает в LockActivity.EventData.LockEventType значение EConcertSyncLockEventType::Unlocked
844   Записывает в LockActivity.EventData.ResourceNames значение LockEvent.ResourceNames
845   Вызывает LockActivity.EventSummary.SetTypedPayload(FConcertSyncLockActivitySummary::CreateSummaryForEvent(LockActivity.EventData))
846   Записывает в LockActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InLockEndpointId)
847   Вызывает AddLockActivity(LockActivity)
849   Вызывает LiveSession->GetSession().SendCustomEvent(LockEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
852 Возвращает ReleasedLockCount == InResourceNames.Num()
```

<a id="sym-146808"></a>

## FConcertServerWorkspace::UnlockAllWorkspaceResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 855 · function

```
void FConcertServerWorkspace::UnlockAllWorkspaceResources(const FGuid & InLockEndpointId)
```

AST · строки 855–889

```
857 Если (!LockedResources)
859   Завершает вызов без значения
862 Объявляет — FConcertResourceLockEvent LockEvent;
863 Цикл — for (auto It = LockedResources->CreateIterator(); It; ++It)
865   Если (It->Value.EndpointId == InLockEndpointId)
867     Вызывает LockEvent.ResourceNames.Add(It->Key)
868     Вызывает It.RemoveCurrent()
872 Если (LockEvent.ResourceNames.Num() > 0)
876   Объявляет — FConcertSyncLockActivity LockActivity;
877   Записывает в LockActivity.EndpointId значение InLockEndpointId
878   Записывает в LockActivity.EventData.LockEventType значение EConcertSyncLockEventType::Unlocked
879   Записывает в LockActivity.EventData.ResourceNames значение LockEvent.ResourceNames
880   Вызывает LockActivity.EventSummary.SetTypedPayload(FConcertSyncLockActivitySummary::CreateSummaryForEvent(LockActivity.EventData))
881   Записывает в LockActivity.bIgnored значение ShouldIgnoreClientActivityOnRestore(InLockEndpointId)
882   Вызывает AddLockActivity(LockActivity)
885   Записывает в LockEvent.ClientId значение InLockEndpointId
886   Записывает в LockEvent.LockType значение EConcertResourceLockType::Unlock
887   Вызывает LiveSession->GetSession().SendCustomEvent(LockEvent, LiveSession->GetSession().GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146809"></a>

## FConcertServerWorkspace::IsWorkspaceResourceLocked

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 891 · function

```
bool FConcertServerWorkspace::IsWorkspaceResourceLocked(const FName InResourceName,const FGuid & InLockEndpointId) const
```

AST · строки 891–900

```
893 Если (!LockedResources)
895   Возвращает true
898 Объявляет — const FLockOwner* Owner = LockedResources->Find(InResourceName);
899 Возвращает Owner && Owner->EndpointId == InLockEndpointId
```

<a id="sym-146810"></a>

## FConcertServerWorkspace::SetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 902 · function

```
void FConcertServerWorkspace::SetEndpoint(const FGuid & InEndpointId,const FConcertSyncEndpointData & InEndpointData)
```

AST · строки 902–916

```
905 Если (LiveSession->GetSessionDatabase().SetEndpoint(InEndpointId, InEndpointData))
907   Вызывает SyncCommandQueue->QueueCommand(LiveSyncEndpoints, [this, SyncEndpointId = InEndpointId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { SendSyncEndpointEvent(InEndpointId, SyncEndpointId, InSyncCommandContext.GetNumRemainingCommands()); })
912 Иначе
914   Вызывает UE_LOGF(LogConcert, Error, "Failed to set endpoint '%ls' on live session '%ls': %ls", *InEndpointId.ToString(), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146811"></a>

## FConcertServerWorkspace::SetEndpoint::__anon9a7d04131102

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 908 · function

```
FConcertServerWorkspace::SetEndpoint::__anon9a7d04131102(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [this, SyncEndpointId = InEndpointId]
909 Вызывает SendSyncEndpointEvent(InEndpointId, SyncEndpointId, InSyncCommandContext.GetNumRemainingCommands())
```

<a id="sym-146812"></a>

## FConcertServerWorkspace::SendSyncEndpointEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 918 · function

```
void FConcertServerWorkspace::SendSyncEndpointEvent(const FGuid & InTargetEndpointId,const FGuid & InSyncEndpointId,const int32 InNumRemainingSyncEvents) const
```

AST · строки 918–931

```
920 Объявляет — FConcertWorkspaceSyncEndpointEvent SyncEvent;
921 Записывает в SyncEvent.NumRemainingSyncEvents значение InNumRemainingSyncEvents
922 Записывает в SyncEvent.Endpoint.EndpointId значение InSyncEndpointId
923 Если (LiveSession->GetSessionDatabase().GetEndpoint(InSyncEndpointId, SyncEvent.Endpoint.EndpointData))
925   Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent, InTargetEndpointId, EConcertMessageFlags::ReliableOrdered)
927 Иначе
929   Вызывает UE_LOGF(LogConcert, Error, "Failed to get endpoint '%ls' from live session '%ls': %ls", *InSyncEndpointId.ToString(), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146813"></a>

## FConcertServerWorkspace::AddConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 933 · function

```
void FConcertServerWorkspace::AddConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity)
```

AST · строки 933–950

```
936 Объявляет — int64 ActivityId = 0;
937 Объявляет — int64 EventId = 0;
938 Если (LiveSession->GetSessionDatabase().AddConnectionActivity(InConnectionActivity, ActivityId, EventId))
940   Вызывает PostActivityAdded(ActivityId)
941   Вызывает SyncCommandQueue->QueueCommand(LiveSyncEndpoints, [this, SyncActivityId = ActivityId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { SendSyncConnectionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); })
946 Иначе
948   Вызывает UE_LOGF(LogConcert, Error, "Failed to set connection activity '%ls' on live session '%ls': %ls", *LexToString(ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146814"></a>

## FConcertServerWorkspace::AddConnectionActivity::__anon9a7d04131202

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 942 · function

```
FConcertServerWorkspace::AddConnectionActivity::__anon9a7d04131202(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 942–944

```
941 Захват лямбды — [this, SyncActivityId = ActivityId]
943 Вызывает SendSyncConnectionActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
```

<a id="sym-146815"></a>

## FConcertServerWorkspace::SendSyncConnectionActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 952 · function

```
void FConcertServerWorkspace::SendSyncConnectionActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents) const
```

AST · строки 952–966

```
954 Объявляет — FConcertSyncConnectionActivity SyncActivity;
955 Если (LiveSession->GetSessionDatabase().GetConnectionActivity(InSyncActivityId, SyncActivity))
957   Объявляет — FConcertWorkspaceSyncActivityEvent SyncEvent;
958   Записывает в SyncEvent.NumRemainingSyncEvents значение InNumRemainingSyncEvents
959   Вызывает SyncEvent.Activity.SetTypedPayload(SyncActivity)
960   Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent, InTargetEndpointId, EConcertMessageFlags::ReliableOrdered)
962 Иначе
964   Вызывает UE_LOGF(LogConcert, Error, "Failed to get connection activity '%ls' from live session '%ls': %ls", *LexToString(InSyncActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146816"></a>

## FConcertServerWorkspace::AddLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 968 · function

```
void FConcertServerWorkspace::AddLockActivity(const FConcertSyncLockActivity & InLockActivity)
```

AST · строки 968–985

```
971 Объявляет — int64 ActivityId = 0;
972 Объявляет — int64 EventId = 0;
973 Если (LiveSession->GetSessionDatabase().AddLockActivity(InLockActivity, ActivityId, EventId))
975   Вызывает PostActivityAdded(ActivityId)
976   Вызывает SyncCommandQueue->QueueCommand(LiveSyncEndpoints, [this, SyncActivityId = ActivityId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { SendSyncLockActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); })
981 Иначе
983   Вызывает UE_LOGF(LogConcert, Error, "Failed to set lock activity '%ls' on live session '%ls': %ls", *LexToString(ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146817"></a>

## FConcertServerWorkspace::AddLockActivity::__anon9a7d04131302

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 977 · function

```
FConcertServerWorkspace::AddLockActivity::__anon9a7d04131302(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 977–979

```
976 Захват лямбды — [this, SyncActivityId = ActivityId]
978 Вызывает SendSyncLockActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
```

<a id="sym-146818"></a>

## FConcertServerWorkspace::SendSyncLockActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 987 · function

```
void FConcertServerWorkspace::SendSyncLockActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents) const
```

AST · строки 987–1001

```
989 Объявляет — FConcertSyncLockActivity SyncActivity;
990 Если (LiveSession->GetSessionDatabase().GetLockActivity(InSyncActivityId, SyncActivity))
992   Объявляет — FConcertWorkspaceSyncActivityEvent SyncEvent;
993   Записывает в SyncEvent.NumRemainingSyncEvents значение InNumRemainingSyncEvents
994   Вызывает SyncEvent.Activity.SetTypedPayload(SyncActivity)
995   Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent, InTargetEndpointId, EConcertMessageFlags::ReliableOrdered)
997 Иначе
999   Вызывает UE_LOGF(LogConcert, Error, "Failed to get lock activity '%ls' from live session '%ls': %ls", *LexToString(InSyncActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146819"></a>

## FConcertServerWorkspace::AddTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1003 · function

```
void FConcertServerWorkspace::AddTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity)
```

AST · строки 1003–1024

```
1006 Объявляет — int64 ActivityId = 0;
1007 Объявляет — int64 EventId = 0;
1008 Если (LiveSession->GetSessionDatabase().AddTransactionActivity(InTransactionActivity, ActivityId, EventId))
1010   Вызывает PostActivityAdded(ActivityId)
1011   Вызывает SyncCommandQueue->QueueCommand([this, SyncActivityId = ActivityId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { TOptional<FConcertWorkspaceSyncActivityEvent> Event = SyncTransactionActivityEvent(SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); if (Event) { LiveSession->GetSession().SendCustomEvent(Event.GetValue(), LiveSyncEndpoints, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId); } })
1020 Иначе
1022   Вызывает UE_LOGF(LogConcert, Error, "Failed to set transaction activity '%ls' on live session '%ls': %ls", *LexToString(ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146820"></a>

## FConcertServerWorkspace::AddTransactionActivity::__anon9a7d04131402

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1012 · function

```
FConcertServerWorkspace::AddTransactionActivity::__anon9a7d04131402(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 1012–1018

```
1011 Захват лямбды — [this, SyncActivityId = ActivityId]
1013 Объявляет — TOptional<FConcertWorkspaceSyncActivityEvent> Event = SyncTransactionActivityEvent(SyncActivityId, InSyncCommandContext.GetNumRemainingCommands());
1014 Если (Event)
1016   Вызывает LiveSession->GetSession().SendCustomEvent(Event.GetValue(), LiveSyncEndpoints, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-146821"></a>

## FConcertServerWorkspace::HashEndpointIdAndActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1026 · function

```
FGuid FConcertServerWorkspace::HashEndpointIdAndActivityId(const FGuid & TargetEndpointId,FActivityID ActivityID)
```

AST · строки 1026–1031

```
1028 Объявляет — const int32 LowBits = static_cast<int32>(ActivityID);
1029 Объявляет — const int32 HighBits = (ActivityID >> 32);
1030 Возвращает FGuid(TargetEndpointId.A + LowBits, TargetEndpointId.B + HighBits, TargetEndpointId.C, TargetEndpointId.D)
```

<a id="sym-146822"></a>

## FConcertServerWorkspace::SyncTransactionActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1033 · function

```
TOptional<FConcertWorkspaceSyncActivityEvent> FConcertServerWorkspace::SyncTransactionActivityEvent(const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents,const bool InLiveOnly) const
```

AST · строки 1033–1060

```
1035 Объявляет — FConcertSyncTransactionActivity SyncActivity;
1036 Если (LiveSession->GetSessionDatabase().GetActivity(InSyncActivityId, SyncActivity))
1038   Объявляет — bool bMetaDataOnly = false;
1040   Объявляет — FConcertSessionFilter SessionFilter;
1041   Записывает в SessionFilter.bOnlyLiveData значение InLiveOnly
1042   Записывает в bMetaDataOnly значение !ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter(SyncActivity.EventId, SessionFilter, LiveSession->GetSessionDatabase())
1045   Если (!LiveSession->GetSessionDatabase().GetTransactionEvent(SyncActivity.EventId, SyncActivity.EventData, bMetaDataOnly))
1047     Вызывает UE_LOGF(LogConcert, Error, "Failed to get transaction event '%ls' from live session '%ls': %ls", *LexToString(SyncActivity.EventId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
1050   Объявляет — FConcertWorkspaceSyncActivityEvent SyncEvent;
1051   Записывает в SyncEvent.NumRemainingSyncEvents значение InNumRemainingSyncEvents
1052   Вызывает SyncEvent.Activity.SetTypedPayload(SyncActivity)
1053   Возвращает MoveTemp(SyncEvent)
1055 Иначе
1057   Вызывает UE_LOGF(LogConcert, Error, "Failed to get transaction activity '%ls' from live session '%ls': %ls", *LexToString(InSyncActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
1059 Возвращает {}
```

<a id="sym-146823"></a>

## FConcertServerWorkspace::SendSyncTransactionActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1062 · function

```
void FConcertServerWorkspace::SendSyncTransactionActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents,const bool InLiveOnly) const
```

AST · строки 1062–1069

```
1064 Объявляет — TOptional<FConcertWorkspaceSyncActivityEvent> SyncEvent = SyncTransactionActivityEvent(InSyncActivityId, InNumRemainingSyncEvents, InLiveOnly);
1065 Если (SyncEvent)
1067   Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent.GetValue(), InTargetEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146824"></a>

## FConcertServerWorkspace::AddPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1071 · function

```
void FConcertServerWorkspace::AddPackageActivity(const FConcertSyncActivity & InPackageActivityBasePart,const FConcertPackageInfo & PackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

AST · строки 1071–1097

```
1073 Вызывает SCOPED_CONCERT_TRACE(FConcertServerWorkspace_AddPackageActivity)
1075 Объявляет — int64 ActivityId = 0;
1076 Объявляет — int64 EventId = 0;
1078 Если (LiveSession->GetSessionDatabase().AddPackageActivity(InPackageActivityBasePart, PackageInfo, InPackageDataStream, ActivityId, EventId))
1080   Вызывает PostActivityAdded(ActivityId)
1081   Объявляет — TOptional<FConcertWorkspaceSyncActivityEvent> SyncEvent = MakeSyncActivityEvent(ActivityId);
1082   Если (SyncEvent)
1084     Вызывает SyncCommandQueue->QueueCommand( LiveSyncEndpoints, [this,Event = MoveTemp(SyncEvent)](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) mutable { Event->NumRemainingSyncEvents = InSyncCommandContext.GetNumRemainingCommands(); SendSyncPackageActivityEvent(Event.GetValue(), InEndpointId); })
1093 Иначе
1095   Вызывает UE_LOGF(LogConcert, Error, "Failed to set package activity '%ls' on live session '%ls': %ls", *LexToString(ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146825"></a>

## FConcertServerWorkspace::AddPackageActivity::__anon9a7d04131502

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1087 · function

```
FConcertServerWorkspace::AddPackageActivity::__anon9a7d04131502(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 1087–1090

```
1086 Захват лямбды — [this,Event = MoveTemp(SyncEvent)]
1088 Записывает в Event->NumRemainingSyncEvents значение InSyncCommandContext.GetNumRemainingCommands()
1089 Вызывает SendSyncPackageActivityEvent(Event.GetValue(), InEndpointId)
```

<a id="sym-146826"></a>

## FConcertServerWorkspace::MakeSyncActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1099 · function

```
TOptional<FConcertWorkspaceSyncActivityEvent> FConcertServerWorkspace::MakeSyncActivityEvent(const int64 InSyncActivityId,bool bInHeadOnly) const
```

AST · строки 1099–1152

```
1101 Вызывает SCOPED_CONCERT_TRACE(FConcertServerWorkspace_MakeSyncActivityEvent)
1102 Объявляет — FConcertSyncPackageActivity SyncActivity;
1103 Если (LiveSession->GetSessionDatabase().GetActivity(InSyncActivityId, SyncActivity))
1105   Объявляет — bool bMetaDataOnly = false;
1107   Объявляет — FConcertSessionFilter SessionFilter;
1108   Записывает в SessionFilter.bOnlyLiveData значение bInHeadOnly
1109   Записывает в bMetaDataOnly значение !ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter(SyncActivity.EventId, SessionFilter, LiveSession->GetSessionDatabase())
1112   Если (!bMetaDataOnly)
1115     Объявляет — EConcertSessionResponseCode FillPackageEventResponseCode = EConcertSessionResponseCode::Success;
1116     Объявляет — auto FillPackageEventFn = [this, &SyncActivity, &FillPackageEventResponseCode](FConcertSyncPackageEventData& PackageEventSrc) { // May embed the package data directly or link it if its too big and file sharing is enabled. FillPackageEventResponseCode = FillPackageEvent(PackageEventSrc, SyncActivity.EventData); };
1122     Если (!LiveSession->GetSessionDatabase().GetPackageEvent(SyncActivity.EventId, FillPackageEventFn) || FillPackageEventResponseCode == EConcertSessionResponseCode::Failed)
1124       Вызывает UE_LOGF(LogConcert, Error, "Failed to get package event '%ls' from live session '%ls': %ls", *LexToString(SyncActivity.EventId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
1131   Иначе
1131     Если (!LiveSession->GetSessionDatabase().GetPackageEventMetaData(SyncActivity.EventId, SyncActivity.EventData.PackageRevision, SyncActivity.EventData.Package.Info))
1133       Вызывает UE_LOGF(LogConcert, Error, "Failed to get package event '%ls' from live session '%ls': %ls", *LexToString(SyncActivity.EventId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
1139   Объявляет — FConcertWorkspaceSyncActivityEvent SyncEvent;
1141   Вызывает SyncEvent.Activity.SetTypedPayload(SyncActivity,EConcertPayloadCompressionType::None)
1142   Возвращает MoveTemp(SyncEvent)
1144 Иначе
1146   Вызывает UE_LOGF(LogConcert, Error, "Failed to get package activity '%ls' from live session '%ls': %ls", *LexToString(InSyncActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
1151 Возвращает {}
```

<a id="sym-146827"></a>

## FConcertServerWorkspace::MakeSyncActivityEvent::__anon9a7d04131602

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1117 · function

```
FConcertServerWorkspace::MakeSyncActivityEvent::__anon9a7d04131602(FConcertSyncPackageEventData& PackageEventSrc)
```

Лямбда AST · строки 1117–1120

```
1116 Захват лямбды — [this, &SyncActivity, &FillPackageEventResponseCode]
1119 Записывает в FillPackageEventResponseCode значение FillPackageEvent(PackageEventSrc, SyncActivity.EventData)
```

<a id="sym-146828"></a>

## FConcertServerWorkspace::SendSyncPackageActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1154 · function

```
void FConcertServerWorkspace::SendSyncPackageActivityEvent(const FConcertWorkspaceSyncActivityEvent & SyncEvent,const FGuid & InTargetEndpointId) const
```

AST · строки 1154–1177

```
1156 Вызывает SCOPED_CONCERT_TRACE(FConcertServerWorkspace_SendSyncPackageActivityEvent)
1158 Если (UE::ConcertSyncCore::ConcertPackageEvents::OnLocalBeginSendPackage().IsBound())
1160   Объявляет — FConcertSyncPackageActivity PackageActivity;
1161   Вызывает SyncEvent.Activity.GetTypedPayload(PackageActivity)
1162   Объявляет — const FGuid TransmissionId = HashEndpointIdAndActivityId(InTargetEndpointId, PackageActivity.ActivityId);
1163   Объявляет — UE::ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams PreTransmitEvent{ { TransmissionId, PackageActivity.EventData.Package.Info, InTargetEndpointId } };
1165   Вызывает LiveSession->GetSessionDatabase().GetPackageEvent(PackageActivity.EventId, [&PreTransmitEvent](const FConcertSyncPackageEventData& Data) { PreTransmitEvent.PackageNumBytes = static_cast<uint64>(Data.PackageDataStream.DataSize); })
1170   Если (PackageActivity.EventData.Package.HasPackageData())
1172     Вызывает UE::ConcertSyncCore::ConcertPackageEvents::OnLocalBeginSendPackage().Broadcast(PreTransmitEvent)
1176 Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent, InTargetEndpointId, EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-146829"></a>

## FConcertServerWorkspace::SendSyncPackageActivityEvent::__anon9a7d04131702

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1166 · function

```
FConcertServerWorkspace::SendSyncPackageActivityEvent::__anon9a7d04131702(const FConcertSyncPackageEventData& Data)
```

Лямбда AST · строки 1166–1168

```
1165 Захват лямбды — [&PreTransmitEvent]
1167 Записывает в PreTransmitEvent.PackageNumBytes значение static_cast<uint64>(Data.PackageDataStream.DataSize)
```

<a id="sym-146830"></a>

## FConcertServerWorkspace::OnAddReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1179 · function

```
void FConcertServerWorkspace::OnAddReplicationActivity(const int64 ActivityId,const bool bSuccess)
```

AST · строки 1179–1193

```
1181 Если (bSuccess)
1183   Вызывает PostActivityAdded(ActivityId)
1184   Вызывает SyncCommandQueue->QueueCommand(LiveSyncEndpoints, [this, SyncActivityId = ActivityId](const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId) { SendSyncReplicationActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands()); })
1189 Иначе
1191   Вызывает UE_LOGF(LogConcert, Error, "Failed to set replication activity '%ls' on live session '%ls': %ls", *LexToString(ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146831"></a>

## FConcertServerWorkspace::OnAddReplicationActivity::__anon9a7d04131802

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1185 · function

```
FConcertServerWorkspace::OnAddReplicationActivity::__anon9a7d04131802(const FConcertServerSyncCommandQueue::FSyncCommandContext& InSyncCommandContext, const FGuid& InEndpointId)
```

Лямбда AST · строки 1185–1187

```
1184 Захват лямбды — [this, SyncActivityId = ActivityId]
1186 Вызывает SendSyncReplicationActivityEvent(InEndpointId, SyncActivityId, InSyncCommandContext.GetNumRemainingCommands())
```

<a id="sym-146832"></a>

## FConcertServerWorkspace::SendSyncReplicationActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1195 · function

```
void FConcertServerWorkspace::SendSyncReplicationActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents)
```

AST · строки 1195–1209

```
1197 Объявляет — FConcertSyncReplicationActivity SyncActivity;
1198 Если (LiveSession->GetSessionDatabase().GetReplicationActivity(InSyncActivityId, SyncActivity))
1200   Объявляет — FConcertWorkspaceSyncActivityEvent SyncEvent;
1201   Записывает в SyncEvent.NumRemainingSyncEvents значение InNumRemainingSyncEvents
1202   Вызывает SyncEvent.Activity.SetTypedPayload(SyncActivity)
1203   Вызывает LiveSession->GetSession().SendCustomEvent(SyncEvent, InTargetEndpointId, EConcertMessageFlags::ReliableOrdered)
1205 Иначе
1207   Вызывает UE_LOGF(LogConcert, Error, "Failed to get replication activity '%ls' from live session '%ls': %ls", *LexToString(InSyncActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-146833"></a>

## FConcertServerWorkspace::PostActivityAdded

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1211 · function

```
void FConcertServerWorkspace::PostActivityAdded(const int64 InActivityId)
```

AST · строки 1211–1230

```
1213 Объявляет — FConcertSyncActivity Activity;
1214 Если (LiveSession->GetSessionDatabase().GetActivity(InActivityId, Activity))
1216   Вызывает LiveSession->GetSessionDatabase().OnActivityProduced().Broadcast(Activity)
1218   Объявляет — FConcertSyncEndpointData EndpointData;
1219   Если (LiveSession->GetSessionDatabase().GetEndpoint(Activity.EndpointId, EndpointData))
1221     Объявляет — FStructOnScope ActivitySummary;
1222     Если (Activity.EventSummary.GetPayload(ActivitySummary))
1224       Вызывает check(ActivitySummary.GetStruct()->IsChildOf(FConcertSyncActivitySummary::StaticStruct()))
1225       Объявляет — const FConcertSyncActivitySummary* ActivitySummaryPtr = (FConcertSyncActivitySummary*)ActivitySummary.GetStructMemory();
1226       Вызывает UE_LOGF(LogConcert, Display, "Endpoint '%ls' produced activity '%ls': %ls", *Activity.EndpointId.ToString(), *LexToString(Activity.ActivityId), *ActivitySummaryPtr->ToDisplayText(FText::AsCultureInvariant(EndpointData.ClientInfo.DisplayName)).ToString())
```

<a id="sym-146834"></a>

## FConcertServerWorkspace::IsFileSharingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1232 · function

```
bool FConcertServerWorkspace::IsFileSharingEnabled() const
```

AST · строки 1232–1235

```
1234 Возвращает FileSharingService && FileSharingService->IsEnabled() && EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableFileSharing)
```

<a id="sym-146835"></a>

## FConcertServerWorkspace::CanExchangePackageDataAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1237 · function

```
bool FConcertServerWorkspace::CanExchangePackageDataAsByteArray(int64 PackageDataSize) const
```

AST · строки 1237–1245

```
1239 Если (IsFileSharingEnabled())
1241   Возвращает FConcertPackage::ShouldEmbedPackageDataAsByteArray(PackageDataSize)
1244 Возвращает FConcertPackage::CanEmbedPackageDataAsByteArray(PackageDataSize)
```

<a id="sym-146836"></a>

## FConcertServerWorkspace::FillPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1247 · function

```
EConcertSessionResponseCode FConcertServerWorkspace::FillPackageEvent(FConcertSyncPackageEventData & InPackageEvent,FConcertSyncPackageEvent & OutPackageEvent) const
```

AST · строки 1247–1275

```
1249 Вызывает SCOPED_CONCERT_TRACE(FConcertSaveWorkspace_FillPackageEvent)
1250 Объявляет — EConcertSessionResponseCode FillPackageEventResponseCode = EConcertSessionResponseCode::Success;
1253 Записывает в OutPackageEvent.PackageRevision значение InPackageEvent.MetaData.PackageRevision
1254 Записывает в OutPackageEvent.Package.Info значение InPackageEvent.MetaData.PackageInfo
1257 Если (CanExchangePackageDataAsByteArray(InPackageEvent.PackageDataStream.DataSize))
1260   Вызывает OutPackageEvent.Package.PackageData.Bytes.AddUninitialized(InPackageEvent.PackageDataStream.DataSize)
1261   Вызывает InPackageEvent.PackageDataStream.DataAr->Serialize(OutPackageEvent.Package.PackageData.Bytes.GetData(), InPackageEvent.PackageDataStream.DataSize)
1263 Иначе
1263   Если (IsFileSharingEnabled())
1266     Записывает в FillPackageEventResponseCode значение FileSharingService->Publish(*InPackageEvent.PackageDataStream.DataAr, InPackageEvent.PackageDataStream.DataSize, OutPackageEvent.Package.FileId) ? EConcertSessionResponseCode::Success : EConcertSessionResponseCode::Failed
1268   Иначе
1271     Записывает в FillPackageEventResponseCode значение EConcertSessionResponseCode::Failed
1274 Возвращает FillPackageEventResponseCode
```

<a id="sym-146837"></a>

## FConcertServerWorkspace::GetPackageDataStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.cpp, строка 1277 · function

```
TSharedPtr<FArchive> FConcertServerWorkspace::GetPackageDataStream(const FConcertPackage & Package)
```

AST · строки 1277–1289

```
1279 Если (!Package.FileId.IsEmpty() && ensure(FileSharingService))
1281   Возвращает FileSharingService->CreateReader(Package.FileId)
1283 Иначе
1283   Если (Package.PackageData.Bytes.Num() > 0)
1285     Возвращает MakeShared<FMemoryReader>(Package.PackageData.Bytes)
1288 Возвращает nullptr
```

<a id="sym-146838"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 33 · prototype

```
ENUM_CLASS_FLAGS(EConcertLockFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-146839"></a>

## FConcertServerWorkspace::FConcertServerWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 39 · prototype

```
FConcertServerWorkspace::FConcertServerWorkspace(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession,TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

[Разбор связанной реализации](symbols-0147.md#sym-146766)

<a id="sym-146840"></a>

## FConcertServerWorkspace::~FConcertServerWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 40 · prototype

```
FConcertServerWorkspace::~FConcertServerWorkspace()
```

[Разбор связанной реализации](symbols-0147.md#sym-146767)

<a id="sym-146841"></a>

## FConcertServerWorkspace::GetReplicationWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 43 · function

```
UE::ConcertSyncServer::Replication::IReplicationWorkspace & FConcertServerWorkspace::GetReplicationWorkspace()
```

Границы Ctags · строки 43–43

```
43 Возвращает ReplicationWorkspace
```

<a id="sym-146842"></a>

## FConcertServerWorkspace::HashEndpointIdAndActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 48 · prototype

```
FGuid FConcertServerWorkspace::HashEndpointIdAndActivityId(const FGuid & TargetEndpointId,FActivityID ActivityID)
```

[Разбор связанной реализации](symbols-0147.md#sym-146821)

Комментарий исходника

```
Creates an ID from the given data through an simple hash function. The ID only depends on the input, allowing us to reconstruct IDs later in time.
```

<a id="sym-146843"></a>

## FConcertServerWorkspace::SyncTransactionActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 58 · prototype

```
TOptional<FConcertWorkspaceSyncActivityEvent> FConcertServerWorkspace::SyncTransactionActivityEvent(const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents,const bool InLiveOnly=true) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146822)

Комментарий исходника

```
Get the sync event for a transaction activity in the session database.

@param InSyncActivityId			The ID of the activity to send the sync event for.
@param InNumRemainingSyncEvents	The number of items left in the sync queue.
@param InLiveOnly				True if the bulk of the transaction data should only be sent if this transaction is live.
Returns the transaction activity event for the given activity id.
```

<a id="sym-146844"></a>

## FConcertServerWorkspace::MakeSyncActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 67 · prototype

```
TOptional<FConcertWorkspaceSyncActivityEvent> FConcertServerWorkspace::MakeSyncActivityEvent(const int64 InSyncActivityId,const bool bInHeadOnly=true) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146826)

Комментарий исходника

```
Get the sync event for a package activity in the session database.

@param InSyncActivityId			The ID of the activity to send the sync event for.
@param InHeadOnly				True if we are only interested in the head revision
Returns the package activity event for the given activity id.
```

<a id="sym-146845"></a>

## FConcertServerWorkspace::BindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 70 · prototype

```
void FConcertServerWorkspace::BindSession(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146768)

Комментарий исходника

```
Bind the workspace to this session.
```

<a id="sym-146846"></a>

## FConcertServerWorkspace::UnbindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 73 · prototype

```
void FConcertServerWorkspace::UnbindSession()
```

[Разбор связанной реализации](symbols-0147.md#sym-146769)

Комментарий исходника

```
Unbind the workspace to its bound session.
```

<a id="sym-146847"></a>

## FConcertServerWorkspace::HandleTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 76 · prototype

```
void FConcertServerWorkspace::HandleTick(IConcertServerSession & InSession,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0147.md#sym-146770)

<a id="sym-146848"></a>

## FConcertServerWorkspace::HandleSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 79 · prototype

```
void FConcertServerWorkspace::HandleSessionClientChanged(IConcertServerSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

[Разбор связанной реализации](symbols-0147.md#sym-146772)

<a id="sym-146849"></a>

## FConcertServerWorkspace::HandleSessionAcknowledgementReceived

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 82 · prototype

```
void FConcertServerWorkspace::HandleSessionAcknowledgementReceived(const FConcertEndpointContext & LocalEndpoint,const FConcertEndpointContext & RemoteEndpoint,const TSharedRef<IConcertMessage> & AckedMessage,const FConcertMessageContext & MessageContext) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146774)

<a id="sym-146850"></a>

## FConcertServerWorkspace::HandleSyncRequestedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 85 · prototype

```
void FConcertServerWorkspace::HandleSyncRequestedEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncRequestedEvent & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146777)

<a id="sym-146851"></a>

## FConcertServerWorkspace::HandlePackageTransmissionStartEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 88 · prototype

```
void FConcertServerWorkspace::HandlePackageTransmissionStartEvent(const FConcertSessionContext & Context,const FConcertPackageTransmissionStartEvent & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146785)

<a id="sym-146852"></a>

## FConcertServerWorkspace::HandlePackageUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 91 · prototype

```
void FConcertServerWorkspace::HandlePackageUpdateEvent(const FConcertSessionContext & Context,const FConcertPackageUpdateEvent & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146786)

<a id="sym-146853"></a>

## FConcertServerWorkspace::HandleTransactionFinalizedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 94 · prototype

```
void FConcertServerWorkspace::HandleTransactionFinalizedEvent(const FConcertSessionContext & InEventContext,const FConcertTransactionFinalizedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146789)

<a id="sym-146854"></a>

## FConcertServerWorkspace::HandleTransactionSnapshotEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 97 · prototype

```
void FConcertServerWorkspace::HandleTransactionSnapshotEvent(const FConcertSessionContext & InEventContext,const FConcertTransactionSnapshotEvent & InEvent)
```

[Разбор связанной реализации](symbols-0147.md#sym-146791)

<a id="sym-146855"></a>

## FConcertServerWorkspace::HandlePlaySessionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 100 · prototype

```
void FConcertServerWorkspace::HandlePlaySessionEvent(const FConcertSessionContext & Context,const FConcertPlaySessionEvent & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146793)

<a id="sym-146856"></a>

## FConcertServerWorkspace::HandleSyncEventRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 103 · prototype

```
EConcertSessionResponseCode FConcertServerWorkspace::HandleSyncEventRequest(const FConcertSessionContext & Context,const FConcertSyncEventRequest & Request,FConcertSyncEventResponse & Response)
```

[Разбор связанной реализации](symbols-0147.md#sym-146795)

<a id="sym-146857"></a>

## FConcertServerWorkspace::HandleResourceLockRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 106 · prototype

```
EConcertSessionResponseCode FConcertServerWorkspace::HandleResourceLockRequest(const FConcertSessionContext & Context,const FConcertResourceLockRequest & Request,FConcertResourceLockResponse & Response)
```

[Разбор связанной реализации](symbols-0147.md#sym-146794)

<a id="sym-146858"></a>

## FConcertServerWorkspace::HandleIgnoredActivityStateChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 109 · prototype

```
void FConcertServerWorkspace::HandleIgnoredActivityStateChanged(const FConcertSessionContext & Context,const FConcertIgnoreActivityStateChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146776)

<a id="sym-146859"></a>

## FConcertServerWorkspace::HandleBeginPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 112 · prototype

```
void FConcertServerWorkspace::HandleBeginPlaySession(const FName InPlayPackageName,const FGuid & InEndpointId,bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0147.md#sym-146796)

Комментарий исходника

```
Invoked when the client corresponding to the specified endpoint begins to "Play" in a mode such as PIE or SIE.
```

<a id="sym-146860"></a>

## FConcertServerWorkspace::HandleEndPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 115 · prototype

```
void FConcertServerWorkspace::HandleEndPlaySession(const FName InPlayPackageName,const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146799)

Комментарий исходника

```
Invoked when the client corresponding to the specified endpoint exits a "Play" mode such as PIE or SIE.
```

<a id="sym-146861"></a>

## FConcertServerWorkspace::HandleSwitchPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 118 · prototype

```
void FConcertServerWorkspace::HandleSwitchPlaySession(const FName InPlayPackageName,const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146797)

Комментарий исходника

```
Invoked when the client corresponding to specified endpoint toggles between PIE and SIE play mode.
```

<a id="sym-146862"></a>

## FConcertServerWorkspace::HandleEndPlaySessions

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 121 · prototype

```
void FConcertServerWorkspace::HandleEndPlaySessions(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146801)

Комментарий исходника

```
Invoked when the cient corresponding to the specified endpoint exits a "Play" mode such as PIE or SIE.
```

<a id="sym-146863"></a>

## FConcertServerWorkspace::HandleServerLoggingEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 124 · prototype

```
void FConcertServerWorkspace::HandleServerLoggingEvent(const FConcertSessionContext & Context,const FConcertServerLogging & Event)
```

[Разбор связанной реализации](symbols-0147.md#sym-146771)

Комментарий исходника

```
A special event sent from the client to enable / disable additional logging on the server.
```

<a id="sym-146864"></a>

## FConcertServerWorkspace::FindPlaySession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 127 · prototype

```
FName FConcertServerWorkspace::FindPlaySession(const FGuid & InEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146802)

Комментарий исходника

```
Returns the package name being played (PIE/SIE) by the specified client endpoint if that endpoint is in such play mode, otherwise, returns an empty name.
```

<a id="sym-146865"></a>

## FConcertServerWorkspace::LockWorkspaceResource

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 134 · prototype

```
bool FConcertServerWorkspace::LockWorkspaceResource(const FName InResourceName,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags)
```

[Разбор связанной реализации](symbols-0147.md#sym-146804)

Комментарий исходника

```
Attempt to lock the given resource to the given endpoint.
@note Passing force will always assign the lock to the given endpoint, even if currently locked by another.
@return True if the resource was locked (or already locked by the given endpoint), false otherwise.
```

<a id="sym-146866"></a>

## FConcertServerWorkspace::LockWorkspaceResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 145 · prototype

```
bool FConcertServerWorkspace::LockWorkspaceResources(const TArray<FName> & InResourceNames,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags,TMap<FName,FGuid> * OutFailedRessources=nullptr)
```

[Разбор связанной реализации](symbols-0147.md#sym-146805)

Комментарий исходника

```
Attempt to lock a list of resources to the given endpoint.
@param InResourceNames The list of resource to lock
@param InLockEndpointId The client id trying to acquire the lock
@param InExplicit mark the lock as explicit
@param InForce steal locks if true
@param OutFailedResources Pointer to an array to gather resources on which acquiring the lock failed.
@return true if the lock was successfully acquired on all InResourceNames
```

<a id="sym-146867"></a>

## FConcertServerWorkspace::UnlockWorkspaceResource

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 152 · prototype

```
bool FConcertServerWorkspace::UnlockWorkspaceResource(const FName InResourceName,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags)
```

[Разбор связанной реализации](symbols-0147.md#sym-146806)

Комментарий исходника

```
Attempt to unlock the given resource from the given endpoint.
@note Passing force will always clear, even if currently locked by another endpoint.
@return True if the resource was unlocked, false otherwise.
```

<a id="sym-146868"></a>

## FConcertServerWorkspace::UnlockWorkspaceResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 163 · prototype

```
bool FConcertServerWorkspace::UnlockWorkspaceResources(const TArray<FName> & InResourceNames,const FGuid & InLockEndpointId,EConcertLockFlags InLockFlags,TMap<FName,FGuid> * OutFailedRessources=nullptr)
```

[Разбор связанной реализации](symbols-0147.md#sym-146807)

Комментарий исходника

```
Attempt to unlock a list of resources from the given endpoint.
@param InResourceNames The list of resource to unlock
@param InLockEndpointId The client id trying to releasing the lock
@param InExplicit mark the unlock as explicit, implicit unlock won't unlock explicit lock
@param InForce release locks even of not owned if true
@param OutFailedResources Pointer to an array to gather resources on which releasing the lock failed.
@return true if the lock was successfully released on all InResourceNames
```

<a id="sym-146869"></a>

## FConcertServerWorkspace::UnlockAllWorkspaceResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 169 · prototype

```
void FConcertServerWorkspace::UnlockAllWorkspaceResources(const FGuid & InLockEndpointId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146808)

Комментарий исходника

```
Unlock all resource locks held by a client.
@param InLockEndpointId the client endpoint id releasing the lock on resources.
```

<a id="sym-146870"></a>

## FConcertServerWorkspace::IsWorkspaceResourceLocked

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 174 · prototype

```
bool FConcertServerWorkspace::IsWorkspaceResourceLocked(const FName InResourceName,const FGuid & InLockEndpointId) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146809)

Комментарий исходника

```
Check to see if the given resource is locked by the given endpoint.
```

<a id="sym-146871"></a>

## FConcertServerWorkspace::SetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 182 · prototype

```
void FConcertServerWorkspace::SetEndpoint(const FGuid & InEndpointId,const FConcertSyncEndpointData & InEndpointData)
```

[Разбор связанной реализации](symbols-0147.md#sym-146810)

Комментарий исходника

```
Set an endpoint in the session database, creating or replacing it, and sync the result back to all clients.

@param InEndpointId				The ID of the endpoint to set.
@param InEndpointData			The endpoint data to set.
```

<a id="sym-146872"></a>

## FConcertServerWorkspace::SendSyncEndpointEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 191 · prototype

```
void FConcertServerWorkspace::SendSyncEndpointEvent(const FGuid & InTargetEndpointId,const FGuid & InSyncEndpointId,const int32 InNumRemainingSyncEvents) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146812)

Комментарий исходника

```
Send a sync event for an endpoint in the session database.

@param InTargetEndpointId		The ID of the endpoint to send the sync event to.
@param InSyncEndpointId			The ID of the endpoint to send the sync event for.
@param InNumRemainingSyncEvents	The number of items left in the sync queue.
```

<a id="sym-146873"></a>

## FConcertServerWorkspace::AddConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 199 · prototype

```
void FConcertServerWorkspace::AddConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity)
```

[Разбор связанной реализации](symbols-0147.md#sym-146813)

Комментарий исходника

```
Add a new connection activity to the session database, assigning it both an activity and connection event ID, and sync the result back to all clients.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InConnectionActivity		The connection activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
```

<a id="sym-146874"></a>

## FConcertServerWorkspace::SendSyncConnectionActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 208 · prototype

```
void FConcertServerWorkspace::SendSyncConnectionActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146815)

Комментарий исходника

```
Send a sync event for a connection activity in the session database.

@param InTargetEndpointId		The ID of the endpoint to send the sync event to.
@param InSyncActivityId			The ID of the activity to send the sync event for.
@param InNumRemainingSyncEvents	The number of items left in the sync queue.
```

<a id="sym-146875"></a>

## FConcertServerWorkspace::AddLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 216 · prototype

```
void FConcertServerWorkspace::AddLockActivity(const FConcertSyncLockActivity & InLockActivity)
```

[Разбор связанной реализации](symbols-0147.md#sym-146816)

Комментарий исходника

```
Add a new lock activity to the session database, assigning it both an activity and lock event ID, and sync the result back to all clients.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InLockActivity			The lock activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
```

<a id="sym-146876"></a>

## FConcertServerWorkspace::SendSyncLockActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 225 · prototype

```
void FConcertServerWorkspace::SendSyncLockActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146818)

Комментарий исходника

```
Send a sync event for a lock activity in the session database.

@param InTargetEndpointId		The ID of the endpoint to send the sync event to.
@param InSyncActivityId			The ID of the activity to send the sync event for.
@param InNumRemainingSyncEvents	The number of items left in the sync queue.
```

<a id="sym-146877"></a>

## FConcertServerWorkspace::AddTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 233 · prototype

```
void FConcertServerWorkspace::AddTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity)
```

[Разбор связанной реализации](symbols-0147.md#sym-146819)

Комментарий исходника

```
Add a new transaction activity to the session database, assigning it both an activity and transaction event ID, and sync the result back to all clients.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InTransactionActivity		The transaction activity to add (the ActivityId, EventTime, EventType, and EventId members are ignored).
```

<a id="sym-146878"></a>

## FConcertServerWorkspace::SendSyncTransactionActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 243 · prototype

```
void FConcertServerWorkspace::SendSyncTransactionActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents,const bool InLiveOnly=true) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146823)

Комментарий исходника

```
Send a sync event for a transaction activity in the session database.

@param InTargetEndpointId		The ID of the endpoint to send the sync event to.
@param InSyncActivityId			The ID of the activity to send the sync event for.
@param InNumRemainingSyncEvents	The number of items left in the sync queue.
@param InLiveOnly				True if the bulk of the transaction data should only be sent if this transaction is live.
```

<a id="sym-146879"></a>

## FConcertServerWorkspace::AddPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 251 · prototype

```
void FConcertServerWorkspace::AddPackageActivity(const FConcertSyncActivity & InPackageActivityBasePart,const FConcertPackageInfo & PackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

[Разбор связанной реализации](symbols-0147.md#sym-146824)

Комментарий исходника

```
Add a new package activity to the session database, assigning it both an activity and package event ID, and sync the result back to all clients.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InPackageActivity			The package activity to add (the ActivityId, EventTime, EventType, EventId, and PackageRevision members are ignored).
```

<a id="sym-146880"></a>

## FConcertServerWorkspace::SendSyncPackageActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 259 · prototype

```
void FConcertServerWorkspace::SendSyncPackageActivityEvent(const FConcertWorkspaceSyncActivityEvent & SyncEvent,const FGuid & InTargetEndpointId) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146828)

Комментарий исходника

```
Send a sync event for a package activity in the session database.

@param SyncEvent				The ID of the endpoint to send the sync event to.
@param InSyncActivityId		The ID of the activity to send the sync event for.
```

<a id="sym-146881"></a>

## FConcertServerWorkspace::OnAddReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 268 · prototype

```
void FConcertServerWorkspace::OnAddReplicationActivity(const int64 ActivityId,const bool bSuccess)
```

[Разбор связанной реализации](symbols-0147.md#sym-146830)

Комментарий исходника

```
Called when the replication workspace attempted to add a FConcertSyncReplicationActivity to the database.
This syncs the result back to all clients.

@param ActivityId	The identifier of the activity that was attempted to be added
@param bSuccess		Whether the activity was actually added to the database (i.e. false means the attempt failed).
```

<a id="sym-146882"></a>

## FConcertServerWorkspace::SendSyncReplicationActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 277 · prototype

```
void FConcertServerWorkspace::SendSyncReplicationActivityEvent(const FGuid & InTargetEndpointId,const int64 InSyncActivityId,const int32 InNumRemainingSyncEvents)
```

[Разбор связанной реализации](symbols-0147.md#sym-146832)

Комментарий исходника

```
Send a sync event for a replication activity in the session database.

@param InTargetEndpointId		The ID of the endpoint to send the sync event to.
@param InSyncActivityId			The ID of the activity to send the sync event for.
@param InNumRemainingSyncEvents	The number of items left in the sync queue.
```

<a id="sym-146883"></a>

## FConcertServerWorkspace::PostActivityAdded

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 284 · prototype

```
void FConcertServerWorkspace::PostActivityAdded(const int64 InActivityId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146833)

Комментарий исходника

```
Called after any activity is added to the session database.

@param InActivityId				The ID of the activity that was added.
```

<a id="sym-146884"></a>

## FConcertServerWorkspace::ShouldIgnoreClientActivityOnRestore

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 291 · function

```
bool FConcertServerWorkspace::ShouldIgnoreClientActivityOnRestore(const FGuid & ClientEndpoint) const
```

Возвращает результат IgnoredActivityClients.Contains с аргументами ClientEndpoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает IgnoredActivityClients.Contains(ClientEndpoint)
```

<a id="sym-146885"></a>

## FConcertServerWorkspace::CanExchangePackageDataAsByteArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 298 · prototype

```
bool FConcertServerWorkspace::CanExchangePackageDataAsByteArray(int64 PackageDataSize) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146835)

Комментарий исходника

```
Returns true if the package data is small enough to be exchanged using a single TArray<> data structure. If the package data is
too big according to a configuration (or a hard limit) the package data will be exchanged through other means like file stream
or file sharing.
```

<a id="sym-146886"></a>

## FConcertServerWorkspace::IsFileSharingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 301 · prototype

```
bool FConcertServerWorkspace::IsFileSharingEnabled() const
```

[Разбор связанной реализации](symbols-0147.md#sym-146834)

Комментарий исходника

```
Returns true if the file sharing service is enabled.
```

<a id="sym-146887"></a>

## FConcertServerWorkspace::FillPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 306 · prototype

```
EConcertSessionResponseCode FConcertServerWorkspace::FillPackageEvent(FConcertSyncPackageEventData & InPackageEventSrc,FConcertSyncPackageEvent & OutPackageEvent) const
```

[Разбор связанной реализации](symbols-0147.md#sym-146836)

Комментарий исходника

```
Write all package event fields from the event and decide if the package data should be directly embedded in the event or linked to a shared file.
```

<a id="sym-146888"></a>

## FConcertServerWorkspace::GetPackageDataStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 311 · prototype

```
TSharedPtr<FArchive> FConcertServerWorkspace::GetPackageDataStream(const FConcertPackage & Package)
```

[Разбор связанной реализации](symbols-0147.md#sym-146837)

Комментарий исходника

```
Open a stream on the package data, depending if the package data was directly embedded in the object (in memory) or linked as a shared file.
```

<a id="sym-146889"></a>

## FConcertServerWorkspace::FPlaySessionInfo::operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertServerWorkspace.h, строка 330 · function

```
bool FConcertServerWorkspace::FPlaySessionInfo::operator ==(const FPlaySessionInfo & Other) const
```

AST · строки 330–330

```
330 Возвращает EndpointId == Other.EndpointId && bIsSimulating == Other.bIsSimulating
```

<a id="sym-146890"></a>

## ConcertSyncServerUtils::GetSessionCreationTime

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 31 · function

```
FDateTime ConcertSyncServerUtils::GetSessionCreationTime(const FString & InSessionRoot)
```

AST · строки 31–38

```
33 Объявляет — IFileManager& FileManager = IFileManager::Get();
35 Объявляет — FFileStatData FileStatData = FileManager.GetStatData(*InSessionRoot);
36 Вызывает check(FileStatData.bIsValid && FileStatData.CreationTime != FDateTime::MinValue())
37 Возвращает FileStatData.CreationTime
```

<a id="sym-146891"></a>

## ConcertSyncServerUtils::WriteSessionInfoToDirectory

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 41 · function

```
bool ConcertSyncServerUtils::WriteSessionInfoToDirectory(const FString & InPath,const FConcertSessionInfo & InSessionInfo)
```

AST · строки 41–57

```
43 Объявляет — const FString SessionInfoPathname = InPath / SessionInfoFilename;
45 Объявляет — TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*SessionInfoPathname));
46 Если (FileWriter)
48   Объявляет — FJsonStructSerializerBackend Backend(*FileWriter, EStructSerializerBackendFlags::Default);
50   Вызывает FStructSerializer::Serialize(InSessionInfo, Backend)
52   Вызывает FileWriter->Close()
53   Возвращает !FileWriter->IsError()
56 Возвращает false
```

<a id="sym-146892"></a>

## ConcertSyncServerUtils::ReadSessionInfoFromDirectory

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 60 · function

```
bool ConcertSyncServerUtils::ReadSessionInfoFromDirectory(const FString & InPath,FConcertSessionInfo & OutSessionInfo)
```

AST · строки 60–76

```
62 Объявляет — const FString SessionInfoPathname = InPath / SessionInfoFilename;
64 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*SessionInfoPathname));
65 Если (FileReader)
67   Объявляет — FJsonStructDeserializerBackend Backend(*FileReader);
69   Вызывает FStructDeserializer::Deserialize(OutSessionInfo, Backend)
71   Вызывает FileReader->Close()
72   Возвращает !FileReader->IsError()
75 Возвращает false
```

<a id="sym-146893"></a>

## ConcertSyncServerUtils::MigrateSessionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 78 · function

```
bool ConcertSyncServerUtils::MigrateSessionData(const FConcertSyncSessionDatabase & InSourceDatabase,const FString & InDestSessionPath,const FConcertSessionFilter & InDestSessionFilter)
```

AST · строки 78–244

```
80 Вызывает check(InSourceDatabase.IsValid())
82 Объявляет — FConcertSyncSessionDatabase DestDatabase;
83 Если (!DestDatabase.Open(InDestSessionPath))
85   Возвращает false
88 Объявляет — bool bResult = true;
89 Операция — #define MIGRATE_SET_ERROR_RESULT_AND_RETURN(MSG, ...) \ UE_LOG(LogConcert, Error, TEXT(MSG), __VA_ARGS__); \ bResult = false; \ return false
94 Обновляет bResult операцией &= с InSourceDatabase.EnumerateEndpoints([&bResult, &DestDatabase](FConcertSyncEndpointIdAndData&& InEndpointData) { if (!DestDatabase.SetEndpoint(InEndpointData.EndpointId, InEndpointData.EndpointData)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set endpoint '%s' on database at '%s': %s", *InEndpointData.EndpointId.ToString(), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } return true; })
103 Если (bResult)
105   Обновляет bResult операцией &= с InSourceDatabase.EnumerateActivityIdsAndEventTypes([&bResult, &InSourceDatabase, &InDestSessionFilter, &DestDatabase](const int64 InActivityId, const EConcertSyncActivityEventType InEventType) { if (!InDestSessionFilter.ActivityIdPassesFilter(InActivityId)) { return true; } static_assert(static_cast<int32>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, update this switch"); switch (InEventType) { case EConcertSyncActivityEventType::Connection: { FConcertSyncConnectionActivity ConnectionActivity; if (!InSourceDatabase.GetConnectionActivity(InActivityId, ConnectionActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get connection activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } if (InDestSessionFilter.bIncludeIgnoredActivities || !ConnectionActivity.bIgnored) { if (!DestDatabase.SetConnectionActivity(ConnectionActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set connection activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } } } break; case EConcertSyncActivityEventType::Lock: { FConcertSyncLockActivity LockActivity; if (!InSourceDatabase.GetLockActivity(InActivityId, LockActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get lock activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } if (InDestSessionFilter.bIncludeIgnoredActivities || !LockActivity.bIgnored) { if (!DestDatabase.SetLockActivity(LockActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set lock activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } } } break; case EConcertSyncActivityEventType::Transaction: { FConcertSyncTransactionActivity TransactionActivity; if (!InSourceDatabase.GetActivity(InActivityId, TransactionActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get transaction activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } if ((InDestSessionFilter.bIncludeIgnoredActivities || !TransactionActivity.bIgnored) && ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter(TransactionActivity.EventId, InDestSessionFilter, InSourceDatabase)) { if (!InSourceDatabase.GetTransactionEvent(TransactionActivity.EventId, TransactionActivity.EventData, InDestSessionFilter.bMetaDataOnly)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get transaction event '%s' from database at '%s': %s", *LexToString(TransactionActivity.EventId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } if (!DestDatabase.SetTransactionActivity(TransactionActivity, InDestSessionFilter.bMetaDataOnly)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set transaction activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } } } break; case EConcertSyncActivityEventType::Package: { FConcertSyncActivity PackageActivityBasePart; if (!InSourceDatabase.GetActivity(InActivityId, PackageActivityBasePart)) // This only fill up the part that is common to all activities. { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get package activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } if ((InDestSessionFilter.bIncludeIgnoredActivities || !PackageActivityBasePart.bIgnored) && ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter(PackageActivityBasePart.EventId, InDestSessionFilter, InSourceDatabase)) { if (InDestSessionFilter.bMetaDataOnly) { FConcertSyncPackageEventData PackageActivityEventPart; if (!InSourceDatabase.GetPackageEventMetaData(PackageActivityBasePart.EventId, PackageActivityEventPart.MetaData.PackageRevision, PackageActivityEventPart.MetaData.PackageInfo)) { check(PackageActivityEventPart.PackageDataStream.DataAr == nullptr); MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get package event '%s' from database at '%s': %s", *LexToString(PackageActivityBasePart.EventId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } // Merge the base part with the event part to reconstruct the package activity. if (!DestDatabase.SetPackageActivity(PackageActivityBasePart, PackageActivityEventPart, InDestSessionFilter.bMetaDataOnly)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set package activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } } else { // Pull the package event required to fill the package specific part of the activity. bool bSuccess = InSourceDatabase.GetPackageEvent(PackageActivityBasePart.EventId, [&DestDatabase, &PackageActivityBasePart, &InDestSessionFilter, InActivityId](FConcertSyncPackageEventData& PackageActivityEventPart) { // Merge the common activity part with the package event to reconstruct and migrate a package activity. if (!DestDatabase.SetPackageActivity(PackageActivityBasePart, PackageActivityEventPart, InDestSessionFilter.bMetaDataOnly)) { UE_LOGF(LogConcert, Error, "Failed to set package activity '%ls' on database at '%ls': %ls", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } }); if (!bSuccess) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get package event '%s' from database at '%s': %s", *LexToString(PackageActivityBasePart.EventId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } } } } break; case EConcertSyncActivityEventType::Replication: { FConcertSyncReplicationActivity ReplicationActivity; if (!InSourceDatabase.GetReplicationActivity(InActivityId, ReplicationActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get replication activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError()); } if (InDestSessionFilter.bIncludeIgnoredActivities || !ReplicationActivity.bIgnored) { if (!DestDatabase.SetReplicationActivity(ReplicationActivity)) { MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set replication activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } } } break; default: checkf(false, TEXT("Unhandled EConcertSyncActivityEventType when migrating session database")); break; } return true; })
240 Вызывает DestDatabase.Close()
242 Операция — #undef MIGRATE_SET_ERROR_RESULT_AND_RETURN
243 Возвращает bResult
```

<a id="sym-146894"></a>

## ConcertSyncServerUtils::MigrateSessionData::__anondd6c71e10102

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 95 · function

```
ConcertSyncServerUtils::MigrateSessionData::__anondd6c71e10102(FConcertSyncEndpointIdAndData&& InEndpointData)
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [&bResult, &DestDatabase]
96 Если (!DestDatabase.SetEndpoint(InEndpointData.EndpointId, InEndpointData.EndpointData))
98   Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set endpoint '%s' on database at '%s': %s", *InEndpointData.EndpointId.ToString(), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
100 Возвращает true
```

<a id="sym-146895"></a>

## ConcertSyncServerUtils::MigrateSessionData::__anondd6c71e10202

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 106 · function

```
ConcertSyncServerUtils::MigrateSessionData::__anondd6c71e10202(const int64 InActivityId, const EConcertSyncActivityEventType InEventType)
```

Лямбда AST · строки 106–237

```
105 Захват лямбды — [&bResult, &InSourceDatabase, &InDestSessionFilter, &DestDatabase]
107 Если (!InDestSessionFilter.ActivityIdPassesFilter(InActivityId))
109   Возвращает true
112 Операция — static_assert(static_cast<int32>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, update this switch");
113 Выбор ветви — switch (InEventType)
115   Ветка EConcertSyncActivityEventType::Connection
117     Объявляет — FConcertSyncConnectionActivity ConnectionActivity;
118     Если (!InSourceDatabase.GetConnectionActivity(InActivityId, ConnectionActivity))
120       Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get connection activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
122     Если (InDestSessionFilter.bIncludeIgnoredActivities || !ConnectionActivity.bIgnored)
124       Если (!DestDatabase.SetConnectionActivity(ConnectionActivity))
126         Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set connection activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EConcertSyncActivityEventType::Lock
134     Объявляет — FConcertSyncLockActivity LockActivity;
135     Если (!InSourceDatabase.GetLockActivity(InActivityId, LockActivity))
137       Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get lock activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
139     Если (InDestSessionFilter.bIncludeIgnoredActivities || !LockActivity.bIgnored)
141       Если (!DestDatabase.SetLockActivity(LockActivity))
143         Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set lock activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
147     Выходит из ближайшего цикла или switch — break;
149   Ветка EConcertSyncActivityEventType::Transaction
151     Объявляет — FConcertSyncTransactionActivity TransactionActivity;
152     Если (!InSourceDatabase.GetActivity(InActivityId, TransactionActivity))
154       Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get transaction activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
156     Если ((InDestSessionFilter.bIncludeIgnoredActivities || !TransactionActivity.bIgnored) && ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter(TransactionActivity.EventId, InDestSessionFilter, InSourceDatabase))
158       Если (!InSourceDatabase.GetTransactionEvent(TransactionActivity.EventId, TransactionActivity.EventData, InDestSessionFilter.bMetaDataOnly))
160         Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get transaction event '%s' from database at '%s': %s", *LexToString(TransactionActivity.EventId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
162       Если (!DestDatabase.SetTransactionActivity(TransactionActivity, InDestSessionFilter.bMetaDataOnly))
164         Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set transaction activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
168     Выходит из ближайшего цикла или switch — break;
170   Ветка EConcertSyncActivityEventType::Package
172     Объявляет — FConcertSyncActivity PackageActivityBasePart;
173     Если (!InSourceDatabase.GetActivity(InActivityId, PackageActivityBasePart))
175       Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get package activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
177     Если ((InDestSessionFilter.bIncludeIgnoredActivities || !PackageActivityBasePart.bIgnored) && ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter(PackageActivityBasePart.EventId, InDestSessionFilter, InSourceDatabase))
179       Если (InDestSessionFilter.bMetaDataOnly)
181         Объявляет — FConcertSyncPackageEventData PackageActivityEventPart;
182         Если (!InSourceDatabase.GetPackageEventMetaData(PackageActivityBasePart.EventId, PackageActivityEventPart.MetaData.PackageRevision, PackageActivityEventPart.MetaData.PackageInfo))
184           Вызывает check(PackageActivityEventPart.PackageDataStream.DataAr == nullptr)
185           Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get package event '%s' from database at '%s': %s", *LexToString(PackageActivityBasePart.EventId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
188         Если (!DestDatabase.SetPackageActivity(PackageActivityBasePart, PackageActivityEventPart, InDestSessionFilter.bMetaDataOnly))
190           Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set package activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
193       Иначе
196         Объявляет — bool bSuccess = InSourceDatabase.GetPackageEvent(PackageActivityBasePart.EventId, [&DestDatabase, &PackageActivityBasePart, &InDestSessionFilter, InActivityId](FConcertSyncPackageEventData& PackageActivityEventPart) { // Merge the common activity part with the package event to reconstruct and migrate a package activity. if (!DestDatabase.SetPackageActivity(PackageActivityBasePart, PackageActivityEventPart, InDestSessionFilter.bMetaDataOnly)) { UE_LOGF(LogConcert, Error, "Failed to set package activity '%ls' on database at '%ls': %ls", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError()); } });
205         Если (!bSuccess)
207           Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get package event '%s' from database at '%s': %s", *LexToString(PackageActivityBasePart.EventId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EConcertSyncActivityEventType::Replication
216     Объявляет — FConcertSyncReplicationActivity ReplicationActivity;
217     Если (!InSourceDatabase.GetReplicationActivity(InActivityId, ReplicationActivity))
219       Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to get replication activity '%s' from database at '%s': %s", *LexToString(InActivityId), *InSourceDatabase.GetFilename(), *InSourceDatabase.GetLastError())
221     Если (InDestSessionFilter.bIncludeIgnoredActivities || !ReplicationActivity.bIgnored)
223       Если (!DestDatabase.SetReplicationActivity(ReplicationActivity))
225         Вызывает MIGRATE_SET_ERROR_RESULT_AND_RETURN("Failed to set replication activity '%s' on database at '%s': %s", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
229     Выходит из ближайшего цикла или switch — break;
231   Ветка default
232     Вызывает checkf(false, TEXT("Unhandled EConcertSyncActivityEventType when migrating session database"))
233     Выходит из ближайшего цикла или switch — break;
236 Возвращает true
```

<a id="sym-146896"></a>

## ConcertSyncServerUtils::MigrateSessionData::__anondd6c71e10202::__anondd6c71e10302

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 197 · function

```
ConcertSyncServerUtils::MigrateSessionData::__anondd6c71e10202::__anondd6c71e10302(FConcertSyncPackageEventData& PackageActivityEventPart)
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — [&DestDatabase, &PackageActivityBasePart, &InDestSessionFilter, InActivityId]
199 Если (!DestDatabase.SetPackageActivity(PackageActivityBasePart, PackageActivityEventPart, InDestSessionFilter.bMetaDataOnly))
201   Вызывает UE_LOGF(LogConcert, Error, "Failed to set package activity '%ls' on database at '%ls': %ls", *LexToString(InActivityId), *DestDatabase.GetFilename(), *DestDatabase.GetLastError())
```

<a id="sym-146897"></a>

## FConcertSyncServer::FConcertSyncServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 248 · function

```
FConcertSyncServer::FConcertSyncServer(const FString & InRole,const FConcertSessionFilter & InAutoArchiveSessionFilter)
```

AST · строки 248–259

```
249 Инициализирует — : ConcertServer(IConcertServerModule::Get().CreateServer(InRole, InAutoArchiveSessionFilter, this)) , SessionFlags(EConcertSyncSessionFlags::None) , LogReplicationStreamsConsoleCommand( TEXT("Replication.LogStreams"), TEXT("Logs the streams registered by all clients"), FConsoleCommandDelegate::CreateRaw(this, &FConcertSyncServer::LogReplicationStreams)) , LogReplicationAuthorityConsoleCommand( TEXT("Replication.LogAutority"), TEXT("Logs the authority of the clients"), FConsoleCommandDelegate::CreateRaw(this, &FConcertSyncServer::LogReplicationAuthority))
259 Пустое тело функции.
```

<a id="sym-146898"></a>

## FConcertSyncServer::~FConcertSyncServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 261 · function

```
FConcertSyncServer::~FConcertSyncServer()
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-146899"></a>

## FConcertSyncServer::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 265 · function

```
void FConcertSyncServer::Startup(const UConcertServerConfig * InServerConfig,const EConcertSyncSessionFlags InSessionFlags)
```

AST · строки 265–273

```
267 Вызывает SCOPED_CONCERT_TRACE(ConcertServer_Startup)
268 Записывает в SessionFlags значение InSessionFlags
271 Вызывает ConcertServer->Configure(InServerConfig)
272 Вызывает ConcertServer->Startup()
```

<a id="sym-146900"></a>

## FConcertSyncServer::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 275 · function

```
void FConcertSyncServer::Shutdown()
```

Передаёт управление ConcertServer->Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает ConcertServer->Shutdown()
```

<a id="sym-146901"></a>

## FConcertSyncServer::GetConcertServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 280 · function

```
IConcertServerRef FConcertSyncServer::GetConcertServer() const
```

AST · строки 280–283

```
282 Возвращает ConcertServer
```

<a id="sym-146902"></a>

## FConcertSyncServer::SetFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 285 · function

```
void FConcertSyncServer::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

AST · строки 285–288

```
287 Вызывает ConcertServer->SetFileSharingService(MoveTemp(InFileSharingService))
```

<a id="sym-146903"></a>

## FConcertSyncServer::GetLiveSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 290 · function

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FConcertSyncServer::GetLiveSessionDatabase(const FGuid & SessionId)
```

AST · строки 290–297

```
292 Если (const TSharedPtr<FConcertSyncServerLiveSession>* Session = LiveSessions.Find(SessionId))
294   Возвращает { &Session->Get()->GetSessionDatabase() }
296 Возвращает {}
```

<a id="sym-146904"></a>

## FConcertSyncServer::GetArchivedSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 299 · function

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FConcertSyncServer::GetArchivedSessionDatabase(const FGuid & SessionId)
```

AST · строки 299–306

```
301 Если (const TSharedPtr<FConcertSyncServerArchivedSession>* Session = ArchivedSessions.Find(SessionId))
303   Возвращает { &Session->Get()->GetSessionDatabase() }
305 Возвращает {}
```

<a id="sym-146905"></a>

## FConcertSyncServer::GetSessionsFromPathImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 308 · function

```
void FConcertSyncServer::GetSessionsFromPathImpl(const IConcertServer & InServer,const FString & InPath,TArray<FConcertSessionInfo> & OutSessionInfos,TArray<FDateTime> * OutSessionCreationTimes)
```

AST · строки 308–335

```
310 Вызывает IFileManager::Get().IterateDirectory(*InPath, [&OutSessionInfos, &OutSessionCreationTimes](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { const FString SessionRoot = FilenameOrDirectory; FConcertSessionInfo SessionInfo; if (ConcertSyncServerUtils::ReadSessionInfoFromDirectory(SessionRoot, SessionInfo)) { const FString SessionFolderName = FPaths::GetBaseFilename(SessionRoot); // The folder name must be a valid GUID and match the session ID FGuid SessionFolderGuid; if (FGuid::Parse(SessionFolderName, SessionFolderGuid) && SessionFolderGuid == SessionInfo.SessionId) { OutSessionInfos.Add(MoveTemp(SessionInfo)); if (OutSessionCreationTimes) { OutSessionCreationTimes->Add(ConcertSyncServerUtils::GetSessionCreationTime(SessionRoot)); } } } } return true; })
```

<a id="sym-146906"></a>

## FConcertSyncServer::GetSessionsFromPathImpl::__anondd6c71e10402

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 311 · function

```
bool FConcertSyncServer::GetSessionsFromPathImpl::__anondd6c71e10402(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 311–334

```
310 Захват лямбды — [&OutSessionInfos, &OutSessionCreationTimes]
312 Если (bIsDirectory)
314   Объявляет — const FString SessionRoot = FilenameOrDirectory;
316   Объявляет — FConcertSessionInfo SessionInfo;
317   Если (ConcertSyncServerUtils::ReadSessionInfoFromDirectory(SessionRoot, SessionInfo))
319     Объявляет — const FString SessionFolderName = FPaths::GetBaseFilename(SessionRoot);
322     Объявляет — FGuid SessionFolderGuid;
323     Если (FGuid::Parse(SessionFolderName, SessionFolderGuid) && SessionFolderGuid == SessionInfo.SessionId)
325       Вызывает OutSessionInfos.Add(MoveTemp(SessionInfo))
326       Если (OutSessionCreationTimes)
328         Вызывает OutSessionCreationTimes->Add(ConcertSyncServerUtils::GetSessionCreationTime(SessionRoot))
333 Возвращает true
```

<a id="sym-146907"></a>

## FConcertSyncServer::OnLiveSessionCreatedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 337 · function

```
bool FConcertSyncServer::OnLiveSessionCreatedImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InSession,const FInternalLiveSessionCreationParams & AdditionalParams)
```

AST · строки 337–341

```
339 Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(InSession->GetSessionWorkingDirectory(), InSession->GetSessionInfo())
340 Возвращает CreateLiveSession(InSession, AdditionalParams)
```

<a id="sym-146908"></a>

## FConcertSyncServer::OnLiveSessionDestroyedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 343 · function

```
void FConcertSyncServer::OnLiveSessionDestroyedImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InSession)
```

Передаёт управление DestroyLiveSession с аргументами InSession. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает DestroyLiveSession(InSession)
```

<a id="sym-146909"></a>

## FConcertSyncServer::OnArchivedSessionCreatedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 348 · function

```
bool FConcertSyncServer::OnArchivedSessionCreatedImpl(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

AST · строки 348–352

```
350 Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(InArchivedSessionRoot, InArchivedSessionInfo)
351 Возвращает CreateArchivedSession(InArchivedSessionRoot, InArchivedSessionInfo)
```

<a id="sym-146910"></a>

## FConcertSyncServer::OnArchivedSessionDestroyedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 354 · function

```
void FConcertSyncServer::OnArchivedSessionDestroyedImpl(const IConcertServer & InServer,const FGuid & InArchivedSessionId)
```

Передаёт управление DestroyArchivedSession с аргументами InArchivedSessionId. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает DestroyArchivedSession(InArchivedSessionId)
```

<a id="sym-146911"></a>

## FConcertSyncServer::ArchiveSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 359 · function

```
bool FConcertSyncServer::ArchiveSessionImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 359–363

```
361 Вызывает SCOPED_CONCERT_TRACE(ConcertServer_ArchiveSession)
362 Возвращает CopySessionImpl(InServer, InLiveSession, InArchivedSessionRoot, InSessionFilter)
```

<a id="sym-146912"></a>

## FConcertSyncServer::ArchiveSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 365 · function

```
bool FConcertSyncServer::ArchiveSessionImpl(const IConcertServer & InServer,const FString & InLiveSessionWorkingDir,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 365–375

```
367 Объявляет — FConcertSyncSessionDatabase LiveSessionDatabase;
368 Вызывает LiveSessionDatabase.Open(InLiveSessionWorkingDir)
370 Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(InArchivedSessionRoot, InArchivedSessionInfo)
371 Объявляет — bool RetVal = ConcertSyncServerUtils::MigrateSessionData(LiveSessionDatabase, InArchivedSessionRoot, InSessionFilter);
373 Вызывает LiveSessionDatabase.Close()
374 Возвращает RetVal
```

<a id="sym-146913"></a>

## FConcertSyncServer::CopySessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 377 · function

```
bool FConcertSyncServer::CopySessionImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & NewSessionRoot,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 377–385

```
379 Вызывает SCOPED_CONCERT_TRACE(ConcertServer_CopySession)
380 Если (TSharedPtr<FConcertSyncServerLiveSession> LiveSession = LiveSessions.FindRef(InLiveSession->GetId()))
382   Возвращает ConcertSyncServerUtils::MigrateSessionData(LiveSession->GetSessionDatabase(), NewSessionRoot, InSessionFilter)
384 Возвращает false
```

<a id="sym-146914"></a>

## FConcertSyncServer::ExportSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 387 · function

```
bool FConcertSyncServer::ExportSessionImpl(const IConcertServer & InServer,const FGuid & InSessionId,const FString & DestDir,const FConcertSessionFilter & InSessionFilter,bool bAnonymizeData)
```

AST · строки 387–402

```
389 Вызывает SCOPED_CONCERT_TRACE(ConcertServer_ExportSession)
390 Если (TSharedPtr<FConcertSyncServerLiveSession> LiveSession = LiveSessions.FindRef(InSessionId))
392   Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(DestDir, LiveSession->GetSession().GetSessionInfo())
393   Возвращает ConcertSyncServerUtils::MigrateSessionData(LiveSession->GetSessionDatabase(), DestDir, InSessionFilter)
395 Иначе
395   Если (TSharedPtr<FConcertSyncServerArchivedSession> ArchivedSession = ArchivedSessions.FindRef(InSessionId))
397     Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(DestDir, ArchivedSession->GetSessionInfo())
398     Возвращает ConcertSyncServerUtils::MigrateSessionData(ArchivedSession->GetSessionDatabase(), DestDir, InSessionFilter)
401 Возвращает false
```

<a id="sym-146915"></a>

## FConcertSyncServer::RestoreSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 404 · function

```
bool FConcertSyncServer::RestoreSessionImpl(const IConcertServer & InServer,const FGuid & InArchivedSessionId,const FString & InLiveSessionRoot,const FConcertSessionInfo & InLiveSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

AST · строки 404–413

```
406 Вызывает SCOPED_CONCERT_TRACE(ConcertServer_RestoreSession)
408 Если (TSharedPtr<FConcertSyncServerArchivedSession> ArchivedSession = ArchivedSessions.FindRef(InArchivedSessionId))
410   Возвращает ConcertSyncServerUtils::MigrateSessionData(ArchivedSession->GetSessionDatabase(), InLiveSessionRoot, InSessionFilter)
412 Возвращает false
```

<a id="sym-146916"></a>

## FConcertSyncServer::GetSessionActivitiesImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 415 · function

```
bool FConcertSyncServer::GetSessionActivitiesImpl(const IConcertServer & InServer,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,TArray<FConcertSessionSerializedPayload> & Activities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,bool bIncludeDetails)
```

AST · строки 415–428

```
417 Вызывает SCOPED_CONCERT_TRACE(ConcertServer_GetSessionActivities)
418 Если (TSharedPtr<FConcertSyncServerLiveSession> LiveSession = LiveSessions.FindRef(SessionId))
420   Возвращает GetSessionActivitiesInternal(LiveSession->GetSessionDatabase(), FromActivityId, ActivityCount, Activities, OutEndpointClientInfoMap, bIncludeDetails)
422 Иначе
422   Если (TSharedPtr<FConcertSyncServerArchivedSession> ArchivedSession = ArchivedSessions.FindRef(SessionId))
424     Возвращает GetSessionActivitiesInternal(ArchivedSession->GetSessionDatabase(), FromActivityId, ActivityCount, Activities, OutEndpointClientInfoMap, bIncludeDetails)
427 Возвращает false
```

<a id="sym-146917"></a>

## FConcertSyncServer::GetSessionActivitiesInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 430 · function

```
bool FConcertSyncServer::GetSessionActivitiesInternal(const FConcertSyncSessionDatabase & Database,int64 FromActivityId,int64 ActivityCount,TArray<FConcertSessionSerializedPayload> & OutActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,bool bIncludeDetails)
```

AST · строки 430–512

```
432 Объявляет — int64 MaxActivityId;
433 Вызывает Database.GetActivityMaxId(MaxActivityId)
435 Если (ActivityCount < 0)
437   Записывает в ActivityCount значение FMath::Abs(ActivityCount)
438   Записывает в FromActivityId значение FMath::Max(1ll, MaxActivityId - ActivityCount + 1)
441 Вызывает OutEndpointClientInfoMap.Reset()
442 Вызывает OutActivities.Reset(FMath::Min(ActivityCount, MaxActivityId))
445 Вызывает Database.EnumerateActivityIdsWithEventTypesAndFlagsInRange(FromActivityId, ActivityCount, [&Database, &OutActivities, &OutEndpointClientInfoMap, bIncludeDetails](const int64 InActivityId, const EConcertSyncActivityEventType InEventType, const EConcertSyncActivityFlags InFlags) { // Maps endpoint client id to the client info. auto UpdateEndpointMap = [](const FConcertSyncSessionDatabase& Database, FGuid EndpointId, TMap<FGuid, FConcertClientInfo>& OutEndpointClientInfoMap) { FConcertSyncEndpointData EndpointData; if (Database.GetEndpoint(EndpointId, EndpointData)) { OutEndpointClientInfoMap.Add(EndpointId, EndpointData.ClientInfo); } }; FConcertSessionSerializedPayload SerializedSyncActivityPayload; if (InEventType == EConcertSyncActivityEventType::Transaction) { FConcertSyncTransactionActivity SyncActivity; if (Database.GetActivity(InActivityId, SyncActivity)) // Get the generic part of the activity. { UpdateEndpointMap(Database, SyncActivity.EndpointId, OutEndpointClientInfoMap); // If the details are requested, get the transaction data, to inspect what properties were affected by this transaction. if (bIncludeDetails) { Database.GetTransactionEvent(SyncActivity.EventId, SyncActivity.EventData, /*bMetaDataOnly*/false); // Transaction data is required to inspect what property changed. } SerializedSyncActivityPayload.SetTypedPayload(SyncActivity); } } else if (InEventType == EConcertSyncActivityEventType::Package) { FConcertSyncPackageActivity SyncActivity; if (Database.GetActivity(InActivityId, SyncActivity)) // Get the generic part of the activity. { UpdateEndpointMap(Database, SyncActivity.EndpointId, OutEndpointClientInfoMap); // If the details are requested, get the package event meta-data, which contain extra info about the package name/version, etc. if (bIncludeDetails) { // Don't pull the package data, it can be huge (few GB) and is not useful in the context of this function design. (It is used to display extra info in UI and parsing the large package data is not practical)
					Database.GetPackageEventMetaData(SyncActivity.EventId, SyncActivity.EventData.PackageRevision, SyncActivity.EventData.Package.Info);
				}

				SerializedSyncActivityPayload.SetTypedPayload(SyncActivity);
			}
		}
		else // Connection/lock -> Don't have interesting info to display outside the generic activity info. { FConcertSyncActivity SyncActivity; if (Database.GetActivity(InActivityId, SyncActivity)) // Get the generic part of the activity. { UpdateEndpointMap(Database, SyncActivity.EndpointId, OutEndpointClientInfoMap); SerializedSyncActivityPayload.SetTypedPayload(SyncActivity); } } const bool bIsAllowed = (InFlags & EConcertSyncActivityFlags::Muted) == EConcertSyncActivityFlags::None; if (bIsAllowed) { OutActivities.Add(MoveTemp(SerializedSyncActivityPayload)); } return true; // Continue until 'ActivityCount' is fetched or the last activity is reached. })
511 Возвращает true
```

<a id="sym-146918"></a>

## FConcertSyncServer::GetSessionActivitiesInternal::__anondd6c71e10502

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 446 · function

```
FConcertSyncServer::GetSessionActivitiesInternal::__anondd6c71e10502(const int64 InActivityId, const EConcertSyncActivityEventType InEventType, const EConcertSyncActivityFlags InFlags)
```

Лямбда AST · строки 446–509

```
445 Захват лямбды — [&Database, &OutActivities, &OutEndpointClientInfoMap, bIncludeDetails]
448 Объявляет — auto UpdateEndpointMap = [](const FConcertSyncSessionDatabase& Database, FGuid EndpointId, TMap<FGuid, FConcertClientInfo>& OutEndpointClientInfoMap) { FConcertSyncEndpointData EndpointData; if (Database.GetEndpoint(EndpointId, EndpointData)) { OutEndpointClientInfoMap.Add(EndpointId, EndpointData.ClientInfo); } };
457 Объявляет — FConcertSessionSerializedPayload SerializedSyncActivityPayload;
459 Если (InEventType == EConcertSyncActivityEventType::Transaction)
461   Объявляет — FConcertSyncTransactionActivity SyncActivity;
462   Если (Database.GetActivity(InActivityId, SyncActivity))
464     Вызывает UpdateEndpointMap(Database, SyncActivity.EndpointId, OutEndpointClientInfoMap)
467     Если (bIncludeDetails)
469       Вызывает Database.GetTransactionEvent(SyncActivity.EventId, SyncActivity.EventData, /*bMetaDataOnly*/false)
472     Вызывает SerializedSyncActivityPayload.SetTypedPayload(SyncActivity)
475 Иначе
475   Если (InEventType == EConcertSyncActivityEventType::Package)
477     Объявляет — FConcertSyncPackageActivity SyncActivity;
478     Если (Database.GetActivity(InActivityId, SyncActivity))
480       Вызывает UpdateEndpointMap(Database, SyncActivity.EndpointId, OutEndpointClientInfoMap)
483       Если (bIncludeDetails)
486         Вызывает Database.GetPackageEventMetaData(SyncActivity.EventId, SyncActivity.EventData.PackageRevision, SyncActivity.EventData.Package.Info)
489       Вызывает SerializedSyncActivityPayload.SetTypedPayload(SyncActivity)
492   Иначе
494     Объявляет — FConcertSyncActivity SyncActivity;
495     Если (Database.GetActivity(InActivityId, SyncActivity))
497       Вызывает UpdateEndpointMap(Database, SyncActivity.EndpointId, OutEndpointClientInfoMap)
498       Вызывает SerializedSyncActivityPayload.SetTypedPayload(SyncActivity)
502 Объявляет — const bool bIsAllowed = (InFlags & EConcertSyncActivityFlags::Muted) == EConcertSyncActivityFlags::None;
503 Если (bIsAllowed)
505   Вызывает OutActivities.Add(MoveTemp(SerializedSyncActivityPayload))
508 Возвращает true
```

<a id="sym-146919"></a>

## FConcertSyncServer::GetSessionActivitiesInternal::__anondd6c71e10502::__anondd6c71e10602

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 449 · function

```
FConcertSyncServer::GetSessionActivitiesInternal::__anondd6c71e10502::__anondd6c71e10602(const FConcertSyncSessionDatabase& Database, FGuid EndpointId, TMap<FGuid, FConcertClientInfo>& OutEndpointClientInfoMap)
```

Лямбда AST · строки 449–455

```
448 Захват лямбды — []
450 Объявляет — FConcertSyncEndpointData EndpointData;
451 Если (Database.GetEndpoint(EndpointId, EndpointData))
453   Вызывает OutEndpointClientInfoMap.Add(EndpointId, EndpointData.ClientInfo)
```

<a id="sym-146920"></a>

## FConcertSyncServer::OnLiveSessionRenamedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 514 · function

```
void FConcertSyncServer::OnLiveSessionRenamedImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

AST · строки 514–517

```
516 Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(InLiveSession->GetSessionWorkingDirectory(), InLiveSession->GetSessionInfo())
```

<a id="sym-146921"></a>

## FConcertSyncServer::OnArchivedSessionRenamedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 519 · function

```
void FConcertSyncServer::OnArchivedSessionRenamedImpl(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

Передаёт управление ConcertSyncServerUtils::WriteSessionInfoToDirectory с аргументами InArchivedSessionRoot, InArchivedSessionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает ConcertSyncServerUtils::WriteSessionInfoToDirectory(InArchivedSessionRoot, InArchivedSessionInfo)
```

<a id="sym-146922"></a>

## FConcertSyncServer::CreateWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 524 · function

```
TSharedRef<FConcertServerWorkspace> FConcertSyncServer::CreateWorkspace(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

AST · строки 524–532

```
526 Вызывает check(InLiveSession->IsValidSession())
527 Вызывает DestroyWorkspace(InLiveSession)
529 Объявляет — const TSharedRef<FConcertServerWorkspace> Workspace = MakeShared<FConcertServerWorkspace>(InLiveSession, ConcertServer->GetFileSharingService());
530 Вызывает LiveSessionWorkspaces.Add(InLiveSession->GetSession().GetId(), Workspace)
531 Возвращает Workspace
```

<a id="sym-146923"></a>

## FConcertSyncServer::DestroyWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 534 · function

```
void FConcertSyncServer::DestroyWorkspace(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

AST · строки 534–537

```
536 Вызывает LiveSessionWorkspaces.Remove(InLiveSession->GetSession().GetId())
```

<a id="sym-146924"></a>

## FConcertSyncServer::CreateSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 539 · function

```
void FConcertSyncServer::CreateSequencerManager(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

AST · строки 539–544

```
541 Вызывает check(InLiveSession->IsValidSession())
542 Вызывает DestroySequencerManager(InLiveSession)
543 Вызывает LiveSessionSequencerManagers.Add(InLiveSession->GetSession().GetId(), MakeShared<FConcertServerSequencerManager>(InLiveSession))
```

<a id="sym-146925"></a>

## FConcertSyncServer::DestroySequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 546 · function

```
void FConcertSyncServer::DestroySequencerManager(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

AST · строки 546–549

```
548 Вызывает LiveSessionSequencerManagers.Remove(InLiveSession->GetSession().GetId())
```

<a id="sym-146926"></a>

## FConcertSyncServer::CreateReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 551 · function

```
void FConcertSyncServer::CreateReplicationManager(const TSharedRef<IConcertServerSession> & InSession,UE::ConcertSyncServer::Replication::IReplicationWorkspace & InWorkspace,EConcertSyncSessionFlags InSessionFlags)
```

AST · строки 551–559

```
553 Объявляет — const FGuid& SessionId = InSession->GetId();
554 Вызывает DestroyReplicationManager(SessionId)
555 Вызывает LiveSessionReplicationManagers.Add( SessionId, MakeShared<UE::ConcertSyncServer::Replication::FConcertServerReplicationManager>(InSession, InWorkspace, InSessionFlags) )
```

<a id="sym-146927"></a>

## FConcertSyncServer::DestroyReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 561 · function

```
void FConcertSyncServer::DestroyReplicationManager(const FGuid & SessionId)
```

Передаёт управление LiveSessionReplicationManagers.Remove с аргументами SessionId. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает LiveSessionReplicationManagers.Remove(SessionId)
```

<a id="sym-146928"></a>

## FConcertSyncServer::CreateLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 566 · function

```
bool FConcertSyncServer::CreateLiveSession(const TSharedRef<IConcertServerSession> & InSession,const FInternalLiveSessionCreationParams & AdditionalParams)
```

AST · строки 566–596

```
568 Вызывает DestroyLiveSession(InSession)
570 Объявляет — TSharedPtr<FConcertSyncServerLiveSession> LiveSession = MakeShared<FConcertSyncServerLiveSession>(InSession, SessionFlags);
571 Если (LiveSession->IsValidSession())
573   Вызывает LiveSessions.Add(InSession->GetId(), LiveSession)
574   Объявляет — const TSharedRef<FConcertServerWorkspace> Workspace = CreateWorkspace(LiveSession.ToSharedRef());
575   Если (EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::EnableSequencer))
577     Вызывает CreateSequencerManager(LiveSession.ToSharedRef())
581   Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableReplication))
583     Вызывает CreateReplicationManager(InSession, Workspace->GetReplicationWorkspace(), LiveSession->GetSessionFlags())
587   Вызывает check(AdditionalParams.OnModifiedCallback.IsBound())
588   Вызывает LiveSession->GetSessionDatabase().OnActivityProduced().AddLambda([OnSessionModifiedCallback = AdditionalParams.OnModifiedCallback](const FConcertSyncActivity&) { OnSessionModifiedCallback.Execute(); })
592   Возвращает true
595 Возвращает false
```

<a id="sym-146929"></a>

## FConcertSyncServer::CreateLiveSession::__anondd6c71e10702

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 589 · function

```
FConcertSyncServer::CreateLiveSession::__anondd6c71e10702(const FConcertSyncActivity&)
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [OnSessionModifiedCallback = AdditionalParams.OnModifiedCallback]
590 Вызывает OnSessionModifiedCallback.Execute()
```

<a id="sym-146930"></a>

## FConcertSyncServer::DestroyLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 598 · function

```
void FConcertSyncServer::DestroyLiveSession(const TSharedRef<IConcertServerSession> & InSession)
```

AST · строки 598–607

```
600 Если (TSharedPtr<FConcertSyncServerLiveSession> LiveSession = LiveSessions.FindRef(InSession->GetId()))
602   Вызывает DestroyWorkspace(LiveSession.ToSharedRef())
603   Вызывает DestroySequencerManager(LiveSession.ToSharedRef())
604   Вызывает DestroyReplicationManager(InSession->GetId())
605   Вызывает LiveSessions.Remove(InSession->GetId())
```

<a id="sym-146931"></a>

## FConcertSyncServer::CreateArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 609 · function

```
bool FConcertSyncServer::CreateArchivedSession(const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

AST · строки 609–621

```
611 Вызывает DestroyArchivedSession(InArchivedSessionInfo.SessionId)
613 Объявляет — TSharedPtr<FConcertSyncServerArchivedSession> ArchivedSession = MakeShared<FConcertSyncServerArchivedSession>(InArchivedSessionRoot, InArchivedSessionInfo);
614 Если (ArchivedSession->IsValidSession())
616   Вызывает ArchivedSessions.Add(ArchivedSession->GetId(), ArchivedSession)
617   Возвращает true
620 Возвращает false
```

<a id="sym-146932"></a>

## FConcertSyncServer::DestroyArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 623 · function

```
void FConcertSyncServer::DestroyArchivedSession(const FGuid & InArchivedSessionId)
```

Передаёт управление ArchivedSessions.Remove с аргументами InArchivedSessionId. Сам вызов записан как отдельная инструкция.

AST · строки 623–626

```
625 Вызывает ArchivedSessions.Remove(InArchivedSessionId)
```

<a id="sym-146933"></a>

## FConcertSyncServer::LogReplicationStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 628 · function

```
void FConcertSyncServer::LogReplicationStreams() const
```

AST · строки 628–668

```
630 Вызывает UE_LOGF(LogConcert, Log, "Printing replication streams...")
632 Объявляет — TWideStringBuilder<2048> StringBuilder;
633 Объявляет — constexpr auto SessionIntent = TEXT("\n");
634 Объявляет — constexpr auto ClientIndent = TEXT("\n\t");
635 Объявляет — constexpr auto StreamIndent = TEXT("\n\t\t");
636 Объявляет — constexpr auto ObjectIndent = TEXT("\n\t\t\t");
637 Объявляет — constexpr auto PropertyIndent = TEXT("\n\t\t\t\t");
639 Перебор — for (const TPair<FGuid, TSharedRef<UE::ConcertSyncServer::Replication::FConcertServerReplicationManager>>& ReplicationManagerPair : LiveSessionReplicationManagers)
641   Объявляет — const TSharedPtr<FConcertSyncServerLiveSession>* LiveSession = LiveSessions.Find(ReplicationManagerPair.Key);
642   Вызывает check(LiveSession)
644   Операция — StringBuilder << SessionIntent << TEXT("Session: ") << *LiveSession->Get()->GetSession().GetName() << TEXT(" (") << *ReplicationManagerPair.Key.ToString() << TEXT(")")
645   Перебор — for (const FConcertSessionClientInfo& ClientInfo : LiveSession->Get()->GetSession().GetSessionClients())
647     Объявляет — const FGuid ClientId = ClientInfo.ClientEndpointId;
648     Операция — StringBuilder << ClientIndent << TEXT("Client: ") << *ClientInfo.ClientInfo.DisplayName << TEXT(" (") << ClientId.ToString() << TEXT(")")
649     Вызывает ReplicationManagerPair.Value->ForEachStream(ClientId, [&StringBuilder, StreamIndent, ObjectIndent, PropertyIndent](const FConcertReplicationStream& Stream) { StringBuilder << StreamIndent << TEXT("Stream: ") << *Stream.BaseDescription.Identifier.ToString(); for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ReplicatedObject : Stream.BaseDescription.ReplicationMap.ReplicatedObjects) { StringBuilder << ObjectIndent << *ReplicatedObject.Key.ToString(); for (const FConcertPropertyChain& Property : ReplicatedObject.Value.PropertySelection.ReplicatedProperties) { StringBuilder << PropertyIndent << Property.ToString(); } } return EBreakBehavior::Continue; })
665 Вызывает UE_LOGF(LogConcert, Log, "%ls", StringBuilder.ToString())
667 Вызывает UE_LOGF(LogConcert, Log, "Done.")
```

<a id="sym-146934"></a>

## FConcertSyncServer::LogReplicationStreams::__anondd6c71e10802

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 650 · function

```
FConcertSyncServer::LogReplicationStreams::__anondd6c71e10802(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 650–661

```
649 Захват лямбды — [&StringBuilder, StreamIndent, ObjectIndent, PropertyIndent]
651 Операция — StringBuilder << StreamIndent << TEXT("Stream: ") << *Stream.BaseDescription.Identifier.ToString()
652 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ReplicatedObject : Stream.BaseDescription.ReplicationMap.ReplicatedObjects)
654   Операция — StringBuilder << ObjectIndent << *ReplicatedObject.Key.ToString()
655   Перебор — for (const FConcertPropertyChain& Property : ReplicatedObject.Value.PropertySelection.ReplicatedProperties)
657     Операция — StringBuilder << PropertyIndent << Property.ToString()
660 Возвращает EBreakBehavior::Continue
```

<a id="sym-146935"></a>

## FConcertSyncServer::LogReplicationAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 670 · function

```
void FConcertSyncServer::LogReplicationAuthority() const
```

AST · строки 670–710

```
672 Объявляет — using namespace UE::ConcertSyncServer::Replication;
673 Вызывает UE_LOGF(LogConcert, Log, "Printing replication authority...")
675 Объявляет — TWideStringBuilder<2048> StringBuilder;
676 Объявляет — constexpr auto SessionIntent = TEXT("\n");
677 Объявляет — constexpr auto ClientIndent = TEXT("\n\t");
678 Объявляет — constexpr auto StreamIndent = TEXT("\n\t\t");
679 Объявляет — constexpr auto ObjectIndent = TEXT("\n\t\t\t");
681 Перебор — for (const TPair<FGuid, TSharedRef<FConcertServerReplicationManager>>& ReplicationManagerPair : LiveSessionReplicationManagers)
683   Объявляет — const TSharedPtr<FConcertSyncServerLiveSession>* LiveSession = LiveSessions.Find(ReplicationManagerPair.Key);
684   Вызывает check(LiveSession)
686   Операция — StringBuilder << SessionIntent << TEXT("Session: ") << *LiveSession->Get()->GetSession().GetName() << TEXT(" (") << *ReplicationManagerPair.Key.ToString() << TEXT(")")
687   Перебор — for (const FConcertSessionClientInfo& ClientInfo : LiveSession->Get()->GetSession().GetSessionClients())
689     Объявляет — const FGuid ClientId = ClientInfo.ClientEndpointId;
690     Операция — StringBuilder << ClientIndent << TEXT("Client: ") << *ClientInfo.ClientInfo.DisplayName << TEXT(" (") << ClientId.ToString() << TEXT(")")
692     Объявляет — const TSharedRef<FConcertServerReplicationManager>& ReplicationManager = ReplicationManagerPair.Value;
693     Вызывает ReplicationManager->ForEachStream(ClientId, [&StringBuilder, StreamIndent, ObjectIndent, ClientId, &ReplicationManager](const FConcertReplicationStream& Stream) { const FGuid StreamId = Stream.BaseDescription.Identifier; StringBuilder << StreamIndent << TEXT("Stream: ") << *StreamId.ToString(); ReplicationManager->GetAuthorityManager().EnumerateAuthority(ClientId, StreamId, [&StringBuilder, ObjectIndent](const FSoftObjectPath& AuthoredObject) { StringBuilder << ObjectIndent << *AuthoredObject.ToString(); return EBreakBehavior::Continue; }); return EBreakBehavior::Continue; })
707 Вызывает UE_LOGF(LogConcert, Log, "%ls", StringBuilder.ToString())
709 Вызывает UE_LOGF(LogConcert, Log, "Done.")
```

<a id="sym-146936"></a>

## FConcertSyncServer::LogReplicationAuthority::__anondd6c71e10902

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 694 · function

```
FConcertSyncServer::LogReplicationAuthority::__anondd6c71e10902(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 694–703

```
693 Захват лямбды — [&StringBuilder, StreamIndent, ObjectIndent, ClientId, &ReplicationManager]
695 Объявляет — const FGuid StreamId = Stream.BaseDescription.Identifier;
696 Операция — StringBuilder << StreamIndent << TEXT("Stream: ") << *StreamId.ToString()
697 Вызывает ReplicationManager->GetAuthorityManager().EnumerateAuthority(ClientId, StreamId, [&StringBuilder, ObjectIndent](const FSoftObjectPath& AuthoredObject) { StringBuilder << ObjectIndent << *AuthoredObject.ToString(); return EBreakBehavior::Continue; })
702 Возвращает EBreakBehavior::Continue
```

<a id="sym-146937"></a>

## FConcertSyncServer::LogReplicationAuthority::__anondd6c71e10902::__anondd6c71e10a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.cpp, строка 698 · function

```
FConcertSyncServer::LogReplicationAuthority::__anondd6c71e10902::__anondd6c71e10a02(const FSoftObjectPath& AuthoredObject)
```

Лямбда AST · строки 698–701

```
697 Захват лямбды — [&StringBuilder, ObjectIndent]
699 Операция — StringBuilder << ObjectIndent << *AuthoredObject.ToString()
700 Возвращает EBreakBehavior::Continue
```

<a id="sym-146938"></a>

## FConcertSyncServer::FConcertSyncServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 33 · prototype

```
FConcertSyncServer::FConcertSyncServer(const FString & InRole,const FConcertSessionFilter & InAutoArchiveSessionFilter)
```

[Разбор связанной реализации](symbols-0147.md#sym-146897)

<a id="sym-146939"></a>

## FConcertSyncServer::~FConcertSyncServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 34 · prototype

```
FConcertSyncServer::~FConcertSyncServer()
```

[Разбор связанной реализации](symbols-0147.md#sym-146898)

<a id="sym-146940"></a>

## FConcertSyncServer::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 37 · prototype

```
void FConcertSyncServer::Startup(const UConcertServerConfig * InServerConfig,const EConcertSyncSessionFlags InSessionFlags)
```

[Разбор связанной реализации](symbols-0147.md#sym-146899)

Комментарий исходника

```
~ IConcertSyncServer interface
```

<a id="sym-146941"></a>

## FConcertSyncServer::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 38 · prototype

```
void FConcertSyncServer::Shutdown()
```

[Разбор связанной реализации](symbols-0147.md#sym-146900)

<a id="sym-146942"></a>

## FConcertSyncServer::GetConcertServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 39 · prototype

```
IConcertServerRef FConcertSyncServer::GetConcertServer() const
```

[Разбор связанной реализации](symbols-0147.md#sym-146901)

<a id="sym-146943"></a>

## FConcertSyncServer::SetFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 40 · prototype

```
void FConcertSyncServer::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

[Разбор связанной реализации](symbols-0147.md#sym-146902)

<a id="sym-146944"></a>

## FConcertSyncServer::GetLiveSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 41 · prototype

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FConcertSyncServer::GetLiveSessionDatabase(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146903)

<a id="sym-146945"></a>

## FConcertSyncServer::GetArchivedSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 42 · prototype

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FConcertSyncServer::GetArchivedSessionDatabase(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146904)

<a id="sym-146946"></a>

## FConcertSyncServer::GetSessionsFromPathImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 45 · prototype

```
void FConcertSyncServer::GetSessionsFromPathImpl(const IConcertServer & InServer,const FString & InPath,TArray<FConcertSessionInfo> & OutSessionInfos,TArray<FDateTime> * OutSessionCreationTimes=nullptr)
```

[Разбор связанной реализации](symbols-0147.md#sym-146905)

Комментарий исходника

```
~ IConcertServerEventSink interface
```

<a id="sym-146947"></a>

## FConcertSyncServer::OnLiveSessionCreatedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 46 · prototype

```
bool FConcertSyncServer::OnLiveSessionCreatedImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FInternalLiveSessionCreationParams & AdditionalParams)
```

[Разбор связанной реализации](symbols-0147.md#sym-146907)

<a id="sym-146948"></a>

## FConcertSyncServer::OnLiveSessionDestroyedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 47 · prototype

```
void FConcertSyncServer::OnLiveSessionDestroyedImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146908)

<a id="sym-146949"></a>

## FConcertSyncServer::OnArchivedSessionCreatedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 48 · prototype

```
bool FConcertSyncServer::OnArchivedSessionCreatedImpl(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

[Разбор связанной реализации](symbols-0147.md#sym-146909)

<a id="sym-146950"></a>

## FConcertSyncServer::OnArchivedSessionDestroyedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 49 · prototype

```
void FConcertSyncServer::OnArchivedSessionDestroyedImpl(const IConcertServer & InServer,const FGuid & InArchivedSessionId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146910)

<a id="sym-146951"></a>

## FConcertSyncServer::ArchiveSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 50 · prototype

```
bool FConcertSyncServer::ArchiveSessionImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

[Разбор связанной реализации](symbols-0147.md#sym-146911)

<a id="sym-146952"></a>

## FConcertSyncServer::ArchiveSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 51 · prototype

```
bool FConcertSyncServer::ArchiveSessionImpl(const IConcertServer & InServer,const FString & InLiveSessionWorkingDir,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

[Разбор связанной реализации](symbols-0147.md#sym-146912)

<a id="sym-146953"></a>

## FConcertSyncServer::CopySessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 52 · prototype

```
bool FConcertSyncServer::CopySessionImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession,const FString & NewSessionRoot,const FConcertSessionFilter & InSessionFilter)
```

[Разбор связанной реализации](symbols-0147.md#sym-146913)

<a id="sym-146954"></a>

## FConcertSyncServer::ExportSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 53 · prototype

```
bool FConcertSyncServer::ExportSessionImpl(const IConcertServer & InServer,const FGuid & InSessionId,const FString & DestDir,const FConcertSessionFilter & InSessionFilter,bool bAnonymizeData)
```

[Разбор связанной реализации](symbols-0147.md#sym-146914)

<a id="sym-146955"></a>

## FConcertSyncServer::RestoreSessionImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 54 · prototype

```
bool FConcertSyncServer::RestoreSessionImpl(const IConcertServer & InServer,const FGuid & InArchivedSessionId,const FString & InLiveSessionRoot,const FConcertSessionInfo & InLiveSessionInfo,const FConcertSessionFilter & InSessionFilter)
```

[Разбор связанной реализации](symbols-0147.md#sym-146915)

<a id="sym-146956"></a>

## FConcertSyncServer::GetSessionActivitiesImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 55 · prototype

```
bool FConcertSyncServer::GetSessionActivitiesImpl(const IConcertServer & InServer,const FGuid & SessionId,int64 FromActivityId,int64 ActivityCount,TArray<FConcertSessionSerializedPayload> & OutActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,bool bIncludeDetails)
```

[Разбор связанной реализации](symbols-0147.md#sym-146916)

<a id="sym-146957"></a>

## FConcertSyncServer::OnLiveSessionRenamedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 56 · prototype

```
void FConcertSyncServer::OnLiveSessionRenamedImpl(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146920)

<a id="sym-146958"></a>

## FConcertSyncServer::OnArchivedSessionRenamedImpl

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 57 · prototype

```
void FConcertSyncServer::OnArchivedSessionRenamedImpl(const IConcertServer & InServer,const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

[Разбор связанной реализации](symbols-0147.md#sym-146921)

<a id="sym-146959"></a>

## FConcertSyncServer::CreateWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 61 · prototype

```
TSharedRef<FConcertServerWorkspace> FConcertSyncServer::CreateWorkspace(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146922)

<a id="sym-146960"></a>

## FConcertSyncServer::DestroyWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 62 · prototype

```
void FConcertSyncServer::DestroyWorkspace(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146923)

<a id="sym-146961"></a>

## FConcertSyncServer::CreateSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 64 · prototype

```
void FConcertSyncServer::CreateSequencerManager(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146924)

<a id="sym-146962"></a>

## FConcertSyncServer::DestroySequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 65 · prototype

```
void FConcertSyncServer::DestroySequencerManager(const TSharedRef<FConcertSyncServerLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146925)

<a id="sym-146963"></a>

## FConcertSyncServer::CreateReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 73 · prototype

```
void FConcertSyncServer::CreateReplicationManager(const TSharedRef<IConcertServerSession> & InSession,UE::ConcertSyncServer::Replication::IReplicationWorkspace & InWorkspace,EConcertSyncSessionFlags InSessionFlags)
```

[Разбор связанной реализации](symbols-0147.md#sym-146926)

Комментарий исходника

```
Initializes the replication manager for the given session.
@param InSession The session to bind the manager to
@param InWorkspace The database interface that manager interacts with. The caller ensures it outlives the lifetime of the widget.
@param InSessionFlags Session flags, which determine optional features.
```

<a id="sym-146964"></a>

## FConcertSyncServer::DestroyReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 77 · prototype

```
void FConcertSyncServer::DestroyReplicationManager(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146927)

<a id="sym-146965"></a>

## FConcertSyncServer::CreateLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 79 · prototype

```
bool FConcertSyncServer::CreateLiveSession(const TSharedRef<IConcertServerSession> & InSession,const FInternalLiveSessionCreationParams & AdditionalParams)
```

[Разбор связанной реализации](symbols-0147.md#sym-146928)

<a id="sym-146966"></a>

## FConcertSyncServer::DestroyLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 80 · prototype

```
void FConcertSyncServer::DestroyLiveSession(const TSharedRef<IConcertServerSession> & InSession)
```

[Разбор связанной реализации](symbols-0147.md#sym-146930)

<a id="sym-146967"></a>

## FConcertSyncServer::CreateArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 82 · prototype

```
bool FConcertSyncServer::CreateArchivedSession(const FString & InArchivedSessionRoot,const FConcertSessionInfo & InArchivedSessionInfo)
```

[Разбор связанной реализации](symbols-0147.md#sym-146931)

<a id="sym-146968"></a>

## FConcertSyncServer::DestroyArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 83 · prototype

```
void FConcertSyncServer::DestroyArchivedSession(const FGuid & InArchivedSessionId)
```

[Разбор связанной реализации](symbols-0147.md#sym-146932)

<a id="sym-146969"></a>

## FConcertSyncServer::GetSessionActivitiesInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 85 · prototype

```
bool FConcertSyncServer::GetSessionActivitiesInternal(const FConcertSyncSessionDatabase & Database,int64 FromActivityId,int64 ActivityCount,TArray<FConcertSessionSerializedPayload> & OutActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,bool bIncludeDetails)
```

[Разбор связанной реализации](symbols-0147.md#sym-146917)

<a id="sym-146970"></a>

## FConcertSyncServer::LogReplicationStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 114 · prototype

```
void FConcertSyncServer::LogReplicationStreams() const
```

[Разбор связанной реализации](symbols-0147.md#sym-146933)

Комментарий исходника

```
Logs the replication streams registered by all clients
```

<a id="sym-146971"></a>

## FConcertSyncServer::LogReplicationAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServer.h, строка 116 · prototype

```
void FConcertSyncServer::LogReplicationAuthority() const
```

[Разбор связанной реализации](symbols-0147.md#sym-146935)

Комментарий исходника

```
Logs the replication authority of the clients
```

<a id="sym-146972"></a>

## FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.cpp, строка 6 · function

```
FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession(const FString & InSessionRootPath,const FConcertSessionInfo & InSessionInfo)
```

AST · строки 6–12

```
7 Инициализирует — : SessionRootPath(InSessionRootPath) , SessionInfo(InSessionInfo) , SessionDatabase(MakeUnique<FConcertSyncSessionDatabase>())
11 Вызывает SessionDatabase->Open(SessionRootPath)
```

<a id="sym-146973"></a>

## FConcertSyncServerArchivedSession::~FConcertSyncServerArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.cpp, строка 14 · function

```
FConcertSyncServerArchivedSession::~FConcertSyncServerArchivedSession()
```

AST · строки 14–18

```
16 Вызывает SessionDatabase->Close()
17 Вызывает SessionDatabase.Reset()
```

<a id="sym-146974"></a>

## FConcertSyncServerArchivedSession::IsValidSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.cpp, строка 20 · function

```
bool FConcertSyncServerArchivedSession::IsValidSession() const
```

Возвращает результат SessionDatabase->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает SessionDatabase->IsValid()
```

<a id="sym-146975"></a>

## FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 13 · prototype

```
FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession(const FString & InSessionRootPath,const FConcertSessionInfo & InSessionInfo)
```

[Разбор связанной реализации](symbols-0147.md#sym-146972)

<a id="sym-146976"></a>

## FConcertSyncServerArchivedSession::~FConcertSyncServerArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 14 · prototype

```
FConcertSyncServerArchivedSession::~FConcertSyncServerArchivedSession()
```

[Разбор связанной реализации](symbols-0147.md#sym-146973)

<a id="sym-146977"></a>

## FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 16 · prototype

```
FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession(const FConcertSyncServerArchivedSession &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-146978"></a>

## FConcertSyncServerArchivedSession::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 17 · prototype

```
FConcertSyncServerArchivedSession & FConcertSyncServerArchivedSession::operator =(const FConcertSyncServerArchivedSession &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-146979"></a>

## FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 19 · prototype

```
FConcertSyncServerArchivedSession::FConcertSyncServerArchivedSession(FConcertSyncServerArchivedSession &&)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-146980"></a>

## FConcertSyncServerArchivedSession::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 20 · prototype

```
FConcertSyncServerArchivedSession & FConcertSyncServerArchivedSession::operator =(FConcertSyncServerArchivedSession &&)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-146981"></a>

## FConcertSyncServerArchivedSession::IsValidSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 23 · prototype

```
bool FConcertSyncServerArchivedSession::IsValidSession() const
```

[Разбор связанной реализации](symbols-0147.md#sym-146974)

Комментарий исходника

```
Is this a valid session? (ie, has been successfully opened)
```

<a id="sym-146982"></a>

## FConcertSyncServerArchivedSession::GetId

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 26 · function

```
const FGuid & FConcertSyncServerArchivedSession::GetId() const
```

Границы Ctags · строки 26–29

```
28 Возвращает SessionInfo.SessionId
```

<a id="sym-146983"></a>

## FConcertSyncServerArchivedSession::GetName

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 32 · function

```
const FString & FConcertSyncServerArchivedSession::GetName() const
```

Границы Ctags · строки 32–35

```
34 Возвращает SessionInfo.SessionName
```

<a id="sym-146984"></a>

## FConcertSyncServerArchivedSession::GetSessionInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 38 · function

```
const FConcertSessionInfo & FConcertSyncServerArchivedSession::GetSessionInfo() const
```

Границы Ctags · строки 38–41

```
40 Возвращает SessionInfo
```

<a id="sym-146985"></a>

## FConcertSyncServerArchivedSession::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 44 · function

```
FString FConcertSyncServerArchivedSession::GetSessionWorkingDirectory() const
```

AST · строки 44–47

```
46 Возвращает SessionRootPath
```

<a id="sym-146986"></a>

## FConcertSyncServerArchivedSession::GetSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 50 · function

```
FConcertSyncSessionDatabase & FConcertSyncServerArchivedSession::GetSessionDatabase()
```

Границы Ctags · строки 50–53

```
52 Возвращает *SessionDatabase
```

<a id="sym-146987"></a>

## FConcertSyncServerArchivedSession::GetSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerArchivedSession.h, строка 56 · function

```
const FConcertSyncSessionDatabase & FConcertSyncServerArchivedSession::GetSessionDatabase() const
```

Границы Ctags · строки 56–59

```
58 Возвращает *SessionDatabase
```

<a id="sym-146988"></a>

## FConcertSyncServerLiveSession::FConcertSyncServerLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.cpp, строка 7 · function

```
FConcertSyncServerLiveSession::FConcertSyncServerLiveSession(const TSharedRef<IConcertServerSession> & InSession,const EConcertSyncSessionFlags InSessionFlags)
```

AST · строки 7–13

```
8 Инициализирует — : Session(InSession) , SessionFlags(InSessionFlags) , SessionDatabase(MakeUnique<FConcertSyncSessionDatabase>())
12 Вызывает SessionDatabase->Open(Session->GetSessionWorkingDirectory())
```

<a id="sym-146989"></a>

## FConcertSyncServerLiveSession::~FConcertSyncServerLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.cpp, строка 15 · function

```
FConcertSyncServerLiveSession::~FConcertSyncServerLiveSession()
```

AST · строки 15–19

```
17 Вызывает SessionDatabase->Close()
18 Вызывает SessionDatabase.Reset()
```

<a id="sym-146990"></a>

## FConcertSyncServerLiveSession::IsValidSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.cpp, строка 21 · function

```
bool FConcertSyncServerLiveSession::IsValidSession() const
```

Возвращает результат SessionDatabase->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает SessionDatabase->IsValid()
```

<a id="sym-146991"></a>

## FConcertSyncServerLiveSession::FConcertSyncServerLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 15 · prototype

```
FConcertSyncServerLiveSession::FConcertSyncServerLiveSession(const TSharedRef<IConcertServerSession> & InSession,const EConcertSyncSessionFlags InSessionFlags)
```

[Разбор связанной реализации](symbols-0147.md#sym-146988)

<a id="sym-146992"></a>

## FConcertSyncServerLiveSession::~FConcertSyncServerLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 16 · prototype

```
FConcertSyncServerLiveSession::~FConcertSyncServerLiveSession()
```

[Разбор связанной реализации](symbols-0147.md#sym-146989)

<a id="sym-146993"></a>

## FConcertSyncServerLiveSession::FConcertSyncServerLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 18 · prototype

```
FConcertSyncServerLiveSession::FConcertSyncServerLiveSession(const FConcertSyncServerLiveSession &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-146994"></a>

## FConcertSyncServerLiveSession::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 19 · prototype

```
FConcertSyncServerLiveSession & FConcertSyncServerLiveSession::operator =(const FConcertSyncServerLiveSession &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-146995"></a>

## FConcertSyncServerLiveSession::FConcertSyncServerLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 21 · prototype

```
FConcertSyncServerLiveSession::FConcertSyncServerLiveSession(FConcertSyncServerLiveSession &&)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-146996"></a>

## FConcertSyncServerLiveSession::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 22 · prototype

```
FConcertSyncServerLiveSession & FConcertSyncServerLiveSession::operator =(FConcertSyncServerLiveSession &&)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-146997"></a>

## FConcertSyncServerLiveSession::IsValidSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 25 · prototype

```
bool FConcertSyncServerLiveSession::IsValidSession() const
```

[Разбор связанной реализации](symbols-0147.md#sym-146990)

Комментарий исходника

```
Is this a valid session? (ie, has been successfully opened)
```

<a id="sym-146998"></a>

## FConcertSyncServerLiveSession::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 28 · function

```
IConcertServerSession & FConcertSyncServerLiveSession::GetSession()
```

Границы Ctags · строки 28–31

```
30 Возвращает *Session
```

<a id="sym-146999"></a>

## FConcertSyncServerLiveSession::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 34 · function

```
const IConcertServerSession & FConcertSyncServerLiveSession::GetSession() const
```

Границы Ctags · строки 34–37

```
36 Возвращает *Session
```

<a id="sym-147000"></a>

## FConcertSyncServerLiveSession::GetSessionFlags

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/Private/ConcertSyncServerLiveSession.h, строка 40 · function

```
EConcertSyncSessionFlags FConcertSyncServerLiveSession::GetSessionFlags() const
```

AST · строки 40–43

```
42 Возвращает SessionFlags
```

