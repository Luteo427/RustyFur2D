# Записи 1256001–1257000

[По модулям](README.md) · [Предыдущий том](symbols-1256.md) · [Следующий том](symbols-1258.md)

<a id="sym-1256001"></a>

## FLinkerDiff::HasDiffs

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 23 · prototype

```
bool FLinkerDiff::HasDiffs() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244014)

<a id="sym-1256002"></a>

## FLinkerDiff::PrintDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 25 · prototype

```
void FLinkerDiff::PrintDiff(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244015)

<a id="sym-1256003"></a>

## FLinkerDiff::Generate

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 28 · prototype

```
void FLinkerDiff::Generate(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244017)

<a id="sym-1256004"></a>

## FLinkerDiff::GenerateSummaryDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 30 · prototype

```
void FLinkerDiff::GenerateSummaryDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244018)

<a id="sym-1256005"></a>

## FLinkerDiff::GenerateNameMapDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 31 · prototype

```
void FLinkerDiff::GenerateNameMapDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244019)

<a id="sym-1256006"></a>

## FLinkerDiff::GenerateGatherableTextDataMapDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 32 · prototype

```
void FLinkerDiff::GenerateGatherableTextDataMapDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244022)

<a id="sym-1256007"></a>

## FLinkerDiff::GenerateImportMapDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 33 · prototype

```
void FLinkerDiff::GenerateImportMapDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244026)

<a id="sym-1256008"></a>

## FLinkerDiff::GenerateExportAndDependsMapDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 34 · prototype

```
void FLinkerDiff::GenerateExportAndDependsMapDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244030)

<a id="sym-1256009"></a>

## FLinkerDiff::GenerateSofPackageReferenceDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 35 · prototype

```
void FLinkerDiff::GenerateSofPackageReferenceDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244031)

<a id="sym-1256010"></a>

## FLinkerDiff::GenerateSearchableNameMapDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 36 · prototype

```
void FLinkerDiff::GenerateSearchableNameMapDiff(FLinker * LHSLinker,FLinker * RHSLinker)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244033)

<a id="sym-1256011"></a>

## FLinkerDiff::GenerateExportDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 38 · prototype

```
void FLinkerDiff::GenerateExportDiff(FLinker * LHSLinker,const FLinkerExportObject & LHSExport,const FLinkerExportObject & RHSExport)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244034)

<a id="sym-1256012"></a>

## FLinkerDiff::GenerateDependsArrayDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 39 · prototype

```
void FLinkerDiff::GenerateDependsArrayDiff(FLinker * LHSLinker,int32 LHSIndex,FLinker * RHSLinker,int32 RHSIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244035)

<a id="sym-1256013"></a>

## FLinkerDiff::GenerateSearchableNameArrayDiff

Source/Runtime/CoreUObject/Public/UObject/LinkerDiff.h, строка 40 · prototype

```
void FLinkerDiff::GenerateSearchableNameArrayDiff(const TArray<FName> & LHSNameArray,const TArray<FName> & RHSNameArray)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244038)

<a id="sym-1256014"></a>

## FLinkerInstancedPackageMap::FLinkerInstancedPackageMap

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 20 · function

```
FLinkerInstancedPackageMap::FLinkerInstancedPackageMap()
```

AST · строки 20–21

```
20 Инициализирует — : FLinkerInstancedPackageMap(EInstanceMappingDirection::OriginalToInstanced)
21 Пустое тело функции.
```

<a id="sym-1256015"></a>

## FLinkerInstancedPackageMap::FLinkerInstancedPackageMap

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 23 · function

```
FLinkerInstancedPackageMap::FLinkerInstancedPackageMap(EInstanceMappingDirection MappingDirection)
```

AST · строки 23–32

```
24 Инициализирует — : InstanceMappingDirection(MappingDirection) , bIsInstanced(false) #if WITH_EDITOR , bEnableNonEditorPath(false) #else , bEnableNonEditorPath(true)
31 Пустое тело функции.
```

<a id="sym-1256016"></a>

## FLinkerInstancedPackageMap::IsInstanced

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 34 · function

```
bool FLinkerInstancedPackageMap::IsInstanced() const
```

AST · строки 34–37

```
36 Возвращает bIsInstanced
```

<a id="sym-1256017"></a>

## FLinkerInstancedPackageMap::RemapPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 40 · function

```
FName FLinkerInstancedPackageMap::RemapPackage(const FName & PackageName,bool * bWasFoundPtr=nullptr) const
```

AST · строки 40–55

```
42 Если (const FName* RemappedName = InstancedPackageMapping.Find(FPackageId::FromName(PackageName)))
44   Если (bWasFoundPtr)
46     Записывает в *bWasFoundPtr значение true
48   Возвращает *RemappedName
50 Если (bWasFoundPtr)
52   Записывает в *bWasFoundPtr значение false
54 Возвращает PackageName
```

<a id="sym-1256018"></a>

## FLinkerInstancedPackageMap::RemapPackageId

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 57 · function

```
FPackageId FLinkerInstancedPackageMap::RemapPackageId(const FPackageId & PackageId,bool * bWasFoundPtr=nullptr) const
```

AST · строки 57–72

```
59 Если (const FName* RemappedName = InstancedPackageMapping.Find(PackageId))
61   Если (bWasFoundPtr)
63     Записывает в *bWasFoundPtr значение true
65   Возвращает FPackageId::FromName(*RemappedName)
67 Если (bWasFoundPtr)
69   Записывает в *bWasFoundPtr значение false
71 Возвращает PackageId
```

<a id="sym-1256019"></a>

## FLinkerInstancedPackageMap::AddPackageMapping

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 75 · prototype

```
void FLinkerInstancedPackageMap::AddPackageMapping(FName Original,FName Instanced)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244084)

Комментарий исходника

```
Add a mapping from a package name to a new package name. There should be no separators (. or :) in these strings.
```

<a id="sym-1256020"></a>

## FLinkerInstancedPackageMap::BuildPackageMapping

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 77 · prototype

```
void FLinkerInstancedPackageMap::BuildPackageMapping(FName Original,FName Instanced,const bool bBuildWorldPartitionCellMapping=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244085)

<a id="sym-1256021"></a>

## FLinkerInstancedPackageMap::FixupSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 79 · prototype

```
bool FLinkerInstancedPackageMap::FixupSoftObjectPath(FSoftObjectPath & InOutSoftObjectPath) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244087)

<a id="sym-1256022"></a>

## FLinkerInstancedPackageMap::ValidateAgainst

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 81 · prototype

```
bool FLinkerInstancedPackageMap::ValidateAgainst(FLinkerInstancedPackageMap & OtherPackageMap) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244086)

<a id="sym-1256023"></a>

## FLinkerInstancedPackageMap::EnableAutomationTest

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 86 · function

```
void FLinkerInstancedPackageMap::EnableAutomationTest()
```

Выполняет присваивание bEnableNonEditorPath из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bEnableNonEditorPath значение true
```

<a id="sym-1256024"></a>

## FLinkerInstancingContext::FLinkerInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 128 · prototype

```
FLinkerInstancingContext::FLinkerInstancingContext()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244062)

<a id="sym-1256025"></a>

## FLinkerInstancingContext::FLinkerInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 131 · prototype

```
FLinkerInstancingContext::FLinkerInstancingContext(const FLinkerInstancingContext &)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244066)

Комментарий исходника

```
Construct an FLinkerInstancingContext from another and share it's data
```

<a id="sym-1256026"></a>

## FLinkerInstancingContext::FLinkerInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 149 · prototype

```
FLinkerInstancingContext::FLinkerInstancingContext(const FLinkerInstancingContext & Source,EContextSharingMode Mode)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244065)

Комментарий исходника

```
Construct an FLinkerInstancingContext from another and specifying the sharing mode: 

Copy:  This will copy the ptr to the shared immutable data from the Source context, and duplicate the shared data of the Source context 

Link: * If the Source context has no shared immutable data it'll construct this context by using the Source context shared data as the 
	     immutable data for this context and create a new share data object to use for mutations specific to this context. 

	   * If the Source context has shared immutable data we copy the ptr to share it as our shared immutable data , and we copy the 
		 the shared data ptr to share it. This means the context has been linked more than 1 time. 

Share: We copy both the shared data and immutable share data ptrs. 

The Link context is intended to be used internally in the loader/linker to ensure that mappings that occur during loading have no side
effects on further loads done with the same FLinkerInstancingContext thus allowing them to be resued.
```

<a id="sym-1256027"></a>

## FLinkerInstancingContext::FLinkerInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 151 · prototype

```
FLinkerInstancingContext::FLinkerInstancingContext(TSet<FName> InTags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244063)

<a id="sym-1256028"></a>

## FLinkerInstancingContext::FLinkerInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 152 · prototype

```
FLinkerInstancingContext::FLinkerInstancingContext(bool bInSoftObjectPathRemappingEnabled)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244064)

<a id="sym-1256029"></a>

## FLinkerInstancingContext::DuplicateContext

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 154 · prototype

```
FLinkerInstancingContext FLinkerInstancingContext::DuplicateContext(const FLinkerInstancingContext & InLinkerInstancingContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244067)

<a id="sym-1256030"></a>

## FLinkerInstancingContext::IsInstanced

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 156 · prototype

```
bool FLinkerInstancingContext::IsInstanced() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244071)

<a id="sym-1256031"></a>

## FLinkerInstancingContext::RemapPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 159 · prototype

```
FName FLinkerInstancingContext::RemapPackage(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244072)

Комментарий исходника

```
Remap the package name from the import table to its instanced counterpart, otherwise return the name unmodified.
```

<a id="sym-1256032"></a>

## FLinkerInstancingContext::RemapPackageId

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 160 · prototype

```
FPackageId FLinkerInstancingContext::RemapPackageId(const FPackageId & PackageId) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244073)

<a id="sym-1256033"></a>

## FLinkerInstancingContext::RemapPath

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 166 · prototype

```
FSoftObjectPath FLinkerInstancingContext::RemapPath(const FSoftObjectPath & Path) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244074)

Комментарий исходника

```
Remap the top level asset part of the path name to its instanced counterpart, otherwise return the name unmodified. 
i.e. remaps /Path/To/Package.AssetName:Inner to /NewPath/To/NewPackage.NewAssetName:Inner
```

<a id="sym-1256034"></a>

## FLinkerInstancingContext::AddPackageMapping

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 169 · prototype

```
void FLinkerInstancingContext::AddPackageMapping(FName Original,FName Instanced)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244075)

Комментарий исходника

```
Add a mapping from a package name to a new package name. There should be no separators (. or :) in these strings.
```

<a id="sym-1256035"></a>

## FLinkerInstancingContext::AddPackageMappingFunc

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 172 · prototype

```
void FLinkerInstancingContext::AddPackageMappingFunc(TFunction<FName (FName)> InInstancedPackageMapFunc)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244076)

Комментарий исходника

```
Add a mapping function from a package name to a new package name. This function should be thread-safe, as it can be invoked from ALT.
```

<a id="sym-1256036"></a>

## FLinkerInstancingContext::AddPathMapping

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 175 · prototype

```
void FLinkerInstancingContext::AddPathMapping(FSoftObjectPath Original,FSoftObjectPath Instanced)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244077)

Комментарий исходника

```
Add a mapping from a top level asset path (/Path/To/Package.AssetName) to another.
```

<a id="sym-1256037"></a>

## FLinkerInstancingContext::AddTag

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 177 · prototype

```
void FLinkerInstancingContext::AddTag(FName NewTag)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244078)

<a id="sym-1256038"></a>

## FLinkerInstancingContext::AppendTags

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 178 · prototype

```
void FLinkerInstancingContext::AppendTags(const TSet<FName> & NewTags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244079)

<a id="sym-1256039"></a>

## FLinkerInstancingContext::HasTag

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 179 · prototype

```
bool FLinkerInstancingContext::HasTag(FName Tag) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244080)

<a id="sym-1256040"></a>

## FLinkerInstancingContext::SetSoftObjectPathRemappingEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 180 · prototype

```
void FLinkerInstancingContext::SetSoftObjectPathRemappingEnabled(bool bInSoftObjectPathRemappingEnabled)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244081)

<a id="sym-1256041"></a>

## FLinkerInstancingContext::GetSoftObjectPathRemappingEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 181 · prototype

```
bool FLinkerInstancingContext::GetSoftObjectPathRemappingEnabled() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244082)

<a id="sym-1256042"></a>

## FLinkerInstancingContext::GetInstancedPackageName

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 184 · function

```
FString FLinkerInstancingContext::GetInstancedPackageName(const FString & InOuterPackageName,const FString & InPackageName)
```

AST · строки 184–187

```
186 Возвращает FString::Printf(TEXT("%s_InstanceOf_%s"), *InOuterPackageName, *InPackageName)
```

<a id="sym-1256043"></a>

## FLinkerInstancingContext::GetInstancedPackageName

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 189 · function

```
FName FLinkerInstancingContext::GetInstancedPackageName(FName InOuterPackageName,FName InPackageName)
```

AST · строки 189–192

```
191 Возвращает *GetInstancedPackageName(InOuterPackageName.ToString(), InPackageName.ToString())
```

<a id="sym-1256044"></a>

## FLinkerInstancingContext::FixupSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 194 · prototype

```
void FLinkerInstancingContext::FixupSoftObjectPath(FSoftObjectPath & InOutSoftObjectPath) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244083)

<a id="sym-1256045"></a>

## FLinkerInstancingContext::EnableAutomationTest

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 197 · prototype

```
void FLinkerInstancingContext::EnableAutomationTest()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244068)

<a id="sym-1256046"></a>

## FLinkerInstancingContext::BuildPackageMapping

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 198 · prototype

```
void FLinkerInstancingContext::BuildPackageMapping(FName Original,FName Instanced)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244069)

<a id="sym-1256047"></a>

## FLinkerInstancingContext::FindPackageMapping

Source/Runtime/CoreUObject/Public/UObject/LinkerInstancingContext.h, строка 199 · prototype

```
bool FLinkerInstancingContext::FindPackageMapping(FName Original,FName & Instanced) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244070)

<a id="sym-1256048"></a>

## LLM_DECLARE_TAG

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 59 · prototype

```
LLM_DECLARE_TAG(UObject_Linker)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1256049"></a>

## FDependencyRef::operator ==

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 79 · function

```
bool FDependencyRef::operator ==(const FDependencyRef & Other) const
```

AST · строки 79–82

```
81 Возвращает Linker == Other.Linker && ExportIndex == Other.ExportIndex
```

<a id="sym-1256050"></a>

## FScopedCreateImportCounter::FScopedCreateImportCounter

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 101 · prototype

```
FScopedCreateImportCounter::FScopedCreateImportCounter(FLinkerLoad * Linker,int32 Index)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244101)

Комментарий исходника

```
Constructor. Called upon CreateImport() entry.
@param Linker	- Current Linker
@param Index	- Index of the current Import
```

<a id="sym-1256051"></a>

## FScopedCreateImportCounter::~FScopedCreateImportCounter

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 104 · prototype

```
FScopedCreateImportCounter::~FScopedCreateImportCounter()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244102)

Комментарий исходника

```
Destructor. Called upon CreateImport() exit.
```

<a id="sym-1256052"></a>

## FLinkerLoad::StaticType

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 158 · function

```
UE_FORCEINLINE_HINT ELinkerType::Type FLinkerLoad::StaticType()
```

Границы Ctags · строки 158–161

```
160 Возвращает ELinkerType::Load
```

<a id="sym-1256053"></a>

## FLinkerLoad::~FLinkerLoad

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 163 · prototype

```
FLinkerLoad::~FLinkerLoad()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244123)

<a id="sym-1256054"></a>

## FLinkerLoad::GetAsyncLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 179 · function

```
UE_FORCEINLINE_HINT FAsyncArchive * FLinkerLoad::GetAsyncLoader()
```

Границы Ctags · строки 179–182

```
181 Возвращает bIsAsyncLoader ? (FAsyncArchive*)Loader : nullptr
```

<a id="sym-1256055"></a>

## FLinkerLoad::GetDebugName

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 184 · function

```
FString FLinkerLoad::GetDebugName() const
```

AST · строки 184–187

```
186 Возвращает GetPackagePath().GetDebugName()
```

<a id="sym-1256056"></a>

## FLinkerLoad::GetPackagePath

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 190 · function

```
const FPackagePath & FLinkerLoad::GetPackagePath() const
```

Границы Ctags · строки 190–193

```
192 Возвращает PackagePath
```

<a id="sym-1256057"></a>

## FLinkerLoad::GetInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 195 · function

```
UE_FORCEINLINE_HINT const FLinkerInstancingContext & FLinkerLoad::GetInstancingContext() const
```

Границы Ctags · строки 195–198

```
197 Возвращает InstancingContext
```

<a id="sym-1256058"></a>

## FLinkerLoad::GetPackageTrailer

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 200 · function

```
const UE::FPackageTrailer * FLinkerLoad::GetPackageTrailer() const
```

Возвращает результат PackageTrailer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает PackageTrailer.Get()
```

<a id="sym-1256059"></a>

## FLinkerLoad::IsPackageRelocated

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 206 · function

```
bool FLinkerLoad::IsPackageRelocated() const
```

AST · строки 206–209

```
208 Возвращает bIsPackageRelocated
```

<a id="sym-1256060"></a>

## FLinkerLoad::SetPackagePath

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 232 · prototype

```
void FLinkerLoad::SetPackagePath(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244109)

Комментарий исходника

```
Set the packagepath being loaded
```

<a id="sym-1256061"></a>

## FLinkerLoad::IsContextInstanced

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 247 · prototype

```
bool FLinkerLoad::IsContextInstanced() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244273)

Комментарий исходника

```
Helper function to access the InstancingContext IsInstanced,
```

<a id="sym-1256062"></a>

## FLinkerLoad::IsSoftObjectRemappingEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 250 · prototype

```
bool FLinkerLoad::IsSoftObjectRemappingEnabled() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244274)

Комментарий исходника

```
Helper function to query if we should do any SoftObjectPath fixup
```

<a id="sym-1256063"></a>

## FLinkerLoad::FixupSoftObjectPathForInstancedPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 253 · prototype

```
void FLinkerLoad::FixupSoftObjectPathForInstancedPackage(FSoftObjectPath & InOutSoftObjectPath)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244275)

Комментарий исходника

```
Remaps SoftObjectPaths using InstancingContextRemap.
```

<a id="sym-1256064"></a>

## FLinkerLoad::SetLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 257 · prototype

```
void FLinkerLoad::SetLoader(FArchive * InLoader,bool bInLoaderNeedsEngineVersionChecks)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244110)

<a id="sym-1256065"></a>

## FLinkerLoad::GetLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 258 · function

```
FArchive * FLinkerLoad::GetLoader() const
```

AST · строки 258–258

```
258 Возвращает Loader
```

<a id="sym-1256066"></a>

## FLinkerLoad::GetLoader_Unsafe

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 266 · function

```
FArchive * FLinkerLoad::GetLoader_Unsafe() const
```

AST · строки 266–269

```
268 Возвращает Loader
```

<a id="sym-1256067"></a>

## FLinkerLoad::HasLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 271 · function

```
bool FLinkerLoad::HasLoader() const
```

Результат определяет оператор != для левого операнда Loader и правого операнда nullptr.

AST · строки 271–274

```
273 Возвращает Loader != nullptr
```

<a id="sym-1256068"></a>

## FLinkerLoad::DestroyLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 276 · prototype

```
void FLinkerLoad::DestroyLoader()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244225)

<a id="sym-1256069"></a>

## FLinkerLoad::DetachLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 284 · prototype

```
void FLinkerLoad::DetachLoader()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244226)

Комментарий исходника

```
Detaches all bulkdata currently attached to the FLinkerLoad followed by destroying the internal loader.
This is a fairly dangerous method to call as it will leave the FLinkerLoad in a state where using it as
a FArchive will cause an assert/crash. It is intended as a short/medium term fix to an internal engine
issue and will be deprecated as soon as possible.
```

<a id="sym-1256070"></a>

## FLinkerLoad::IsDestroyingLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 286 · function

```
UE_FORCEINLINE_HINT bool FLinkerLoad::IsDestroyingLoader() const
```

AST · строки 286–289

```
288 Возвращает bIsDestroyingLoader
```

<a id="sym-1256071"></a>

## FLinkerLoad::GetHashBucket

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 307 · function

```
UE_FORCEINLINE_HINT int32 FLinkerLoad::GetHashBucket(FName Object)
```

AST · строки 307–310

```
309 Возвращает GetTypeHash(Object.GetComparisonIndex()) & (ExportHashCount - 1)
```

<a id="sym-1256072"></a>

## FLinkerLoad::FindPreviousNamesForClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 328 · prototype

```
TArray<FName> FLinkerLoad::FindPreviousNamesForClass(const FString & CurrentClassPath,bool bIsInstance)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244248)

Комментарий исходника

```
Utility functions to query the object name redirects list for previous names for a class
@param CurrentClassPath The current name of the class, with a full path
@param bIsInstance If true, we're an instance, so check instance only maps as well
@return Names without path of all classes that were redirected to this name. Empty if none found.
```

<a id="sym-1256073"></a>

## FLinkerLoad::FindPreviousPathNamesForClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 337 · prototype

```
TArray<FString> FLinkerLoad::FindPreviousPathNamesForClass(const FString & CurrentClassPath,bool bIsInstance,bool bIncludeShortNames=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244249)

Комментарий исходника

```
Utility functions to query the object name redirects list for previous names for a class
@param CurrentClassPath The current name of the class, with a full path
@param bIsInstance If true, we're an instance, so check instance only maps as well
@param bIncludeShortNames If true, also include short names without a package
@return Full object paths of all classes that were redirected to this name. Empty if none found.
```

<a id="sym-1256074"></a>

## FLinkerLoad::FindNewNameForClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 344 · prototype

```
FName FLinkerLoad::FindNewNameForClass(FName OldClassName,bool bIsInstance)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244252)

Комментарий исходника

```
Utility functions to query the object name redirects list for the current name for a class
@param OldClassName An old class name, without path
@return Current name of the class. It will be None if no redirect found
```

<a id="sym-1256075"></a>

## FLinkerLoad::FindNewPathNameForClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 351 · prototype

```
FString FLinkerLoad::FindNewPathNameForClass(const FString & OldClassNameOrPathName,bool bIsInstance)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244253)

Комментарий исходника

```
Utility functions to query the object name redirects list for the current name for a class
@param OldClassNameOrPathName An old class name or pathname
@return Current full path of the class. It will be empty if no redirect found
```

<a id="sym-1256076"></a>

## FLinkerLoad::FindNewNameForEnum

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 358 · prototype

```
FName FLinkerLoad::FindNewNameForEnum(FName OldEnumName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244250)

Комментарий исходника

```
Utility functions to query the enum name redirects list for the current name for an enum
@param OldEnumName An old enum name, without path
@return Current full path of the enum. It will be None if no redirect found
```

<a id="sym-1256077"></a>

## FLinkerLoad::FindNewNameForStruct

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 365 · prototype

```
FName FLinkerLoad::FindNewNameForStruct(FName OldStructName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244251)

Комментарий исходника

```
Utility functions to query the struct name redirects list for the current name for a struct
@param OldStructName An old struct name, without path
@return Current full path of the struct. It will be None if no redirect found
```

<a id="sym-1256078"></a>

## FLinkerLoad::IsKnownMissingPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 372 · prototype

```
bool FLinkerLoad::IsKnownMissingPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244254)

Комментарий исходника

```
Utility functions to check the list of known missing packages and silence any warnings
that may have occurred on load.
@return true if the provided package is in the KnownMissingPackage list
```

<a id="sym-1256079"></a>

## FLinkerLoad::AddKnownMissingPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 377 · prototype

```
void FLinkerLoad::AddKnownMissingPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244255)

Комментарий исходника

```
Register that a package is now known missing and that it should silence future warnings/issues
```

<a id="sym-1256080"></a>

## FLinkerLoad::RemoveKnownMissingPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 383 · prototype

```
bool FLinkerLoad::RemoveKnownMissingPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244256)

Комментарий исходника

```
Register that a package is no longer known missing and that it should be searched for again in the future
@return true if the provided package was removed from the KnownMissingPackage list
```

<a id="sym-1256081"></a>

## FLinkerLoad::IsImportLazyLoadEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 390 · prototype

```
bool FLinkerLoad::IsImportLazyLoadEnabled()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244257)

<a id="sym-1256082"></a>

## FLinkerLoad::IsImportLazyLoadEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 392 · function

```
bool FLinkerLoad::IsImportLazyLoadEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 392–392

```
392 Возвращает false
```

<a id="sym-1256083"></a>

## FLinkerLoad::OnNewFileAdded

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 398 · prototype

```
void FLinkerLoad::OnNewFileAdded(const FString & Filename)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244258)

<a id="sym-1256084"></a>

## FLinkerLoad::OnPakFileMounted

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 400 · prototype

```
void FLinkerLoad::OnPakFileMounted(const IPakFile & PakFile)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244259)

<a id="sym-1256085"></a>

## FLinkerLoad::HasAnyObjectsPendingLoad

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 405 · prototype

```
bool FLinkerLoad::HasAnyObjectsPendingLoad() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244270)

Комментарий исходника

```
Checks if the linker has any objects in the export table that require loading.
```

<a id="sym-1256086"></a>

## FLinkerLoad::AddGameNameRedirect

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 410 · prototype

```
void FLinkerLoad::AddGameNameRedirect(const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244260)

Комментарий исходника

```
Add a new redirect from old game name to new game name for ImportMap
```

<a id="sym-1256087"></a>

## FLinkerLoad::SerializeBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 412 · prototype

```
bool FLinkerLoad::SerializeBulkData(FBulkData & BulkData,const FBulkDataSerializationParams & Params)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244280)

<a id="sym-1256088"></a>

## FLinkerLoad::SerializeBulkMeta

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 416 · prototype

```
void FLinkerLoad::SerializeBulkMeta(UE::BulkData::Private::FBulkMetaData & Meta,FBulkDataCookedIndex & CookedIndex,int64 & DuplicateSerialOffset,int32 ElementSize)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244281)

<a id="sym-1256089"></a>

## FLinkerLoad::FPackagePrecacheInfo::FPackagePrecacheInfo

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 519 · function

```
FLinkerLoad::FPackagePrecacheInfo::FPackagePrecacheInfo()
```

AST · строки 519–524

```
520 Инициализирует — : SynchronizationObject(NULL) , PackageData(NULL) , PackageDataSize(0)
523 Пустое тело функции.
```

<a id="sym-1256090"></a>

## FLinkerLoad::FPackagePrecacheInfo::~FPackagePrecacheInfo

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 528 · function

```
FLinkerLoad::FPackagePrecacheInfo::~FPackagePrecacheInfo()
```

AST · строки 528–531

```
530 Операция — delete SynchronizationObject
```

<a id="sym-1256091"></a>

## FLinkerLoad::ShouldReportProgress

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 546 · function

```
UE_FORCEINLINE_HINT bool FLinkerLoad::ShouldReportProgress() const
```

AST · строки 546–549

```
548 Возвращает !IsAsyncLoading() && (LoadFlags & (LOAD_Quiet | LOAD_Async)) == 0
```

<a id="sym-1256092"></a>

## FLinkerLoad::ShouldCreateThrottledSlowTask

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 552 · prototype

```
bool FLinkerLoad::ShouldCreateThrottledSlowTask() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244095)

Комментарий исходника

```
Test whether we should report progress or not based on how recently we last created a progress task
```

<a id="sym-1256093"></a>

## FLinkerLoad::PushDebugDataString

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 554 · function

```
void FLinkerLoad::PushDebugDataString(const FName & DebugData)
```

AST · строки 554–559

```
556 Вызывает FArchiveUObject::PushDebugDataString(DebugData)
557 Если ( Loader )
558   Вызывает Loader->PushDebugDataString(DebugData)
```

<a id="sym-1256094"></a>

## FLinkerLoad::PopDebugDataString

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 561 · function

```
void FLinkerLoad::PopDebugDataString()
```

AST · строки 561–566

```
563 Вызывает FArchiveUObject::PopDebugDataString()
564 Если ( Loader )
565   Вызывает Loader->PopDebugDataString()
```

<a id="sym-1256095"></a>

## FLinkerLoad::CreateActiveRedirectsMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 575 · prototype

```
void FLinkerLoad::CreateActiveRedirectsMap(const FString & GEngineIniName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244100)

Комментарий исходника

```
Add redirects to FLinkerLoad static map
```

<a id="sym-1256096"></a>

## FLinkerLoad::IsValidPackageIndex

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 580 · prototype

```
bool FLinkerLoad::IsValidPackageIndex(FPackageIndex InIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244099)

Комментарий исходника

```
Test whether the given package index is a valid import or export in this package
```

<a id="sym-1256097"></a>

## FLinkerLoad::FindImportPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 585 · prototype

```
bool FLinkerLoad::FindImportPackage(FName PackageName,FPackageIndex & PackageIdx)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244242)

Комментарий исходника

```
Locates package index for a UPackage import
```

<a id="sym-1256098"></a>

## FLinkerLoad::FindImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 590 · prototype

```
bool FLinkerLoad::FindImport(FPackageIndex OuterIndex,FName ObjectName,FPackageIndex & OutObjectIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244243)

Комментарий исходника

```
Locates package index for a given name in an outer.
```

<a id="sym-1256099"></a>

## FLinkerLoad::FindImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 597 · prototype

```
bool FLinkerLoad::FindImport(FStringView FullObjectPath,FPackageIndex & OutObjectIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244244)

Комментарий исходника

```
Finds an import given the full object path as a string.

Note: since imports are stored in an array, it needs to linearly search for _each_ import in the object path.
```

<a id="sym-1256100"></a>

## FLinkerLoad::FindImportClassAndPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 602 · prototype

```
bool FLinkerLoad::FindImportClassAndPackage(FName ClassName,FPackageIndex & ClassIdx,FPackageIndex & PackageIdx)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244245)

Комментарий исходника

```
Locates the class adjusted index and its package adjusted index for a given class name in the import map
```

<a id="sym-1256101"></a>

## FLinkerLoad::CreateImportClassAndPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 607 · prototype

```
bool FLinkerLoad::CreateImportClassAndPackage(FName ClassName,FName PackageName,FPackageIndex & ClassIdx,FPackageIndex & PackageIdx)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244247)

Комментарий исходника

```
Attempts to find the index for the given class object in the import list and adds it + its package if it does not exist
```

<a id="sym-1256102"></a>

## FLinkerLoad::FixupExportMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 612 · prototype

```
ELinkerStatus FLinkerLoad::FixupExportMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244268)

Комментарий исходника

```
Allows object instances to be converted to other classes upon loading a package
```

<a id="sym-1256103"></a>

## FLinkerLoad::HasFinishedInitialization

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 619 · function

```
UE_FORCEINLINE_HINT bool FLinkerLoad::HasFinishedInitialization() const
```

AST · строки 619–622

```
621 Возвращает bHasFinishedInitialization
```

<a id="sym-1256104"></a>

## FLinkerLoad::GetOwnerThreadId

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 625 · function

```
UE_FORCEINLINE_HINT int32 FLinkerLoad::GetOwnerThreadId() const
```

AST · строки 625–628

```
627 Возвращает OwnerThread
```

<a id="sym-1256105"></a>

## FLinkerLoad::GetLinker

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 633 · function

```
FLinker * FLinkerLoad::GetLinker()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 633–633

```
633 Возвращает this
```

<a id="sym-1256106"></a>

## FLinkerLoad::FlushCache

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 636 · prototype

```
void FLinkerLoad::FlushCache()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244269)

Комментарий исходника

```
Flush Loader Cache
```

<a id="sym-1256107"></a>

## FLinkerLoad::CreateLinker

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 649 · prototype

```
FLinkerLoad * FLinkerLoad::CreateLinker(FUObjectSerializeContext * LoadContext,UPackage * Parent,const FPackagePath & PackagePath,uint32 LoadFlags,FArchive * InLoader=nullptr,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244107)

Комментарий исходника

```
Creates and returns a FLinkerLoad object.

@param	Parent				Parent object to load into, can be NULL (most likely case)
@param	PackagePath			Path of the package on disk to load
@param	LoadFlags			Load flags determining behavior
@param	InLoader			Loader archive override
@param	InstancingContext	Context to remap package name when loading a package on disk into a package with a different name

@return	new FLinkerLoad object for Parent/ Filename
```

<a id="sym-1256108"></a>

## FLinkerLoad::Verify

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 651 · prototype

```
void FLinkerLoad::Verify()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244174)

<a id="sym-1256109"></a>

## FLinkerLoad::GetExportClassPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 653 · prototype

```
FName FLinkerLoad::GetExportClassPackage(int32 i)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244175)

<a id="sym-1256110"></a>

## FLinkerLoad::GetArchiveName

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 654 · prototype

```
FString FLinkerLoad::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244176)

<a id="sym-1256111"></a>

## FLinkerLoad::GatherExportDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 665 · prototype

```
void FLinkerLoad::GatherExportDependencies(int32 ExportIndex,TSet<FDependencyRef> & Dependencies,bool bSkipLoadedObjects=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244177)

Комментарий исходника

```
Recursively gathers the dependencies of a given export (the recursive chain of imports
and their imports, and so on)

@param ExportIndex Index into the linker's ExportMap that we are checking dependencies
@param Dependencies Set of all dependencies needed
@param bSkipLoadedObjects Whether to skip already loaded objects when gathering dependencies
```

<a id="sym-1256112"></a>

## FLinkerLoad::GatherImportDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 675 · prototype

```
void FLinkerLoad::GatherImportDependencies(int32 ImportIndex,TSet<FDependencyRef> & Dependencies,bool bSkipLoadedObjects=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244178)

Комментарий исходника

```
Recursively gathers the dependencies of a given import (the recursive chain of imports
and their imports, and so on)

@param ImportIndex Index into the linker's ImportMap that we are checking dependencies
@param Dependencies Set of all dependencies needed
@param bSkipLoadedObjects Whether to skip already loaded objects when gathering dependencies
```

<a id="sym-1256113"></a>

## FLinkerLoad::VerifyImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 688 · prototype

```
EVerifyResult FLinkerLoad::VerifyImport(int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244179)

Комментарий исходника

```
A wrapper around VerifyImportInner. If the VerifyImportInner (previously VerifyImport) fails, this function
will look for a UObjectRedirector that will point to the real location of the object. You will see this if
an object was renamed to a different package or group, but something that was referencing the object was not
not currently open. (Rename fixes up references of all loaded objects, but naturally not for ones that aren't
loaded).

@param	ImportIndex	The index into this package's ImportMap to verify
@return Verify import result
```

<a id="sym-1256114"></a>

## FLinkerLoad::LoadAllObjects

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 696 · prototype

```
void FLinkerLoad::LoadAllObjects(bool bForcePreload)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244210)

Комментарий исходника

```
Loads all objects in package.

@param bForcePreload	Whether to explicitly call Preload (serialize) right away instead of being
					called from EndLoad()
```

<a id="sym-1256115"></a>

## FLinkerLoad::ResolveResourceName

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 705 · prototype

```
FName FLinkerLoad::ResolveResourceName(FPackageIndex ResourceIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244211)

Комментарий исходника

```
Returns the ObjectName associated with the resource indicated.

@param	ResourceIndex	location of the object resource

@return	ObjectName for the FObjectResource at ResourceIndex, or NAME_None if not found
```

<a id="sym-1256116"></a>

## FLinkerLoad::ResolveResource

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 714 · prototype

```
UE_INTERNAL UObject * FLinkerLoad::ResolveResource(FPackageIndex ResourceIndex)
```

Комментарий исходника

```
Returns the Object associated with the resource indicated.

@param	ResourceIndex	location of the object resource

@return	The UObject at ResourceIndex, or nullptr if not found
```

<a id="sym-1256117"></a>

## FLinkerLoad::FindExportIndex

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 717 · prototype

```
int32 FLinkerLoad::FindExportIndex(FName ClassName,FName ClassPackage,FName ObjectName,FPackageIndex ExportOuterIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1256118"></a>

## FLinkerLoad::Preload

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 735 · prototype

```
void FLinkerLoad::Preload(UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244213)

Комментарий исходника

```
Serialize the object data for the specified object from the unreal package file.  Loads any
additional resources required for the object to be in a valid state to receive the loaded
data, such as the object's Outer, Class, or ObjectArchetype.

When this function exits, Object is guaranteed to contain the data stored that was stored on disk.

@param	Object	The object to load data for.  If the data for this object isn't stored in this
				FLinkerLoad, routes the call to the appropriate linker.  Data serialization is 
				skipped if the object has already been loaded (as indicated by the RF_NeedLoad flag
				not set for the object), so safe to call on objects that have already been loaded.
				Note that this function assumes that Object has already been initialized against
				its template object.
				If Object is a UClass and the class default object has already been created, calls
				Preload for the class default object as well.
```

<a id="sym-1256119"></a>

## FLinkerLoad::FindExistingExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 747 · prototype

```
UObject * FLinkerLoad::FindExistingExport(int32 ExportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244172)

Комментарий исходника

```
Before loading a persistent object from disk, this function can be used to discover
the object in memory. This could happen in the editor when you save a package (which
destroys the linker) and then play PIE, which would cause the Linker to be
recreated. However, the objects are still in memory, so there is no need to reload
them.

@param ExportIndex	The index of the export to hunt down
@return The object that was found, or null if it wasn't found
```

<a id="sym-1256120"></a>

## FLinkerLoad::FindExistingImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 753 · prototype

```
UObject * FLinkerLoad::FindExistingImport(int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244173)

Комментарий исходника

```
@param ImportIndex	The index of the import to hunt down
@return The object that was found, or null if it wasn't found
```

<a id="sym-1256121"></a>

## FLinkerLoad::BuildPathName

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 761 · prototype

```
void FLinkerLoad::BuildPathName(FString & OutPathName,FPackageIndex ExportIndex) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244214)

Комментарий исходника

```
Builds a string containing the full path for a resource in the export table.

@param OutPathName		[out] Will contain the full path for the resource
@param ResourceIndex		Index of a resource in the export table
```

<a id="sym-1256122"></a>

## FLinkerLoad::WillTextureBeLoaded

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 770 · prototype

```
bool FLinkerLoad::WillTextureBeLoaded(UClass * Class,int32 ExportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244215)

Комментарий исходника

```
Checks if the specified export should be loaded or not.
Performs similar checks as CreateExport().

@param ExportIndex	Index of the export to check
@return				true of the export should be loaded
```

<a id="sym-1256123"></a>

## FLinkerLoad::MarkScriptSerializationStart

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 775 · prototype

```
void FLinkerLoad::MarkScriptSerializationStart(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244240)

Комментарий исходника

```
Called when an object begins serializing property data using script serialization.
```

<a id="sym-1256124"></a>

## FLinkerLoad::MarkScriptSerializationEnd

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 780 · prototype

```
void FLinkerLoad::MarkScriptSerializationEnd(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244241)

Комментарий исходника

```
Called when an object stops serializing property data using script serialization.
```

<a id="sym-1256125"></a>

## FLinkerLoad::GetArchetypeFromLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 782 · prototype

```
UObject * FLinkerLoad::GetArchetypeFromLoader(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244246)

<a id="sym-1256126"></a>

## FLinkerLoad::FindExistingLinkerForPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 787 · prototype

```
FLinkerLoad * FLinkerLoad::FindExistingLinkerForPackage(const UPackage * Package)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244111)

Комментарий исходника

```
Looks for an existing linker for the given package, without trying to make one if it doesn't exist
```

<a id="sym-1256127"></a>

## FLinkerLoad::PRIVATE_PatchNewObjectIntoExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 798 · prototype

```
void FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(UObject * OldObject,UObject * NewObject,FUObjectSerializeContext * InLoadContext=nullptr,bool bHideGarbageObjects=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244113)

Комментарий исходника

```
Replaces OldObject's entry in its linker with NewObject, so that all subsequent loads of OldObject will return NewObject.
This is used to update instanced components that were serialized out, but regenerated during compile-on-load

OldObject will be consigned to oblivion, and NewObject will take its place.

WARNING!!!	This function is potentially very dangerous!  It should only be used at very specific times, and in very specific cases.
			If you're unsure, DON'T TRY TO USE IT!!!
```

<a id="sym-1256128"></a>

## FLinkerLoad::PRIVATE_PatchNewObjectIntoExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 800 · prototype

```
void FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(int32 OldExportIndex,UObject * NewObject,FUObjectSerializeContext * InLoadContext=nullptr,bool bHideGarbageObjects=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244114)

<a id="sym-1256129"></a>

## FLinkerLoad::PRIVATE_ForceLoadAllDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 813 · prototype

```
void FLinkerLoad::PRIVATE_ForceLoadAllDependencies(UPackage * Package)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238813)

Комментарий исходника

```
Wraps a call to the package linker's ResolveAllImports().

@param  Package    The package whose imports you want all loaded.

WARNING!!!	This function shouldn't be used carelessly, and serves as a
			hacky entrypoint to FLinkerLoad's privates. It should only 
			be used at very specific times, and in very specific cases.
			If you're unsure, DON'T TRY TO USE IT!!!
```

<a id="sym-1256130"></a>

## FLinkerLoad::InvalidateExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 819 · prototype

```
void FLinkerLoad::InvalidateExport(UObject * OldObject,bool bHideGarbageObjects=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244115)

Комментарий исходника

```
Invalidates the future loading of a specific object, so that subsequent loads will fail
This is used to invalidate sub objects of a replaced object that may no longer be valid
```

<a id="sym-1256131"></a>

## FLinkerLoad::GetPreloadingEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 822 · prototype

```
bool FLinkerLoad::GetPreloadingEnabled()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244276)

<a id="sym-1256132"></a>

## FLinkerLoad::SetPreloadingEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 823 · prototype

```
void FLinkerLoad::SetPreloadingEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244277)

<a id="sym-1256133"></a>

## FLinkerLoad::TryGetPreloadedLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 824 · prototype

```
bool FLinkerLoad::TryGetPreloadedLoader(const FPackagePath & InPackagePath,FOpenPackageResult & OutResult)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244278)

<a id="sym-1256134"></a>

## FLinkerLoad::AttachExternalReadDependency

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 835 · prototype

```
bool FLinkerLoad::AttachExternalReadDependency(FExternalReadCallback & ReadCallback)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244271)

Комментарий исходника

```
Adds external read dependency 

@return true if dependency has been added
```

<a id="sym-1256135"></a>

## FLinkerLoad::FinishExternalReadDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 842 · prototype

```
bool FLinkerLoad::FinishExternalReadDependencies(double TimeLimit)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244272)

Комментарий исходника

```
Finalizes external dependencies till time limit is exceeded

@return true if all dependencies are finished, false otherwise
```

<a id="sym-1256136"></a>

## FLinkerLoad::DoesSavedClassMatchActualClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 851 · prototype

```
bool FLinkerLoad::DoesSavedClassMatchActualClass(int32 ExportIndex) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244264)

Комментарий исходника

```
Returns a bool indicating that the class the object (specified by ExportIndex) was saved with matches the class
that it was created with. Most commonly this returns false when native user (non-coreuobject) code has required
a specific class of a specific type
```

<a id="sym-1256137"></a>

## FLinkerLoad::GetCurrentObjectAtIndex

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 857 · prototype

```
const UObject * FLinkerLoad::GetCurrentObjectAtIndex(FPackageIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244266)

Комментарий исходника

```
Helper that returns the current object (import or export) specified by package index. Does not attempt to resolve the object.
See related function: IndexToObject.
```

<a id="sym-1256138"></a>

## FLinkerLoad::FixupDuplicateExports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 862 · prototype

```
void FLinkerLoad::FixupDuplicateExports()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244267)

Комментарий исходника

```
Nulls duplicated exports and fixes indexes in ExportMap to point to original objects instead of duplicates.
```

<a id="sym-1256139"></a>

## FLinkerLoad::ReplaceExportIndexes

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 867 · prototype

```
void FLinkerLoad::ReplaceExportIndexes(const FPackageIndex & OldIndex,const FPackageIndex & NewIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244263)

Комментарий исходника

```
Replaces all instances of OldIndex in ExportMap with NewIndex.
```

<a id="sym-1256140"></a>

## FLinkerLoad::FindDirectChildExportsFromExportTable

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 874 · prototype

```
void FLinkerLoad::FindDirectChildExportsFromExportTable(int32 ExportIndex,TArray<int32> & OutChildExports)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244116)

Комментарий исходника

```
Helper for recursion in PRIVATE_ForceLoadAllDependencies; searches the Export table to find
all children of the given ExportIndex. Does not search recursively - does not find children of children.
```

<a id="sym-1256141"></a>

## FLinkerLoad::InvalidateExportIndex

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 879 · prototype

```
void FLinkerLoad::InvalidateExportIndex(int32 ExportIndex,bool bHideGarbageObjects)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244117)

Комментарий исходника

```
Recursive helper for InvalidateExport. Invalidates an export even if it does not have a UObject* in memory,
and recursively invalidates child exports.
```

<a id="sym-1256142"></a>

## FLinkerLoad::IsPackageReferenceAllowed

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 887 · prototype

```
bool FLinkerLoad::IsPackageReferenceAllowed(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244217)

Комментарий исходника

```
Validate if the current linker may reference a certain package
Checks if the reference to a certain package from this linker is legal if that package isn't externally referenceable (i.e private outiside its plugin)
@param InPackage the package to validate
@returns true if the package can be referenced from this linker
```

<a id="sym-1256143"></a>

## FLinkerLoad::CreateExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 889 · prototype

```
UObject * FLinkerLoad::CreateExport(int32 Index)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244218)

<a id="sym-1256144"></a>

## FLinkerLoad::CreateExportAndPreload

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 900 · prototype

```
UObject * FLinkerLoad::CreateExportAndPreload(int32 ExportIndex,bool bForcePreload=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244188)

Комментарий исходника

```
Creates export and preload if requested.

@param Index Index of the export in export map.
@param bForcePreload Whether to explicitly call Preload (serialize)
       right away instead of being called from EndLoad().

@return Created object.
```

<a id="sym-1256145"></a>

## FLinkerLoad::GetExportLoadClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 908 · prototype

```
UClass * FLinkerLoad::GetExportLoadClass(int32 ExportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244189)

Комментарий исходника

```
Utility function for easily retrieving the specified export's UClass.

@param  ExportIndex    Index of the export you want a class for.
@return The class that the specified export's ClassIndex references.
```

<a id="sym-1256146"></a>

## FLinkerLoad::TryCreatePlaceholderClassImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 923 · prototype

```
UClass * FLinkerLoad::TryCreatePlaceholderClassImport(int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244191)

Комментарий исходника

```
Utility function for callers to try and create a placeholder class
object in the specified import slot if it represents a class object.
This allows for objects to still be serialized even if missing its
class type on load (the data will be serialized into a property bag).

Note: If the import is already non-NULL, this will not create a
placeholder class (and the function will return NULL as a result).

@param  ImportIndex    Index of the import that may be a missing class.
@return A reference to the placeholder class (if created), otherwise NULL.
```

<a id="sym-1256147"></a>

## FLinkerLoad::CreateUniversalPlaceholders

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 930 · prototype

```
void FLinkerLoad::CreateUniversalPlaceholders()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244192)

Комментарий исходника

```
Universal placeholders force the loader to make placeholders for all objects
inferring what it can about the objects within the package and creating
placeholder imports to serve only the interests of the objects within the
package. To understand these functions simply read CreateUniversalPlaceholders
```

<a id="sym-1256148"></a>

## FLinkerLoad::TryCreateImportedPackage

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 931 · prototype

```
void FLinkerLoad::TryCreateImportedPackage(FObjectImport & Import)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244196)

<a id="sym-1256149"></a>

## FLinkerLoad::CreatePlaceholderImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 932 · prototype

```
void FLinkerLoad::CreatePlaceholderImport(FObjectImport & Import)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244197)

<a id="sym-1256150"></a>

## FLinkerLoad::TryCreatePlaceholderClassExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 933 · prototype

```
void FLinkerLoad::TryCreatePlaceholderClassExport(const FObjectExport & Export)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244198)

<a id="sym-1256151"></a>

## FLinkerLoad::TryCreateImportedClassForExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 934 · prototype

```
void FLinkerLoad::TryCreateImportedClassForExport(const FObjectExport & Export)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244200)

<a id="sym-1256152"></a>

## FLinkerLoad::TryCreateImportedClassesForImports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 935 · prototype

```
void FLinkerLoad::TryCreateImportedClassesForImports()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244201)

<a id="sym-1256153"></a>

## FLinkerLoad::ForceCreatePlaceholderClassImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 936 · prototype

```
UClass * FLinkerLoad::ForceCreatePlaceholderClassImport(FObjectImport & Import,UClass * SuperClassOverride=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244205)

<a id="sym-1256154"></a>

## FLinkerLoad::SetBoundsImpl

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 941 · prototype

```
void FLinkerLoad::SetBoundsImpl(FArchiveBounds NewBounds)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244206)

Комментарий исходника

```
FArchive bounds implementation - needed for high placeholder environments but
likely useful everywhere that can afford them:
```

<a id="sym-1256155"></a>

## FLinkerLoad::GetBoundsImpl

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 942 · prototype

```
FArchiveBounds FLinkerLoad::GetBoundsImpl() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244207)

<a id="sym-1256156"></a>

## FLinkerLoad::TryCreatePlaceholderClassForExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 954 · prototype

```
UClass * FLinkerLoad::TryCreatePlaceholderClassForExport(int32 ExportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244208)

Комментарий исходника

```
Utility function to create a placeholder class for the specified export.
This will be called if the export could not resolve its LoadClass import.
In that case, its data might still be serializable (into a property bag).

@param  ExportIndex    Index of the export that's missing its type.
@return The placeholder type that will be used to load the export's data.
```

<a id="sym-1256157"></a>

## FLinkerLoad::LoadMetaDataFromExportMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 967 · prototype

```
int32 FLinkerLoad::LoadMetaDataFromExportMap(bool bForcePreload)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244209)

Комментарий исходника

```
Looks for and loads meta data object from export map.

@param bForcePreload Whether to explicitly call Preload (serialize)
       right away instead of being called from EndLoad().

@return If found returns index of meta data object in the export map,
        INDEX_NONE otherwise.
```

<a id="sym-1256158"></a>

## FLinkerLoad::CreateImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 970 · prototype

```
UObject * FLinkerLoad::CreateImport(int32 Index)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244221)

<a id="sym-1256159"></a>

## FLinkerLoad::IsImportNative

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 980 · prototype

```
bool FLinkerLoad::IsImportNative(const int32 ImportIndex) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244220)

Комментарий исходника

```
Determines if the specified import belongs to a native "compiled in"
package (as opposed to an asset-file package). Recursive if the
specified import is not a package itself.

@param  ImportIndex    An index into the ImportMap, defining the import you wish to check.
@return True if the specified import comes from (or is) a "compiled in" package, otherwise false (it is an asset import).
```

<a id="sym-1256160"></a>

## FLinkerLoad::FindExistingLinkerForImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 991 · prototype

```
FLinkerLoad * FLinkerLoad::FindExistingLinkerForImport(int32 ImportIndex) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244112)

Комментарий исходника

```
Attempts to lookup and return the corresponding FLinkerLoad object for 
the specified import WITHOUT invoking  a load, or continuing to load 
the import package (will only return one if it has already been 
created... could still be in the process of loading).

@param  ImportIndex    Specifies the import that you would like a linker for.
@return The imports associated linker (null if it hasn't been created yet).
```

<a id="sym-1256161"></a>

## FLinkerLoad::IndexToObject

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 993 · prototype

```
UObject * FLinkerLoad::IndexToObject(FPackageIndex Index)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244222)

<a id="sym-1256162"></a>

## FLinkerLoad::DetachExport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 995 · prototype

```
void FLinkerLoad::DetachExport(int32 i)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244223)

<a id="sym-1256163"></a>

## FLinkerLoad::AttachBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1004 · prototype

```
void FLinkerLoad::AttachBulkData(UObject * Owner,FBulkData * BulkData)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244229)

Комментарий исходника

```
Attaches/ associates the passed in bulk data object with the linker.

@param	Owner		UObject owning the bulk data
@param	BulkData	Bulk data object to associate
```

<a id="sym-1256164"></a>

## FLinkerLoad::AttachBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1005 · prototype

```
void FLinkerLoad::AttachBulkData(UE::Serialization::FEditorBulkData * BulkData)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244230)

<a id="sym-1256165"></a>

## FLinkerLoad::DetachBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1012 · prototype

```
void FLinkerLoad::DetachBulkData(FBulkData * BulkData,bool bEnsureBulkDataIsLoaded)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244231)

Комментарий исходника

```
Detaches the passed in bulk data object from the linker.

@param	BulkData	Bulk data object to detach
@param	bEnsureBulkDataIsLoaded	Whether to ensure that the bulk data is loaded before detaching
```

<a id="sym-1256166"></a>

## FLinkerLoad::DetachBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1013 · prototype

```
void FLinkerLoad::DetachBulkData(UE::Serialization::FEditorBulkData * BulkData,bool bEnsureBulkDataIsLoaded)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244232)

<a id="sym-1256167"></a>

## FLinkerLoad::DetachAllBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1020 · prototype

```
void FLinkerLoad::DetachAllBulkData(bool bEnsureBulkDataIsLoaded)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244233)

<a id="sym-1256168"></a>

## FLinkerLoad::LoadAndDetachAllBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1026 · prototype

```
void FLinkerLoad::LoadAndDetachAllBulkData()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244224)

Комментарий исходника

```
Detaches linker from bulk data.
```

<a id="sym-1256169"></a>

## FLinkerLoad::Detach

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1031 · prototype

```
void FLinkerLoad::Detach()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244228)

Комментарий исходника

```
Detaches linker from bulk data and exports and removes itself from array of loaders.
```

<a id="sym-1256170"></a>

## FLinkerLoad::DetachExports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1036 · prototype

```
void FLinkerLoad::DetachExports()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244227)

Комментарий исходника

```
Only detaches the linker from its exports and the reset their cached state in the linker without touching bulkdata or underlying loader
```

<a id="sym-1256171"></a>

## FLinkerLoad::Precache

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1056 · function

```
bool FLinkerLoad::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 1056–1063

```
1058 Ветка препроцессора — #if WITH_EDITOR
1059   Вызывает checkf(!bDetachedLoader, TEXT("Attempting to call ::Precache on a FLinkerLoad that has previously called ::DetachLoader"))
1062 Возвращает Loader->Precache(PrecacheOffset, PrecacheSize)
```

<a id="sym-1256172"></a>

## FLinkerLoad::Seek

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1065 · function

```
void FLinkerLoad::Seek(int64 InPos)
```

AST · строки 1065–1072

```
1067 Ветка препроцессора — #if WITH_EDITOR
1068   Вызывает checkf(!bDetachedLoader, TEXT("Attempting to call ::Seek on a FLinkerLoad that has previously called ::DetachLoader"))
1071 Вызывает Loader->Seek(InPos)
```

<a id="sym-1256173"></a>

## FLinkerLoad::Tell

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1074 · function

```
int64 FLinkerLoad::Tell()
```

AST · строки 1074–1081

```
1076 Ветка препроцессора — #if WITH_EDITOR
1077   Вызывает checkf(!bDetachedLoader, TEXT("Attempting to call ::Tell on a FLinkerLoad that has previously called ::DetachLoader"))
1080 Возвращает Loader->Tell()
```

<a id="sym-1256174"></a>

## FLinkerLoad::TotalSize

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1083 · function

```
int64 FLinkerLoad::TotalSize()
```

AST · строки 1083–1090

```
1085 Ветка препроцессора — #if WITH_EDITOR
1086   Вызывает checkf(!bDetachedLoader, TEXT("Attempting to call ::TotalSize on a FLinkerLoad that has previously called ::DetachLoader"))
1089 Возвращает Loader->TotalSize()
```

<a id="sym-1256175"></a>

## FLinkerLoad::Serialize

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1094 · function

```
void FLinkerLoad::Serialize(void * V,int64 Length)
```

AST с фрагментами · строки 1094–1129

```
1096 Ветка препроцессора — #if WITH_EDITOR
1097   Вызывает checkf(!bDetachedLoader, TEXT("Attempting to call ::Serialize on a FLinkerLoad that has previously called ::DetachLoader"))
1100 Ветка препроцессора — #if WITH_EDITOR
1104   Ветка препроцессора — #if UE_INTERNAL_LINKER_BOUNDS
1106     Объявляет — const bool bOutOfBounds = CurrentBounds == FArchiveBounds() ? false : Tell() + Length > CurrentBounds.BoundsBasis + CurrentBounds.BoundsSize;
1110   Если (UNLIKELY(IsLoadingToPropertyBagObject() && !bIsSerializingScriptProperties))
1112     Вызывает Loader->Seek(Tell() + Length)
1114   Ветка препроцессора — #if UE_INTERNAL_LINKER_BOUNDS
1115     Вложенное определение — else if (UNLIKELY(bOutOfBounds))
1124   Операция — else
1127 Вызывает Loader->Serialize(V, Length)
```

<a id="sym-1256176"></a>

## FLinkerLoad::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1131 · prototype

```
FArchive & FLinkerLoad::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244234)

<a id="sym-1256177"></a>

## FLinkerLoad::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1132 · function

```
FArchive & FLinkerLoad::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 1132–1139

```
1134 Объявляет — FArchive& Ar = *this;
1135 Объявляет — FUniqueObjectGuid ID;
1136 Операция — Ar << ID
1137 Записывает в LazyObjectPtr значение ID
1138 Возвращает Ar
```

<a id="sym-1256178"></a>

## FLinkerLoad::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1141 · prototype

```
FArchive & FLinkerLoad::operator <<(FObjectPtr & ObjectPtr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244235)

<a id="sym-1256179"></a>

## FLinkerLoad::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1142 · prototype

```
FArchive & FLinkerLoad::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244237)

<a id="sym-1256180"></a>

## FLinkerLoad::BadSoftObjectPathError

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1144 · prototype

```
void FLinkerLoad::BadSoftObjectPathError(int32 SoftObjIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244238)

<a id="sym-1256181"></a>

## FLinkerLoad::BadNameIndexError

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1145 · prototype

```
void FLinkerLoad::BadNameIndexError(int32 NameIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244239)

<a id="sym-1256182"></a>

## FLinkerLoad::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1147 · function

```
FArchive & FLinkerLoad::operator <<(FName & Name)
```

Границы Ctags · строки 1147–1171

```
1149 Объявляет — FArchive& Ar = *this;
1150 Объявляет — int32 NameIndex;
1151 Операция — Ar << NameIndex
1152 Объявляет — int32 Number = 0;
1153 Операция — Ar << Number
1155 Если (NameMap.IsValidIndex(NameIndex))
1158   Объявляет — FNameEntryId MappedName = NameMap[NameIndex];
1161   Записывает в Name значение FName::CreateFromDisplayId(MappedName, Number)
1163 Иначе
1165   Записывает в Name значение FName()
1166   Вызывает BadNameIndexError(NameIndex)
1167   Вызывает SetCriticalError()
1170 Возвращает *this
```

<a id="sym-1256183"></a>

## FLinkerLoad::SetSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1173 · function

```
void FLinkerLoad::SetSerializedProperty(FProperty * InProperty)
```

AST · строки 1173–1177

```
1175 Вызывает FArchiveUObject::SetSerializedProperty(InProperty)
1176 Вызывает Loader->SetSerializedProperty(InProperty)
```

<a id="sym-1256184"></a>

## FLinkerLoad::SetSerializedPropertyChain

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1178 · function

```
void FLinkerLoad::SetSerializedPropertyChain(const FArchiveSerializedPropertyChain * InSerializedPropertyChain,class FProperty * InSerializedPropertyOverride=nullptr)
```

AST · строки 1178–1183

```
1181 Вызывает FArchiveUObject::SetSerializedPropertyChain(InSerializedPropertyChain, InSerializedPropertyOverride)
1182 Вызывает Loader->SetSerializedPropertyChain(InSerializedPropertyChain, InSerializedPropertyOverride)
```

<a id="sym-1256185"></a>

## FLinkerLoad::PushSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1184 · function

```
void FLinkerLoad::PushSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 1184–1188

```
1186 Вызывает FArchive::PushSerializedProperty(InProperty, bIsEditorOnlyProperty)
1187 Вызывает Loader->PushSerializedProperty(InProperty, bIsEditorOnlyProperty)
```

<a id="sym-1256186"></a>

## FLinkerLoad::PopSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1189 · function

```
void FLinkerLoad::PopSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 1189–1193

```
1191 Вызывает FArchive::PopSerializedProperty(InProperty, bIsEditorOnlyProperty)
1192 Вызывает Loader->PopSerializedProperty(InProperty, bIsEditorOnlyProperty)
```

<a id="sym-1256187"></a>

## FLinkerLoad::IsEditorOnlyPropertyOnTheStack

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1195 · function

```
bool FLinkerLoad::IsEditorOnlyPropertyOnTheStack() const
```

Возвращает результат Loader->IsEditorOnlyPropertyOnTheStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1198

```
1197 Возвращает Loader->IsEditorOnlyPropertyOnTheStack()
```

<a id="sym-1256188"></a>

## FLinkerLoad::SetDebugSerializationFlags

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1201 · function

```
void FLinkerLoad::SetDebugSerializationFlags(uint32 InCustomFlags)
```

AST · строки 1201–1205

```
1203 Вызывает FArchiveUObject::SetDebugSerializationFlags(InCustomFlags)
1204 Вызывает Loader->SetDebugSerializationFlags(InCustomFlags)
```

<a id="sym-1256189"></a>

## FLinkerLoad::VerifyImportInner

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1219 · prototype

```
bool FLinkerLoad::VerifyImportInner(const int32 ImportIndex,FString & WarningSuffix)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244184)

Комментарий исходника

```
Safely verify that an import in the ImportMap points to a good object. This decides whether or not
a failure to load the object redirector in the wrapper is a fatal error or not (return value)

@param	i				The index into this packages ImportMap to verify
@param	WarningSuffix	[out] additional information about the load failure that should be appended to
						the name of the object in the load failure dialog.

@return true if the wrapper should crash if it can't find a good object redirector to load
```

<a id="sym-1256190"></a>

## FLinkerLoad::CreateLinkerAsync

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1236 · prototype

```
FLinkerLoad * FLinkerLoad::CreateLinkerAsync(FUObjectSerializeContext * LoadContext,UPackage * Parent,const FPackagePath & PackagePath,uint32 LoadFlags,const FLinkerInstancingContext * InstancingContext,TFunction<void ()> && InSummaryReadyCallback)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244118)

Комментарий исходника

```
Creates a FLinkerLoad object for async creation. Tick has to be called manually till it returns
true in which case the returned linker object has finished the async creation process.

@param	Parent				Parent object to load into, can be NULL (most likely case)
@param	PackagePath			Path of the package data to load
@param	LoadFlags			Load flags determining behavior
@param	InstancingContext	Context to remap package name when loading a package on disk into a package with a different name

@return	new FLinkerLoad object for Parent/ Filename
```

<a id="sym-1256191"></a>

## FLinkerLoad::Tick

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1251 · prototype

```
ELinkerStatus FLinkerLoad::Tick(float InTimeLimit,bool bInUseTimeLimit,bool bInUseFullTimeLimit,TMap<TPair<FName,FPackageIndex>,FPackageIndex> * ObjectNameWithOuterToExportMap)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244120)

Комментарий исходника

```
Ticks an in-flight linker and spends InTimeLimit seconds on creation. This is a soft time limit used
if bInUseTimeLimit is true.

@param	InTimeLimit		Soft time limit to use if bInUseTimeLimit is true
@param	bInUseTimeLimit	Whether to use a (soft) timelimit
@param	bInUseFullTimeLimit	Whether to use the entire time limit, even if blocked on I/O

@return	true if linker has finished creation, false if it is still in flight
```

<a id="sym-1256192"></a>

## FLinkerLoad::FLinkerLoad

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1261 · prototype

```
FLinkerLoad::FLinkerLoad(UPackage * InParent,const FPackagePath & PackagePath,uint32 InLoadFlags,FLinkerInstancingContext InstancingContext=FLinkerInstancingContext ())
```

[Разбор связанной реализации](symbols-1245.md#sym-1244122)

Комментарий исходника

```
Private constructor, passing arguments through from CreateLinker.

@param	Parent				Parent object to load into, can be NULL (most likely case)
@param	PackagePath			Path of the package data to load
@param	LoadFlags			Load flags determining behavior
@param	InstancingContext	The instancing context for remapping imports if needed.
```

<a id="sym-1256193"></a>

## FLinkerLoad::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1271 · prototype

```
bool FLinkerLoad::IsTimeLimitExceeded(const TCHAR * CurrentTask,int32 Granularity=1)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244124)

Комментарий исходника

```
Returns whether the time limit allotted has been exceeded, if enabled.

@param CurrentTask	description of current task performed for logging spilling over time limit
@param Granularity	Granularity on which to check timing, useful in cases where FPlatformTime::Seconds is slow (e.g. PC)

@return true if time limit has been exceeded (and is enabled), false otherwise (including if time limit is disabled)
```

<a id="sym-1256194"></a>

## FLinkerLoad::CreateLoader

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1276 · prototype

```
ELinkerStatus FLinkerLoad::CreateLoader(TFunction<void ()> && InSummaryReadyCallback)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244126)

Комментарий исходника

```
Creates loader used to serialize content.
```

<a id="sym-1256195"></a>

## FLinkerLoad::ProcessPackageSummary

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1280 · prototype

```
ELinkerStatus FLinkerLoad::ProcessPackageSummary(TMap<TPair<FName,FPackageIndex>,FPackageIndex> * ObjectNameWithOuterToExportMap)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244119)

<a id="sym-1256196"></a>

## FLinkerLoad::SerializePackageFileSummary

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1285 · prototype

```
ELinkerStatus FLinkerLoad::SerializePackageFileSummary()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244139)

Комментарий исходника

```
Start the process of serializing the package file summary if needed
```

<a id="sym-1256197"></a>

## FLinkerLoad::SerializePackageFileSummaryInternal

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1290 · prototype

```
ELinkerStatus FLinkerLoad::SerializePackageFileSummaryInternal()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244129)

Комментарий исходника

```
Does the actual serialization of  the package file summary.
```

<a id="sym-1256198"></a>

## FLinkerLoad::UpdateFromPackageFileSummary

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1295 · prototype

```
ELinkerStatus FLinkerLoad::UpdateFromPackageFileSummary()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244140)

Комментарий исходника

```
Updates the linker, loader and root package with data from the package file summary.
```

<a id="sym-1256199"></a>

## FLinkerLoad::SerializePackageTrailer

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1300 · prototype

```
ELinkerStatus FLinkerLoad::SerializePackageTrailer()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244143)

Комментарий исходника

```
Serializes the header for the package trailer, allowing us to identify the payloads of the package
```

<a id="sym-1256200"></a>

## FLinkerLoad::SerializeNameMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1305 · prototype

```
ELinkerStatus FLinkerLoad::SerializeNameMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244146)

Комментарий исходника

```
Serializes the name map.
```

<a id="sym-1256201"></a>

## FLinkerLoad::SerializeSoftObjectPathList

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1310 · prototype

```
ELinkerStatus FLinkerLoad::SerializeSoftObjectPathList()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244147)

Комментарий исходника

```
Serializes the soft object map.
```

<a id="sym-1256202"></a>

## FLinkerLoad::SerializeImportMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1315 · prototype

```
ELinkerStatus FLinkerLoad::SerializeImportMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244149)

Комментарий исходника

```
Serializes the import map.
```

<a id="sym-1256203"></a>

## FLinkerLoad::FixupImportMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1320 · prototype

```
ELinkerStatus FLinkerLoad::FixupImportMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244150)

Комментарий исходника

```
Fixes up the import map, performing remapping for backward compatibility and such.
```

<a id="sym-1256204"></a>

## FLinkerLoad::PopulateInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1325 · prototype

```
ELinkerStatus FLinkerLoad::PopulateInstancingContext()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244153)

Комментарий исходника

```
Generate remapping for the instancing context if this is an instanced package.
```

<a id="sym-1256205"></a>

## FLinkerLoad::RelocateReferences

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1327 · prototype

```
ELinkerStatus FLinkerLoad::RelocateReferences()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244156)

<a id="sym-1256206"></a>

## FLinkerLoad::ApplyInstancingContext

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1329 · prototype

```
ELinkerStatus FLinkerLoad::ApplyInstancingContext()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244157)

<a id="sym-1256207"></a>

## FLinkerLoad::SerializeExportMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1334 · prototype

```
ELinkerStatus FLinkerLoad::SerializeExportMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244158)

Комментарий исходника

```
Serializes the export map.
```

<a id="sym-1256208"></a>

## FLinkerLoad::ConstructExportsReaders

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1340 · prototype

```
ELinkerStatus FLinkerLoad::ConstructExportsReaders()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244161)

Комментарий исходника

```
Create the export readers.
```

<a id="sym-1256209"></a>

## FLinkerLoad::SerializeMetaData

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1347 · prototype

```
ELinkerStatus FLinkerLoad::SerializeMetaData()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244162)

Комментарий исходника

```
Serializes the depends map.
```

<a id="sym-1256210"></a>

## FLinkerLoad::SerializeDependsMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1353 · prototype

```
ELinkerStatus FLinkerLoad::SerializeDependsMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244163)

Комментарий исходника

```
Serializes the depends map.
```

<a id="sym-1256211"></a>

## FLinkerLoad::SerializePreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1358 · prototype

```
ELinkerStatus FLinkerLoad::SerializePreloadDependencies()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244164)

Комментарий исходника

```
Serializes the preload dependencies.
```

<a id="sym-1256212"></a>

## FLinkerLoad::SerializeDataResourceMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1363 · prototype

```
ELinkerStatus FLinkerLoad::SerializeDataResourceMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244165)

Комментарий исходника

```
Serializes the data resource map.
```

<a id="sym-1256213"></a>

## FLinkerLoad::SerializeImportTypeHierarchies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1369 · prototype

```
FLinkerLoad::ELinkerStatus FLinkerLoad::SerializeImportTypeHierarchies()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244166)

Комментарий исходника

```
Serializes the import type hierarchy map.
```

<a id="sym-1256214"></a>

## FLinkerLoad::AddDynamicImports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1374 · prototype

```
ELinkerStatus FLinkerLoad::AddDynamicImports()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244167)

Комментарий исходника

```
Handle class callbacks for each export.
```

<a id="sym-1256215"></a>

## FLinkerLoad::ResetStatusInfo

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1378 · prototype

```
void FLinkerLoad::ResetStatusInfo()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244125)

Комментарий исходника

```
Sets the basic linker archive info
```

<a id="sym-1256216"></a>

## FLinkerLoad::SerializeGatherableTextDataMap

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1383 · prototype

```
ELinkerStatus FLinkerLoad::SerializeGatherableTextDataMap(bool bForceEnableForCommandlet=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244148)

Комментарий исходника

```
Serializes the gatherable text data container.
```

<a id="sym-1256217"></a>

## FLinkerLoad::SerializeThumbnails

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1388 · prototype

```
ELinkerStatus FLinkerLoad::SerializeThumbnails(bool bForceEnableForCommandlet=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244168)

Комментарий исходника

```
Serializes thumbnails
```

<a id="sym-1256218"></a>

## FLinkerLoad::ForceBlueprintFinalization

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1391 · prototype

```
void FLinkerLoad::ForceBlueprintFinalization()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238821)

Комментарий исходника

```
Inform the archive that blueprint finalization is pending.
```

<a id="sym-1256219"></a>

## FLinkerLoad::IsBlueprintFinalizationPending

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1402 · prototype

```
bool FLinkerLoad::IsBlueprintFinalizationPending() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238822)

Комментарий исходника

```
Query method to help handle recursive behavior. When this returns true,
this linker is in the middle of, or is about to call FinalizeBlueprint()
(for a blueprint class somewhere in the current callstack). Needed when
we get to finalizing a sub-class before we've finished finalizing its
super (so we know we need to finish finalizing the super first).

@return True if FinalizeBlueprint() is currently being ran (or about to be ran) for an export (Blueprint) class.
```

<a id="sym-1256220"></a>

## FLinkerLoad::RequestPlaceholderValue

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1418 · prototype

```
UObject * FLinkerLoad::RequestPlaceholderValue(const FProperty * Property,const UClass * ObjectType,const TCHAR * ObjectPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238827)

Комментарий исходника

```
Gives external code the ability to create FLinkerPlaceholderBase objects
in place of loads that may violate the LOAD_DeferDependencyLoads state.
This will only produce a placeholder if LOAD_DeferDependencyLoads is set
for this linker.

NOTE: For now, this will only produce UClass placeholders, as that is the 
      only type we've identified needing.

@param  Property		 The property for which you want to defer loading the value.
@param  ObjectType    The expected type of the object you want to defer loading of.
@param  ObjectPath    The full object/package path for the expected object.
@return A FLinkerPlaceholderBase UObject that can be used in place of the import dependency.
```

<a id="sym-1256221"></a>

## FLinkerLoad::RegenerateBlueprintClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1428 · prototype

```
bool FLinkerLoad::RegenerateBlueprintClass(UClass * LoadClass,UObject * ExportObject)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238787)

Комментарий исходника

```
Regenerates/Refreshes a blueprint class

@param	LoadClass		Instance of the class currently being loaded and which is the parent for the blueprint
@param	ExportObject	Current object bein exported
@return	Returns true if regeneration was successful, otherwise false
```

<a id="sym-1256222"></a>

## FLinkerLoad::DeferPotentialCircularImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1437 · prototype

```
bool FLinkerLoad::DeferPotentialCircularImport(const int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238800)

Комментарий исходника

```
Determines if the specified import should be deferred. If so, it will 
instantiate a placeholder object in its place.

@param  ImportIndex    An index into this linker's ImportMap, specifying which import to check.
@return True if the specified import was deferred, other wise false (it is ok to load it).
```

<a id="sym-1256223"></a>

## FLinkerLoad::IsSuppressableBlueprintImportError

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1446 · prototype

```
bool FLinkerLoad::IsSuppressableBlueprintImportError(int32 ImportIndex) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238802)

Комментарий исходника

```
Determines if the Object Import error should be suppressed

@param  ImportIndex    Internal index into this linker's ImportMap, references the import to check for suppression.
@return True if the import error should be suppressed
```

<a id="sym-1256224"></a>

## FLinkerLoad::IsLoadingToPropertyBagObject

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1449 · prototype

```
bool FLinkerLoad::IsLoadingToPropertyBagObject() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244279)

Комментарий исходника

```
@return True when the loader is serializing to a property bag placeholder object.
```

<a id="sym-1256225"></a>

## FLinkerLoad::DeferExportCreation

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1462 · prototype

```
bool FLinkerLoad::DeferExportCreation(const int32 ExportIndex,UObject * Outer)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238805)

Комментарий исходника

```
Stubs in a ULinkerPlaceholderExportObject for the specified export (if 
one is required, meaning: the export's LoadClass is not fully formed). 
This should rarely happen, but has been seen in cyclic Blueprint 
scenarios involving Blueprinted components.

@param  ExportIndex    Identifies the export you want deferred.
@param Outer			The outer of the export to potentially defer
@return True if the export has been deferred (and should not be loaded).
```

<a id="sym-1256226"></a>

## FLinkerLoad::FindCDOExportIndex

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1472 · prototype

```
int32 FLinkerLoad::FindCDOExportIndex(UClass * LoadClass)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238806)

Комментарий исходника

```
Iterates through this linker's ExportMap, looking for the corresponding
class-default-object for the specified class (assumes that the supplied 
class is an export itself, making this a Blueprint package).

@param  LoadClass    The Blueprint class that this linker is in charge of loading (also belonging to its ExportMap).
@return An index into this linker's ExportMap array (INDEX_NONE if the CDO wasn't found).
```

<a id="sym-1256227"></a>

## FLinkerLoad::ResolveDeferredDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1480 · prototype

```
void FLinkerLoad::ResolveDeferredDependencies(UStruct * LoadStruct)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238809)

Комментарий исходника

```
Combs the ImportMap for any imports that were deferred, and then creates 
them (via CreateImport).

@param  LoadStruct    The (Blueprint) class or struct that you want resolved (so that it no longer contains dependency placeholders).
```

<a id="sym-1256228"></a>

## FLinkerLoad::ResolveDependencyPlaceholder

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1493 · prototype

```
int32 FLinkerLoad::ResolveDependencyPlaceholder(class FLinkerPlaceholderBase * Placeholder,UClass * ReferencingClass=nullptr,const FName ObjectPath=NAME_None)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238812)

Комментарий исходника

```
Loads the import that the Placeholder was initially stubbed in for (NOTE:
this could cause recursive behavior), and then replaces all known 
placeholder references with the proper class.

@param  Placeholder		A ULinkerPlaceholderClass that was substituted in place of a deferred dependency.
@param  ReferencingClass	The (Blueprint) class that was loading, while we deferred dependencies (now referencing the placeholder).
@param  ObjectPath		Optional param that denotes the full object/package path for the object the placeholder is supposed to represent 
                         (used when the passed placeholder is not tied to an import in the linker's ImportMap).
@return The number of placeholder references replaced (could be none, if this was recursively resolved).
```

<a id="sym-1256229"></a>

## FLinkerLoad::HasUnresolvedDependencies

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1503 · prototype

```
bool FLinkerLoad::HasUnresolvedDependencies() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238811)

Комментарий исходника

```
Query method to help catch recursive behavior. When this returns true, a 
dependency placeholder is in the middle of being resolved by 
ResolveDependencyPlaceholder(). Used so a nested call would know to 
complete that placeholder before continuing.

@return True if ResolveDependencyPlaceholder() is being ran on a placeholder that has yet to be resolved.
```

<a id="sym-1256230"></a>

## FLinkerLoad::ResolveAllImports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1511 · prototype

```
void FLinkerLoad::ResolveAllImports()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238814)

Комментарий исходника

```
Iterates through the ImportMap and calls CreateImport() for every entry, 
creating/loading each import as we go. This also makes sure that class 
imports have had ResolveDeferredDependencies() completely executed for 
them (even those already running through it earlier in the callstack).
```

<a id="sym-1256231"></a>

## FLinkerLoad::FinalizeBlueprint

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1519 · prototype

```
void FLinkerLoad::FinalizeBlueprint(UClass * LoadClass)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238815)

Комментарий исходника

```
Takes the supplied serialized class and serializes in its CDO, then 
regenerates both.

@param  LoadClass    The loaded blueprint class (assumes that it has been fully loaded/serialized).
```

<a id="sym-1256232"></a>

## FLinkerLoad::ResolveDeferredExports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1531 · prototype

```
void FLinkerLoad::ResolveDeferredExports(UClass * LoadClass)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238817)

Комментарий исходника

```
Combs the ExportMap for any stubbed in ULinkerPlaceholderExportObjects,
and finalizes the real export's class before actually creating it
(exports are deferred when their class isn't fully formed at the time
CreateExport() is called). Also, this function ensures that deferred CDO  
serialization is executed (expects its class to be fully resolved at this
point).

@param  LoadClass    A fully loaded/serialized class that may have property references to placeholder export objects (in need of fix-up).
```

<a id="sym-1256233"></a>

## FLinkerLoad::ResolvePlaceholder

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1534 · prototype

```
void FLinkerLoad::ResolvePlaceholder(ULinkerPlaceholderExportObject * Placeholder)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238819)

Комментарий исходника

```
Called when a class is loaded and its now safe to load deferred instances
```

<a id="sym-1256234"></a>

## FLinkerLoad::ResolvedDeferredSubobjects

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1537 · prototype

```
void FLinkerLoad::ResolvedDeferredSubobjects(ULinkerPlaceholderExportObject * OwningPlaceholder)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238820)

Комментарий исходника

```
Helper function to recursively resolve placeholders that were waiting for their outer
```

<a id="sym-1256235"></a>

## FLinkerLoad::ForceRegenerateClass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1554 · prototype

```
bool FLinkerLoad::ForceRegenerateClass(UClass * ImportClass)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238823)

Комментарий исходника

```
Sometimes we have to instantiate an export object that is of an imported 
type, and sometimes in those scenarios (thanks to cyclic dependencies) 
the type class could be a Blueprint type that is half resolved. To avoid
having to re-instance objects on load, we have to ensure that the class
is fully regenerated before we spawn any instances of it. That's where 
this function comes in. It will make sure that the specified class is 
fully loaded, finalized, and regenerated.

NOTE: be wary, if called in the wrong place, then this could introduce 
      nasty infinite recursion!

@param  ImportClass    The class you want to make sure is fully regenerated.
@return True if the class could be regenerated (false if it didn't have its linker set).
```

<a id="sym-1256236"></a>

## FLinkerLoad::IsExportBeingResolved

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1566 · prototype

```
bool FLinkerLoad::IsExportBeingResolved(int32 ExportIndex)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238824)

Комментарий исходника

```
Checks to see if an export (or one up its outer chain) is currently 
in the middle of having its class dependency force-regenerated. This 
function is meant to help avoid unnecessary recursion, as 
ForceRegenerateClass() does nothing itself to stave off infinite 
recursion.

@param  ExportIndex    Identifies the export you're about to call CreateExport() on.
@return True if the specified export's class (or one up its outer chain) is currently being force-regenerated.
```

<a id="sym-1256237"></a>

## FLinkerLoad::ResetDeferredLoadingState

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1568 · prototype

```
void FLinkerLoad::ResetDeferredLoadingState()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238825)

<a id="sym-1256238"></a>

## FLinkerLoad::HasPerformedFullExportResolvePass

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1570 · prototype

```
bool FLinkerLoad::HasPerformedFullExportResolvePass()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238826)

<a id="sym-1256239"></a>

## FLinkerLoad::FindImport

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1573 · prototype

```
UObject * FLinkerLoad::FindImport(UClass * ImportClass,UObject * ImportOuter,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238828)

Комментарий исходника

```
Finds import, tries to fall back to dynamic class if the object could not be found
```

<a id="sym-1256240"></a>

## FLinkerLoad::FindImportFast

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1575 · prototype

```
UObject * FLinkerLoad::FindImportFast(UClass * ImportClass,UObject * ImportOuter,FName Name,bool bFindObjectbyName=false)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238829)

Комментарий исходника

```
Finds import, tries to fall back to dynamic class if the object could not be found
```

<a id="sym-1256241"></a>

## FLinkerLoad::CreateExportHash

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1611 · prototype

```
ELinkerStatus FLinkerLoad::CreateExportHash()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244169)

Комментарий исходника

```
0 *00 0C0r0e0ates the export hash.
```

<a id="sym-1256242"></a>

## FLinkerLoad::FindExistingExports

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1618 · prototype

```
ELinkerStatus FLinkerLoad::FindExistingExports()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244170)

Комментарий исходника

```
Finds existing exports in memory and matches them up with this linker. This is required for PIE to work correctly
and also for script compilation as saving a package will reset its linker and loading will reload/ replace existing
objects without a linker.
```

<a id="sym-1256243"></a>

## FLinkerLoad::FinalizeCreation

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1623 · prototype

```
ELinkerStatus FLinkerLoad::FinalizeCreation(TMap<TPair<FName,FPackageIndex>,FPackageIndex> * ObjectNameWithOuterToExportMap)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244171)

Комментарий исходника

```
Finalizes linker creation, adding linker to loaders array and potentially verifying imports.
```

<a id="sym-1256244"></a>

## FLinkerLoad::GetExportSlot

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1633 · prototype

```
FStructuredArchiveSlot FLinkerLoad::GetExportSlot(FPackageIndex InExportIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244159)

Комментарий исходника

```
Function to get a slot for a given export
```

<a id="sym-1256245"></a>

## IsEnforcePackageCompatibleVersionCheck

Source/Runtime/CoreUObject/Public/UObject/LinkerLoad.h, строка 1637 · prototype

```
bool IsEnforcePackageCompatibleVersionCheck()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244097)

<a id="sym-1256246"></a>

## FLinkerSave::StaticType

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 51 · function

```
UE_FORCEINLINE_HINT ELinkerType::Type FLinkerSave::StaticType()
```

Границы Ctags · строки 51–54

```
53 Возвращает ELinkerType::Save
```

<a id="sym-1256247"></a>

## FLinkerSave::~FLinkerSave

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 56 · prototype

```
FLinkerSave::~FLinkerSave()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244427)

<a id="sym-1256248"></a>

## FLinkerSave::FLinkerSave

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 145 · prototype

```
FLinkerSave::FLinkerSave(UPackage * InParent,const TCHAR * InFilename,bool bForceByteSwapping,bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244419)

Комментарий исходника

```
Constructor for file writer
```

<a id="sym-1256249"></a>

## FLinkerSave::FLinkerSave

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 148 · prototype

```
FLinkerSave::FLinkerSave(UPackage * InParent,bool bForceByteSwapping,bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244421)

Комментарий исходника

```
Constructor for memory writer
```

<a id="sym-1256250"></a>

## FLinkerSave::FLinkerSave

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 151 · prototype

```
FLinkerSave::FLinkerSave(UPackage * InParent,FArchive * InSaver,bool bForceByteSwapping,bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244420)

Комментарий исходника

```
Constructor for custom savers. The linker assumes ownership of the custom saver.
```

<a id="sym-1256251"></a>

## FLinkerSave::FLinkerSave

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 157 · prototype

```
FLinkerSave::FLinkerSave(UPackage * InParent)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244418)

Комментарий исходника

```
Partially construct the FLinkerSave. No FArchive functions may be called on *this until AssignSaver has been
called with a non-null FArchive.
```

<a id="sym-1256252"></a>

## FLinkerSave::AssignSaver

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 169 · prototype

```
void FLinkerSave::AssignSaver(FArchive * InSaver,bool bForceByteSwapping,bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244422)

Комментарий исходника

```
Assign the Saver that will receive the binary data for the package and write it to disk/memory/unspecified.
Must be called only once, after construction and before any calls to FArchive functions on this.
Takes ownership of the given archive, and deletes it in CloseAndDestroySaver or destructor.

@param bForceByteSwapping Passed to FArchive::IsByteSwapping
@param bInSaveUnversioned Passed to FPackageFileSummary::bUnversioned, which if true removes native versioning
       and custom versions from the saved package. Used for cooked packages, which exactly match native
       runtime version.
```

<a id="sym-1256253"></a>

## FLinkerSave::AssignMemorySaver

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 171 · prototype

```
void FLinkerSave::AssignMemorySaver(bool bForceByteSwapping,bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244423)

Комментарий исходника

```
Construct a FMemoryWriter archive and call AssignSaver with it. @see AssignSaver.
```

<a id="sym-1256254"></a>

## FLinkerSave::TryAssignFileSaver

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 179 · prototype

```
bool FLinkerSave::TryAssignFileSaver(FStringView InFilename,bool bForceByteSwapping,bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244424)

Комментарий исходника

```
Construct a file saver from IPlatformFile and call AssignSaver with it. @see AssignSaver.
If the file write fails, the Saver will be set to nullptr and it is a fatal error to call FArchive functions on
*this. Caller must handle returnvalue == false and if so destroy *this without calling FArchive functions.

@return Whether the creation of the Saver archive succeeded.
```

<a id="sym-1256255"></a>

## FLinkerSave::AssignSaveContext

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 184 · function

```
void FLinkerSave::AssignSaveContext(FSaveContext * InContext)
```

Выполняет присваивание SaveContext из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в SaveContext значение InContext
```

<a id="sym-1256256"></a>

## FLinkerSave::IsUnsaveable

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 193 · prototype

```
UE_INTERNAL bool FLinkerSave::IsUnsaveable(TObjectPtr<UObject> Object) const
```

Комментарий исходника

```
Query the temporary SaveContext for the saveable state of an object, if any.
Returns false if no save context is available
```

<a id="sym-1256257"></a>

## FLinkerSave::MapName

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 196 · prototype

```
int32 FLinkerSave::MapName(FNameEntryId Name) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244429)

Комментарий исходника

```
Returns the appropriate name index for the source name, or INDEX_NONE if not found in NameIndices
```

<a id="sym-1256258"></a>

## FLinkerSave::MapSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 199 · prototype

```
int32 FLinkerSave::MapSoftObjectPath(const FSoftObjectPath & SoftObjectPath) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244430)

Комментарий исходника

```
Returns the appropriate soft object path index for the source soft object path, or INDEX_NONE if not found.
```

<a id="sym-1256259"></a>

## FLinkerSave::MapObject

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 202 · prototype

```
FPackageIndex FLinkerSave::MapObject(TObjectPtr<const UObject> Object,bool bValidateExcluded=true) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244431)

Комментарий исходника

```
Returns the appropriate package index for the source object, or default value if not found in ObjectIndicesMap
```

<a id="sym-1256260"></a>

## FLinkerSave::MarkScriptSerializationStart

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 207 · prototype

```
void FLinkerSave::MarkScriptSerializationStart(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244432)

Комментарий исходника

```
Called when an object begins serializing property data using script serialization.
```

<a id="sym-1256261"></a>

## FLinkerSave::MarkScriptSerializationEnd

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 212 · prototype

```
void FLinkerSave::MarkScriptSerializationEnd(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244433)

Комментарий исходника

```
Called when an object stops serializing property data using script serialization.
```

<a id="sym-1256262"></a>

## FLinkerSave::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 216 · prototype

```
FArchive & FLinkerSave::operator <<(FName & InName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244442)

<a id="sym-1256263"></a>

## FLinkerSave::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 217 · prototype

```
FArchive & FLinkerSave::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244443)

<a id="sym-1256264"></a>

## FLinkerSave::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 218 · prototype

```
FArchive & FLinkerSave::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244444)

<a id="sym-1256265"></a>

## FLinkerSave::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 220 · prototype

```
FArchive & FLinkerSave::operator <<(Verse::VCell * & Cell)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244446)

<a id="sym-1256266"></a>

## FLinkerSave::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 222 · prototype

```
FArchive & FLinkerSave::operator <<(FSoftObjectPath & SoftObjectPath)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244447)

<a id="sym-1256267"></a>

## FLinkerSave::operator <<

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 223 · prototype

```
FArchive & FLinkerSave::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244448)

<a id="sym-1256268"></a>

## FLinkerSave::ShouldSkipProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 224 · prototype

```
bool FLinkerSave::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244449)

<a id="sym-1256269"></a>

## FLinkerSave::UsingCustomVersion

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 225 · prototype

```
void FLinkerSave::UsingCustomVersion(const struct FGuid & Guid)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244450)

<a id="sym-1256270"></a>

## FLinkerSave::SetUseUnversionedPropertySerialization

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 226 · prototype

```
void FLinkerSave::SetUseUnversionedPropertySerialization(bool bInUseUnversioned)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244451)

<a id="sym-1256271"></a>

## FLinkerSave::SetDebugSerializationFlags

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 227 · prototype

```
void FLinkerSave::SetDebugSerializationFlags(uint32 InCustomFlags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244452)

<a id="sym-1256272"></a>

## FLinkerSave::SetFilterEditorOnly

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 228 · prototype

```
void FLinkerSave::SetFilterEditorOnly(bool bInFilterEditorOnly)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244453)

<a id="sym-1256273"></a>

## FLinkerSave::SetTransientPropertyOverrides

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 231 · function

```
void FLinkerSave::SetTransientPropertyOverrides(const TMap<UObject *,TSet<FProperty * >> & InTransientPropertyOverrides)
```

AST · строки 231–234

```
233 Записывает в TransientPropertyOverrides значение &InTransientPropertyOverrides
```

<a id="sym-1256274"></a>

## FLinkerSave::SetMemoryMapAlignment

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 237 · function

```
void FLinkerSave::SetMemoryMapAlignment(int64 InAlignment)
```

Выполняет присваивание MemoryMappingAlignment из InAlignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в MemoryMappingAlignment значение InAlignment
```

<a id="sym-1256275"></a>

## FLinkerSave::SetFileRegionsEnabled

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 243 · function

```
void FLinkerSave::SetFileRegionsEnabled(bool bEnabled)
```

Выполняет присваивание bFileRegionsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в bFileRegionsEnabled значение bEnabled
```

<a id="sym-1256276"></a>

## FLinkerSave::SetDeclareRegionForEachAdditionalFile

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 249 · function

```
void FLinkerSave::SetDeclareRegionForEachAdditionalFile(bool bValue)
```

Выполняет присваивание bDeclareRegionForEachAdditionalFile из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в bDeclareRegionForEachAdditionalFile значение bValue
```

<a id="sym-1256277"></a>

## FLinkerSave::SetSaveBulkDataByReference

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 255 · function

```
void FLinkerSave::SetSaveBulkDataByReference(bool bValue)
```

Выполняет присваивание bSaveBulkDataByReference из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в bSaveBulkDataByReference значение bValue
```

<a id="sym-1256278"></a>

## FLinkerSave::SetSaveBulkDataToSeparateFiles

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 261 · function

```
void FLinkerSave::SetSaveBulkDataToSeparateFiles(bool bValue)
```

Выполняет присваивание bSaveBulkDataToSeparateFiles из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в bSaveBulkDataToSeparateFiles значение bValue
```

<a id="sym-1256279"></a>

## FLinkerSave::PushDebugDataString

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 268 · function

```
void FLinkerSave::PushDebugDataString(const FName & DebugData)
```

Передаёт управление Saver->PushDebugDataString с аргументами DebugData. Сам вызов записан как отдельная инструкция.

AST · строки 268–268

```
268 Вызывает Saver->PushDebugDataString(DebugData)
```

<a id="sym-1256280"></a>

## FLinkerSave::PopDebugDataString

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 269 · function

```
void FLinkerSave::PopDebugDataString()
```

Передаёт управление Saver->PopDebugDataString без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 269–269

```
269 Вызывает Saver->PopDebugDataString()
```

<a id="sym-1256281"></a>

## FLinkerSave::GetArchiveName

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 272 · prototype

```
FString FLinkerSave::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244441)

<a id="sym-1256282"></a>

## FLinkerSave::GetLinker

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 277 · function

```
FLinker * FLinkerSave::GetLinker()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 277–277

```
277 Возвращает this
```

<a id="sym-1256283"></a>

## FLinkerSave::Seek

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 279 · prototype

```
void FLinkerSave::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244434)

<a id="sym-1256284"></a>

## FLinkerSave::Tell

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 280 · prototype

```
int64 FLinkerSave::Tell()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244435)

<a id="sym-1256285"></a>

## FLinkerSave::Serialize

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 283 · prototype

```
void FLinkerSave::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244436)

<a id="sym-1256286"></a>

## FLinkerSave::OnPostSave

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 286 · prototype

```
void FLinkerSave::OnPostSave(const FPackagePath & PackagePath,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244437)

Комментарий исходника

```
Invoke all of the callbacks in PostSaveCallbacks and then empty it.
```

<a id="sym-1256287"></a>

## FLinkerSave::OnPostSaveBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 289 · prototype

```
void FLinkerSave::OnPostSaveBulkData()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244463)

Комментарий исходника

```
Triggered after bulk data payloads has been serialized to disk/package writer.
```

<a id="sym-1256288"></a>

## FLinkerSave::SetSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 291 · prototype

```
void FLinkerSave::SetSerializedProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244464)

<a id="sym-1256289"></a>

## FLinkerSave::SetSerializedPropertyChain

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 292 · prototype

```
void FLinkerSave::SetSerializedPropertyChain(const FArchiveSerializedPropertyChain * InSerializedPropertyChain,class FProperty * InSerializedPropertyOverride=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244465)

<a id="sym-1256290"></a>

## FLinkerSave::PushSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 294 · prototype

```
void FLinkerSave::PushSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244466)

<a id="sym-1256291"></a>

## FLinkerSave::PopSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 295 · prototype

```
void FLinkerSave::PopSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244467)

<a id="sym-1256292"></a>

## FLinkerSave::IsEditorOnlyPropertyOnTheStack

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 297 · prototype

```
bool FLinkerSave::IsEditorOnlyPropertyOnTheStack() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244468)

<a id="sym-1256293"></a>

## FLinkerSave::GetDebugName

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 301 · prototype

```
FString FLinkerSave::GetDebugName() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244438)

Комментарий исходника

```
FLinker interface
```

<a id="sym-1256294"></a>

## FLinkerSave::CloseAndDestroySaver

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 308 · prototype

```
bool FLinkerSave::CloseAndDestroySaver()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244426)

Комментарий исходника

```
Closes and deletes the Saver (file, memory or custom writer) which will close any associated file handle.
Returns false if the owned saver contains errors after closing it, true otherwise.
```

<a id="sym-1256295"></a>

## FLinkerSave::GetFilename

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 311 · prototype

```
const FString & FLinkerSave::GetFilename() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244439)

Комментарий исходника

```
Get the filename being saved to
```

<a id="sym-1256296"></a>

## FLinkerSave::SetOutputDevice

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 314 · function

```
void FLinkerSave::SetOutputDevice(FOutputDevice * InOutputDevice)
```

Выполняет присваивание LogOutput из InOutputDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в LogOutput значение InOutputDevice
```

<a id="sym-1256297"></a>

## FLinkerSave::GetOutputDevice

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 320 · function

```
FOutputDevice * FLinkerSave::GetOutputDevice() const
```

AST · строки 320–323

```
322 Возвращает LogOutput
```

<a id="sym-1256298"></a>

## FLinkerSave::AddDerivedData

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 331 · prototype

```
UE::FDerivedData FLinkerSave::AddDerivedData(const UE::FDerivedData & Data)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244454)

Комментарий исходника

```
Adds the derived data to the package. This is only supported when saving a cooked package.

@return A reference that can be used to load the derived data from the cooked package.
```

<a id="sym-1256299"></a>

## FLinkerSave::SerializeBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 334 · prototype

```
bool FLinkerSave::SerializeBulkData(FBulkData & BulkData,const FBulkDataSerializationParams & Params)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244455)

<a id="sym-1256300"></a>

## FLinkerSave::ForEachBulkDataCookedIndex

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 336 · prototype

```
void FLinkerSave::ForEachBulkDataCookedIndex(TUniqueFunction<void (FBulkDataCookedIndex,FFileRegionMemoryWriter &)> && Func,EBulkDataPayloadType Type) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244457)

<a id="sym-1256301"></a>

## FLinkerSave::GetBulkDataArchive

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 338 · prototype

```
FFileRegionMemoryWriter & FLinkerSave::GetBulkDataArchive(FBulkDataCookedIndex CookedIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244458)

<a id="sym-1256302"></a>

## FLinkerSave::GetOptionalBulkDataArchive

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 339 · prototype

```
FFileRegionMemoryWriter & FLinkerSave::GetOptionalBulkDataArchive(FBulkDataCookedIndex CookedIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244459)

<a id="sym-1256303"></a>

## FLinkerSave::GetMemoryMappedBulkDataArchive

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 340 · prototype

```
FFileRegionMemoryWriter & FLinkerSave::GetMemoryMappedBulkDataArchive(FBulkDataCookedIndex CookedIndex)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244460)

<a id="sym-1256304"></a>

## FLinkerSave::HasCookedIndexBulkData

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 342 · prototype

```
bool FLinkerSave::HasCookedIndexBulkData() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244461)

<a id="sym-1256305"></a>

## FLinkerSave::SetFilename

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 346 · prototype

```
void FLinkerSave::SetFilename(FStringView InFilename)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244440)

Комментарий исходника

```
Set the filename being saved to
```

<a id="sym-1256306"></a>

## FLinkerSave::GetArchives

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 348 · prototype

```
const TMap<FBulkDataCookedIndex,TUniquePtr<FFileRegionMemoryWriter>> & FLinkerSave::GetArchives(EBulkDataPayloadType Type) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244462)

<a id="sym-1256307"></a>

## FLinkerSave::SerializeObjectPointer

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 350 · prototype

```
void FLinkerSave::SerializeObjectPointer(const FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244445)

<a id="sym-1256308"></a>

## FLinkerSave::AssignSaverInternal

Source/Runtime/CoreUObject/Public/UObject/LinkerSave.h, строка 352 · prototype

```
void FLinkerSave::AssignSaverInternal(FArchive * InSaver,bool bForceByteSwapping,bool bInSaveUnversioned)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244425)

<a id="sym-1256309"></a>

## UDEPRECATED_MetaData::Serialize

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 52 · prototype

```
void UDEPRECATED_MetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244475)

Комментарий исходника

```
UObject interface
```

<a id="sym-1256310"></a>

## UDEPRECATED_MetaData::NeedsLoadForEditorGame

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 53 · function

```
bool UDEPRECATED_MetaData::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1256311"></a>

## UDEPRECATED_MetaData::IsAsset

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 54 · function

```
bool UDEPRECATED_MetaData::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1256312"></a>

## UDEPRECATED_MetaData::InitializeRedirectMap

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 58 · prototype

```
void UDEPRECATED_MetaData::InitializeRedirectMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244478)

<a id="sym-1256313"></a>

## FMetaData::RemapObjectKeys

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 82 · prototype

```
void FMetaData::RemapObjectKeys(FName OldPackageName,FName NewPackageName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244479)

Комментарий исходника

```
Remap all object keys when renaming the owner package.
```

<a id="sym-1256314"></a>

## FMetaData::FMetaData

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 85 · prototype

```
FMetaData::FMetaData()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256315"></a>

## FMetaData::FMetaData

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 86 · function

```
FMetaData::FMetaData(EConstEval)
```

AST · строки 86–90

```
87 Инициализирует — : ObjectMetaDataMap(ConstEval) , RootMetaDataMap(ConstEval)
89 Пустое тело функции.
```

<a id="sym-1256316"></a>

## FMetaData::GetValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 100 · prototype

```
const FString & FMetaData::GetValue(const UObject * Object,const TCHAR * Key)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244481)

Комментарий исходника

```
Return the value for the given key in the given property
@param Object the object to lookup the metadata for
@param Key The key to lookup
@return The value if found, otherwise an empty string
```

<a id="sym-1256317"></a>

## FMetaData::GetValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 108 · prototype

```
const FString & FMetaData::GetValue(const UObject * Object,FName Key)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244480)

Комментарий исходника

```
Return the value for the given key in the given property
@param Object the object to lookup the metadata for
@param Key The key to lookup
@return The value if found, otherwise an empty string
```

<a id="sym-1256318"></a>

## FMetaData::HasValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 116 · function

```
bool FMetaData::HasValue(const UObject * Object,const TCHAR * Key)
```

AST · строки 116–119

```
118 Возвращает FindValue(Object, Key) != nullptr
```

<a id="sym-1256319"></a>

## FMetaData::HasValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 127 · function

```
bool FMetaData::HasValue(const UObject * Object,FName Key)
```

AST · строки 127–130

```
129 Возвращает FindValue(Object, Key) != nullptr
```

<a id="sym-1256320"></a>

## FMetaData::FindValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 138 · prototype

```
const FString * FMetaData::FindValue(const UObject * Object,const TCHAR * Key)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244483)

Комментарий исходника

```
Returns the value for a the given key if it exists, null otherwise
@param Object the object to lookup the metadata for
@param Key The key to query for existence
@return true if found
```

<a id="sym-1256321"></a>

## FMetaData::FindValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 146 · prototype

```
const FString * FMetaData::FindValue(const UObject * Object,FName Key)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244482)

Комментарий исходника

```
Returns the value for a the given key if it exists, null otherwise
@param Object the object to lookup the metadata for
@param Key The key to query for existence
@return true if found
```

<a id="sym-1256322"></a>

## FMetaData::HasObjectValues

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 153 · prototype

```
bool FMetaData::HasObjectValues(const UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244484)

Комментарий исходника

```
Is there any metadata for this property?
@param Object the object to lookup the metadata for
@return TrUE if the object has any metadata at all
```

<a id="sym-1256323"></a>

## FMetaData::SetObjectValues

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 160 · prototype

```
void FMetaData::SetObjectValues(const UObject * Object,const TMap<FName,FString> & Values)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244485)

Комментарий исходника

```
Set the key/value pair in the Property's metadata
@param Object the object to set the metadata for
@Values The metadata key/value pairs
```

<a id="sym-1256324"></a>

## FMetaData::SetObjectValues

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 167 · prototype

```
void FMetaData::SetObjectValues(const UObject * Object,TMap<FName,FString> && Values)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244486)

Комментарий исходника

```
Set the key/value pair in the Property's metadata
@param Object the object to set the metadata for
@Values The metadata key/value pairs
```

<a id="sym-1256325"></a>

## FMetaData::SetValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 175 · prototype

```
void FMetaData::SetValue(const UObject * Object,const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244488)

Комментарий исходника

```
Set the key/value pair in the Object's metadata
@param Object the object to set the metadata for
@param Key A key to set the data for
@param Value The value to set for the key
```

<a id="sym-1256326"></a>

## FMetaData::SetValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 184 · prototype

```
void FMetaData::SetValue(const UObject * Object,FName Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244487)

Комментарий исходника

```
Set the key/value pair in the Property's metadata
@param Object the object to set the metadata for
@param Key A key to set the data for
@param Value The value to set for the key
@Values The metadata key/value pairs
```

<a id="sym-1256327"></a>

## FMetaData::RemoveValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 191 · prototype

```
void FMetaData::RemoveValue(const UObject * Object,const TCHAR * Key)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244489)

Комментарий исходника

```
Remove any entry with the supplied Key form the Property's metadata 
@param Object the object to clear the metadata for
@param Key A key to clear the data for
```

<a id="sym-1256328"></a>

## FMetaData::RemoveValue

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 198 · prototype

```
void FMetaData::RemoveValue(const UObject * Object,FName Key)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244490)

Комментарий исходника

```
Remove any entry with the supplied Key form the Property's metadata 
@param Object the object to clear the metadata for
@param Key A key to clear the data for
```

<a id="sym-1256329"></a>

## FMetaData::GetMapForObject

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 201 · prototype

```
TMap<FName,FString> * FMetaData::GetMapForObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244491)

Комментарий исходника

```
Find the name/value map for metadata for a specific object
```

<a id="sym-1256330"></a>

## FMetaData::CopyMetadata

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 204 · prototype

```
void FMetaData::CopyMetadata(UObject * SourceObject,UObject * DestObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244492)

Комментарий исходника

```
Copy all metadata from the source object to the destination object. This will add to any existing metadata entries for SourceObject.
```

<a id="sym-1256331"></a>

## FMetaData::RemoveMetaDataOutsidePackage

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 209 · prototype

```
void FMetaData::RemoveMetaDataOutsidePackage(UPackage * MetaDataPackage)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244493)

Комментарий исходника

```
Removes any metadata entries that are to objects not inside the same package as this UMetaData object.
```

<a id="sym-1256332"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 211 · function

```
FArchive & operator <<(FArchive & Ar,FMetaData & MetaData)
```

Границы Ctags · строки 211–214

```
213 Возвращает Ar << MetaData.ObjectMetaDataMap << MetaData.RootMetaDataMap
```

<a id="sym-1256333"></a>

## FMetaData::GetRemappedKeyName

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 217 · prototype

```
FName FMetaData::GetRemappedKeyName(FName OldKey)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244494)

Комментарий исходника

```
Returns the remapped key name, or NAME_None was not remapped.
```

<a id="sym-1256334"></a>

## FMetaData::InitializeRedirectMap

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 220 · prototype

```
void FMetaData::InitializeRedirectMap()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244495)

<a id="sym-1256335"></a>

## FMetaDataUtilities::DumpAllMetaData

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 235 · prototype

```
void FMetaDataUtilities::DumpAllMetaData()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244471)

Комментарий исходника

```
Find all UMetadata and print its contents to the log
```

<a id="sym-1256336"></a>

## FMetaDataUtilities::DumpMetaData

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 238 · prototype

```
void FMetaDataUtilities::DumpMetaData(UPackage * Package)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244470)

Комментарий исходника

```
Output contents of this metadata object to the log
```

<a id="sym-1256337"></a>

## FMetaDataUtilities::FMoveMetadataHelperContext::FMoveMetadataHelperContext

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 253 · prototype

```
FMetaDataUtilities::FMoveMetadataHelperContext::FMoveMetadataHelperContext(UObject * SourceObject,bool bSearchChildren)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244472)

Комментарий исходника

```
Backs up the metadata for the UObject (and optionally its children).

@param	SourceObject		The main UObject to move metadata for.
@param	bSearchChildren		When true all the metadata for classes
```

<a id="sym-1256338"></a>

## FMetaDataUtilities::FMoveMetadataHelperContext::~FMoveMetadataHelperContext

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 258 · prototype

```
FMetaDataUtilities::FMoveMetadataHelperContext::~FMoveMetadataHelperContext()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244473)

Комментарий исходника

```
Patches up the new metadata on destruction.
```

<a id="sym-1256339"></a>

## FMetaDataUtilities::FMetaDataUtilities

Source/Runtime/CoreUObject/Public/UObject/MetaData.h, строка 275 · function

```
FMetaDataUtilities::FMetaDataUtilities()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1256340"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 58 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogObj,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1256341"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 88 · prototype

```
ENUM_CLASS_FLAGS(EEditChangePropagationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1256342"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 106 · prototype

```
UObject::UObject()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1256343"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 113 · prototype

```
UObject::UObject(const FObjectInitializer & ObjectInitializer)
```

Комментарий исходника

```
Constructor that takes an ObjectInitializer. 
 Typically not needed, but can be useful for class hierarchies that support
 optional subobjects or subobject class overriding
```

<a id="sym-1256344"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 116 · prototype

```
UObject::UObject(EStaticConstructor,EObjectFlags InFlags)
```

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for statically-created objects.
```

<a id="sym-1256345"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 119 · prototype

```
UObject::UObject(FVTableHelper & Helper)
```

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1256346"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 122 · function

```
UObject::UObject(UE::CodeGen::ConstInit::FObjectParams InParams)
```

AST · строки 122–125

```
123 Инициализирует — : UObjectBaseUtility(InParams)
124 Пустое тело функции.
```

<a id="sym-1256347"></a>

## UObject::CreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 129 · prototype

```
UObject * UObject::CreateDefaultSubobject(FName SubobjectFName,UClass * ReturnType,UClass * ClassToCreateByDefault,bool bIsRequired,bool bIsTransient)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244507)

Комментарий исходника

```
Utility function for templates below
```

<a id="sym-1256348"></a>

## UObject::CreateEditorOnlyDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 138 · function

```
TReturnType * UObject::CreateEditorOnlyDefaultSubobject(FName SubobjectName,bool bTransient=false)
```

AST · строки 138–142

```
140 Объявляет — UClass* ReturnType = TReturnType::StaticClass();
141 Возвращает static_cast<TReturnType*>(CreateEditorOnlyDefaultSubobjectImpl(SubobjectName, ReturnType, bTransient))
```

<a id="sym-1256349"></a>

## UObject::CreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 151 · function

```
TReturnType * UObject::CreateDefaultSubobject(FName SubobjectName,bool bTransient=false)
```

AST · строки 151–155

```
153 Объявляет — UClass* ReturnType = TReturnType::StaticClass();
154 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(SubobjectName, ReturnType, ReturnType, /*bIsRequired =*/ true, bTransient))
```

<a id="sym-1256350"></a>

## UObject::CreateDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 165 · function

```
TReturnType * UObject::CreateDefaultSubobject(FName SubobjectName,bool bTransient=false)
```

AST · строки 165–168

```
167 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(SubobjectName, TReturnType::StaticClass(), TClassToConstructByDefault::StaticClass(), /*bIsRequired =*/ true, bTransient))
```

<a id="sym-1256351"></a>

## UObject::CreateOptionalDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 178 · function

```
TReturnType * UObject::CreateOptionalDefaultSubobject(FName SubobjectName,bool bTransient=false)
```

AST · строки 178–182

```
180 Объявляет — UClass* ReturnType = TReturnType::StaticClass();
181 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(SubobjectName, ReturnType, ReturnType, /*bIsRequired =*/ false, bTransient))
```

<a id="sym-1256352"></a>

## UObject::CreateOptionalDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 193 · function

```
TReturnType * UObject::CreateOptionalDefaultSubobject(FName SubobjectName,bool bTransient=false)
```

AST · строки 193–196

```
195 Возвращает static_cast<TReturnType*>(CreateDefaultSubobject(SubobjectName, TReturnType::StaticClass(), TClassToConstructByDefault::StaticClass(), /*bIsRequired =*/ false, bTransient))
```

<a id="sym-1256353"></a>

## UObject::GetDefaultSubobjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 202 · prototype

```
void UObject::GetDefaultSubobjects(TArray<UObject * > & OutDefaultSubobjects)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244509)

Комментарий исходника

```
Gets all directly nested default subobjects that are associated with this object instance.
@param	OutDefaultSubobjects	Array containing the directly nested default subobjects of this object.
```

<a id="sym-1256354"></a>

## UObject::GetDefaultSubobjectByName

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 208 · prototype

```
UObject * UObject::GetDefaultSubobjectByName(FName ToFind)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244511)

Комментарий исходника

```
Finds a default subobject associated with this object instance by its name.
@param	Name	Object name to look for matching the SubobjectName used to create the default subobject
```

<a id="sym-1256355"></a>

## UObject::GetDetailedInfoInternal

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 219 · function

```
FString UObject::GetDetailedInfoInternal() const
```

Возвращает результат TEXT с аргументами "No_Detailed_Info_Specified". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает TEXT("No_Detailed_Info_Specified")
```

<a id="sym-1256356"></a>

## UObject::PostInitProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 226 · prototype

```
void UObject::PostInitProperties()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248376)

Комментарий исходника

```
Called after the C++ constructor and after the properties have been initialized, including those loaded from config.
This is called before any serialization, Verse construction, or other setup has occurred.
```

<a id="sym-1256357"></a>

## UObject::PostReinitProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 232 · prototype

```
void UObject::PostReinitProperties()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248375)

Комментарий исходника

```
Called after properties are overwritten, including after subobjects initialization from a CDO.
This could be called multiple times during an object lifetime, which is not the case for PostInitProperties which is expected to be called only once.
```

<a id="sym-1256358"></a>

## UObject::PostCDOContruct

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 238 · function

```
void UObject::PostCDOContruct()
```

AST · строки 238–240

```
239 Пустое тело функции.
```

<a id="sym-1256359"></a>

## UObject::PostCDOCompiled

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 250 · function

```
void UObject::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

AST · строки 250–252

```
251 Пустое тело функции.
```

<a id="sym-1256360"></a>

## UObject::PreSaveRoot

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 262 · prototype

```
void UObject::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244561)

Комментарий исходника

```
Called from within SavePackage on the passed in base/root object. The return value of this function will be passed to PostSaveRoot. 
This is used to allow objects used as a base to perform required actions before saving and cleanup afterwards.

@param	ObjectSaveContext Context providing access to parameters of the save,
						  Also allows storage of variables like bCleanupIsRequired for use in PostSaveRoot
```

<a id="sym-1256361"></a>

## UObject::PostSaveRoot

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 270 · prototype

```
void UObject::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244562)

Комментарий исходника

```
Called from within SavePackage on the passed in base/root object. 
This function is called after the package has been saved and can perform cleanup.

@param	ObjectSaveContext Context providing access to parameters of the save and to values from PreSaveRoot
```

<a id="sym-1256362"></a>

## UObject::PreSave

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 278 · prototype

```
void UObject::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244563)

Комментарий исходника

```
Presave function. Gets called once before an object gets serialized for saving. This function is necessary
for save time computation as Serialize gets called three times per object from within SavePackage.

@warning: Objects created from within PreSave will NOT have PreSave called on them!!!
```

<a id="sym-1256363"></a>

## UObject::CollectSaveOverrides

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 283 · prototype

```
void UObject::CollectSaveOverrides(FObjectCollectSaveOverridesContext SaveContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244564)

Комментарий исходника

```
Collect any save override state.
```

<a id="sym-1256364"></a>

## UObject::OnCookEvent

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 290 · function

```
void UObject::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & Context)
```

AST · строки 290–292

```
291 Пустое тело функции.
```

<a id="sym-1256365"></a>

## UObject::Modify

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 303 · prototype

```
bool UObject::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244566)

Комментарий исходника

```
Note that the object will be modified.  If we are currently recording into the 
transaction buffer (undo/redo), save a copy of this object into the buffer and 
marks the package as needing to be saved.

@param	bAlwaysMarkDirty	if true, marks the package dirty even if we aren't
							currently recording an active undo/redo transaction
@return true if the object was saved to the transaction buffer
```

<a id="sym-1256366"></a>

## UObject::IsCapturingAsRootObjectForTransaction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 306 · prototype

```
bool UObject::IsCapturingAsRootObjectForTransaction() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244567)

Комментарий исходника

```
Method to disable the sub object special handling in the transaction buffer for this object
```

<a id="sym-1256367"></a>

## UObject::CanModify

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 309 · prototype

```
bool UObject::CanModify() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244565)

Комментарий исходника

```
Utility to allow overrides of Modify to avoid doing work if this object cannot be safely modified
```

<a id="sym-1256368"></a>

## UObject::Modify

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 312 · function

```
UE_FORCEINLINE_HINT bool UObject::Modify(bool bAlwaysMarkDirty=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–312

```
312 Возвращает false
```

<a id="sym-1256369"></a>

## UObject::IsCapturingAsRootObjectForTransaction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 313 · function

```
UE_FORCEINLINE_HINT bool UObject::IsCapturingAsRootObjectForTransaction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–313

```
313 Возвращает false
```

<a id="sym-1256370"></a>

## UObject::LoadedFromAnotherClass

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 320 · function

```
void UObject::LoadedFromAnotherClass(const FName & OldClassName)
```

AST · строки 320–320

```
320 Пустое тело функции.
```

<a id="sym-1256371"></a>

## UObject::ResolveSubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 335 · function

```
bool UObject::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 335–335

```
335 Возвращает false
```

<a id="sym-1256372"></a>

## UObject::IsReadyForAsyncPostLoad

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 340 · function

```
bool UObject::IsReadyForAsyncPostLoad() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–340

```
340 Возвращает true
```

<a id="sym-1256373"></a>

## UObject::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 346 · prototype

```
void UObject::PostLoad()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244514)

Комментарий исходника

```
Do any object-specific cleanup required immediately after loading an object.
This is not called for newly-created objects, and by default will always execute on the game thread.
```

<a id="sym-1256374"></a>

## UObject::PostLoadSubobjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 355 · prototype

```
void UObject::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244557)

Комментарий исходника

```
Instances components for objects being loaded from disk, if necessary.  Ensures that component references
between nested components are fixed up correctly.

@param	OuterInstanceGraph	when calling this method on subobjects, specifies the instancing graph which contains all instanced
							subobjects and components for a subobject root.
```

<a id="sym-1256375"></a>

## UObject::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 361 · prototype

```
void UObject::BeginDestroy()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244545)

Комментарий исходника

```
Called before destroying the object.  This is called immediately upon deciding to destroy the object, to allow the object to begin an
asynchronous cleanup process.
```

<a id="sym-1256376"></a>

## UObject::IsReadyForFinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 368 · function

```
bool UObject::IsReadyForFinishDestroy()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 368–368

```
368 Возвращает true
```

<a id="sym-1256377"></a>

## UObject::PostLinkerChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 374 · function

```
void UObject::PostLinkerChange()
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-1256378"></a>

## UObject::FinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 382 · prototype

```
void UObject::FinishDestroy()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244546)

Комментарий исходника

```
Called to finish destroying the object.  After UObject::FinishDestroy is called, the object's memory should no longer be accessed.

@warning Because properties are destroyed here, Super::FinishDestroy() should always be called at the end of your child class's FinishDestroy() method, rather than at the beginning.
```

<a id="sym-1256379"></a>

## UObject::Serialize

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 388 · prototype

```
void UObject::Serialize(FArchive & Ar)
```

Комментарий исходника

```
Handles reading, writing, and reference collecting using FArchive.
This implementation handles all FProperty serialization, but can be overridden for native variables.
```

<a id="sym-1256380"></a>

## UObject::Serialize

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 389 · prototype

```
void UObject::Serialize(FStructuredArchive::FRecord Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1256381"></a>

## UObject::DeclareCustomVersions

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 396 · prototype

```
void UObject::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244572)

Комментарий исходника

```
Call Ar.UsingCustomVersion for every CustomVersion that might be serialized by this class when saving.
This duplicates CustomVersions declared in Serialize; Serialize still needs to declare them.
Used to track which customversions will be used by a package when it is resaved.
Not yet exhaustive; add CustomVersions as necessary to remove EditorDomain warnings about missing versions.
```

<a id="sym-1256382"></a>

## UObject::AppendToClassSchema

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 402 · prototype

```
void UObject::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244574)

Комментарий исходника

```
Append config values or settings that can change how instances of the class are cooked, including especially
values that determine how version upgraded are conducted. Can also append a unique guid when necessary to
invalidate previous results because serialization changed and no custom version was udpated.
```

<a id="sym-1256383"></a>

## UObject::DeclareConstructClasses

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 411 · prototype

```
void UObject::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244575)

Комментарий исходника

```
Declare classes that can be constructed by this class during loading. This declaration is implicitly transitive;
the caller is responsible for following the graph of ConstructClasses to find all transitive ConstructClasses.

@param OutConstructClasses Output list of classes that this class can construct.
@param SpecificSubclass The class on which DeclaredConstructClasses was called. This can differ from the current
       class because each class calls Super::DeclareConstructClasses.
```

<a id="sym-1256384"></a>

## UObject::InjectDynamicImportsFor

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 419 · prototype

```
void UObject::InjectDynamicImportsFor(const class FLinkerLoad & Linker,const struct FObjectExport & Export,TArray<struct FDynamicImport> & OutDynamicImports)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244576)

Комментарий исходника

```
Allows class to inject items into the linker tables of the package that is loading an export of this class, for example
adding dynamically determined imports. Only objects with RF_HasDynamicImports currently invoke this.
@param Linker  A reference to the linker used for loading the export
@param Export  The export being processed
@param OutDynamicImports  The dynamic imports to inject
```

<a id="sym-1256385"></a>

## UObject::ShutdownAfterError

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 423 · function

```
void UObject::ShutdownAfterError()
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-1256386"></a>

## UObject::PreEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 431 · prototype

```
void UObject::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244515)

Комментарий исходника

```
This is called when a property is about to be modified externally

@param PropertyThatWillChange	Property that will be changed
```

<a id="sym-1256387"></a>

## UObject::PreEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 439 · prototype

```
void UObject::PreEditChange(class FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244518)

Комментарий исходника

```
This alternate version of PreEditChange is called when properties inside structs are modified.  The property that was actually modified
is located at the tail of the list.  The head of the list of the FStructProperty member variable that contains the property that was modified.

@param PropertyAboutToChange the property that is about to be modified
```

<a id="sym-1256388"></a>

## UObject::CanEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 450 · prototype

```
bool UObject::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244520)

Комментарий исходника

```
Called by the editor to query whether a property of this object is allowed to be modified.
The property editor uses this to disable controls for properties that should not be changed.
When overriding this function you should always call the parent implementation first.

@param	InProperty	The property to query

@return	true if the property can be modified in the editor, otherwise false
```

<a id="sym-1256389"></a>

## UObject::CanEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 461 · prototype

```
bool UObject::CanEditChange(const FEditPropertyChain & PropertyChain) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244521)

Комментарий исходника

```
Alternate version of CanEditChange that includes the full property chain leading to the property in question.
The head of the chain is the FStructProperty member variable that contains the property that was modified.
The active property in the chain is the specific FProperty in question (the one given to the other signature of CanEditChange)

@param PropertyChain The chain to the property in question. The ActiveNode of the chain corresponds to the specific property in question.

@return	true if the property can be modified in the editor, otherwise false
```

<a id="sym-1256390"></a>

## UObject::PostEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 466 · prototype

```
void UObject::PostEditChange()
```

Комментарий исходника

```
Intentionally non-virtual as it calls the FPropertyChangedEvent version
```

<a id="sym-1256391"></a>

## UObject::PostEditChangeProperty

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 473 · prototype

```
void UObject::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244517)

Комментарий исходника

```
Called when a property on this object has been modified externally

@param PropertyThatChanged the property that was modified
```

<a id="sym-1256392"></a>

## UObject::PostEditChangeChainProperty

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 479 · prototype

```
void UObject::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244519)

Комментарий исходника

```
This alternate version of PostEditChange is called when properties inside structs are modified.  The property that was actually modified
is located at the tail of the list.  The head of the list of the FStructProperty member variable that contains the property that was modified.
```

<a id="sym-1256393"></a>

## UObject::SetEditChangePropagationFlags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 482 · prototype

```
void UObject::SetEditChangePropagationFlags(EEditChangePropagationFlags InFlags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244524)

Комментарий исходника

```
Called to set the flags that control how editor change events get propagated to archetype instances.
```

<a id="sym-1256394"></a>

## UObject::PreEditUndo

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 485 · prototype

```
void UObject::PreEditUndo()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244525)

Комментарий исходника

```
Called before applying a transaction to the object.  Default implementation simply calls PreEditChange.
```

<a id="sym-1256395"></a>

## UObject::PostEditUndo

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 488 · prototype

```
void UObject::PostEditUndo()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244526)

Комментарий исходника

```
Called after applying a transaction to the object.  Default implementation simply calls PostEditChange.
```

<a id="sym-1256396"></a>

## UObject::PostEditUndo

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 491 · prototype

```
void UObject::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244527)

Комментарий исходника

```
Called after applying a transaction to the object in cases where transaction annotation was provided. Default implementation simply calls PostEditChange.
```

<a id="sym-1256397"></a>

## UObject::PostTransacted

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 498 · prototype

```
void UObject::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244528)

Комментарий исходника

```
Called after the object has been transacted in some way.
TransactionEvent describes what actually happened.
@note Unlike PostEditUndo (which is called for any object in the transaction), this is only called on objects that are actually changed by the transaction.
```

<a id="sym-1256398"></a>

## UObject::FindOrCreateTransactionAnnotation

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 501 · prototype

```
TSharedPtr<ITransactionObjectAnnotation> UObject::FindOrCreateTransactionAnnotation() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244529)

Комментарий исходника

```
Find or create and populate an annotation object with any external data required for applying a transaction
```

<a id="sym-1256399"></a>

## UObject::CreateAndRestoreTransactionAnnotation

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 504 · prototype

```
TSharedPtr<ITransactionObjectAnnotation> UObject::CreateAndRestoreTransactionAnnotation(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244530)

Комментарий исходника

```
Create and restore a previously serialized annotation object with any external data required for applying a transaction
```

<a id="sym-1256400"></a>

## UObject::FactoryTransactionAnnotation

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 509 · function

```
TSharedPtr<ITransactionObjectAnnotation> UObject::FactoryTransactionAnnotation(const ETransactionAnnotationCreationMode InCreationMode) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 509–509

```
509 Возвращает nullptr
```

<a id="sym-1256401"></a>

## UObject::IsSelectedInEditor

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 517 · prototype

```
bool UObject::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244531)

Комментарий исходника

```
Test the selection state of a UObject

@return		true if the object is selected, false otherwise.
@todo UE	 this doesn't belong here, but it doesn't belong anywhere else any better
```

<a id="sym-1256402"></a>

## UObject::PostRename

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 523 · prototype

```
void UObject::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244532)

Комментарий исходника

```
Called at the end of Rename(), but only if the rename was actually carried out
```

<a id="sym-1256403"></a>

## UObject::PreDuplicate

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 532 · function

```
void UObject::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 532–532

```
532 Пустое тело функции.
```

<a id="sym-1256404"></a>

## UObject::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 538 · function

```
void UObject::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 538–538

```
538 Пустое тело функции.
```

<a id="sym-1256405"></a>

## UObject::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 539 · function

```
void UObject::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

Передаёт управление PostDuplicate с аргументами DuplicateMode == EDuplicateMode::PIE. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает PostDuplicate(DuplicateMode == EDuplicateMode::PIE)
```

<a id="sym-1256406"></a>

## UObject::PostMigrate

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 548 · prototype

```
void UObject::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247002)

Комментарий исходника

```
Called when an object is about to be migrated and after it's been migrated to another process.
```

<a id="sym-1256407"></a>

## UObject::IsMigrationRoot

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 550 · function

```
bool UObject::IsMigrationRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 550–550

```
550 Возвращает false
```

<a id="sym-1256408"></a>

## UObject::NeedsLoadForClient

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 559 · prototype

```
bool UObject::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244538)

Комментарий исходника

```
Called during saving to determine the load flags to save with the object.
If false, this object will be discarded on clients

@return	true if this object should be loaded on clients
```

<a id="sym-1256409"></a>

## UObject::NeedsLoadForServer

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 567 · prototype

```
bool UObject::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244536)

Комментарий исходника

```
Called during saving to determine the load flags to save with the object.
If false, this object will be discarded on servers

@return	true if this object should be loaded on servers
```

<a id="sym-1256410"></a>

## UObject::NeedsLoadForTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 575 · prototype

```
bool UObject::NeedsLoadForTargetPlatform(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244540)

Комментарий исходника

```
Called during saving to determine the load flags to save with the object.
If false, this object will be discarded on the target platform

@return	true if this object should be loaded on the target platform
```

<a id="sym-1256411"></a>

## UObject::NeedsLoadForEditorGame

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 583 · function

```
bool UObject::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 583–586

```
585 Возвращает false
```

<a id="sym-1256412"></a>

## UObject::IsEditorOnly

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 593 · function

```
bool UObject::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 593–596

```
595 Возвращает false
```

<a id="sym-1256413"></a>

## UObject::HasNonEditorOnlyReferences

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 604 · function

```
bool UObject::HasNonEditorOnlyReferences() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 604–607

```
606 Возвращает false
```

<a id="sym-1256414"></a>

## UObject::IsPostLoadThreadSafe

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 614 · function

```
bool UObject::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 614–617

```
616 Возвращает false
```

<a id="sym-1256415"></a>

## UObject::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 624 · prototype

```
void UObject::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244569)

Комментарий исходника

```
Called during cooking. Must return all objects that will be Preload()ed when this is serialized at load time. Only used by the EDL.

@param	OutDeps				all objects that will be preloaded when this is serialized at load time
```

<a id="sym-1256416"></a>

## UObject::GetPrestreamPackages

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 631 · function

```
void UObject::GetPrestreamPackages(TArray<UObject * > & OutPrestream)
```

AST · строки 631–633

```
632 Пустое тело функции.
```

<a id="sym-1256417"></a>

## UObject::UpdateClassesExcludedFromDedicatedServer

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 638 · prototype

```
void UObject::UpdateClassesExcludedFromDedicatedServer(const TArray<FString> & InClassNames,const TArray<FString> & InModulesNames)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244537)

Комментарий исходника

```
Update the list of classes that we should exclude from dedicated server builds
```

<a id="sym-1256418"></a>

## UObject::UpdateClassesExcludedFromDedicatedClient

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 643 · prototype

```
void UObject::UpdateClassesExcludedFromDedicatedClient(const TArray<FString> & InClassNames,const TArray<FString> & InModulesNames)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244539)

Комментарий исходника

```
Update the list of classes that we should exclude from dedicated client builds
```

<a id="sym-1256419"></a>

## UObject::CanCreateInCurrentContext

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 649 · prototype

```
bool UObject::CanCreateInCurrentContext(UObject * Template)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244541)

Комментарий исходника

```
Determines if you can create an object from the supplied template in the current context (editor, client only, dedicated server, game/listen) 
This calls NeedsLoadForClient & NeedsLoadForServer
```

<a id="sym-1256420"></a>

## UObject::ExportCustomProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 660 · function

```
void UObject::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 660–660

```
660 Пустое тело функции.
```

<a id="sym-1256421"></a>

## UObject::ImportCustomProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 671 · function

```
void UObject::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 671–671

```
671 Пустое тело функции.
```

<a id="sym-1256422"></a>

## UObject::PostEditImport

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 678 · function

```
void UObject::PostEditImport()
```

AST · строки 678–678

```
678 Пустое тело функции.
```

<a id="sym-1256423"></a>

## UObject::PostReloadConfig

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 683 · function

```
void UObject::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

AST · строки 683–683

```
683 Пустое тело функции.
```

<a id="sym-1256424"></a>

## UObject::Rename

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 693 · prototype

```
bool UObject::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244512)

Комментарий исходника

```
Rename this object to a unique name, or change its outer.
@remark A unique name will be generated if NewName is null and if either is true: NewOuter is null or NewOuter equals the current outer.

@param	NewName		The new name of the object, if null then NewOuter should be set
@param	NewOuter	New Outer this object will be placed within, if null it will use the current outer
@param	Flags		Flags to specify what happens during the rename
```

<a id="sym-1256425"></a>

## UObject::GetDesc

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 696 · function

```
FString UObject::GetDesc()
```

Возвращает результат TEXT с аргументами  "" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–696

```
696 Возвращает TEXT( "" )
```

<a id="sym-1256426"></a>

## UObject::GetSparseClassDataStruct

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 699 · prototype

```
UScriptStruct * UObject::GetSparseClassDataStruct() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244559)

Комментарий исходника

```
Return the UStruct corresponding to the sidecar data structure that stores data that is constant for all instances of this class.
```

<a id="sym-1256427"></a>

## UObject::MoveDataToSparseClassDataStruct

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 702 · function

```
void UObject::MoveDataToSparseClassDataStruct() const
```

AST · строки 702–702

```
702 Пустое тело функции.
```

<a id="sym-1256428"></a>

## UObject::ConformSparseClassDataStruct

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 703 · function

```
bool UObject::ConformSparseClassDataStruct(UScriptStruct * SourceSparseClassDataStruct,void * SourceSparseClassData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 703–703

```
703 Возвращает false
```

<a id="sym-1256429"></a>

## UObject::GetWorld

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 711 · prototype

```
class:UWorld * UObject::GetWorld() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244548)

Комментарий исходника

```
Returns what UWorld this object is contained within. 
By default this will follow its Outer chain, but it should be overridden if that will not work.
```

<a id="sym-1256430"></a>

## UObject::GetWorldChecked

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 714 · prototype

```
class:UWorld * UObject::GetWorldChecked(bool & bSupported) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244549)

Комментарий исходника

```
Internal function used by UEngine::GetWorldFromContextObject()
```

<a id="sym-1256431"></a>

## UObject::ImplementsGetWorld

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 718 · prototype

```
bool UObject::ImplementsGetWorld() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244550)

Комментарий исходника

```
Checks to see if GetWorld() is implemented on a specific class. Optionally overridable in derived classes.
```

<a id="sym-1256432"></a>

## UObject::GetNativePropertyValues

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 735 · function

```
bool UObject::GetNativePropertyValues(TMap<FString,FString> & out_PropertyValues,uint32 ExportFlags=0) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 735–738

```
737 Возвращает false
```

<a id="sym-1256433"></a>

## UObject::GetResourceSizeEx

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 746 · prototype

```
void UObject::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244611)

Комментарий исходника

```
Get the size of the object/resource for use in memory tools or to display to artists/LDs in the Editor
This is the extended version which separates up the used memory into different memory regions (the actual definition of which may be platform specific).

@param	CumulativeResourceSize	Struct used to count up the cumulative size of the resource as to be displayed to artists/LDs in the Editor.
```

<a id="sym-1256434"></a>

## UObject::GetResourceSizeBytes

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 755 · function

```
SIZE_T UObject::GetResourceSizeBytes(EResourceSizeMode::Type Mode)
```

AST · строки 755–760

```
757 Объявляет — FResourceSizeEx ResSize = FResourceSizeEx(Mode);
758 Вызывает GetResourceSizeEx(ResSize)
759 Возвращает ResSize.GetTotalMemoryBytes()
```

<a id="sym-1256435"></a>

## UObject::GetExporterName

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 766 · function

```
FName UObject::GetExporterName(void)
```

AST · строки 766–769

```
768 Возвращает ( FName() )
```

<a id="sym-1256436"></a>

## UObject::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 778 · prototype

```
void UObject::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243619)

Комментарий исходника

```
Callback used to allow object register its direct object references that are not already covered by
the token stream.

@param InThis Object to collect references from.
@param Collector	FReferenceCollector objects to be used to collect references.
```

<a id="sym-1256437"></a>

## UObject::CallAddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 785 · prototype

```
void UObject::CallAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243618)

Комментарий исходника

```
Helper function to call AddReferencedObjects for this object's class.

@param Collector	FReferenceCollector objects to be used to collect references.
```

<a id="sym-1256438"></a>

## UObject::VerseMarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 791 · prototype

```
void UObject::VerseMarkAsReachable() const
```

Комментарий исходника

```
Coming from verse, marks the object as Reachable if it's currently marked as MaybeUnreachable by incremental GC.
```

<a id="sym-1256439"></a>

## UObject::GetRestoreForUObjectOverwrite

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 800 · function

```
FRestoreForUObjectOverwrite * UObject::GetRestoreForUObjectOverwrite()
```

AST · строки 800–803

```
802 Возвращает NULL
```

<a id="sym-1256440"></a>

## UObject::AreNativePropertiesIdenticalTo

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 812 · function

```
bool UObject::AreNativePropertiesIdenticalTo(UObject * Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 812–815

```
814 Возвращает true
```

<a id="sym-1256441"></a>

## UObject::FAssetRegistryTag::FAssetRegistryTag

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 862 · prototype

```
UObject::FAssetRegistryTag::FAssetRegistryTag()
```

Явное объявление · строки 862–862

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256442"></a>

## UObject::FAssetRegistryTag::FAssetRegistryTag

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 863 · function

```
UObject::FAssetRegistryTag::FAssetRegistryTag(FName InName,const FString & InValue,ETagType InType,uint32 InDisplayFlags=TD_None)
```

AST · строки 863–864

```
864 Инициализирует — : Name(InName), Value(InValue), Type(InType), DisplayFlags(InDisplayFlags)
864 Пустое тело функции.
```

<a id="sym-1256443"></a>

## UObject::FAssetRegistryTag::FAssetRegistryTag

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 865 · function

```
UObject::FAssetRegistryTag::FAssetRegistryTag(FName InName,FString && InValue,ETagType InType,uint32 InDisplayFlags=TD_None)
```

AST · строки 865–866

```
866 Инициализирует — : Name(InName), Value(MoveTemp(InValue)), Type(InType), DisplayFlags(InDisplayFlags)
866 Пустое тело функции.
```

<a id="sym-1256444"></a>

## UObject::FAssetRegistryTag::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 872 · prototype

```
UObject::FAssetRegistryTag::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnGetObjectAssetRegistryTagsWithContext,FAssetRegistryTagsContext)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for listeners who want to add tags to some UObjects' GetAssetRegistryTags. 
Listeners should be threadsafe as this event may be broadcast on a background thread during concurrent save
```

<a id="sym-1256445"></a>

## UObject::FAssetRegistryTag::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 875 · prototype

```
UObject::FAssetRegistryTag::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnGetObjectAssetRegistryTags,const UObject *,TArray<FAssetRegistryTag> &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1256446"></a>

## UObject::FAssetRegistryTag::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 878 · prototype

```
UObject::FAssetRegistryTag::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnGetExtendedAssetRegistryTagsForSave,const UObject *,const ITargetPlatform * TargetPlatform,TArray<FAssetRegistryTag> &)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-1256447"></a>

## UObject::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 891 · prototype

```
void UObject::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244595)

Комментарий исходника

```
Gathers a list of asset registry searchable tags which are name/value pairs with some type information.
This only needs to be implemented for asset objects.
For editor localization please also implement GetAssetRegistryTagMetadata.
@param	OutTags		A list of key-value pairs associated with this object and their types
@see GetAssetRegistryTagMetadata
```

<a id="sym-1256448"></a>

## UObject::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 893 · prototype

```
void UObject::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244594)

<a id="sym-1256449"></a>

## UObject::GetAdditionalAssetDataObjectsForCook

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 900 · prototype

```
void UObject::GetAdditionalAssetDataObjectsForCook(FArchiveCookContext & CookContext,TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244600)

Комментарий исходника

```
Get an additional object that should be added to the AssetDatas stored for a cooked package, to handle
objects stripped from cooked packages. e.g. UBlueprintGeneratedClass returns its UBlueprint.
```

<a id="sym-1256450"></a>

## UObject::GetExtendedAssetRegistryTagsForSave

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 908 · prototype

```
void UObject::GetExtendedAssetRegistryTagsForSave(const ITargetPlatform * TargetPlatform,TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244601)

Комментарий исходника

```
Temporary interim solution to gather asset registry data at save time only.  Can depend on the target platform being saved for.

@param	TargetPlatform	The platform that this object is being saved for.
@param	OutTags			A list of key-value pairs associated with this object and their types
```

<a id="sym-1256451"></a>

## UObject::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 911 · prototype

```
void UObject::GetAssetRegistryTags(FAssetData & Out) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244604)

<a id="sym-1256452"></a>

## UObject::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 916 · prototype

```
void UObject::GetAssetRegistryTags(FAssetRegistryTagsContext Context,FAssetData & Out) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244605)

Комментарий исходника

```
Gathers a list of asset registry tags for an FAssetData. Output data will be removed from the Context and
moved onto the Out FAssetData.
```

<a id="sym-1256453"></a>

## UObject::SourceFileTagName

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 919 · prototype

```
const FName & UObject::SourceFileTagName()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244606)

Комментарий исходника

```
Get the common tag name used for all asset source file import paths
```

<a id="sym-1256454"></a>

## UObject::FPostLoadAssetRegistryTagsContext::FPostLoadAssetRegistryTagsContext

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 926 · function

```
UObject::FPostLoadAssetRegistryTagsContext::FPostLoadAssetRegistryTagsContext(const FAssetData & InAssetData,TArray<FAssetRegistryTag> & InTagsAndValuesToUpdate,bool bInCanCreateObjects)
```

AST · строки 926–928

```
928 Инициализирует — : AssetData(InAssetData), TagsAndValuesToUpdate(InTagsAndValuesToUpdate), bCanCreateObjects(bInCanCreateObjects)
928 Пустое тело функции.
```

<a id="sym-1256455"></a>

## UObject::FPostLoadAssetRegistryTagsContext::GetAssetData

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 930 · function

```
const FAssetData & UObject::FPostLoadAssetRegistryTagsContext::GetAssetData() const
```

Границы Ctags · строки 930–930

```
930 Возвращает AssetData
```

<a id="sym-1256456"></a>

## UObject::FPostLoadAssetRegistryTagsContext::AddTagToUpdate

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 931 · function

```
void UObject::FPostLoadAssetRegistryTagsContext::AddTagToUpdate(const FAssetRegistryTag & Tag)
```

Передаёт управление TagsAndValuesToUpdate.Add с аргументами Tag. Сам вызов записан как отдельная инструкция.

AST · строки 931–931

```
931 Вызывает TagsAndValuesToUpdate.Add(Tag)
```

<a id="sym-1256457"></a>

## UObject::FPostLoadAssetRegistryTagsContext::CanCreateObjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 933 · function

```
bool UObject::FPostLoadAssetRegistryTagsContext::CanCreateObjects() const
```

AST · строки 933–933

```
933 Возвращает bCanCreateObjects
```

<a id="sym-1256458"></a>

## UObject::FPostLoadAssetRegistryTagsContext::PostLoadCouldComplete

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 934 · function

```
bool UObject::FPostLoadAssetRegistryTagsContext::PostLoadCouldComplete() const
```

AST · строки 934–934

```
934 Возвращает bPostLoadCouldComplete
```

<a id="sym-1256459"></a>

## UObject::FPostLoadAssetRegistryTagsContext::SetPostLoadCouldComplete

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 935 · function

```
void UObject::FPostLoadAssetRegistryTagsContext::SetPostLoadCouldComplete(bool bValue)
```

Выполняет присваивание bPostLoadCouldComplete из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 935–935

```
935 Записывает в bPostLoadCouldComplete значение bValue
```

<a id="sym-1256460"></a>

## UObject::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 956 · function

```
void UObject::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 956–956

```
956 Пустое тело функции.
```

<a id="sym-1256461"></a>

## UObject::ThreadedPostLoadAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 961 · prototype

```
void UObject::ThreadedPostLoadAssetRegistryTags(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244608)

Комментарий исходника

```
Internal use function for the AssetRegistry. Performs general fixup required by UObject and invokes ThreadedPostLoadAssetRegistryTagsOverride
```

<a id="sym-1256462"></a>

## UObject::FAssetRegistryTagMetadata::SetDisplayName

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 974 · function

```
FAssetRegistryTagMetadata & UObject::FAssetRegistryTagMetadata::SetDisplayName(const FText & InDisplayName)
```

Границы Ctags · строки 974–978

```
976 Записывает в DisplayName значение InDisplayName
977 Возвращает *this
```

<a id="sym-1256463"></a>

## UObject::FAssetRegistryTagMetadata::SetTooltip

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 981 · function

```
FAssetRegistryTagMetadata & UObject::FAssetRegistryTagMetadata::SetTooltip(const FText & InTooltipText)
```

Границы Ctags · строки 981–985

```
983 Записывает в TooltipText значение InTooltipText
984 Возвращает *this
```

<a id="sym-1256464"></a>

## UObject::FAssetRegistryTagMetadata::SetSuffix

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 988 · function

```
FAssetRegistryTagMetadata & UObject::FAssetRegistryTagMetadata::SetSuffix(const FText & InSuffix)
```

Границы Ctags · строки 988–992

```
990 Записывает в Suffix значение InSuffix
991 Возвращает *this
```

<a id="sym-1256465"></a>

## UObject::FAssetRegistryTagMetadata::SetImportantValue

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 995 · function

```
FAssetRegistryTagMetadata & UObject::FAssetRegistryTagMetadata::SetImportantValue(const FString & InImportantValue)
```

Границы Ctags · строки 995–999

```
997 Записывает в ImportantValue значение InImportantValue
998 Возвращает *this
```

<a id="sym-1256466"></a>

## UObject::GetAssetRegistryTagMetadata

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1003 · prototype

```
void UObject::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244610)

Комментарий исходника

```
Gathers a collection of asset registry tag metadata
```

<a id="sym-1256467"></a>

## UObject::GetMetaDataTagsForAssetRegistry

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1006 · prototype

```
TSet<FName> & UObject::GetMetaDataTagsForAssetRegistry()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244609)

Комментарий исходника

```
The metadata tags to be transferred from the FMetaData to the Asset Registry
```

<a id="sym-1256468"></a>

## UObject::IsAsset

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1011 · prototype

```
bool UObject::IsAsset() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244612)

Комментарий исходника

```
Returns true if this object is considered an asset.
```

<a id="sym-1256469"></a>

## UObject::GetPrimaryAssetId

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1018 · prototype

```
FPrimaryAssetId UObject::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244613)

Комментарий исходника

```
Returns an Type:Name pair representing the PrimaryAssetId for this object.
Assets that need to be globally referenced at runtime should return a valid Identifier.
If this is valid, the object can be referenced by identifier using the AssetManager
```

<a id="sym-1256470"></a>

## UObject::IsLocalizedResource

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1024 · prototype

```
bool UObject::IsLocalizedResource() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244614)

<a id="sym-1256471"></a>

## UObject::IsSafeForRootSet

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1028 · prototype

```
bool UObject::IsSafeForRootSet() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244615)

Комментарий исходника

```
Returns true if this object is safe to add to the root set.
```

<a id="sym-1256472"></a>

## UObject::TagSubobjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1035 · prototype

```
void UObject::TagSubobjects(EObjectFlags NewFlags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244616)

Комментарий исходника

```
Tags objects that are part of the same asset with the specified object flag, used for GC checking

@param	ObjectFlags	Object Flags to enable on the related objects
```

<a id="sym-1256473"></a>

## UObject::GetLifetimeReplicatedProps

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1044 · prototype

```
void UObject::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244678)

Комментарий исходника

```
Returns the list of replicated properties for the class and their replication configuration.
This function used to require every replicated property of the class to be registered in the array. 
But now you can leave it empty (or call the Super) and the class's replicated properties will still be replicated.
The NetDriver will automatically add all properties that are CPF_Net and not found in the array.
Note that these auto-added properties will use default configs: No conditions, PushModel = off, etc.
```

<a id="sym-1256474"></a>

## UObject::GetReplicatedCustomConditionState

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1047 · prototype

```
void UObject::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244679)

Комментарий исходника

```
Called when this object begins replicating to initialize the state of custom property conditions
```

<a id="sym-1256475"></a>

## UObject::RegisterReplicationFragments

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1055 · prototype

```
void UObject::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244680)

Комментарий исходника

```
RegisterReplicationFragments is called when we an object is added to the ReplicationSystem, it allows an object to register new or existing ReplicationFragments describing data to be replicated and how it should be accessed
For more information about ReplicationFragments see ReplicationFragment.h

@param Context Context FFragmentRegistrationContext in which FReplicationFragments could be registered
@param RegistrationFlags Flags specifying what should be registered in the call
```

<a id="sym-1256476"></a>

## UObject::IsNameStableForNetworking

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1058 · prototype

```
bool UObject::IsNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244685)

Комментарий исходника

```
IsNameStableForNetworking means an object can be referred to its path name (relative to outer) over the network
```

<a id="sym-1256477"></a>

## UObject::IsFullNameStableForNetworking

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1061 · prototype

```
bool UObject::IsFullNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244686)

Комментарий исходника

```
IsFullNameStableForNetworking means an object can be referred to its full path name over the network
```

<a id="sym-1256478"></a>

## UObject::IsSupportedForNetworking

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1064 · prototype

```
bool UObject::IsSupportedForNetworking() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244687)

Комментарий исходника

```
IsSupportedForNetworking means an object can be referenced over the network
```

<a id="sym-1256479"></a>

## UObject::GetSubobjectsWithStableNamesForNetworking

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1069 · function

```
void UObject::GetSubobjectsWithStableNamesForNetworking(TArray<UObject * > & ObjList)
```

AST · строки 1069–1069

```
1069 Пустое тело функции.
```

<a id="sym-1256480"></a>

## UObject::PreNetReceive

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1073 · prototype

```
void UObject::PreNetReceive()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244681)

Комментарий исходника

```
Called right before receiving a bunch
```

<a id="sym-1256481"></a>

## UObject::PostNetReceive

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1076 · prototype

```
void UObject::PostNetReceive()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244682)

Комментарий исходника

```
Called right after receiving a bunch
```

<a id="sym-1256482"></a>

## UObject::PostRepNotifies

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1079 · function

```
void UObject::PostRepNotifies()
```

AST · строки 1079–1079

```
1079 Пустое тело функции.
```

<a id="sym-1256483"></a>

## UObject::PreDestroyFromReplication

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1082 · prototype

```
void UObject::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244683)

Комментарий исходника

```
Called right before being marked for destruction due to network replication
```

<a id="sym-1256484"></a>

## UObject::IsDataValid

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1092 · prototype

```
EDataValidationResult UObject::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244684)

Комментарий исходника

```
Generic function to validate objects during changelist validations, etc.

@param	Context	the context holding validation warnings/errors.
@return Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass 
        the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-1256485"></a>

## UObject::IsSelected

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1105 · prototype

```
bool UObject::IsSelected() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244568)

Комментарий исходника

```
Test the selection state of a UObject

@return		true if the object is selected, false otherwise.
@todo UE this doesn't belong here, but it doesn't belong anywhere else any better
```

<a id="sym-1256486"></a>

## UObject::PropagatePreEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1114 · prototype

```
void UObject::PropagatePreEditChange(TArray<UObject * > & AffectedObjects,FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244522)

Комментарий исходника

```
Calls PreEditChange on all instances based on an archetype in AffectedObjects. Recurses on any instances.

@param	AffectedObjects		the array of objects which have this object in their ObjectArchetype chain and will be affected by the change.
							Objects which have this object as their direct ObjectArchetype are removed from the list once they're processed.
```

<a id="sym-1256487"></a>

## UObject::PropagatePostEditChange

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1122 · prototype

```
void UObject::PropagatePostEditChange(TArray<UObject * > & AffectedObjects,FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244523)

Комментарий исходника

```
Calls PostEditChange on all instances based on an archetype in AffectedObjects. Recurses on any instances.

@param	AffectedObjects		the array of objects which have this object in their ObjectArchetype chain and will be affected by the change.
							Objects which have this object as their direct ObjectArchetype are removed from the list once they're processed.
```

<a id="sym-1256488"></a>

## UObject::SerializeScriptProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1131 · prototype

```
void UObject::SerializeScriptProperties(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244577)

Комментарий исходника

```
Serializes the script property data located at Data.  When saving, only saves those properties which differ from the corresponding
value in the specified 'DiffObject' (usually the object's archetype).

@param	Ar				the archive to use for serialization
```

<a id="sym-1256489"></a>

## UObject::SerializeScriptProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1139 · prototype

```
void UObject::SerializeScriptProperties(FStructuredArchive::FSlot Slot) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244579)

Комментарий исходника

```
Serializes the script property data located at Data.  When saving, only saves those properties which differ from the corresponding
value in the specified 'DiffObject' (usually the object's archetype).

@param	Slot				the archive slot to serialize to
```

<a id="sym-1256490"></a>

## UObject::ReinitializeProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1148 · prototype

```
void UObject::ReinitializeProperties(UObject * SourceObject=NULL,struct FObjectInstancingGraph * InstanceGraph=NULL)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244645)

Комментарий исходника

```
Wrapper function for InitProperties() which handles safely tearing down this object before re-initializing it
from the specified source object.

@param	SourceObject	the object to use for initializing property values in this object.  If not specified, uses this object's archetype.
@param	InstanceGraph	contains the mappings of instanced objects and components to their templates
```

<a id="sym-1256491"></a>

## UObject::GetDetailedInfo

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1158 · prototype

```
FString UObject::GetDetailedInfo() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244547)

Комментарий исходника

```
This will return detail info about this specific object. (e.g. AudioComponent will return the name of the cue,
ParticleSystemComponent will return the name of the ParticleSystem)  The idea here is that in many places
you have a component of interest but what you really want is some characteristic that you can use to track
down where it came from.  

@note	safe to call on NULL object pointers!
```

<a id="sym-1256492"></a>

## UObject::ConditionalBeginDestroy

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1164 · prototype

```
bool UObject::ConditionalBeginDestroy()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244553)

Комментарий исходника

```
Called before destroying the object.  This is called immediately upon deciding to destroy the object, to allow the object to begin an
asynchronous cleanup process.
```

<a id="sym-1256493"></a>

## UObject::ConditionalFinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1167 · prototype

```
bool UObject::ConditionalFinishDestroy()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244554)

Комментарий исходника

```
Called when an object is actually destroyed, memory should never be accessed again
```

<a id="sym-1256494"></a>

## UObject::ConditionalPostLoad

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1170 · prototype

```
void UObject::ConditionalPostLoad()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244555)

Комментарий исходника

```
PostLoad if needed.
```

<a id="sym-1256495"></a>

## UObject::ConditionalPreload

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1173 · prototype

```
void UObject::ConditionalPreload()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244556)

Комментарий исходника

```
Preload if needed. Mostly used in the loader or loader threads.
```

<a id="sym-1256496"></a>

## UObject::ConditionalPostLoadSubobjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1182 · prototype

```
void UObject::ConditionalPostLoadSubobjects(struct FObjectInstancingGraph * OuterInstanceGraph=NULL)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244560)

Комментарий исходника

```
Instances subobjects and components for objects being loaded from disk, if necessary.  Ensures that references
between nested components are fixed up correctly.

@param	OuterInstanceGraph	when calling this method on subobjects, specifies the instancing graph which contains all instanced
							subobjects and components for a subobject root.
```

<a id="sym-1256497"></a>

## UObject::BeginCacheForCookedPlatformData

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1192 · function

```
void UObject::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1192–1192

```
1192 Пустое тело функции.
```

<a id="sym-1256498"></a>

## UObject::IsCachedCookedPlatformDataLoaded

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1199 · function

```
bool UObject::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1199–1199

```
1199 Возвращает true
```

<a id="sym-1256499"></a>

## UObject::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1204 · function

```
void UObject::WillNeverCacheCookedPlatformDataAgain()
```

AST · строки 1204–1204

```
1204 Пустое тело функции.
```

<a id="sym-1256500"></a>

## UObject::ClearCachedCookedPlatformData

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1211 · function

```
void UObject::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1211–1211

```
1211 Пустое тело функции.
```

<a id="sym-1256501"></a>

## UObject::ClearAllCachedCookedPlatformData

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1218 · function

```
void UObject::ClearAllCachedCookedPlatformData()
```

AST · строки 1218–1218

```
1218 Пустое тело функции.
```

<a id="sym-1256502"></a>

## UObject::CookAdditionalFiles

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1228 · function

```
void UObject::CookAdditionalFiles(const TCHAR * PackageFilename,const ITargetPlatform * TargetPlatform,TFunctionRef<void (const TCHAR * Filename,void * Data,int64 Size)> WriteAdditionalFile)
```

Передаёт управление CookAdditionalFilesOverride с аргументами PackageFilename, TargetPlatform, WriteAdditionalFile. Сам вызов записан как отдельная инструкция.

AST · строки 1228–1232

```
1231 Вызывает CookAdditionalFilesOverride(PackageFilename, TargetPlatform, WriteAdditionalFile)
```

<a id="sym-1256503"></a>

## UObject::CookAdditionalFilesOverride

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1245 · function

```
void UObject::CookAdditionalFilesOverride(const TCHAR * PackageFilename,const ITargetPlatform * TargetPlatform,TFunctionRef<void (const TCHAR * Filename,void * Data,int64 Size)> WriteAdditionalFile)
```

AST · строки 1245–1248

```
1247 Пустое тело функции.
```

<a id="sym-1256504"></a>

## UObject::IsBasedOnArchetype

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1255 · prototype

```
bool UObject::IsBasedOnArchetype(const UObject * const SomeObject) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261425)

Комментарий исходника

```
Determine if this object has SomeObject in its archetype chain.
```

<a id="sym-1256505"></a>

## UObject::FindFunction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1258 · prototype

```
UFunction * UObject::FindFunction(FName InName) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247635)

Комментарий исходника

```
Returns a UFunction with the specified name, wrapper for UClass::FindFunctionByName()
```

<a id="sym-1256506"></a>

## UObject::FindFunctionChecked

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1261 · prototype

```
UFunction * UObject::FindFunctionChecked(FName InName) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247636)

Комментарий исходника

```
Version of FindFunction() that will assert if the function was not found
```

<a id="sym-1256507"></a>

## UObject::BuildSubobjectMapping

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1269 · prototype

```
void UObject::BuildSubobjectMapping(UObject * OtherObject,TMap<UObject *,UObject * > & ObjectMapping) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244580)

Комментарий исходника

```
Given OtherObject (which will be the same type as 'this'), recursively find any matching sub-objects from 'this' that also exist within OtherObject, and add the mappings to ObjectMapping.

@param	OtherObject		The to find matching sub-objects within.
@param	ObjectMapping	The complete mapping between this object hierarchy and the other object hierarchy.
```

<a id="sym-1256508"></a>

## UObject::CheckDefaultSubobjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1277 · prototype

```
bool UObject::CheckDefaultSubobjects(bool bForceCheck=false) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244588)

Комментарий исходника

```
Checks default sub-object assumptions.

@param bForceCheck Force checks even if not enabled globally.
@return true if the assumptions are met, false otherwise.
```

<a id="sym-1256509"></a>

## UObject::SaveConfig

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1283 · prototype

```
void UObject::SaveConfig(uint64 RequiredPropertyFlags=CPF_Config,const TCHAR * Filename=nullptr,FConfigCacheIni * Config=GConfig,bool bAllowCopyToDefaultObject=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244633)

Комментарий исходника

```
Save configuration out to ini files
@warning Must be safe to call on class-default object
```

<a id="sym-1256510"></a>

## UObject::SaveConfig

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1297 · prototype

```
void UObject::SaveConfig(const FSaveConfigContext & Context)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244634)

<a id="sym-1256511"></a>

## UObject::TryUpdateDefaultConfigFile

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1306 · prototype

```
bool UObject::TryUpdateDefaultConfigFile(const FString & SpecificFileLocation="",bool bWarnIfFail=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244640)

Комментарий исходника

```
Try to Saves just the section(s) for this class into the default ini file for the class (with just the changes from base)

 @param SpecificFileLocation The Ini file or if Empty the default ini file for the call
 @param bWarnIfFail If true and unable to update the Ini file due to being read only log a warning
 @return true if it was able to write false otherwise
```

<a id="sym-1256512"></a>

## UObject::UpdateGlobalUserConfigFile

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1311 · prototype

```
void UObject::UpdateGlobalUserConfigFile()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244641)

Комментарий исходника

```
Saves just the section(s) for this class into the global user ini file for the class (with just the changes from base)
```

<a id="sym-1256513"></a>

## UObject::UpdateProjectUserConfigFile

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1316 · prototype

```
void UObject::UpdateProjectUserConfigFile()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244642)

Комментарий исходника

```
Saves just the section(s) for this class into the project user ini file for the class (with just the changes from base)
```

<a id="sym-1256514"></a>

## UObject::UpdateSinglePropertyInConfigFile

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1321 · prototype

```
void UObject::UpdateSinglePropertyInConfigFile(const FProperty * InProperty,const FString & InConfigIniName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244643)

Комментарий исходника

```
Saves just the property into the global user ini file for the class (with just the changes from base)
```

<a id="sym-1256515"></a>

## UObject::UpdateSingleSectionOfConfigFile

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1327 · prototype

```
void UObject::UpdateSingleSectionOfConfigFile(const FString & ConfigIniName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244639)

Комментарий исходника

```
Saves just the section(s) for this class into the given ini file for the class (with just the changes from base)
```

<a id="sym-1256516"></a>

## UObject::EnsureNotRetrievingVTablePtr

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1333 · prototype

```
void UObject::EnsureNotRetrievingVTablePtr() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244506)

Комментарий исходника

```
Ensures that current thread is NOT during vtable ptr retrieval process
of some UClass.
```

<a id="sym-1256517"></a>

## UObject::GetDefaultConfigFilename

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1339 · prototype

```
FString UObject::GetDefaultConfigFilename() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244636)

Комментарий исходника

```
Get the default config filename for the specified UObject
```

<a id="sym-1256518"></a>

## UObject::GetGlobalUserConfigFilename

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1344 · prototype

```
FString UObject::GetGlobalUserConfigFilename() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244637)

Комментарий исходника

```
Get the global user override config filename for the specified UObject
```

<a id="sym-1256519"></a>

## UObject::GetProjectUserConfigFilename

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1349 · prototype

```
FString UObject::GetProjectUserConfigFilename() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244638)

Комментарий исходника

```
Get the project user override config filename for the specified UObject
```

<a id="sym-1256520"></a>

## UObject::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1356 · prototype

```
UObject::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnGetPreviewPlatform,FName &)
```

Явное объявление · строки 1356–1356

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGetPreviewPlatform,FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1256521"></a>

## UObject::GetConfigOverridePlatform

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1363 · function

```
const TCHAR * UObject::GetConfigOverridePlatform() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1363–1363

```
1363 Возвращает nullptr
```

<a id="sym-1256522"></a>

## UObject::OverrideConfigSection

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1370 · function

```
void UObject::OverrideConfigSection(FString & SectionName)
```

AST · строки 1370–1370

```
1370 Пустое тело функции.
```

<a id="sym-1256523"></a>

## UObject::OverridePerObjectConfigSection

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1377 · function

```
void UObject::OverridePerObjectConfigSection(FString & SectionName)
```

AST · строки 1377–1377

```
1377 Пустое тело функции.
```

<a id="sym-1256524"></a>

## UObject::LoadConfig

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1389 · prototype

```
void UObject::LoadConfig(UClass * ConfigClass=nullptr,const TCHAR * Filename=nullptr,uint32 PropagationFlags=UE::LCPF_None,class FProperty * PropertyToLoad=nullptr,TArray<UE::ConfigAccessTracking::FConfigAccessData> * OutAccessedKeys=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244619)

Комментарий исходника

```
Imports property values from an .ini file.

@param	Class				the class to use for determining which section of the ini to retrieve text values from
@param	Filename			indicates the filename to load values from; if not specified, uses ConfigClass's ClassConfigName
@param	PropagationFlags	indicates how this call to LoadConfig should be propagated; expects a bitmask of UE::ELoadConfigPropagationFlags values.
@param	PropertyToLoad		if specified, only the ini value for the specified property will be imported.
@param 	OutAccessedKeys     if specified the object is not modified and (EditorOnly) all the config keys it
                             would read are added to OutAccessedKeys. In non-editor, function returns with no action.
```

<a id="sym-1256525"></a>

## UObject::FLoadConfigParams::FLoadConfigParams

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1395 · prototype

```
UObject::FLoadConfigParams::FLoadConfigParams()
```

Явное объявление · строки 1395–1395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256526"></a>

## UObject::LoadConfig

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1414 · prototype

```
void UObject::LoadConfig(const FLoadConfigParams & Context)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244632)

<a id="sym-1256527"></a>

## UObject::ReloadConfig

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1425 · prototype

```
void UObject::ReloadConfig(UClass * ConfigClass=NULL,const TCHAR * Filename=NULL,uint32 PropagationFlags=UE::LCPF_None,class FProperty * PropertyToLoad=NULL)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244617)

Комментарий исходника

```
Wrapper method for LoadConfig that is used when reloading the config data for objects at runtime which have already loaded their config data at least once.
Allows the objects the receive a callback that its configuration data has been reloaded.

@param	Class				the class to use for determining which section of the ini to retrieve text values from
@param	Filename			indicates the filename to load values from; if not specified, uses ConfigClass's ClassConfigName
@param	PropagationFlags	indicates how this call to LoadConfig should be propagated; expects a bitmask of UE::ELoadConfigPropagationFlags values.
@param	PropertyToLoad		if specified, only the ini value for the specified property will be imported
```

<a id="sym-1256528"></a>

## UObject::ParseParms

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1428 · prototype

```
void UObject::ParseParms(const TCHAR * Parms)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244651)

Комментарий исходника

```
Import an object from a file.
```

<a id="sym-1256529"></a>

## UObject::OutputReferencers

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1436 · prototype

```
void UObject::OutputReferencers(FOutputDevice & Ar,FReferencerInformationList * Referencers=NULL)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244649)

Комментарий исходника

```
Outputs a string to an arbitrary output device, describing the list of objects which are holding references to this one.

@param	Ar						the output device to send output to
@param	Referencers				optionally allows the caller to specify the list of references to output.
```

<a id="sym-1256530"></a>

## UObject::RetrieveReferencers

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1439 · prototype

```
void UObject::RetrieveReferencers(TArray<FReferencerInformation> * OutInternalReferencers,TArray<FReferencerInformation> * OutExternalReferencers)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244650)

Комментарий исходника

```
Called by OutputReferencers() to get the internal list of referencers to write
```

<a id="sym-1256531"></a>

## UObject::SetLinker

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1450 · prototype

```
void UObject::SetLinker(FLinkerLoad * LinkerLoad,int32 LinkerIndex,bool bShouldDetachExisting=true,bool bSilenceLogs=false)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248635)

Комментарий исходника

```
Changes the linker and linker index to the passed in one. A linker of NULL and linker index of INDEX_NONE
indicates that the object is without a linker.

@param LinkerLoad				New LinkerLoad object to set
@param LinkerIndex				New LinkerIndex to set
@param bShouldDetachExisting		If true, detach existing linker and call PostLinkerChange
@param bSilenceLogs				If true, this function will not output non-fatal log messages
```

<a id="sym-1256532"></a>

## UObject::GetArchetypeFromRequiredInfo

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1457 · prototype

```
UObject * UObject::GetArchetypeFromRequiredInfo(const UClass * Class,const UObject * Outer,FName Name,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248051)

Комментарий исходника

```
Return the template that an object with this class, outer and name would be

@return the archetype for this object
```

<a id="sym-1256533"></a>

## UObject::GetArchetype

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1464 · prototype

```
UObject * UObject::GetArchetype() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248053)

Комментарий исходника

```
Return the template this object is based on. 

@return the archetype for this object
```

<a id="sym-1256534"></a>

## UObject::GetArchetypeInstances

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1471 · prototype

```
void UObject::GetArchetypeInstances(TArray<UObject * > & Instances)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244542)

Комментарий исходника

```
Builds a list of objects which have this object in their archetype chain.

@param	Instances	receives the list of objects which have this one in their archetype chain
```

<a id="sym-1256535"></a>

## UObject::InstanceSubobjectTemplates

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1476 · prototype

```
void UObject::InstanceSubobjectTemplates(struct FObjectInstancingGraph * InstanceGraph=NULL)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244644)

Комментарий исходника

```
Wrapper for calling UClass::InstanceSubobjectTemplates() for this object.
```

<a id="sym-1256536"></a>

## UObject::Implements

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1482 · prototype

```
bool UObject::Implements() const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254521)

Комментарий исходника

```
Returns true if this object implements the interface T, false otherwise.
```

<a id="sym-1256537"></a>

## UObject::ProcessEvent

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1490 · prototype

```
void UObject::ProcessEvent(UFunction * Function,void * Parms)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247662)

Комментарий исходника

```
Called by VM to execute a UFunction with a filled in UStruct of parameters
```

<a id="sym-1256538"></a>

## UObject::GetFunctionCallspace

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1500 · function

```
int32 UObject::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 1500–1503

```
1502 Возвращает FunctionCallspace::Local
```

<a id="sym-1256539"></a>

## UObject::CallRemoteFunction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1514 · function

```
bool UObject::CallRemoteFunction(UFunction * Function,void * Parms,struct FOutParmRec * OutParms,FFrame * Stack)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1514–1517

```
1516 Возвращает false
```

<a id="sym-1256540"></a>

## UObject::CallFunctionByNameWithArguments

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1520 · prototype

```
bool UObject::CallFunctionByNameWithArguments(const TCHAR * Cmd,FOutputDevice & Ar,UObject * Executor,bool bForceCallWithNonExec=false)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247634)

Комментарий исходника

```
Handle calling a function by name when executed from the console or a command line
```

<a id="sym-1256541"></a>

## UObject::CallFunction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1523 · prototype

```
void UObject::CallFunction(FFrame & Stack,RESULT_DECL,UFunction * Function)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247628)

Комментарий исходника

```
Internal VM method for executing a function
```

<a id="sym-1256542"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1529 · prototype

```
UObject::DECLARE_FUNCTION(ProcessInternal)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Internal function call processing.
@warning: might not write anything to Result if proper type isn't returned.
```

<a id="sym-1256543"></a>

## UObject::ProcessConsoleExec

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1535 · function

```
bool UObject::ProcessConsoleExec(const TCHAR * Cmd,FOutputDevice & Ar,UObject * Executor)
```

Возвращает результат CallFunctionByNameWithArguments с аргументами Cmd, Ar, Executor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1538

```
1537 Возвращает CallFunctionByNameWithArguments(Cmd, Ar, Executor)
```

<a id="sym-1256544"></a>

## UObject::SkipFunction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1545 · prototype

```
void UObject::SkipFunction(FFrame & Stack,RESULT_DECL,UFunction * Function)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247624)

Комментарий исходника

```
advances Stack's code past the parameters to the given Function and if the function has a return value, copies the zero value for that property to the memory for the return value
@param Stack the script stack frame
@param Result pointer to where the return value should be written
@param Function the function being called
```

<a id="sym-1256545"></a>

## UObject::RegenerateClass

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1552 · function

```
UClass * UObject::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1552–1552

```
1552 Возвращает nullptr
```

<a id="sym-1256546"></a>

## UObject::RegenerateClass

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1556 · function

```
UClass * UObject::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1556–1556

```
1556 Возвращает nullptr
```

<a id="sym-1256547"></a>

## UObject::IsInBlueprint

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1562 · prototype

```
bool UObject::IsInBlueprint() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238830)

Комментарий исходника

```
Returns whether this object is contained in or part of a blueprint object
```

<a id="sym-1256548"></a>

## UObject::DestroyNonNativeProperties

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1567 · prototype

```
void UObject::DestroyNonNativeProperties()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238831)

Комментарий исходника

```
Destroy properties that won't be destroyed by the native destructor
```

<a id="sym-1256549"></a>

## UObject::MarkAsEditorOnlySubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1571 · function

```
void UObject::MarkAsEditorOnlySubobject()
```

AST · строки 1571–1571

```
1571 Пустое тело функции.
```

<a id="sym-1256550"></a>

## UObject::MarkAsEditorOnlySubobject

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1575 · function

```
void UObject::MarkAsEditorOnlySubobject()
```

AST · строки 1575–1575

```
1575 Пустое тело функции.
```

<a id="sym-1256551"></a>

## UObject::AbortInsideMemberFunction

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1582 · prototype

```
void UObject::AbortInsideMemberFunction() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244677)

Комментарий исходника

```
Abort with a member function call at the top of the callstack, helping to ensure that most platforms will stuff this object's memory into the resulting minidump.
```

<a id="sym-1256552"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1587 · prototype

```
UObject::DECLARE_FUNCTION(execUndefined)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Undefined native handler
```

<a id="sym-1256553"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1590 · prototype

```
UObject::DECLARE_FUNCTION(execLocalVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Variables
```

<a id="sym-1256554"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1591 · prototype

```
UObject::DECLARE_FUNCTION(execInstanceVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256555"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1592 · prototype

```
UObject::DECLARE_FUNCTION(execDefaultVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256556"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1593 · prototype

```
UObject::DECLARE_FUNCTION(execLocalOutVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256557"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1594 · prototype

```
UObject::DECLARE_FUNCTION(execInterfaceVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256558"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1595 · prototype

```
UObject::DECLARE_FUNCTION(execClassSparseDataVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256559"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1596 · prototype

```
UObject::DECLARE_FUNCTION(execInterfaceContext)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256560"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1597 · prototype

```
UObject::DECLARE_FUNCTION(execArrayElement)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256561"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1598 · prototype

```
UObject::DECLARE_FUNCTION(execBoolVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256562"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1599 · prototype

```
UObject::DECLARE_FUNCTION(execClassDefaultVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256563"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1600 · prototype

```
UObject::DECLARE_FUNCTION(execEndFunctionParms)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256564"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1603 · prototype

```
UObject::DECLARE_FUNCTION(execNothing)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Do Nothing
```

<a id="sym-1256565"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1604 · prototype

```
UObject::DECLARE_FUNCTION(execNothingInt32)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256566"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1605 · prototype

```
UObject::DECLARE_FUNCTION(execNothingOp4a)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256567"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1608 · prototype

```
UObject::DECLARE_FUNCTION(execBreakpoint)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Breakpoint; only observed in the editor; executing it at any other time is a NOP
```

<a id="sym-1256568"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1611 · prototype

```
UObject::DECLARE_FUNCTION(execTracepoint)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Tracepoint; only observed in the editor; executing it at any other time is a NOP
```

<a id="sym-1256569"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1612 · prototype

```
UObject::DECLARE_FUNCTION(execWireTracepoint)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256570"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1615 · prototype

```
UObject::DECLARE_FUNCTION(execInstrumentation)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Instrumentation event for profiling; only observed in the builds with blueprint instrumentation
```

<a id="sym-1256571"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1617 · prototype

```
UObject::DECLARE_FUNCTION(execEndOfScript)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256572"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1620 · prototype

```
UObject::DECLARE_FUNCTION(execReturnNothing)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
failsafe for functions that return a value - returns the zero value for a property and logs that control reached the end of a non-void function
```

<a id="sym-1256573"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1621 · prototype

```
UObject::DECLARE_FUNCTION(execEmptyParmValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256574"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1624 · prototype

```
UObject::DECLARE_FUNCTION(execJump)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Commands
```

<a id="sym-1256575"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1625 · prototype

```
UObject::DECLARE_FUNCTION(execJumpIfNot)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256576"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1626 · prototype

```
UObject::DECLARE_FUNCTION(execAssert)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256577"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1632 · prototype

```
UObject::DECLARE_FUNCTION(execPushExecutionFlow)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Push a code offset onto the execution flow stack for future execution.  
Current execution continues to the next instruction after the push one.
```

<a id="sym-1256578"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1638 · prototype

```
UObject::DECLARE_FUNCTION(execPopExecutionFlow)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Pops a code offset from the execution flow stack and starts execution there.
If there are no stack entries left, it is treated as an execution error.
```

<a id="sym-1256579"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1639 · prototype

```
UObject::DECLARE_FUNCTION(execComputedJump)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256580"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1645 · prototype

```
UObject::DECLARE_FUNCTION(execPopExecutionFlowIfNot)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Pops a code offset from the execution flow stack and starts execution there, if a condition is not true.
If there are no stack entries left, it is treated as an execution error.
```

<a id="sym-1256581"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1649 · prototype

```
UObject::DECLARE_FUNCTION(execLet)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Assignment
```

<a id="sym-1256582"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1650 · prototype

```
UObject::DECLARE_FUNCTION(execLetObj)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256583"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1651 · prototype

```
UObject::DECLARE_FUNCTION(execLetWeakObjPtr)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256584"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1652 · prototype

```
UObject::DECLARE_FUNCTION(execLetBool)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256585"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1653 · prototype

```
UObject::DECLARE_FUNCTION(execLetDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256586"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1654 · prototype

```
UObject::DECLARE_FUNCTION(execLetMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256587"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1657 · prototype

```
UObject::DECLARE_FUNCTION(execAddMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Delegates
```

<a id="sym-1256588"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1658 · prototype

```
UObject::DECLARE_FUNCTION(execClearMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256589"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1659 · prototype

```
UObject::DECLARE_FUNCTION(execEatReturnValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256590"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1660 · prototype

```
UObject::DECLARE_FUNCTION(execRemoveMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256591"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1663 · prototype

```
UObject::DECLARE_FUNCTION(execSelf)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Context expressions
```

<a id="sym-1256592"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1664 · prototype

```
UObject::DECLARE_FUNCTION(execContext)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256593"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1665 · prototype

```
UObject::DECLARE_FUNCTION(execContext_FailSilent)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256594"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1666 · prototype

```
UObject::DECLARE_FUNCTION(execStructMemberContext)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256595"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1669 · prototype

```
UObject::DECLARE_FUNCTION(execVirtualFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Function calls
```

<a id="sym-1256596"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1670 · prototype

```
UObject::DECLARE_FUNCTION(execFinalFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256597"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1671 · prototype

```
UObject::DECLARE_FUNCTION(execLocalVirtualFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256598"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1672 · prototype

```
UObject::DECLARE_FUNCTION(execLocalFinalFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256599"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1675 · prototype

```
UObject::DECLARE_FUNCTION(execStructCmpEq)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Struct comparison
```

<a id="sym-1256600"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1676 · prototype

```
UObject::DECLARE_FUNCTION(execStructCmpNe)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256601"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1677 · prototype

```
UObject::DECLARE_FUNCTION(execStructMember)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256602"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1679 · prototype

```
UObject::DECLARE_FUNCTION(execEqualEqual_DelegateDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256603"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1680 · prototype

```
UObject::DECLARE_FUNCTION(execNotEqual_DelegateDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256604"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1681 · prototype

```
UObject::DECLARE_FUNCTION(execEqualEqual_DelegateFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256605"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1682 · prototype

```
UObject::DECLARE_FUNCTION(execNotEqual_DelegateFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256606"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1685 · prototype

```
UObject::DECLARE_FUNCTION(execIntConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Constants
```

<a id="sym-1256607"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1686 · prototype

```
UObject::DECLARE_FUNCTION(execInt64Const)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256608"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1687 · prototype

```
UObject::DECLARE_FUNCTION(execUInt64Const)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256609"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1688 · prototype

```
UObject::DECLARE_FUNCTION(execSkipOffsetConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256610"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1689 · prototype

```
UObject::DECLARE_FUNCTION(execFloatConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256611"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1690 · prototype

```
UObject::DECLARE_FUNCTION(execDoubleConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256612"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1691 · prototype

```
UObject::DECLARE_FUNCTION(execStringConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256613"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1692 · prototype

```
UObject::DECLARE_FUNCTION(execUnicodeStringConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256614"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1693 · prototype

```
UObject::DECLARE_FUNCTION(execTextConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256615"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1694 · prototype

```
UObject::DECLARE_FUNCTION(execPropertyConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256616"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1695 · prototype

```
UObject::DECLARE_FUNCTION(execObjectConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256617"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1696 · prototype

```
UObject::DECLARE_FUNCTION(execSoftObjectConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256618"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1697 · prototype

```
UObject::DECLARE_FUNCTION(execFieldPathConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256619"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1699 · prototype

```
UObject::DECLARE_FUNCTION(execInstanceDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256620"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1700 · prototype

```
UObject::DECLARE_FUNCTION(execNameConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256621"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1701 · prototype

```
UObject::DECLARE_FUNCTION(execByteConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256622"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1702 · prototype

```
UObject::DECLARE_FUNCTION(execIntZero)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256623"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1703 · prototype

```
UObject::DECLARE_FUNCTION(execIntOne)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256624"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1704 · prototype

```
UObject::DECLARE_FUNCTION(execTrue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256625"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1705 · prototype

```
UObject::DECLARE_FUNCTION(execFalse)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256626"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1706 · prototype

```
UObject::DECLARE_FUNCTION(execNoObject)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256627"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1707 · prototype

```
UObject::DECLARE_FUNCTION(execNullInterface)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256628"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1708 · prototype

```
UObject::DECLARE_FUNCTION(execIntConstByte)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256629"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1709 · prototype

```
UObject::DECLARE_FUNCTION(execRotationConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256630"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1710 · prototype

```
UObject::DECLARE_FUNCTION(execVectorConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256631"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1711 · prototype

```
UObject::DECLARE_FUNCTION(execVector3fConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256632"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1712 · prototype

```
UObject::DECLARE_FUNCTION(execTransformConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256633"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1713 · prototype

```
UObject::DECLARE_FUNCTION(execStructConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256634"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1714 · prototype

```
UObject::DECLARE_FUNCTION(execSetArray)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256635"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1715 · prototype

```
UObject::DECLARE_FUNCTION(execSetSet)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256636"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1716 · prototype

```
UObject::DECLARE_FUNCTION(execSetMap)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256637"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1717 · prototype

```
UObject::DECLARE_FUNCTION(execArrayConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256638"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1718 · prototype

```
UObject::DECLARE_FUNCTION(execSetConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256639"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1719 · prototype

```
UObject::DECLARE_FUNCTION(execMapConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256640"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1720 · prototype

```
UObject::DECLARE_FUNCTION(execBitFieldConst)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256641"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1723 · prototype

```
UObject::DECLARE_FUNCTION(execNew)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Object construction
```

<a id="sym-1256642"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1724 · prototype

```
UObject::DECLARE_FUNCTION(execClassContext)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256643"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1725 · prototype

```
UObject::DECLARE_FUNCTION(execNativeParm)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256644"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1728 · prototype

```
UObject::DECLARE_FUNCTION(execCast)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Conversions
```

<a id="sym-1256645"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1729 · prototype

```
UObject::DECLARE_FUNCTION(execDynamicCast)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256646"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1730 · prototype

```
UObject::DECLARE_FUNCTION(execMetaCast)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256647"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1731 · prototype

```
UObject::DECLARE_FUNCTION(execInterfaceCast)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256648"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1732 · prototype

```
UObject::DECLARE_FUNCTION(execDoubleToFloatCast)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256649"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1733 · prototype

```
UObject::DECLARE_FUNCTION(execFloatToDoubleCast)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256650"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1734 · prototype

```
UObject::DECLARE_FUNCTION(execObjectToBool)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256651"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1735 · prototype

```
UObject::DECLARE_FUNCTION(execInterfaceToBool)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256652"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1736 · prototype

```
UObject::DECLARE_FUNCTION(execObjectToInterface)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256653"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1737 · prototype

```
UObject::DECLARE_FUNCTION(execInterfaceToInterface)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256654"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1738 · prototype

```
UObject::DECLARE_FUNCTION(execInterfaceToObject)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256655"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1742 · prototype

```
UObject::DECLARE_FUNCTION(execGetDynArrayElement)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Dynamic array functions
Array support
```

<a id="sym-1256656"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1743 · prototype

```
UObject::DECLARE_FUNCTION(execSetDynArrayElement)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256657"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1744 · prototype

```
UObject::DECLARE_FUNCTION(execGetDynArrayLength)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256658"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1745 · prototype

```
UObject::DECLARE_FUNCTION(execSetDynArrayLength)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256659"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1746 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayInsert)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256660"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1747 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayRemove)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256661"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1748 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayFind)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256662"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1749 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayFindStruct)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256663"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1750 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayAdd)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256664"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1751 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayAddItem)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256665"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1752 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayInsertItem)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256666"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1753 · prototype

```
UObject::DECLARE_FUNCTION(execDynArrayRemoveItem)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256667"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1754 · prototype

```
UObject::DECLARE_FUNCTION(execDynArraySort)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256668"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1756 · prototype

```
UObject::DECLARE_FUNCTION(execBindDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256669"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1757 · prototype

```
UObject::DECLARE_FUNCTION(execCallMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256670"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1759 · prototype

```
UObject::DECLARE_FUNCTION(execLetValueOnPersistentFrame)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256671"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1761 · prototype

```
UObject::DECLARE_FUNCTION(execCallMathFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256672"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1763 · prototype

```
UObject::DECLARE_FUNCTION(execSwitchValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256673"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1765 · prototype

```
UObject::DECLARE_FUNCTION(execArrayGetByRef)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256674"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1767 · prototype

```
UObject::DECLARE_FUNCTION(execAutoRtfmTransact)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256675"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1768 · prototype

```
UObject::DECLARE_FUNCTION(execAutoRtfmStopTransact)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256676"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1769 · prototype

```
UObject::DECLARE_FUNCTION(execAutoRtfmAbortIfNot)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256677"></a>

## UObject::DECLARE_FUNCTION

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1770 · prototype

```
UObject::DECLARE_FUNCTION(execAutoRtfmAbort)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1256678"></a>

## UObject::ExecuteUbergraph

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1779 · prototype

```
void UObject::ExecuteUbergraph(int32 EntryPoint)
```

Явное объявление · строки 1779–1779

```
1779 Объявляет событие UObject::ExecuteUbergraph для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1256679"></a>

## UObject::CanCheckDefaultSubObjects

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1783 · prototype

```
bool UObject::CanCheckDefaultSubObjects(bool bForceCheck,bool & bResult) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244587)

Комментарий исходника

```
Checks it's ok to perform subobjects check at this time.
```

<a id="sym-1256680"></a>

## UObject::CheckDefaultSubobjectsInternal

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1790 · prototype

```
bool UObject::CheckDefaultSubobjectsInternal() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244589)

Комментарий исходника

```
Checks default sub-object assumptions.

@return true if the assumptions are met, false otherwise.
```

<a id="sym-1256681"></a>

## UObject::ProcessContextOpcode

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1793 · prototype

```
void UObject::ProcessContextOpcode(FFrame & Stack,RESULT_DECL,bool bCanFailSilent)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247734)

<a id="sym-1256682"></a>

## UObject::CreateEditorOnlyDefaultSubobjectImpl

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1802 · prototype

```
UObject * UObject::CreateEditorOnlyDefaultSubobjectImpl(FName SubobjectName,UClass * ReturnType,bool bTransient=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244508)

Комментарий исходника

```
Create a component or subobject only to be used with the editor.
@param	Outer						outer to construct the subobject in
@param	ReturnType					type of the new component
@param	SubobjectName				name of the new component
@param	bTransient					true if the component is being assigned to a transient property
```

<a id="sym-1256683"></a>

## UObject::ValidateGeneratedRepEnums

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1813 · function

```
void UObject::ValidateGeneratedRepEnums(const TArray<struct FRepRecord> & ClassReps) const
```

AST · строки 1813–1813

```
1813 Пустое тело функции.
```

<a id="sym-1256684"></a>

## UObject::ValidateGeneratedRepEnums

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1816 · function

```
void UObject::ValidateGeneratedRepEnums(const TArray<struct FRepRecord> & ClassReps) const
```

AST · строки 1816–1816

```
1816 Пустое тело функции.
```

<a id="sym-1256685"></a>

## UObject::SetNetPushIdDynamic

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1822 · function

```
void UObject::SetNetPushIdDynamic(const uint64 NewNetPushId)
```

AST · строки 1822–1827

```
1826 Вызывает checkf(false, TEXT("REPLICATED_BASE_CLASS macro is not implemented in %s. Something went very wrong."), *GetFullName())
```

<a id="sym-1256686"></a>

## UObject::GetNetPushIdDynamic

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1835 · function

```
uint64 UObject::GetNetPushIdDynamic() const
```

AST · строки 1835–1838

```
1837 Возвращает uint64(int64(INDEX_NONE))
```

<a id="sym-1256687"></a>

## FObjectNetPushIdHelper::SetNetPushIdDynamic

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1848 · function

```
void FObjectNetPushIdHelper::SetNetPushIdDynamic(UObject * Object,const uint64 NewNetPushId)
```

Передаёт управление Object->SetNetPushIdDynamic с аргументами NewNetPushId. Сам вызов записан как отдельная инструкция.

AST · строки 1848–1851

```
1850 Вызывает Object->SetNetPushIdDynamic(NewNetPushId)
```

<a id="sym-1256688"></a>

## FInternalUObjectBaseUtilityIsValidFlagsChecker::CheckObjectValidBasedOnItsFlags

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1856 · function

```
bool FInternalUObjectBaseUtilityIsValidFlagsChecker::CheckObjectValidBasedOnItsFlags(const UObject * Test)
```

AST · строки 1856–1862

```
1858 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(Test->InternalIndex);
1860 Вызывает checkSlow(ObjectItem->HasAnyFlags(EInternalObjectFlags::Garbage) == Test->HasAnyFlags(RF_MirroredGarbage))
1861 Возвращает !ObjectItem->HasAnyFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable)
```

<a id="sym-1256689"></a>

## FAppendToClassSchemaContext::FAppendToClassSchemaContext

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1869 · function

```
FAppendToClassSchemaContext::FAppendToClassSchemaContext(void * InHasher)
```

AST · строки 1869–1872

```
1870 Инициализирует — :Hasher(InHasher)
1871 Пустое тело функции.
```

<a id="sym-1256690"></a>

## FAppendToClassSchemaContext::Update

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1873 · prototype

```
void FAppendToClassSchemaContext::Update(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241590)

<a id="sym-1256691"></a>

## IsValid

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1886 · function

```
UE_FORCEINLINE_HINT bool IsValid(const UObject * Test)
```

AST · строки 1886–1889

```
1888 Возвращает Test && FInternalUObjectBaseUtilityIsValidFlagsChecker::CheckObjectValidBasedOnItsFlags(Test)
```

<a id="sym-1256692"></a>

## IsValidChecked

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1897 · function

```
bool IsValidChecked(const UObject * Test)
```

AST · строки 1897–1901

```
1899 Вызывает check(Test)
1900 Возвращает FInternalUObjectBaseUtilityIsValidFlagsChecker::CheckObjectValidBasedOnItsFlags(Test)
```

<a id="sym-1256693"></a>

## GetValid

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1910 · function

```
T * GetValid(T * Test)
```

AST · строки 1910–1914

```
1912 Операция — static_assert(std::is_base_of<UObject, T>::value, "GetValid can only work with UObject-derived classes");
1913 Возвращает IsValid(Test) ? Test : nullptr
```

<a id="sym-1256694"></a>

## GetValid

Source/Runtime/CoreUObject/Public/UObject/Object.h, строка 1923 · function

```
const T * GetValid(const T * Test)
```

AST · строки 1923–1927

```
1925 Операция — static_assert(std::is_base_of<UObject, T>::value, "GetValid can only work with UObject-derived classes");
1926 Возвращает IsValid(Test) ? Test : nullptr
```

<a id="sym-1256695"></a>

## UE::EditorOptional::ConditionalUpgradeObject

Source/Runtime/CoreUObject/Public/UObject/ObjectEditorOptionalSupport.h, строка 18 · prototype

```
void UE::EditorOptional::ConditionalUpgradeObject(FArchive & Ar,TNotNull<UObject * > SecondaryObject,const FGuid & VersionGuid,int Version)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244695)

<a id="sym-1256696"></a>

## UE::EditorOptional::UpgradeObject

Source/Runtime/CoreUObject/Public/UObject/ObjectEditorOptionalSupport.h, строка 20 · prototype

```
void UE::EditorOptional::UpgradeObject(FArchive & Ar,TNotNull<UObject * > SecondaryObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244696)

<a id="sym-1256697"></a>

## UE::EditorOptional::CreateEditorOptionalObject

Source/Runtime/CoreUObject/Public/UObject/ObjectEditorOptionalSupport.h, строка 22 · prototype

```
UObject * UE::EditorOptional::CreateEditorOptionalObject(TNotNull<UObject * > MainObject,TNotNull<const UClass * > EditorOptionalClass,const TCHAR * OverrideName=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244697)

<a id="sym-1256698"></a>

## UE::EditorOptional::CreateEditorOptionalObject

Source/Runtime/CoreUObject/Public/UObject/ObjectEditorOptionalSupport.h, строка 25 · function

```
EditorOptionalClass * UE::EditorOptional::CreateEditorOptionalObject(TNotNull<UObject * > MainObject)
```

AST · строки 25–29

```
28 Возвращает Cast<EditorOptionalClass>(CreateEditorOptionalObject(MainObject, EditorOptionalClass::StaticClass()))
```

<a id="sym-1256699"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 20 · prototype

```
ENUM_CLASS_FLAGS(EObjectFullNameFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1256700"></a>

## UE::GC::MarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 27 · prototype

```
void UE::GC::MarkAsReachable(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243210)

Комментарий исходника

```
Marks the object as Reachable if it's currently marked as MaybeUnreachable by incremental GC.
```

<a id="sym-1256701"></a>

## UE::CoreUObject::Private::GetPackage

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 32 · prototype

```
UPackage * UE::CoreUObject::Private::GetPackage(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244703)

<a id="sym-1256702"></a>

## UE::CoreUObject::Private::GetFullName

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 34 · prototype

```
FString UE::CoreUObject::Private::GetFullName(const UObject * Obj,const UObject * StopOuter=nullptr,EObjectFullNameFlags Flags=EObjectFullNameFlags::None)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244704)

<a id="sym-1256703"></a>

## UE::CoreUObject::Private::GetPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 38 · prototype

```
FString UE::CoreUObject::Private::GetPathName(const UObject * Obj,const UObject * StopOuter=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244702)

<a id="sym-1256704"></a>

## UE::CoreUObject::Private::GetClass

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 40 · prototype

```
UClass * UE::CoreUObject::Private::GetClass(UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244698)

<a id="sym-1256705"></a>

## UE::CoreUObject::Private::GetFName

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 41 · prototype

```
FName UE::CoreUObject::Private::GetFName(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244699)

<a id="sym-1256706"></a>

## UE::CoreUObject::Private::GetOuter

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 42 · prototype

```
UObject * UE::CoreUObject::Private::GetOuter(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244700)

<a id="sym-1256707"></a>

## UE::CoreUObject::Private::IsIn

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 43 · prototype

```
bool UE::CoreUObject::Private::IsIn(const UObject * Obj,const UObject * SomeOuter)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244701)

<a id="sym-1256708"></a>

## UE::CoreUObject::Private::HasAnyFlags

Source/Runtime/CoreUObject/Public/UObject/ObjectFwd.h, строка 45 · prototype

```
bool UE::CoreUObject::Private::HasAnyFlags(const UObject * Obj,int32 FlagsToCheck)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244705)

<a id="sym-1256709"></a>

## IsObjectHandleNull

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 57 · prototype

```
bool IsObjectHandleNull(FObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256734)

<a id="sym-1256710"></a>

## IsObjectHandleResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 58 · prototype

```
bool IsObjectHandleResolved(FObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256735)

<a id="sym-1256711"></a>

## IsObjectHandleTypeSafe

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 59 · prototype

```
bool IsObjectHandleTypeSafe(FObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256739)

<a id="sym-1256712"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::GetPointerOrRef

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 82 · function

```
UE_FORCEINLINE_HINT UPTRINT UE::CoreUObject::Private::FObjectHandlePrivate::GetPointerOrRef() const
```

AST · строки 82–85

```
84 Возвращает PointerOrRef
```

<a id="sym-1256713"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::operator bool

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 87 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::operator bool() const
```

Результат определяет оператор != для левого операнда PointerOrRef и правого операнда 0.

Границы Ctags · строки 87–90

```
89 Возвращает PointerOrRef != 0
```

<a id="sym-1256714"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::operator bool

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 92 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::operator bool() const
```

Результат определяет оператор != для левого операнда Pointer и правого операнда nullptr.

Границы Ctags · строки 92–95

```
94 Возвращает Pointer != nullptr
```

<a id="sym-1256715"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 100 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate()
```

AST · строки 100–103

```
101 Инициализирует — : Pointer(nullptr)
102 Пустое тело функции.
```

<a id="sym-1256716"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::~FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 104 · prototype

```
UE::CoreUObject::Private::FObjectHandlePrivate::~FObjectHandlePrivate()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256717"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 105 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate(const void * InPointer)
```

AST · строки 105–108

```
106 Инициализирует — : Pointer(InPointer)
107 Пустое тело функции.
```

<a id="sym-1256718"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 110 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate(UPTRINT Packed)
```

AST · строки 110–113

```
111 Инициализирует — : PointerOrRef(Packed)
112 Пустое тело функции.
```

<a id="sym-1256719"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 116 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate(UE::CodeGen::ConstInit::FCompiledInObjectPtr InCompiledInPtr)
```

AST · строки 116–119

```
117 Инициализирует — : CompiledInPtr(InCompiledInPtr)
118 Пустое тело функции.
```

<a id="sym-1256720"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 122 · function

```
UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate(const FObjectHandlePrivate & Other)
```

AST с фрагментами · строки 122–132

```
124 Операция — UE_IF_CONSTEVAL { Pointer = Other.Pointer
```

<a id="sym-1256721"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 133 · function

```
FObjectHandlePrivate & UE::CoreUObject::Private::FObjectHandlePrivate::operator =(const FObjectHandlePrivate & Other)
```

Границы Ctags с фрагментами · строки 133–144

```
135 Операция — UE_IF_CONSTEVAL { Pointer = Other.Pointer
```

<a id="sym-1256722"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 146 · prototype

```
UE::CoreUObject::Private::FObjectHandlePrivate::FObjectHandlePrivate(const FObjectHandlePrivate &)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256720)

<a id="sym-1256723"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 147 · prototype

```
FObjectHandlePrivate & UE::CoreUObject::Private::FObjectHandlePrivate::operator =(const FObjectHandlePrivate &)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256721)

<a id="sym-1256724"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 150 · prototype

```
bool UE::CoreUObject::Private::FObjectHandlePrivate::UEOpEquals(FObjectHandlePrivate Rhs) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1257.md#sym-1256740) · [вариант 2](symbols-1257.md#sym-1256742)

<a id="sym-1256725"></a>

## UE::CoreUObject::Private::UE_OPS_NAMESPACE_VISIBLE

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 154 · prototype

```
UE::CoreUObject::Private::UE_OPS_NAMESPACE_VISIBLE(FObjectHandlePrivate)
```

[Одноимённые определения макроса](macros.md#macro-1970)

Комментарий исходника

```
Allow generated operators to be accessible from comparisons in other namespaces.
```

<a id="sym-1256726"></a>

## UE::CoreUObject::Private::MakeObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 161 · prototype

```
FObjectRef UE::CoreUObject::Private::MakeObjectRef(FPackedObjectRef Handle)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244736)

Комментарий исходника

```
Creates and ObjectRef from a packed object ref
```

<a id="sym-1256727"></a>

## UE::CoreUObject::Private::MakeObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 302 · prototype

```
FObjectHandle UE::CoreUObject::Private::MakeObjectHandle(UObject * Object)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256746)

Комментарий исходника

```
Makes a resolved FObjectHandle from an UObject.
```

<a id="sym-1256728"></a>

## UE::CoreUObject::Private::ResolveObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 305 · prototype

```
UObject * UE::CoreUObject::Private::ResolveObjectHandle(FObjectHandle & Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256748)

Комментарий исходника

```
Returns the UObject from Handle and the handle is updated cache the resolved UObject
```

<a id="sym-1256729"></a>

## UE::CoreUObject::Private::ResolveObjectHandleClass

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 308 · prototype

```
UClass * UE::CoreUObject::Private::ResolveObjectHandleClass(FObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256750)

Комментарий исходника

```
Returns the UClass for UObject store in Handle. Handle is not resolved
```

<a id="sym-1256730"></a>

## UE::CoreUObject::Private::ResolveObjectHandleNoRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 313 · prototype

```
UObject * UE::CoreUObject::Private::ResolveObjectHandleNoRead(FObjectHandle & Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256751)

Комментарий исходника

```
Returns the UObject from Handle and the handle is updated cache the resolved UObject.
Does not cause ObjectHandleTracking to fire a read event
```

<a id="sym-1256731"></a>

## UE::CoreUObject::Private::ResolveObjectHandleNoReadNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 316 · prototype

```
UObject * UE::CoreUObject::Private::ResolveObjectHandleNoReadNoCheck(FObjectHandle & Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256753)

Комментарий исходника

```
Resolves an ObjectHandle without checking if already resolved. Invalid to call for resolved handles
```

<a id="sym-1256732"></a>

## UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 319 · prototype

```
UObject * UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(FObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256754)

Комментарий исходника

```
Read the handle as a pointer without checking if it is resolved. Invalid to call for unresolved handles.
```

<a id="sym-1256733"></a>

## UE::CoreUObject::Private::MakeCompiledInObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 328 · prototype

```
FObjectHandle UE::CoreUObject::Private::MakeCompiledInObjectHandle(void * Ptr,UE::CodeGen::ConstInit::FCompiledInObjectPtr CompiledInPtr)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256747)

Комментарий исходника

```
Makes an object handle from generated parameters from UHT.
If Ptr is non-null, makes a direct object ptr that can be linked by the linker.
Otherwise if CompiledInPtr is an encoded reference, makes an encoded pointer that can be linked at runtime.
Otherwise, makes a null handle.
```

<a id="sym-1256734"></a>

## IsObjectHandleNull

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 335 · function

```
bool IsObjectHandleNull(FObjectHandle Handle)
```

AST · строки 335–344

```
337 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
338   Возвращает !Handle.PointerOrRef
339   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
340     Возвращает !Handle.Payload
341     Ветка препроцессора — #else
342       Возвращает !Handle
```

<a id="sym-1256735"></a>

## IsObjectHandleResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 350 · function

```
bool IsObjectHandleResolved(FObjectHandle Handle)
```

AST · строки 350–369

```
352 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
353   Возвращает !(Handle.PointerOrRef & 1)
354   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
355     Если (Handle.ExtractHandleType() == UE::CoreUObject::Private::ERemoteObjectHandleType::ObjectPointer)
357       Если (IsObjectHandleNull(Handle))
359         Возвращает true
362       Возвращает UE::RemoteObject::Handle::GetResidence(ReadObjectHandlePointerNoCheck(Handle)) == EResidence::Local
365     Возвращает false
366     Ветка препроцессора — #else
367       Возвращает true
```

<a id="sym-1256736"></a>

## IsObjectHandleResolved_ForGC

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 375 · function

```
bool IsObjectHandleResolved_ForGC(FObjectHandle Handle)
```

AST · строки 375–383

```
377 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
379   Возвращает (Handle.ExtractHandleType() == UE::CoreUObject::Private::ERemoteObjectHandleType::ObjectPointer)
380   Ветка препроцессора — #else
381     Возвращает IsObjectHandleResolved(Handle)
```

<a id="sym-1256737"></a>

## IsObjectHandleRemote

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 390 · function

```
bool IsObjectHandleRemote(FObjectHandle Handle)
```

AST с фрагментами · строки 390–412

```
392 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
393   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Handle.ExtractHandleType() == UE::CoreUObject::Private::ERemoteObjectHandleType::ObjectPointer)
396   Если (!IsObjectHandleNull(Handle))
398     Возвращает UE::RemoteObject::Handle::IsRemote(ReadObjectHandlePointerNoCheck(Handle))
401   Объявляет — else if (Handle.ExtractHandleType() == UE::CoreUObject::Private::ERemoteObjectHandleType::StubPointer)
403   Возвращает UE::RemoteObject::Handle::IsRemote(Handle.ExtractStubPointer())
405   Объявляет — else if (Handle.ExtractHandleType() == UE::CoreUObject::Private::ERemoteObjectHandleType::RemoteId)
407   Возвращает UE::RemoteObject::Handle::IsRemote(Handle.ExtractRemoteId())
409   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
411 Возвращает false
```

<a id="sym-1256738"></a>

## GetObjectHandleResidence

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 418 · function

```
EResidence GetObjectHandleResidence(FObjectHandle Handle)
```

AST · строки 418–437

```
420 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
421   Объявляет — using namespace UE::CoreUObject::Private;
423   Выбор ветви — switch (Handle.ExtractHandleType())
425     Ветка ERemoteObjectHandleType::ObjectPointer
426       Возвращает UE::RemoteObject::Handle::GetResidence(Handle.ExtractObjectPointer())
427     Ветка ERemoteObjectHandleType::StubPointer
428       Возвращает UE::RemoteObject::Handle::GetResidence(Handle.ExtractStubPointer())
429     Ветка ERemoteObjectHandleType::RemoteId
430       Возвращает UE::RemoteObject::Handle::GetResidence(Handle.ToStub())
431     Ветка default
432       Вызывает checkf(false, TEXT("Unexpected remote object handle type"))
433       Выходит из ближайшего цикла или switch — break;
436 Возвращает EResidence::Local
```

<a id="sym-1256739"></a>

## IsObjectHandleTypeSafe

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 442 · function

```
bool IsObjectHandleTypeSafe(FObjectHandle Handle)
```

AST · строки 442–451

```
444 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE && UE_WITH_OBJECT_HANDLE_TYPE_SAFETY
445   Возвращает !((Handle.PointerOrRef & 3) == 3)
446   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
447     Возвращает true
448     Ветка препроцессора — #else
449       Возвращает true
```

<a id="sym-1256740"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 455 · function

```
bool UE::CoreUObject::Private::FObjectHandlePrivate::UEOpEquals(FObjectHandlePrivate RHS) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
```

Границы Ctags · строки 455–505

```
457 Объявляет — using namespace UE::CoreUObject::Private;
459 Объявляет — bool LhsResolved = IsObjectHandleResolved(*this);
460 Объявляет — bool RhsResolved = IsObjectHandleResolved(RHS);
463 Если (LhsResolved == RhsResolved)
465   Возвращает PointerOrRef == RHS.PointerOrRef
469 Если (LhsResolved)
472   Объявляет — const UObject* Obj = ReadObjectHandlePointerNoCheck(*this);
473   Если (!Obj)
475     Возвращает false
479   Объявляет — FPackedObjectRef PackedLhs = FindExistingPackedObjectRef(Obj);
480   Если (PackedLhs.EncodedRef == 0)
482     Возвращает false
484   Возвращает PackedLhs.EncodedRef == RHS.PointerOrRef
487 Иначе
490   Объявляет — const UObject* Obj = ReadObjectHandlePointerNoCheck(RHS);
491   Если (!Obj)
493     Возвращает false
497   Объявляет — FPackedObjectRef PackedRhs = FindExistingPackedObjectRef(Obj);
498   Если (PackedRhs.EncodedRef == 0)
500     Возвращает false
502   Возвращает PackedRhs.EncodedRef == PointerOrRef
```

<a id="sym-1256741"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 507 · function

```
uint32 GetTypeHash(UE::CoreUObject::Private::FObjectHandlePrivate Handle)
```

AST · строки 507–528

```
509 Объявляет — using namespace UE::CoreUObject::Private;
511 Если (Handle.PointerOrRef == 0)
513   Возвращает 0
516 Если (IsObjectHandleResolved(Handle))
518   Объявляет — const UObject* Obj = ReadObjectHandlePointerNoCheck(Handle);
520   Объявляет — FPackedObjectRef PackedObjectRef = FindExistingPackedObjectRef(Obj);
521   Если (PackedObjectRef.EncodedRef == 0)
523     Возвращает GetTypeHash(Obj)
525   Возвращает GetTypeHash(PackedObjectRef.EncodedRef)
527 Возвращает GetTypeHash(Handle.GetPointerOrRef())
```

<a id="sym-1256742"></a>

## UE::CoreUObject::Private::FObjectHandlePrivate::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 530 · function

```
bool UE::CoreUObject::Private::FObjectHandlePrivate::UEOpEquals(FObjectHandlePrivate RHS) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE → #elif UE_WITH_CONSTINIT_UOBJECT && !IS_MONOLITHIC
```

Результат определяет оператор == для левого операнда Pointer и правого операнда RHS.Pointer.

Границы Ctags · строки 530–533

```
532 Возвращает Pointer == RHS.Pointer
```

<a id="sym-1256743"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 535 · function

```
uint32 GetTypeHash(UE::CoreUObject::Private::FObjectHandlePrivate Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.Pointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает GetTypeHash(Handle.Pointer)
```

<a id="sym-1256744"></a>

## GetRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 541 · function

```
FRemoteObjectId GetRemoteObjectId(UE::CoreUObject::Private::FRemoteObjectHandlePrivate Handle)
```

AST · строки 541–546

```
543 Объявляет — using namespace UE::CoreUObject::Private;
544 Объявляет — using namespace UE::RemoteObject::Handle;
545 Возвращает Handle.GetRemoteId()
```

<a id="sym-1256745"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 551 · function

```
uint32 GetTypeHash(UE::CoreUObject::Private::FRemoteObjectHandlePrivate Handle)
```

AST · строки 551–554

```
553 Возвращает GetTypeHash(GetRemoteObjectId(Handle))
```

<a id="sym-1256746"></a>

## UE::CoreUObject::Private::MakeObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 562 · function

```
FObjectHandle UE::CoreUObject::Private::MakeObjectHandle(UObject * Object)
```

AST с фрагментами · строки 562–572

```
564 Операция — UE_IF_CONSTEVAL { return FObjectHandle(Object)
```

<a id="sym-1256747"></a>

## UE::CoreUObject::Private::MakeCompiledInObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 586 · function

```
FObjectHandle UE::CoreUObject::Private::MakeCompiledInObjectHandle(void * Ptr,UE::CodeGen::ConstInit::FCompiledInObjectPtr CompiledInPtr)
```

AST · строки 586–600

```
588 Если (Ptr)
590   Возвращает FObjectHandle(Ptr)
592 Иначе
592   Если (!CompiledInPtr.IsUnset())
594     Возвращает FObjectHandle(CompiledInPtr)
596   Иначе
598     Возвращает FObjectHandle(nullptr)
```

<a id="sym-1256748"></a>

## UE::CoreUObject::Private::ResolveObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 603 · function

```
UObject * UE::CoreUObject::Private::ResolveObjectHandle(FObjectHandle & Handle)
```

AST · строки 603–615

```
605 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
606   Объявляет — UObject* ResolvedObject = ResolveObjectHandleNoRead(Handle);
607   Вызывает UE::CoreUObject::Private::OnHandleRead(ResolvedObject)
608   Возвращает ResolvedObject
609   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
610     Объявляет — UObject* ResolvedObject = ResolveObjectHandleNoRead(Handle);
611     Возвращает ResolvedObject
612     Ветка препроцессора — #else
613       Возвращает ReadObjectHandlePointerNoCheck(Handle)
```

<a id="sym-1256749"></a>

## UE::CoreUObject::Private::ReadObjectHandlePackedObjectRefNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 618 · function

```
FPackedObjectRef UE::CoreUObject::Private::ReadObjectHandlePackedObjectRefNoCheck(FObjectHandle Handle)
```

AST · строки 618–621

```
620 Возвращает FPackedObjectRef{ Handle.PointerOrRef }
```

<a id="sym-1256750"></a>

## UE::CoreUObject::Private::ResolveObjectHandleClass

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 624 · function

```
UClass * UE::CoreUObject::Private::ResolveObjectHandleClass(FObjectHandle Handle)
```

AST · строки 624–662

```
626 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
627   Если (IsObjectHandleResolved(Handle))
629     Объявляет — UObject* Obj = ReadObjectHandlePointerNoCheck(Handle);
630     Возвращает Obj != nullptr ? UE::CoreUObject::Private::GetClass(Obj) : nullptr
632   Иначе
635     Объявляет — FPackedObjectRef PackedObjectRef = ReadObjectHandlePackedObjectRefNoCheck(Handle);
636     Объявляет — FObjectRef ObjectRef = MakeObjectRef(PackedObjectRef);
637     Возвращает ObjectRef.ResolveObjectRefClass()
639   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
640     Объявляет — UObject* Obj = nullptr;
641     Если (IsObjectHandleResolved_ForGC(Handle))
643       Записывает в Obj значение ReadObjectHandlePointerNoCheck(Handle)
645     Иначе
647       Объявляет — const UE::RemoteObject::Handle::FRemoteObjectStub* Stub = Handle.ToStub();
648       Если (UClass* Class = Stub->Class.GetClass())
650         Возвращает Class
652       Иначе
654         Записывает в Obj значение ResolveObjectHandle(Handle)
657     Возвращает Obj != nullptr ? UE::CoreUObject::Private::GetClass(Obj) : nullptr
658     Ветка препроцессора — #else
659       Объявляет — UObject* Obj = ReadObjectHandlePointerNoCheck(Handle);
660       Возвращает Obj != nullptr ? UE::CoreUObject::Private::GetClass(Obj) : nullptr
```

<a id="sym-1256751"></a>

## UE::CoreUObject::Private::ResolveObjectHandleNoRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 664 · function

```
UObject * UE::CoreUObject::Private::ResolveObjectHandleNoRead(FObjectHandle & Handle)
```

AST с фрагментами · строки 664–717

```
666 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
667   Объявляет — FObjectHandle LocalHandle = Handle;
668   Если (IsObjectHandleResolved(LocalHandle))
670     Объявляет — UObject* ResolvedObject = ReadObjectHandlePointerNoCheck(LocalHandle);
671     Возвращает ResolvedObject
673   Иначе
675     Объявляет — FPackedObjectRef PackedObjectRef = ReadObjectHandlePackedObjectRefNoCheck(LocalHandle);
676     Объявляет — FObjectRef ObjectRef = MakeObjectRef(PackedObjectRef);
677     Объявляет — UObject* ResolvedObject = ObjectRef.Resolve();
678     Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TYPE_SAFETY
679       Если (IsObjectHandleTypeSafe(LocalHandle))
679         Операция — 
682     Записывает в Handle значение MakeObjectHandle(ResolvedObject)
684     Возвращает ResolvedObject
686   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
687     Объявляет — FObjectHandle LocalHandle = Handle;
688     Объявляет — UObject* ResolvedObject = nullptr;
689     Если (LocalHandle.ExtractHandleType() == ERemoteObjectHandleType::RemoteId)
691       Записывает в ResolvedObject значение UE::RemoteObject::Handle::ResolveObject(LocalHandle.ToStub())
693     Иначе
693       Если (LocalHandle.ExtractHandleType() == ERemoteObjectHandleType::StubPointer)
695         Записывает в ResolvedObject значение UE::RemoteObject::Handle::ResolveObject(LocalHandle.ExtractStubPointer())
697       Иначе
697         Если (LocalHandle.ExtractHandleType() == ERemoteObjectHandleType::ObjectPointer)
699           Записывает в ResolvedObject значение const_cast<UObject*>(LocalHandle.ExtractObjectPointer())
700           Если (ResolvedObject != nullptr && UE::RemoteObject::Handle::GetResidence(ResolvedObject) != EResidence::Local)
702             Записывает в ResolvedObject значение UE::RemoteObject::Handle::ResolveObject(ResolvedObject)
708     Если (!RemoteObject::IsPointerOnRemoteHeap(&Handle))
710       Записывает в Handle значение MakeObjectHandle(ResolvedObject)
712     Вызывает UE::RemoteObject::Handle::TouchResidentObject(ResolvedObject)
713     Возвращает ResolvedObject
714     Ветка препроцессора — #else
715       Возвращает ReadObjectHandlePointerNoCheck(Handle)
```

<a id="sym-1256752"></a>

## UE::CoreUObject::Private::NoResolveObjectHandleNoRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 720 · function

```
UObject * UE::CoreUObject::Private::NoResolveObjectHandleNoRead(const FObjectHandle & Handle)
```

AST · строки 720–732

```
722 Объявляет — FObjectHandle LocalHandle = Handle;
723 Если (IsObjectHandleResolved_ForGC(LocalHandle))
725   Объявляет — UObject* ResolvedObject = ReadObjectHandlePointerNoCheck(LocalHandle);
726   Возвращает ResolvedObject
728 Иначе
730   Возвращает nullptr
```

<a id="sym-1256753"></a>

## UE::CoreUObject::Private::ResolveObjectHandleNoReadNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 734 · function

```
UObject * UE::CoreUObject::Private::ResolveObjectHandleNoReadNoCheck(FObjectHandle & Handle)
```

AST с фрагментами · строки 734–767

```
736 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
737   Объявляет — FObjectHandle LocalHandle = Handle;
738   Объявляет — FPackedObjectRef PackedObjectRef = ReadObjectHandlePackedObjectRefNoCheck(LocalHandle);
739   Объявляет — FObjectRef ObjectRef = MakeObjectRef(PackedObjectRef);
740   Объявляет — UObject* ResolvedObject = ObjectRef.Resolve();
741   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TYPE_SAFETY
742     Если (IsObjectHandleTypeSafe(LocalHandle))
742       Операция — 
745   Записывает в LocalHandle значение MakeObjectHandle(ResolvedObject)
746   Записывает в Handle значение LocalHandle
748   Возвращает ResolvedObject
749   Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
750     Объявляет — FObjectHandle LocalHandle = Handle;
752     Объявляет — UObject* ResolvedObject = nullptr;
753     Если (IsObjectHandleResolved_ForGC(LocalHandle))
755       Записывает в ResolvedObject значение UE::RemoteObject::Handle::ResolveObject(ReadObjectHandlePointerNoCheck(LocalHandle))
757     Иначе
759       Записывает в ResolvedObject значение UE::RemoteObject::Handle::ResolveObject(LocalHandle.ToStub())
761     Записывает в LocalHandle значение MakeObjectHandle(ResolvedObject)
762     Записывает в Handle значение LocalHandle
763     Возвращает ResolvedObject
764     Ветка препроцессора — #else
765       Возвращает ReadObjectHandlePointerNoCheck(Handle)
```

<a id="sym-1256754"></a>

## UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 769 · function

```
UObject * UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(FObjectHandle Handle)
```

AST · строки 769–780

```
771 Ветка препроцессора — #if UE_OBJECT_HANDLE_IS_OBJECT_PTR
772   Возвращает Handle
773   Ветка препроцессора — #elif UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
774     Возвращает reinterpret_cast<UObject*>(Handle.GetPointerOrRef())
775     Ветка препроцессора — #elif UE_WITH_REMOTE_OBJECT_HANDLE
776       Возвращает const_cast<UObject*>(Handle.ExtractObjectPointer())
777       Ветка препроцессора — #else
778         Возвращает const_cast<UObject*>(reinterpret_cast<const UObject*>(Handle.Pointer))
```

<a id="sym-1256755"></a>

## UE::CoreUObject::Private::InitObjectHandles

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 830 · prototype

```
void UE::CoreUObject::Private::InitObjectHandles(int32 Size)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244722)

Комментарий исходника

```
forward declarations
```

<a id="sym-1256756"></a>

## UE::CoreUObject::Private::FreeObjectHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 831 · prototype

```
void UE::CoreUObject::Private::FreeObjectHandle(const UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244733)

<a id="sym-1256757"></a>

## UE::CoreUObject::Private::UpdateRenamedObject

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 832 · prototype

```
void UE::CoreUObject::Private::UpdateRenamedObject(const UObject * Obj,FName NewName,UObject * NewOuter)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244734)

<a id="sym-1256758"></a>

## UE::CoreUObject::Private::MakePackedObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectHandle.h, строка 833 · prototype

```
UE::CoreUObject::Private::FPackedObjectRef UE::CoreUObject::Private::MakePackedObjectRef(const UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244737)

<a id="sym-1256759"></a>

## UE::CoreUObject::FObjectHandleTrackingCallbackId::IsValid

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 61 · function

```
bool UE::CoreUObject::FObjectHandleTrackingCallbackId::IsValid()
```

Результат определяет оператор != для левого операнда Id и правого операнда -1.

AST · строки 61–61

```
61 Возвращает Id != -1
```

<a id="sym-1256760"></a>

## UE::CoreUObject::AddObjectHandleReadCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 70 · prototype

```
FObjectHandleTrackingCallbackId UE::CoreUObject::AddObjectHandleReadCallback(FObjectHandleReadFunc Delegate)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244766)

Комментарий исходника

```
Installs a new callback for notifications that an object value has been read from a handle.

@param Function		The new handle read callback to install.
@return				The handle so that you can remove the callback at a later date.
```

<a id="sym-1256761"></a>

## UE::CoreUObject::RemoveObjectHandleReadCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 71 · prototype

```
void UE::CoreUObject::RemoveObjectHandleReadCallback(FObjectHandleTrackingCallbackId DelegateHandle)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244767)

<a id="sym-1256762"></a>

## UE::CoreUObject::AddObjectHandleClassResolvedCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 79 · prototype

```
FObjectHandleTrackingCallbackId UE::CoreUObject::AddObjectHandleClassResolvedCallback(FObjectHandleClassResolvedFunc Callback)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244768)

Комментарий исходника

```
Installs a new callback for notifications that a class has been resolved from an object handle or object reference.

@param Function		The new class resolved callback to install.
@return				The handle so that you can remove the callback at a later date.
```

<a id="sym-1256763"></a>

## UE::CoreUObject::RemoveObjectHandleClassResolvedCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 80 · prototype

```
void UE::CoreUObject::RemoveObjectHandleClassResolvedCallback(FObjectHandleTrackingCallbackId DelegateHandle)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244769)

<a id="sym-1256764"></a>

## UE::CoreUObject::AddObjectHandleReferenceResolvedCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 88 · prototype

```
FObjectHandleTrackingCallbackId UE::CoreUObject::AddObjectHandleReferenceResolvedCallback(FObjectHandleReferenceResolvedFunc Callback)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244770)

Комментарий исходника

```
Installs a new callback for notifications that an object has been resolved from an object handle or object reference.

@param Function		The new object resolved callback to install.
@return				The handle so that you can remove the callback at a later date.
```

<a id="sym-1256765"></a>

## UE::CoreUObject::RemoveObjectHandleReferenceResolvedCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 89 · prototype

```
void UE::CoreUObject::RemoveObjectHandleReferenceResolvedCallback(FObjectHandleTrackingCallbackId DelegateHandle)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244771)

<a id="sym-1256766"></a>

## UE::CoreUObject::AddObjectHandleReferenceLoadedCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 97 · prototype

```
FObjectHandleTrackingCallbackId UE::CoreUObject::AddObjectHandleReferenceLoadedCallback(FObjectHandleReferenceLoadedFunc Callback)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244772)

Комментарий исходника

```
Installs a new callback for notifications that an object has been loaded from an object handle or object reference.

@param Function		The new object resolved callback to install.
@return				The handle so that you can remove the callback at a later date.
```

<a id="sym-1256767"></a>

## UE::CoreUObject::RemoveObjectHandleReferenceLoadedCallback

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 98 · prototype

```
void UE::CoreUObject::RemoveObjectHandleReferenceLoadedCallback(FObjectHandleTrackingCallbackId DelegateHandle)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244773)

<a id="sym-1256768"></a>

## UE::CoreUObject::Private::OnHandleReadInternal

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 107 · prototype

```
void UE::CoreUObject::Private::OnHandleReadInternal(TArrayView<const UObject * const> Objects)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244761)

<a id="sym-1256769"></a>

## UE::CoreUObject::Private::OnHandleReadInternal

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 108 · prototype

```
void UE::CoreUObject::Private::OnHandleReadInternal(const UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244762)

<a id="sym-1256770"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 109 · function

```
void UE::CoreUObject::Private::OnHandleRead(TArrayView<const UObject * const> Objects)
```

AST · строки 109–115

```
111 Если (HandleReadCallbackQuantity.load(std::memory_order_relaxed) > 0)
113   Вызывает OnHandleReadInternal(Objects)
```

<a id="sym-1256771"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 116 · function

```
void UE::CoreUObject::Private::OnHandleRead(const UObject * Object)
```

AST · строки 116–122

```
118 Если (HandleReadCallbackQuantity.load(std::memory_order_relaxed) > 0)
120   Вызывает OnHandleReadInternal(Object)
```

<a id="sym-1256772"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 123 · prototype

```
void UE::CoreUObject::Private::OnClassReferenceResolved(const FObjectRef & ObjectRef,UPackage * ClassPackage,UClass * Class)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244763)

<a id="sym-1256773"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 124 · prototype

```
void UE::CoreUObject::Private::OnReferenceResolved(const FObjectRef & ObjectRef,UPackage * ObjectPackage,UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244764)

<a id="sym-1256774"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 125 · prototype

```
void UE::CoreUObject::Private::OnReferenceLoaded(const FObjectRef & ObjectRef,UPackage * ObjectPackage,UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244765)

<a id="sym-1256775"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 131 · function

```
void UE::CoreUObject::Private::OnHandleRead(const UObject * Object)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1256776"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 132 · function

```
void UE::CoreUObject::Private::OnHandleRead(TArrayView<const UObject * const> Objects)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1256777"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 133 · function

```
void UE::CoreUObject::Private::OnClassReferenceResolved(const FObjectRef & ObjectRef,UPackage * Package,UClass * Class)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1256778"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 134 · function

```
void UE::CoreUObject::Private::OnReferenceResolved(const FObjectRef & ObjectRef,UPackage * Package,UClass * Class)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1256779"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Public/UObject/ObjectHandleTracking.h, строка 135 · function

```
void UE::CoreUObject::Private::OnReferenceLoaded(const FObjectRef & ObjectRef,UPackage * Package,UObject * Object)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1256780"></a>

## UE::CoreUObject::Private::MakeObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 14 · prototype

```
FObjectKey UE::CoreUObject::Private::MakeObjectKey(int32 ObjectIndex,int32 ObjectSerialNumber)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244789)

<a id="sym-1256781"></a>

## FObjectKey::FObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 22 · function

```
FObjectKey::FObjectKey()
```

AST · строки 22–26

```
23 Инициализирует — : ObjectIndex(UE::Core::Private::InvalidWeakObjectIndex) , ObjectSerialNumber(0)
25 Пустое тело функции.
```

<a id="sym-1256782"></a>

## FObjectKey::FObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 29 · function

```
FObjectKey::FObjectKey(const UObject * Object)
```

AST · строки 29–42

```
30 Инициализирует — : ObjectIndex(UE::Core::Private::InvalidWeakObjectIndex) , ObjectSerialNumber(0)
33 Если (Object)
35   Объявляет — FWeakObjectPtr Weak(Object);
36   Записывает в ObjectIndex значение Weak.ObjectIndex
37   Записывает в ObjectSerialNumber значение Weak.ObjectSerialNumber
38   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
39     Записывает в RemoteId значение Weak.ObjectRemoteId
```

<a id="sym-1256783"></a>

## FObjectKey::FObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 47 · function

```
UE_FORCEINLINE_HINT FObjectKey::FObjectKey(U Object)
```

AST · строки 47–50

```
49 Пустое тело функции.
```

<a id="sym-1256784"></a>

## FObjectKey::operator ==

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 53 · function

```
bool FObjectKey::operator ==(const FObjectKey & Other) const
```

AST · строки 53–60

```
55 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
56   Возвращает RemoteId == Other.RemoteId
57   Ветка препроцессора — #else
58     Возвращает ObjectIndex == Other.ObjectIndex && ObjectSerialNumber == Other.ObjectSerialNumber
```

<a id="sym-1256785"></a>

## FObjectKey::operator !=

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 63 · function

```
bool FObjectKey::operator !=(const FObjectKey & Other) const
```

AST · строки 63–70

```
65 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
66   Возвращает RemoteId != Other.RemoteId
67   Ветка препроцессора — #else
68     Возвращает ObjectIndex != Other.ObjectIndex || ObjectSerialNumber != Other.ObjectSerialNumber
```

<a id="sym-1256786"></a>

## FObjectKey::operator <

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 73 · function

```
bool FObjectKey::operator <(const FObjectKey & Other) const
```

AST · строки 73–80

```
75 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
76   Возвращает RemoteId < Other.RemoteId
77   Ветка препроцессора — #else
78     Возвращает ObjectIndex < Other.ObjectIndex || (ObjectIndex == Other.ObjectIndex && ObjectSerialNumber < Other.ObjectSerialNumber)
```

<a id="sym-1256787"></a>

## FObjectKey::operator <=

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 83 · function

```
bool FObjectKey::operator <=(const FObjectKey & Other) const
```

AST · строки 83–90

```
85 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
86   Возвращает RemoteId <= Other.RemoteId
87   Ветка препроцессора — #else
88     Возвращает ObjectIndex <= Other.ObjectIndex || (ObjectIndex == Other.ObjectIndex && ObjectSerialNumber <= Other.ObjectSerialNumber)
```

<a id="sym-1256788"></a>

## FObjectKey::operator >

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 93 · function

```
bool FObjectKey::operator >(const FObjectKey & Other) const
```

AST · строки 93–100

```
95 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
96   Возвращает RemoteId > Other.RemoteId
97   Ветка препроцессора — #else
98     Возвращает ObjectIndex > Other.ObjectIndex || (ObjectIndex == Other.ObjectIndex && ObjectSerialNumber > Other.ObjectSerialNumber)
```

<a id="sym-1256789"></a>

## FObjectKey::operator >=

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 103 · function

```
bool FObjectKey::operator >=(const FObjectKey & Other) const
```

AST · строки 103–110

```
105 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
106   Возвращает RemoteId >= Other.RemoteId
107   Ветка препроцессора — #else
108     Возвращает ObjectIndex > Other.ObjectIndex || (ObjectIndex == Other.ObjectIndex && ObjectSerialNumber >= Other.ObjectSerialNumber)
```

<a id="sym-1256790"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 112 · function

```
FArchive & operator <<(FArchive & Ar,FObjectKey & Key)
```

Границы Ctags с фрагментами · строки 112–120

```
114 Вызывает check(!Ar.IsPersistent())
115 Возвращает Ar << Key.ObjectIndex << Key.ObjectSerialNumber
116 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
117   Фрагмент с неоднозначным синтаксисом — << Key.RemoteId
119 Операция — ;
```

<a id="sym-1256791"></a>

## FObjectKey::ResolveObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 126 · function

```
UObject * FObjectKey::ResolveObjectPtr() const
```

AST · строки 126–135

```
128 Объявляет — FWeakObjectPtr WeakPtr;
129 Записывает в WeakPtr.ObjectIndex значение ObjectIndex
130 Записывает в WeakPtr.ObjectSerialNumber значение ObjectSerialNumber
131 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
132   Записывает в WeakPtr.ObjectRemoteId значение RemoteId
134 Возвращает WeakPtr.Get()
```

<a id="sym-1256792"></a>

## FObjectKey::ResolveObjectPtrEvenIfGarbage

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 141 · function

```
UObject * FObjectKey::ResolveObjectPtrEvenIfGarbage() const
```

AST · строки 141–151

```
143 Объявляет — FWeakObjectPtr WeakPtr;
144 Записывает в WeakPtr.ObjectIndex значение ObjectIndex
145 Записывает в WeakPtr.ObjectSerialNumber значение ObjectSerialNumber
146 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
147   Записывает в WeakPtr.ObjectRemoteId значение RemoteId
149 Объявляет — constexpr bool bEvenIfGarbage = true;
150 Возвращает WeakPtr.Get(bEvenIfGarbage)
```

<a id="sym-1256793"></a>

## FObjectKey::ResolveObjectPtrEvenIfUnreachable

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 157 · function

```
UObject * FObjectKey::ResolveObjectPtrEvenIfUnreachable() const
```

AST · строки 157–166

```
159 Объявляет — FWeakObjectPtr WeakPtr;
160 Записывает в WeakPtr.ObjectIndex значение ObjectIndex
161 Записывает в WeakPtr.ObjectSerialNumber значение ObjectSerialNumber
162 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
163   Записывает в WeakPtr.ObjectRemoteId значение RemoteId
165 Возвращает WeakPtr.GetEvenIfUnreachable()
```

<a id="sym-1256794"></a>

## FObjectKey::GetWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 172 · function

```
FWeakObjectPtr FObjectKey::GetWeakObjectPtr() const
```

AST · строки 172–181

```
174 Объявляет — FWeakObjectPtr WeakPtr;
175 Записывает в WeakPtr.ObjectIndex значение ObjectIndex
176 Записывает в WeakPtr.ObjectSerialNumber значение ObjectSerialNumber
177 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
178   Записывает в WeakPtr.ObjectRemoteId значение RemoteId
180 Возвращает WeakPtr
```

<a id="sym-1256795"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 184 · function

```
uint32 GetTypeHash(const FObjectKey & Key)
```

AST · строки 184–191

```
186 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
187   Возвращает GetTypeHash(Key.RemoteId)
188   Ветка препроцессора — #else
189     Возвращает HashCombine(Key.ObjectIndex, Key.ObjectSerialNumber)
```

<a id="sym-1256796"></a>

## FObjectKey::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 195 · function

```
FRemoteObjectId FObjectKey::GetRemoteId() const
```

AST · строки 195–198

```
197 Возвращает RemoteId
```

<a id="sym-1256797"></a>

## FObjectKey::FObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 203 · function

```
FObjectKey::FObjectKey(int32 Index,int32 Serial)
```

AST · строки 203–207

```
204 Инициализирует — : ObjectIndex(Index) , ObjectSerialNumber(Serial)
206 Пустое тело функции.
```

<a id="sym-1256798"></a>

## TObjectKey::TObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 227 · prototype

```
UE_FORCEINLINE_HINT TObjectKey::TObjectKey()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256799"></a>

## TObjectKey::TObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 234 · function

```
UE_FORCEINLINE_HINT TObjectKey::TObjectKey(U Object)
```

Границы Ctags · строки 234–237

```
236 Пустое тело функции.
```

<a id="sym-1256800"></a>

## TObjectKey::operator ==

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 240 · function

```
UE_FORCEINLINE_HINT bool TObjectKey::operator ==(const TObjectKey & Other) const
```

Результат определяет оператор == для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 240–243

```
242 Возвращает ObjectKey == Other.ObjectKey
```

<a id="sym-1256801"></a>

## TObjectKey::operator !=

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 246 · function

```
UE_FORCEINLINE_HINT bool TObjectKey::operator !=(const TObjectKey & Other) const
```

Результат определяет оператор != для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 246–249

```
248 Возвращает ObjectKey != Other.ObjectKey
```

<a id="sym-1256802"></a>

## TObjectKey::operator <

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 252 · function

```
UE_FORCEINLINE_HINT bool TObjectKey::operator <(const TObjectKey & Other) const
```

Результат определяет оператор < для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 252–255

```
254 Возвращает ObjectKey < Other.ObjectKey
```

<a id="sym-1256803"></a>

## TObjectKey::operator <=

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 258 · function

```
UE_FORCEINLINE_HINT bool TObjectKey::operator <=(const TObjectKey & Other) const
```

Результат определяет оператор <= для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 258–261

```
260 Возвращает ObjectKey <= Other.ObjectKey
```

<a id="sym-1256804"></a>

## TObjectKey::operator >

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 264 · function

```
UE_FORCEINLINE_HINT bool TObjectKey::operator >(const TObjectKey & Other) const
```

Результат определяет оператор > для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 264–267

```
266 Возвращает ObjectKey > Other.ObjectKey
```

<a id="sym-1256805"></a>

## TObjectKey::operator >=

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 270 · function

```
UE_FORCEINLINE_HINT bool TObjectKey::operator >=(const TObjectKey & Other) const
```

Результат определяет оператор >= для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 270–273

```
272 Возвращает ObjectKey >= Other.ObjectKey
```

<a id="sym-1256806"></a>

## TObjectKey::operator FObjectKey

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 276 · function

```
UE_REWRITE TObjectKey::operator FObjectKey() const
```

Границы Ctags · строки 276–279

```
278 Возвращает ObjectKey
```

<a id="sym-1256807"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 282 · function

```
uint32 GetTypeHash(const TObjectKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает GetTypeHash(Key.ObjectKey)
```

<a id="sym-1256808"></a>

## TObjectKey::ResolveObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 291 · function

```
InElementType * TObjectKey::ResolveObjectPtr() const
```

AST · строки 291–294

```
293 Возвращает (InElementType*)ObjectKey.ResolveObjectPtr()
```

<a id="sym-1256809"></a>

## TObjectKey::ResolveObjectPtrEvenIfGarbage

Source/Runtime/CoreUObject/Public/UObject/ObjectKey.h, строка 300 · function

```
InElementType * TObjectKey::ResolveObjectPtrEvenIfGarbage() const
```

AST · строки 300–303

```
302 Возвращает static_cast<InElementType*>(ObjectKey.ResolveObjectPtrEvenIfGarbage())
```

<a id="sym-1256810"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 177 · prototype

```
ENUM_CLASS_FLAGS(EPackageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1256811"></a>

## FVTableHelper::FVTableHelper

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 190 · function

```
FVTableHelper::FVTableHelper()
```

AST · строки 190–193

```
192 Вызывает EnsureRetrievingVTablePtrDuringCtor(TEXT("FVTableHelper()"))
```

<a id="sym-1256812"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 289 · prototype

```
ENUM_CLASS_FLAGS(EClassFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

Комментарий исходника

```
Declare bitwise operators to allow EClassFlags to be combined but still retain type safety
```

<a id="sym-1256813"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 572 · prototype

```
ENUM_CLASS_FLAGS(EPropertyObjectReferenceType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1256814"></a>

## LexToString

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 576 · prototype

```
const TCHAR * LexToString(EPropertyObjectReferenceType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1256815"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 648 · prototype

```
ENUM_CLASS_FLAGS(EObjectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1256816"></a>

## LexToString

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 650 · prototype

```
FString LexToString(EObjectFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1256817"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 702 · prototype

```
ENUM_CLASS_FLAGS(EInternalObjectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1256818"></a>

## FReferencerInformation::FReferencerInformation

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 752 · prototype

```
FReferencerInformation::FReferencerInformation(UObject * inReferencer)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246519)

<a id="sym-1256819"></a>

## FReferencerInformation::FReferencerInformation

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 753 · prototype

```
FReferencerInformation::FReferencerInformation(UObject * inReferencer,int32 InReferences,const TArray<const FProperty * > & InProperties)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246518)

<a id="sym-1256820"></a>

## FReferencerInformationList::FReferencerInformationList

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 761 · prototype

```
FReferencerInformationList::FReferencerInformationList()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246520)

<a id="sym-1256821"></a>

## FReferencerInformationList::FReferencerInformationList

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 762 · prototype

```
FReferencerInformationList::FReferencerInformationList(const TArray<FReferencerInformation> & InternalRefs,const TArray<FReferencerInformation> & ExternalRefs)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246521)

<a id="sym-1256822"></a>

## TUObjectCppClassStaticThunks::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2123 · function

```
void TUObjectCppClassStaticThunks::AddReferencedObjects(UObject * ThisObject,FReferenceCollector & Ar)
```

Передаёт управление T::AddReferencedObjects с аргументами ThisObject, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 2123–2126

```
2125 Вызывает T::AddReferencedObjects(ThisObject, Ar)
```

<a id="sym-1256823"></a>

## TUObjectCppClassStaticThunks::DeclareCustomVersions

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2129 · function

```
void TUObjectCppClassStaticThunks::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

Передаёт управление T::DeclareCustomVersions с аргументами Ar, SpecificSubclass. Сам вызов записан как отдельная инструкция.

AST · строки 2129–2132

```
2131 Вызывает T::DeclareCustomVersions(Ar, SpecificSubclass)
```

<a id="sym-1256824"></a>

## TUObjectCppClassStaticThunks::AppendToClassSchema

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2133 · function

```
void TUObjectCppClassStaticThunks::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

Передаёт управление T::AppendToClassSchema с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 2133–2136

```
2135 Вызывает T::AppendToClassSchema(Context)
```

<a id="sym-1256825"></a>

## TUObjectCppClassStaticThunks::DeclareConstructClasses

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2137 · function

```
void TUObjectCppClassStaticThunks::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

Передаёт управление T::DeclareConstructClasses с аргументами OutConstructClasses, SpecificSubclass. Сам вызов записан как отдельная инструкция.

AST · строки 2137–2140

```
2139 Вызывает T::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
```

<a id="sym-1256826"></a>

## TUObjectCppClassStaticThunks::InjectDynamicImportsFor

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2141 · function

```
void TUObjectCppClassStaticThunks::InjectDynamicImportsFor(const class FLinkerLoad & Linker,const struct FObjectExport & Export,TArray<struct FDynamicImport> & OutDynamicImports)
```

Передаёт управление T::InjectDynamicImportsFor с аргументами Linker, Export, OutDynamicImports. Сам вызов записан как отдельная инструкция.

AST · строки 2141–2144

```
2143 Вызывает T::InjectDynamicImportsFor(Linker, Export, OutDynamicImports)
```

<a id="sym-1256827"></a>

## FUObjectCppClassStaticFunctions::ForClass

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2169 · function

```
FUObjectCppClassStaticFunctions FUObjectCppClassStaticFunctions::ForClass()
```

AST с фрагментами · строки 2169–2182

```
2171 Ветка препроцессора — #if IS_MONOLITHIC
2172   Операция — using DispatchType = TClass;
2173   Ветка препроцессора — #else
2174     Операция — using DispatchType = TUObjectCppClassStaticThunks<TClass>;
2176 Возвращает FUObjectCppClassStaticFunctions( &DispatchType::AddReferencedObjects #if WITH_EDITORONLY_DATA , &DispatchType::DeclareCustomVersions, &DispatchType::AppendToClassSchema, &DispatchType::DeclareConstructClasses, &DispatchType::InjectDynamicImportsFor #endif )
```

<a id="sym-1256828"></a>

## FUObjectCppClassStaticFunctions::FUObjectCppClassStaticFunctions

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2185 · function

```
FUObjectCppClassStaticFunctions::FUObjectCppClassStaticFunctions(AddReferencedObjectsType InAddReferencedObjects,DeclareCustomVersionsType InDeclareCustomVersions,AppendToClassSchemaType InAppendToClassSchema,DeclareConstructClassesType InDeclareConstructClasses,InjectDynamicImportsForType InInjectDynamicImportsFor)
```

AST · строки 2185–2211

```
2193 Инициализирует — : AddReferencedObjects(InAddReferencedObjects) #if WITH_EDITORONLY_DATA , DeclareCustomVersions(InDeclareCustomVersions) , AppendToClassSchema(InAppendToClassSchema) , DeclareConstructClasses(InDeclareConstructClasses) , InjectDynamicImportsFor(InInjectDynamicImportsFor)
2202 Вызывает check(InAddReferencedObjects)
2203 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2204   Вызывает check(InDeclareCustomVersions)
2205   Вызывает check(InAppendToClassSchema)
2206   Вызывает check(InDeclareConstructClasses)
2207   Вызывает check(InInjectDynamicImportsFor)
```

<a id="sym-1256829"></a>

## FUObjectCppClassStaticFunctions::FUObjectCppClassStaticFunctions

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2213 · prototype

```
FUObjectCppClassStaticFunctions::FUObjectCppClassStaticFunctions()
```

Явное объявление · строки 2213–2213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256830"></a>

## FUObjectCppClassStaticFunctions::FUObjectCppClassStaticFunctions

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2214 · prototype

```
FUObjectCppClassStaticFunctions::FUObjectCppClassStaticFunctions(const FUObjectCppClassStaticFunctions &)
```

Явное объявление · строки 2214–2214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256831"></a>

## FUObjectCppClassStaticFunctions::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2215 · prototype

```
FUObjectCppClassStaticFunctions & FUObjectCppClassStaticFunctions::operator =(const FUObjectCppClassStaticFunctions &)
```

Явное объявление · строки 2215–2215

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1256832"></a>

## FUObjectCppClassStaticFunctions::IsInitialized

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2216 · function

```
bool FUObjectCppClassStaticFunctions::IsInitialized() const
```

Результат определяет оператор != для левого операнда AddReferencedObjects и правого операнда nullptr.

AST · строки 2216–2221

```
2220 Возвращает AddReferencedObjects != nullptr
```

<a id="sym-1256833"></a>

## FUObjectCppClassStaticFunctions::Reset

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2222 · function

```
void FUObjectCppClassStaticFunctions::Reset()
```

AST · строки 2222–2225

```
2224 Записывает в *this значение FUObjectCppClassStaticFunctions()
```

<a id="sym-1256834"></a>

## FUObjectCppClassStaticFunctions::GetAddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2228 · function

```
AddReferencedObjectsType FUObjectCppClassStaticFunctions::GetAddReferencedObjects() const
```

AST · строки 2228–2231

```
2230 Возвращает AddReferencedObjects
```

<a id="sym-1256835"></a>

## FUObjectCppClassStaticFunctions::SetAddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2232 · function

```
void FUObjectCppClassStaticFunctions::SetAddReferencedObjects(AddReferencedObjectsType InAddReferencedObjects)
```

AST · строки 2232–2236

```
2234 Вызывает check(InAddReferencedObjects != nullptr)
2235 Записывает в AddReferencedObjects значение InAddReferencedObjects
```

<a id="sym-1256836"></a>

## FUObjectCppClassStaticFunctions::GetDeclareCustomVersions

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2238 · function

```
DeclareCustomVersionsType FUObjectCppClassStaticFunctions::GetDeclareCustomVersions() const
```

AST · строки 2238–2241

```
2240 Возвращает DeclareCustomVersions
```

<a id="sym-1256837"></a>

## FUObjectCppClassStaticFunctions::SetDeclareCustomVersions

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2242 · function

```
void FUObjectCppClassStaticFunctions::SetDeclareCustomVersions(DeclareCustomVersionsType InDeclareCustomVersions)
```

AST · строки 2242–2246

```
2244 Вызывает check(InDeclareCustomVersions != nullptr)
2245 Записывает в DeclareCustomVersions значение InDeclareCustomVersions
```

<a id="sym-1256838"></a>

## FUObjectCppClassStaticFunctions::GetAppendToClassSchema

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2247 · function

```
AppendToClassSchemaType FUObjectCppClassStaticFunctions::GetAppendToClassSchema() const
```

AST · строки 2247–2250

```
2249 Возвращает AppendToClassSchema
```

<a id="sym-1256839"></a>

## FUObjectCppClassStaticFunctions::SetAppendToClassSchema

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2251 · function

```
void FUObjectCppClassStaticFunctions::SetAppendToClassSchema(AppendToClassSchemaType InAppendToClassSchema)
```

AST · строки 2251–2255

```
2253 Вызывает check(InAppendToClassSchema != nullptr)
2254 Записывает в AppendToClassSchema значение InAppendToClassSchema
```

<a id="sym-1256840"></a>

## FUObjectCppClassStaticFunctions::GetDeclareConstructClasses

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2256 · function

```
DeclareConstructClassesType FUObjectCppClassStaticFunctions::GetDeclareConstructClasses() const
```

AST · строки 2256–2259

```
2258 Возвращает DeclareConstructClasses
```

<a id="sym-1256841"></a>

## FUObjectCppClassStaticFunctions::SetDeclareConstructClasses

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2260 · function

```
void FUObjectCppClassStaticFunctions::SetDeclareConstructClasses(DeclareConstructClassesType InDeclareConstructClasses)
```

AST · строки 2260–2264

```
2262 Вызывает check(InDeclareConstructClasses != nullptr)
2263 Записывает в DeclareConstructClasses значение InDeclareConstructClasses
```

<a id="sym-1256842"></a>

## FUObjectCppClassStaticFunctions::GetInjectDynamicImportsFor

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2265 · function

```
InjectDynamicImportsForType FUObjectCppClassStaticFunctions::GetInjectDynamicImportsFor() const
```

AST · строки 2265–2268

```
2267 Возвращает InjectDynamicImportsFor
```

<a id="sym-1256843"></a>

## FUObjectCppClassStaticFunctions::SetInjectDynamicImportsFor

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2269 · function

```
void FUObjectCppClassStaticFunctions::SetInjectDynamicImportsFor(InjectDynamicImportsForType InInjectDynamicImportsFor)
```

AST · строки 2269–2273

```
2271 Вызывает check(InInjectDynamicImportsFor != nullptr)
2272 Записывает в InjectDynamicImportsFor значение InInjectDynamicImportsFor
```

<a id="sym-1256844"></a>

## FRestoreForUObjectOverwrite::~FRestoreForUObjectOverwrite

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2526 · prototype

```
FRestoreForUObjectOverwrite::~FRestoreForUObjectOverwrite()
```

Явное объявление · строки 2526–2526

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1256845"></a>

## FRestoreForUObjectOverwrite::Restore

Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h, строка 2529 · prototype

```
void FRestoreForUObjectOverwrite::Restore() const
```

Явное объявление · строки 2529–2529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1256846"></a>

## FObjectMemoryUsage::FObjectMemoryUsage

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 35 · function

```
FObjectMemoryUsage::FObjectMemoryUsage()
```

AST · строки 35–41

```
36 Инициализирует — : InclusiveMemoryUsage(0) , ExclusiveMemoryUsage(0) , Flags(0) , Object(NULL)
40 Пустое тело функции.
```

<a id="sym-1256847"></a>

## FObjectMemoryUsage::FObjectMemoryUsage

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 46 · function

```
FObjectMemoryUsage::FObjectMemoryUsage(SIZE_T InclusiveMemUsage,SIZE_T ExclusiveMemUsage,uint32 InFlags=0)
```

AST · строки 46–52

```
47 Инициализирует — : InclusiveMemoryUsage(InclusiveMemUsage) , ExclusiveMemoryUsage(ExclusiveMemUsage) , Flags(InFlags) , Object(NULL)
51 Пустое тело функции.
```

<a id="sym-1256848"></a>

## FObjectMemoryUsage::IsDefault

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 57 · function

```
UE_FORCEINLINE_HINT bool FObjectMemoryUsage::IsDefault()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-1256849"></a>

## FObjectMemoryUsage::IsRoot

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 62 · function

```
UE_FORCEINLINE_HINT bool FObjectMemoryUsage::IsRoot() const
```

AST · строки 62–62

```
62 Возвращает !!(Flags&EObjFlags::IsRoot)
```

<a id="sym-1256850"></a>

## FObjectMemoryUsage::IsReferencedByRoot

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 63 · function

```
UE_FORCEINLINE_HINT bool FObjectMemoryUsage::IsReferencedByRoot() const
```

AST · строки 63–63

```
63 Возвращает !!(Flags&EObjFlags::IsReferencedByRoot)
```

<a id="sym-1256851"></a>

## FObjectMemoryUsage::IsProcessed

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 64 · function

```
UE_FORCEINLINE_HINT bool FObjectMemoryUsage::IsProcessed() const
```

AST · строки 64–64

```
64 Возвращает !!(Flags&EObjFlags::IsProcessed)
```

<a id="sym-1256852"></a>

## FObjectMemoryUsage::IsReferencedByNonRoot

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 65 · function

```
UE_FORCEINLINE_HINT bool FObjectMemoryUsage::IsReferencedByNonRoot() const
```

AST · строки 65–65

```
65 Возвращает !!(Flags&EObjFlags::IsReferencedByNonRoot)
```

<a id="sym-1256853"></a>

## FObjectMemoryAnalyzer::FCompareFSortBySize::FCompareFSortBySize

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 109 · function

```
FObjectMemoryAnalyzer::FCompareFSortBySize::FCompareFSortBySize(ESortKey::Type InSortKey)
```

AST · строки 109–111

```
110 Инициализирует — : SortKey( InSortKey )
111 Пустое тело функции.
```

<a id="sym-1256854"></a>

## FObjectMemoryAnalyzer::FCompareFSortBySize::operator ()

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 113 · function

```
bool FObjectMemoryAnalyzer::FCompareFSortBySize::operator ()(const FObjectMemoryUsage & A,const FObjectMemoryUsage & B) const
```

AST · строки 113–127

```
115 Выбор ветви — switch (SortKey)
117   Ветка ESortKey::InclusiveSize
117     Возвращает A.InclusiveMemoryUsage > B.InclusiveMemoryUsage
118   Ветка ESortKey::ExclusiveSize
118     Возвращает A.ExclusiveMemoryUsage > B.ExclusiveMemoryUsage
119   Ветка ESortKey::InclusiveResSize
119     Возвращает A.InclusiveResourceSize > B.InclusiveResourceSize
120   Ветка ESortKey::ExclusiveResSize
120     Возвращает A.ExclusiveResourceSize > B.ExclusiveResourceSize
121   Ветка ESortKey::InclusiveTotal
121     Возвращает (A.InclusiveMemoryUsage + A.InclusiveResourceSize*1024) > (B.InclusiveMemoryUsage + B.InclusiveResourceSize*1024)
122   Ветка ESortKey::ExclusiveTotal
122     Возвращает (A.ExclusiveMemoryUsage + A.ExclusiveResourceSize*1024) > (B.ExclusiveMemoryUsage + B.ExclusiveResourceSize*1024)
125 Вызывает check(false)
126 Возвращает false
```

<a id="sym-1256855"></a>

## FObjectMemoryAnalyzer::FObjectMemoryAnalyzer

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 132 · prototype

```
FObjectMemoryAnalyzer::FObjectMemoryAnalyzer(uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244774)

<a id="sym-1256856"></a>

## FObjectMemoryAnalyzer::FObjectMemoryAnalyzer

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 133 · prototype

```
FObjectMemoryAnalyzer::FObjectMemoryAnalyzer(class UClass * BaseClass,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244775)

<a id="sym-1256857"></a>

## FObjectMemoryAnalyzer::FObjectMemoryAnalyzer

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 134 · prototype

```
FObjectMemoryAnalyzer::FObjectMemoryAnalyzer(class UObject * Object,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244776)

<a id="sym-1256858"></a>

## FObjectMemoryAnalyzer::FObjectMemoryAnalyzer

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 135 · prototype

```
FObjectMemoryAnalyzer::FObjectMemoryAnalyzer(const TArray<class UObject * > & ObjectList,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244777)

<a id="sym-1256859"></a>

## FObjectMemoryAnalyzer::AnalyzeObject

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 138 · prototype

```
void FObjectMemoryAnalyzer::AnalyzeObject(class UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244779)

Комментарий исходника

```
Analyzes the memory usage of the specified object
```

<a id="sym-1256860"></a>

## FObjectMemoryAnalyzer::AnalyzeObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 140 · prototype

```
void FObjectMemoryAnalyzer::AnalyzeObjects(const TArray<class UObject * > & ObjectList)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244778)

Комментарий исходника

```
Analyzes the memory usage of the specified object list
```

<a id="sym-1256861"></a>

## FObjectMemoryAnalyzer::AnalyzeObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 142 · prototype

```
void FObjectMemoryAnalyzer::AnalyzeObjects(class UClass * BaseClass)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244780)

Комментарий исходника

```
Analyzes the memory usage of all objects with the specified class
```

<a id="sym-1256862"></a>

## FObjectMemoryAnalyzer::GetResults

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 145 · prototype

```
int32 FObjectMemoryAnalyzer::GetResults(TArray<FObjectMemoryUsage> & Results)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244787)

Комментарий исходника

```
Returns the results
```

<a id="sym-1256863"></a>

## FObjectMemoryAnalyzer::GetObjectMemoryUsage

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 147 · prototype

```
const FObjectMemoryUsage & FObjectMemoryAnalyzer::GetObjectMemoryUsage(class UObject * Obj)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244788)

Комментарий исходника

```
Returns the memory usage of an object not in the result set ( ex. referenced by a result )
```

<a id="sym-1256864"></a>

## FObjectMemoryAnalyzer::PrintResults

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 160 · prototype

```
void FObjectMemoryAnalyzer::PrintResults(FOutputDevice & Ar,uint32 PrintFlags=0)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244786)

<a id="sym-1256865"></a>

## FObjectMemoryAnalyzer::GetReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 163 · prototype

```
int32 FObjectMemoryAnalyzer::GetReferencedObjects(UObject * Obj,TArray<UObject * > & ReferencedObjects)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244781)

<a id="sym-1256866"></a>

## FObjectMemoryAnalyzer::ProcessSubObjRecursive

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 164 · prototype

```
void FObjectMemoryAnalyzer::ProcessSubObjRecursive(UObject * Root,UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244782)

<a id="sym-1256867"></a>

## FObjectMemoryAnalyzer::CalculateSizeRecursive

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 165 · prototype

```
SIZE_T FObjectMemoryAnalyzer::CalculateSizeRecursive(UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244783)

<a id="sym-1256868"></a>

## FObjectMemoryAnalyzer::GetFlagsString

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 166 · prototype

```
FString FObjectMemoryAnalyzer::GetFlagsString(const FObjectMemoryUsage & Annotation)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244784)

<a id="sym-1256869"></a>

## FObjectMemoryAnalyzer::PrintSubObjects

Source/Runtime/CoreUObject/Public/UObject/ObjectMemoryAnalyzer.h, строка 167 · prototype

```
void FObjectMemoryAnalyzer::PrintSubObjects(FOutputDevice & Ar,const FString & Indent,UObject * Parent,uint32 PrintFlags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244785)

<a id="sym-1256870"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 57 · function

```
FObjectPtr::FObjectPtr()
```

AST · строки 57–60

```
58 Инициализирует — : Handle(UE::CoreUObject::Private::MakeObjectHandle(nullptr))
59 Пустое тело функции.
```

<a id="sym-1256871"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 62 · function

```
FObjectPtr::FObjectPtr(ENoInit)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1256872"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 66 · function

```
FObjectPtr::FObjectPtr(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 66–69

```
68 Пустое тело функции.
```

<a id="sym-1256873"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 71 · function

```
FObjectPtr::FObjectPtr(UObject * Object)
```

AST · строки 71–77

```
72 Инициализирует — : Handle(UE::CoreUObject::Private::MakeObjectHandle(Object))
74 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
75   Вызывает ConditionallyMarkAsReachable(Object)
```

<a id="sym-1256874"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 80 · function

```
FObjectPtr::FObjectPtr(void * IncompleteObject)
```

AST · строки 80–83

```
81 Инициализирует — : Handle(UE::CoreUObject::Private::MakeObjectHandle(reinterpret_cast<UObject*>(IncompleteObject)))
82 Пустое тело функции.
```

<a id="sym-1256875"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 87 · function

```
FObjectPtr::FObjectPtr(UE::CodeGen::ConstInit::TObjectRefParam<U> Ptr)
```

AST · строки 87–94

```
91 Инициализирует — : Handle(UE::CoreUObject::Private::MakeCompiledInObjectHandle(Ptr.ObjectPtr, Ptr.CompiledInPtr))
93 Пустое тело функции.
```

<a id="sym-1256876"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 98 · function

```
FObjectPtr::FObjectPtr(FObjectHandle Handle)
```

AST · строки 98–104

```
99 Инициализирует — : Handle(Handle)
101 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
102   Вызывает ConditionallyMarkAsReachable(*this)
```

<a id="sym-1256877"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 107 · function

```
FObjectPtr::FObjectPtr(FRemoteObjectId ObjectId)
```

AST · строки 107–114

```
111 Инициализирует — : FObjectPtr()
113 Пустое тело функции.
```

<a id="sym-1256878"></a>

## FObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 116 · function

```
UObject * FObjectPtr::Get() const
```

Возвращает результат UE::CoreUObject::Private::ResolveObjectHandle с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает UE::CoreUObject::Private::ResolveObjectHandle(Handle)
```

<a id="sym-1256879"></a>

## FObjectPtr::GetClass

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 121 · function

```
UClass * FObjectPtr::GetClass() const
```

Возвращает результат UE::CoreUObject::Private::ResolveObjectHandleClass с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает UE::CoreUObject::Private::ResolveObjectHandleClass(Handle)
```

<a id="sym-1256880"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 128 · function

```
FObjectPtr::FObjectPtr(FObjectPtr && InOther)
```

AST · строки 128–132

```
129 Инициализирует — : Handle(MoveTemp(InOther.Handle))
131 Вызывает ConditionallyMarkAsReachable(*this)
```

<a id="sym-1256881"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 134 · function

```
FObjectPtr::FObjectPtr(const FObjectPtr & InOther)
```

AST · строки 134–138

```
135 Инициализирует — : Handle(InOther.Handle)
137 Вызывает ConditionallyMarkAsReachable(*this)
```

<a id="sym-1256882"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 140 · function

```
FObjectPtr & FObjectPtr::operator =(FObjectPtr && InOther)
```

Границы Ctags · строки 140–145

```
142 Вызывает ConditionallyMarkAsReachable(InOther)
143 Записывает в Handle значение MoveTemp(InOther.Handle)
144 Возвращает *this
```

<a id="sym-1256883"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 147 · function

```
FObjectPtr & FObjectPtr::operator =(const FObjectPtr & InOther)
```

Границы Ctags · строки 147–152

```
149 Вызывает ConditionallyMarkAsReachable(InOther)
150 Записывает в Handle значение InOther.Handle
151 Возвращает *this
```

<a id="sym-1256884"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 154 · prototype

```
FObjectPtr::FObjectPtr(FObjectPtr &&)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256880)

<a id="sym-1256885"></a>

## FObjectPtr::FObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 155 · prototype

```
FObjectPtr::FObjectPtr(const FObjectPtr &)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256881)

<a id="sym-1256886"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 156 · prototype

```
FObjectPtr & FObjectPtr::operator =(FObjectPtr &&)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256882)

<a id="sym-1256887"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 157 · prototype

```
FObjectPtr & FObjectPtr::operator =(const FObjectPtr &)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256883)

<a id="sym-1256888"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 160 · function

```
FObjectPtr & FObjectPtr::operator =(UObject * Other)
```

Границы Ctags · строки 160–167

```
162 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
163   Вызывает ConditionallyMarkAsReachable(Other)
165 Записывает в Handle значение UE::CoreUObject::Private::MakeObjectHandle(Other)
166 Возвращает *this
```

<a id="sym-1256889"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 170 · function

```
FObjectPtr::operator =(void * IncompleteOther)
```

Границы Ctags · строки 170–174

```
172 Записывает в Handle значение UE::CoreUObject::Private::MakeObjectHandle(reinterpret_cast<UObject*>(IncompleteOther))
173 Возвращает *this
```

<a id="sym-1256890"></a>

## FObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 176 · function

```
FObjectPtr & FObjectPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 176–180

```
178 Записывает в Handle значение UE::CoreUObject::Private::MakeObjectHandle(nullptr)
179 Возвращает *this
```

<a id="sym-1256891"></a>

## FObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 182 · function

```
bool FObjectPtr::UEOpEquals(const FObjectPtr & Other) const
```

AST · строки 182–185

```
184 Возвращает (Handle == Other.Handle)
```

<a id="sym-1256892"></a>

## FObjectPtr::ToTObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 188 · prototype

```
FObjectPtr::ToTObjectPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1256893"></a>

## FObjectPtr::ToTObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 190 · prototype

```
UE_OBJPTR_DEPRECATED (5.0,"Use of ToTObjectPtr is unsafe and is deprecated.")const TObjectPtr<UObject> & FObjectPtr::ToTObjectPtr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1256894"></a>

## FObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 192 · function

```
UObject * FObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает Get()
```

<a id="sym-1256895"></a>

## FObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 193 · function

```
UObject & FObjectPtr::operator *() const
```

Границы Ctags · строки 193–193

```
193 Возвращает *Get()
```

<a id="sym-1256896"></a>

## FObjectPtr::operator !

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 195 · function

```
bool FObjectPtr::operator !() const
```

Возвращает результат IsObjectHandleNull с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает IsObjectHandleNull(Handle)
```

<a id="sym-1256897"></a>

## FObjectPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 196 · function

```
FObjectPtr::operator bool() const
```

Границы Ctags · строки 196–196

```
196 Возвращает !IsObjectHandleNull(Handle)
```

<a id="sym-1256898"></a>

## FObjectPtr::IsResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 198 · function

```
bool FObjectPtr::IsResolved() const
```

Возвращает результат IsObjectHandleResolved с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает IsObjectHandleResolved(Handle)
```

<a id="sym-1256899"></a>

## FObjectPtr::GetResidence

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 204 · function

```
EResidence FObjectPtr::GetResidence() const
```

Возвращает результат GetObjectHandleResidence с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает GetObjectHandleResidence(Handle)
```

<a id="sym-1256900"></a>

## FObjectPtr::IsRemote

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 207 · function

```
bool FObjectPtr::IsRemote() const
```

AST · строки 207–207

```
207 Возвращает GetResidence() == EResidence::Remote
```

<a id="sym-1256901"></a>

## FObjectPtr::GetPath

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 211 · function

```
FString FObjectPtr::GetPath() const
```

Возвращает результат GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает GetPathName()
```

<a id="sym-1256902"></a>

## FObjectPtr::GetPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 215 · prototype

```
FString FObjectPtr::GetPathName() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1245.md#sym-1244850) · [вариант 2](symbols-1245.md#sym-1244856) · [вариант 3](symbols-1257.md#sym-1256909)

Комментарий исходника

```
Gets the PathName of the object without resolving the object reference.
```

<a id="sym-1256903"></a>

## FObjectPtr::GetFName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 218 · prototype

```
FName FObjectPtr::GetFName() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1245.md#sym-1244851) · [вариант 2](symbols-1245.md#sym-1244857) · [вариант 3](symbols-1257.md#sym-1256910)

Комментарий исходника

```
Gets the FName of the object without resolving the object reference.
```

<a id="sym-1256904"></a>

## FObjectPtr::GetName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 221 · function

```
FString FObjectPtr::GetName() const
```

AST · строки 221–241

```
223 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
224   Если (IsObjectHandleNull(Handle))
226     Возвращает TEXT("None")
230   Объявляет — const FName MyName = GetFName();
231   Если (MyName != NAME_None)
233     Возвращает MyName.ToString()
237   Возвращает FString::Printf(TEXT("%s (%s)"), *GetRemoteId().ToString(), EnumToString(GetResidence()))
238   Ветка препроцессора — #else
239     Возвращает GetFName().ToString()
```

<a id="sym-1256905"></a>

## FObjectPtr::GetOuter

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 244 · prototype

```
FObjectPtr FObjectPtr::GetOuter() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1245.md#sym-1244853) · [вариант 2](symbols-1245.md#sym-1244859) · [вариант 3](symbols-1257.md#sym-1256912)

Комментарий исходника

```
Gets the Outer UObject for this Object without resolving the object reference.
```

<a id="sym-1256906"></a>

## FObjectPtr::GetPackage

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 247 · prototype

```
FObjectPtr FObjectPtr::GetPackage() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1245.md#sym-1244854) · [вариант 2](symbols-1245.md#sym-1244860) · [вариант 3](symbols-1257.md#sym-1256913)

Комментарий исходника

```
Gets the package for this Object without resolving the object reference.
```

<a id="sym-1256907"></a>

## FObjectPtr::IsIn

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 250 · prototype

```
bool FObjectPtr::IsIn(FObjectPtr SomeOuter) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1245.md#sym-1244855) · [вариант 2](symbols-1245.md#sym-1244861) · [вариант 3](symbols-1257.md#sym-1256914)

Комментарий исходника

```
Reports whether this Object is within an Outer or Package. In some cases may need to resolve the object reference.
```

<a id="sym-1256908"></a>

## FObjectPtr::GetFullName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 253 · prototype

```
FString FObjectPtr::GetFullName(EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

[Разбор связанной реализации](symbols-1257.md#sym-1256915)

Комментарий исходника

```
Returns the full name for the object in the form: Class ObjectPath
```

<a id="sym-1256909"></a>

## FObjectPtr::GetPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 255 · function

```
FString FObjectPtr::GetPathName() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE → #else
```

AST · строки 255–259

```
257 Объявляет — const UObject* ResolvedObject = Get();
258 Возвращает ResolvedObject ? UE::CoreUObject::Private::GetPathName(ResolvedObject) : TEXT("None")
```

<a id="sym-1256910"></a>

## FObjectPtr::GetFName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 261 · function

```
FName FObjectPtr::GetFName() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE → #else
```

AST · строки 261–265

```
263 Объявляет — const UObject* ResolvedObject = Get();
264 Возвращает ResolvedObject ? UE::CoreUObject::Private::GetFName(ResolvedObject) : NAME_None
```

<a id="sym-1256911"></a>

## FObjectPtr::GetName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 267 · function

```
FString FObjectPtr::GetName() const
```

AST · строки 267–270

```
269 Возвращает GetFName().ToString()
```

<a id="sym-1256912"></a>

## FObjectPtr::GetOuter

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 272 · function

```
FObjectPtr FObjectPtr::GetOuter() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE → #else
```

AST · строки 272–276

```
274 Объявляет — const UObject* ResolvedObject = Get();
275 Возвращает ResolvedObject ? FObjectPtr(UE::CoreUObject::Private::GetOuter(ResolvedObject)) : FObjectPtr(nullptr)
```

<a id="sym-1256913"></a>

## FObjectPtr::GetPackage

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 278 · function

```
FObjectPtr FObjectPtr::GetPackage() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE → #else
```

AST · строки 278–282

```
280 Объявляет — const UObject* ResolvedObject = Get();
281 Возвращает ResolvedObject ? FObjectPtr(UE::CoreUObject::Private::GetPackage(ResolvedObject)) : FObjectPtr(nullptr)
```

<a id="sym-1256914"></a>

## FObjectPtr::IsIn

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 284 · function

```
bool FObjectPtr::IsIn(FObjectPtr SomeOuter) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE → #else
```

AST · строки 284–290

```
286 Объявляет — const UObject* ResolvedObject = Get();
287 Объявляет — const UObject* ResolvedSomeOuter = SomeOuter.Get();
288 Возвращает (ResolvedObject && ResolvedSomeOuter) ? UE::CoreUObject::Private::IsIn(ResolvedObject, ResolvedSomeOuter) : false
```

<a id="sym-1256915"></a>

## FObjectPtr::GetFullName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 296 · function

```
FString FObjectPtr::GetFullName(EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

AST · строки 296–300

```
299 Возвращает UE::CoreUObject::Private::GetFullName(Get(), nullptr, Flags)
```

<a id="sym-1256916"></a>

## FObjectPtr::GetHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 303 · function

```
FObjectHandle FObjectPtr::GetHandle() const
```

AST · строки 303–303

```
303 Возвращает Handle
```

<a id="sym-1256917"></a>

## FObjectPtr::GetHandleRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 304 · function

```
FObjectHandle & FObjectPtr::GetHandleRef() const
```

Границы Ctags · строки 304–304

```
304 Возвращает Handle
```

<a id="sym-1256918"></a>

## FObjectPtr::IsA

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 306 · prototype

```
bool FObjectPtr::IsA(const UClass * SomeBase) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244862)

<a id="sym-1256919"></a>

## FObjectPtr::IsA

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 309 · function

```
bool FObjectPtr::IsA() const
```

AST · строки 309–312

```
311 Возвращает IsA(T::StaticClass())
```

<a id="sym-1256920"></a>

## FObjectPtr::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 314 · function

```
FRemoteObjectId FObjectPtr::GetRemoteId() const
```

AST · строки 314–321

```
316 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
317   Возвращает GetHandle().GetRemoteId()
318   Ветка препроцессора — #else
319     Возвращает FRemoteObjectId()
```

<a id="sym-1256921"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 324 · function

```
uint32 GetTypeHash(const FObjectPtr & Object)
```

Возвращает результат GetTypeHash с аргументами Object.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает GetTypeHash(Object.Handle)
```

<a id="sym-1256922"></a>

## FObjectPtr::ConditionallyMarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 338 · function

```
void FObjectPtr::ConditionallyMarkAsReachable(const FObjectPtr & InPtr) const
```

Текст тела в диапазоне Ctags · строки 338–350

```
340 Строка реализации — UE_IF_NOT_CONSTEVAL
342 Условие в исходнике — if (UE::GC::GIsIncrementalReachabilityPending && InPtr.IsResolved())
344 Условие в исходнике — if (UObject* Obj = UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(InPtr.GetHandleRef()))
346 Строка реализации — UE::GC::MarkAsReachable(Obj);
```

<a id="sym-1256923"></a>

## FObjectPtr::ConditionallyMarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 351 · function

```
void FObjectPtr::ConditionallyMarkAsReachable(const UObject * InObj) const
```

Текст тела в диапазоне Ctags · строки 351–360

```
353 Строка реализации — UE_IF_NOT_CONSTEVAL
355 Условие в исходнике — if (UE::GC::GIsIncrementalReachabilityPending && InObj)
357 Строка реализации — UE::GC::MarkAsReachable(InObj);
```

<a id="sym-1256924"></a>

## ObjectPtr_Private::CoerceToPointer

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 371 · function

```
const T * ObjectPtr_Private::CoerceToPointer(const T * Other)
```

AST · строки 371–374

```
373 Возвращает Other
```

<a id="sym-1256925"></a>

## ObjectPtr_Private::CoerceToPointer

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 382 · function

```
std::common_type_t<const T *,U> ObjectPtr_Private::CoerceToPointer(const U & Other)
```

Границы Ctags · строки 382–385

```
384 Возвращает Other
```

<a id="sym-1256926"></a>

## ObjectPtr_Private::CoerceToPointer

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 393 · function

```
decltype(Other.Get ()) ObjectPtr_Private::CoerceToPointer(const U & Other)
```

Возвращает результат Other.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает Other.Get()
```

<a id="sym-1256927"></a>

## ObjectPtr_Private::IsObjectPtrEqualToRawPtrOfRelatedType

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 399 · function

```
bool ObjectPtr_Private::IsObjectPtrEqualToRawPtrOfRelatedType(const TObjectPtr<T> & Ptr,const U * Other)
```

AST · строки 399–423

```
402 Если (!Ptr)
404   Возвращает !Other
407 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE
408   Если (Ptr.IsResolved())
410     Возвращает Ptr.GetNoResolveNoCheck() == Other
412   Иначе
412     Если (!Other)
414       Возвращает false
417 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
419   Возвращает Ptr.GetRemoteId() == FRemoteObjectId(reinterpret_cast<const UObjectBase*>(Other))
420   Ветка препроцессора — #else
421     Возвращает Ptr.GetNoReadNoCheck() == Other
```

<a id="sym-1256928"></a>

## ObjectPtr_Private::IsObjectPtrEqual

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 432 · function

```
bool ObjectPtr_Private::IsObjectPtrEqual(const TObjectPtr<T> & Ptr,const U & Other)
```

AST · строки 432–437

```
436 Возвращает IsObjectPtrEqualToRawPtrOfRelatedType<T>(Ptr, ObjectPtr_Private::CoerceToPointer<T>(Other))
```

<a id="sym-1256929"></a>

## ObjectPtr_Private::IsObjectPtrNull

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 446 · function

```
bool ObjectPtr_Private::IsObjectPtrNull(const FObjectPtr & ObjectPtr)
```

AST с фрагментами · строки 446–449

```
448 Возвращает !ObjectPtr.operator bool()
```

<a id="sym-1256930"></a>

## ObjectPtr_Private::Get

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 458 · function

```
T * ObjectPtr_Private::Get(const FObjectPtr & ObjectPtr)
```

AST · строки 458–461

```
460 Возвращает (T*)ObjectPtr.Get()
```

<a id="sym-1256931"></a>

## ObjectPtr_Private::IsObjectPtrNull

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 469 · function

```
bool ObjectPtr_Private::IsObjectPtrNull(const FObjectPtr & ObjectPtr)
```

AST с фрагментами · строки 469–478

```
471 Если (!IsObjectHandleTypeSafe(ObjectPtr.GetHandle()))
474   Возвращает true
477 Возвращает !ObjectPtr.operator bool()
```

<a id="sym-1256932"></a>

## ObjectPtr_Private::Get

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 485 · function

```
T * ObjectPtr_Private::Get(const FObjectPtr & ObjectPtr)
```

AST · строки 485–494

```
487 Если (!IsObjectHandleTypeSafe(ObjectPtr.GetHandle()))
490   Возвращает nullptr
493 Возвращает (T*)ObjectPtr.Get()
```

<a id="sym-1256933"></a>

## ObjectPtr_Private::ResolveTypeIsComplete

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 498 · prototype

```
char (&)[2] ObjectPtr_Private::ResolveTypeIsComplete(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1256934"></a>

## ObjectPtr_Private::ResolveTypeIsComplete

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 501 · prototype

```
char (&)[1] ObjectPtr_Private::ResolveTypeIsComplete(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1256935"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 534 · function

```
TObjectPtr::TObjectPtr()
```

AST · строки 534–537

```
535 Инициализирует — : ObjectPtr()
536 Пустое тело функции.
```

<a id="sym-1256936"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 540 · function

```
TObjectPtr::TObjectPtr(TObjectPtr<T> && Other)
```

AST · строки 540–543

```
541 Инициализирует — : ObjectPtr(MoveTemp(Other.ObjectPtr))
542 Пустое тело функции.
```

<a id="sym-1256937"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 544 · function

```
TObjectPtr::TObjectPtr(const TObjectPtr<T> & Other)
```

AST · строки 544–547

```
545 Инициализирует — : ObjectPtr(Other.ObjectPtr)
546 Пустое тело функции.
```

<a id="sym-1256938"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 549 · prototype

```
TObjectPtr::TObjectPtr(TObjectPtr<T> && Other)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256936)

<a id="sym-1256939"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 550 · prototype

```
TObjectPtr::TObjectPtr(const TObjectPtr<T> & Other)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256937)

<a id="sym-1256940"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 553 · function

```
TObjectPtr::TObjectPtr(ENoInit)
```

AST · строки 553–556

```
554 Инициализирует — : ObjectPtr(NoInit)
555 Пустое тело функции.
```

<a id="sym-1256941"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 558 · function

```
TObjectPtr::TObjectPtr(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 558–561

```
560 Пустое тело функции.
```

<a id="sym-1256942"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 563 · function

```
TObjectPtr::TObjectPtr(FObjectPtr ObjPtr)
```

AST · строки 563–566

```
564 Инициализирует — : ObjectPtr(ObjPtr)
565 Пустое тело функции.
```

<a id="sym-1256943"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 568 · function

```
TObjectPtr::TObjectPtr(EConstEval,T * Object)
```

AST · строки 568–571

```
569 Инициализирует — : ObjectPtr(static_cast<UObject*>(Object))
570 Пустое тело функции.
```

<a id="sym-1256944"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 574 · function

```
TObjectPtr::TObjectPtr(UE::CodeGen::ConstInit::TObjectRefParam<T> Ptr)
```

AST · строки 574–577

```
575 Инициализирует — : ObjectPtr(Ptr)
576 Пустое тело функции.
```

<a id="sym-1256945"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 584 · function

```
TObjectPtr::TObjectPtr(const TObjectPtr<U> & Other)
```

Передаёт управление IWYU_MARKUP_IMPLICIT_CAST с аргументами U, T. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 584–588

```
587 Вызывает IWYU_MARKUP_IMPLICIT_CAST(U, T)
```

<a id="sym-1256946"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 594 · function

```
TObjectPtr::TObjectPtr(const U & Object)
```

Границы Ctags · строки 594–597

```
596 Пустое тело функции.
```

<a id="sym-1256947"></a>

## TObjectPtr::TObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 599 · function

```
TObjectPtr::TObjectPtr(TPrivateObjectPtr<T> && PrivatePtr)
```

AST · строки 599–602

```
600 Инициализирует — : ObjectPtr(const_cast<UObject*>(PrivatePtr.Pointer))
601 Пустое тело функции.
```

<a id="sym-1256948"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 605 · function

```
TObjectPtr<T> & TObjectPtr::operator =(TObjectPtr<T> && Other)
```

Границы Ctags · строки 605–609

```
607 Записывает в ObjectPtr значение MoveTemp(Other.ObjectPtr)
608 Возвращает *this
```

<a id="sym-1256949"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 610 · function

```
TObjectPtr<T> & TObjectPtr::operator =(const TObjectPtr<T> & Other)
```

Границы Ctags · строки 610–614

```
612 Записывает в ObjectPtr значение Other.ObjectPtr
613 Возвращает *this
```

<a id="sym-1256950"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 616 · prototype

```
TObjectPtr<T> & TObjectPtr::operator =(TObjectPtr<T> &&)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256948)

<a id="sym-1256951"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 617 · prototype

```
TObjectPtr<T> & TObjectPtr::operator =(const TObjectPtr<T> &)
```

[Разбор связанной реализации](symbols-1257.md#sym-1256949)

<a id="sym-1256952"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 620 · function

```
TObjectPtr<T> & TObjectPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 620–624

```
622 Записывает в ObjectPtr значение nullptr
623 Возвращает *this
```

<a id="sym-1256953"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 630 · function

```
TObjectPtr<T> & TObjectPtr::operator =(const TObjectPtr<U> & Other)
```

Границы Ctags · строки 630–635

```
632 Вызывает IWYU_MARKUP_IMPLICIT_CAST(U, T)
633 Записывает в ObjectPtr значение Other.ObjectPtr
634 Возвращает *this
```

<a id="sym-1256954"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 641 · function

```
TObjectPtr<T> & TObjectPtr::operator =(U && Object)
```

Границы Ctags · строки 641–645

```
643 Записывает в ObjectPtr значение const_cast<std::remove_const_t<T>*>(ImplicitConv<T*>(Object))
644 Возвращает *this
```

<a id="sym-1256955"></a>

## TObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 647 · function

```
TObjectPtr<T> & TObjectPtr::operator =(TPrivateObjectPtr<T> && PrivatePtr)
```

Границы Ctags · строки 647–651

```
649 Записывает в ObjectPtr значение const_cast<UObject*>(PrivatePtr.Pointer)
650 Возвращает *this
```

<a id="sym-1256956"></a>

## TObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 658 · function

```
bool TObjectPtr::UEOpEquals(const TObjectPtr<U> & Other) const
```

AST · строки 658–673

```
660 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TYPE_SAFETY
663   Если (ObjectPtr_Private::IsObjectPtrNull<T>(ObjectPtr))
665     Возвращает ObjectPtr_Private::IsObjectPtrNull<U>(Other.ObjectPtr)
667   Иначе
667     Если (ObjectPtr_Private::IsObjectPtrNull<U>(Other.ObjectPtr))
669       Возвращает false
672 Возвращает ObjectPtr == Other.ObjectPtr
```

<a id="sym-1256957"></a>

## TObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 676 · function

```
bool TObjectPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

AST · строки 676–679

```
678 Возвращает ObjectPtr_Private::IsObjectPtrNull<T>(ObjectPtr)
```

<a id="sym-1256958"></a>

## TObjectPtr::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 686 · function

```
bool TObjectPtr::UEOpEquals(const U & Other) const
```

Возвращает результат ObjectPtr_Private::IsObjectPtrEqual с аргументами *this, Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает ObjectPtr_Private::IsObjectPtrEqual(*this, Other)
```

<a id="sym-1256959"></a>

## TObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 697 · function

```
T * TObjectPtr::Get() const
```

AST · строки 697–697

```
697 Возвращает ObjectPtr_Private::Get<T>(ObjectPtr)
```

<a id="sym-1256960"></a>

## TObjectPtr::GetClass

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 698 · function

```
UClass * TObjectPtr::GetClass() const
```

Возвращает результат ObjectPtr.GetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–698

```
698 Возвращает ObjectPtr.GetClass()
```

<a id="sym-1256961"></a>

## TObjectPtr::GetOuter

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 699 · function

```
TObjectPtr<UObject> TObjectPtr::GetOuter() const
```

AST · строки 699–703

```
701 Объявляет — FObjectPtr Ptr = ObjectPtr.GetOuter();
702 Возвращает TObjectPtr<UObject>(Ptr)
```

<a id="sym-1256962"></a>

## TObjectPtr::GetPackage

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 705 · function

```
TObjectPtr<UPackage> TObjectPtr::GetPackage() const
```

AST · строки 705–709

```
707 Объявляет — FObjectPtr Ptr = ObjectPtr.GetPackage();
708 Возвращает TObjectPtr<UPackage>(Ptr)
```

<a id="sym-1256963"></a>

## TObjectPtr::IsIn

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 711 · function

```
bool TObjectPtr::IsIn(FObjectPtr SomeOuter) const
```

Возвращает результат ObjectPtr.IsIn с аргументами SomeOuter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–714

```
713 Возвращает ObjectPtr.IsIn(SomeOuter)
```

<a id="sym-1256964"></a>

## TObjectPtr::IsIn

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 717 · function

```
bool TObjectPtr::IsIn(TObjectPtr<U> SomeOuter) const
```

Возвращает результат ObjectPtr.IsIn с аргументами SomeOuter.ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает ObjectPtr.IsIn(SomeOuter.ObjectPtr)
```

<a id="sym-1256965"></a>

## TObjectPtr::operator T*

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 722 · function

```
TObjectPtr::operator T*() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает Get()
```

<a id="sym-1256966"></a>

## TObjectPtr::operator U*

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 728 · function

```
TObjectPtr::operator U*() const
```

Границы Ctags · строки 728–731

```
730 Возвращает (U*)Get()
```

<a id="sym-1256967"></a>

## TObjectPtr::operator UPTRINT

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 732 · function

```
TObjectPtr::operator UPTRINT() const
```

Границы Ctags · строки 732–735

```
734 Возвращает (UPTRINT)Get()
```

<a id="sym-1256968"></a>

## TObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 736 · function

```
T * TObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает Get()
```

<a id="sym-1256969"></a>

## TObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 740 · function

```
T & TObjectPtr::operator *() const
```

Границы Ctags · строки 740–743

```
742 Возвращает *Get()
```

<a id="sym-1256970"></a>

## TObjectPtr::operator T*&

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 746 · function

```
TObjectPtr::operator T*&()
```

Возвращает результат GetInternalRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 746–749

```
748 Возвращает GetInternalRef()
```

<a id="sym-1256971"></a>

## TObjectPtr::operator !

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 751 · function

```
bool TObjectPtr::operator !() const
```

AST · строки 751–754

```
753 Возвращает ObjectPtr_Private::IsObjectPtrNull<T>(ObjectPtr)
```

<a id="sym-1256972"></a>

## TObjectPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 755 · function

```
TObjectPtr::operator bool() const
```

Границы Ctags · строки 755–758

```
757 Возвращает !ObjectPtr_Private::IsObjectPtrNull<T>(ObjectPtr)
```

<a id="sym-1256973"></a>

## TObjectPtr::IsResolved

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 759 · function

```
bool TObjectPtr::IsResolved() const
```

Возвращает результат ObjectPtr.IsResolved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает ObjectPtr.IsResolved()
```

<a id="sym-1256974"></a>

## TObjectPtr::IsRemote

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 764 · function

```
bool TObjectPtr::IsRemote() const
```

AST с фрагментами · строки 764–769

```
766 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ObjectPtr.IsRemote();
768 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1256975"></a>

## TObjectPtr::GetResidence

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 770 · function

```
EResidence TObjectPtr::GetResidence() const
```

Возвращает результат ObjectPtr.GetResidence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает ObjectPtr.GetResidence()
```

<a id="sym-1256976"></a>

## TObjectPtr::GetPath

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 774 · function

```
FString TObjectPtr::GetPath() const
```

Возвращает результат ObjectPtr.GetPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает ObjectPtr.GetPath()
```

<a id="sym-1256977"></a>

## TObjectPtr::GetPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 778 · function

```
FString TObjectPtr::GetPathName() const
```

Возвращает результат ObjectPtr.GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает ObjectPtr.GetPathName()
```

<a id="sym-1256978"></a>

## TObjectPtr::GetFName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 782 · function

```
FName TObjectPtr::GetFName() const
```

Возвращает результат ObjectPtr.GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает ObjectPtr.GetFName()
```

<a id="sym-1256979"></a>

## TObjectPtr::GetName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 786 · function

```
FString TObjectPtr::GetName() const
```

Возвращает результат ObjectPtr.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает ObjectPtr.GetName()
```

<a id="sym-1256980"></a>

## TObjectPtr::GetFullName

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 790 · function

```
FString TObjectPtr::GetFullName(EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

Возвращает результат ObjectPtr.GetFullName с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–793

```
792 Возвращает ObjectPtr.GetFullName(Flags)
```

<a id="sym-1256981"></a>

## TObjectPtr::GetHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 794 · function

```
FObjectHandle TObjectPtr::GetHandle() const
```

Возвращает результат ObjectPtr.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает ObjectPtr.GetHandle()
```

<a id="sym-1256982"></a>

## TObjectPtr::IsA

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 798 · function

```
bool TObjectPtr::IsA(const UClass * SomeBase) const
```

Возвращает результат ObjectPtr.IsA с аргументами SomeBase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает ObjectPtr.IsA(SomeBase)
```

<a id="sym-1256983"></a>

## TObjectPtr::IsA

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 803 · function

```
bool TObjectPtr::IsA() const
```

AST · строки 803–806

```
805 Возвращает ObjectPtr.IsA<U>()
```

<a id="sym-1256984"></a>

## TObjectPtr::GetPtrTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 808 · function

```
uint32 TObjectPtr::GetPtrTypeHash() const
```

Возвращает результат GetTypeHash с аргументами ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает GetTypeHash(ObjectPtr)
```

<a id="sym-1256985"></a>

## TObjectPtr::SerializePtrStructured

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 813 · function

```
void TObjectPtr::SerializePtrStructured(FStructuredArchiveSlot Slot)
```

AST · строки 813–816

```
815 Операция — Slot << ObjectPtr
```

<a id="sym-1256986"></a>

## TObjectPtr::GetAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 818 · function

```
TObjectPtr<T> & TObjectPtr::GetAccessTrackedObjectPtr()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 818–821

```
820 Возвращает *this
```

<a id="sym-1256987"></a>

## TObjectPtr::GetAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 823 · function

```
const TObjectPtr<T> & TObjectPtr::GetAccessTrackedObjectPtr() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 823–826

```
825 Возвращает *this
```

<a id="sym-1256988"></a>

## TObjectPtr::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 829 · function

```
FRemoteObjectId TObjectPtr::GetRemoteId() const
```

Возвращает результат ObjectPtr.GetRemoteId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает ObjectPtr.GetRemoteId()
```

<a id="sym-1256989"></a>

## TObjectPtr::GetNoReadNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 841 · function

```
T * TObjectPtr::GetNoReadNoCheck() const
```

AST · строки 841–841

```
841 Возвращает (T*)(UE::CoreUObject::Private::ResolveObjectHandleNoReadNoCheck(ObjectPtr.GetHandleRef()))
```

<a id="sym-1256990"></a>

## TObjectPtr::GetNoResolveNoCheck

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 842 · function

```
T * TObjectPtr::GetNoResolveNoCheck() const
```

AST · строки 842–842

```
842 Возвращает (T*)(UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(ObjectPtr.GetHandleRef()))
```

<a id="sym-1256991"></a>

## TObjectPtr::GetHandleRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 844 · function

```
UE_REWRITE FObjectHandle & TObjectPtr::GetHandleRef() const
```

Возвращает результат ObjectPtr.GetHandleRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 844–847

```
846 Возвращает ObjectPtr.GetHandleRef()
```

<a id="sym-1256992"></a>

## TObjectPtr::GetInternalRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 852 · function

```
T * & TObjectPtr::GetInternalRef()
```

Границы Ctags · строки 852–859

```
854 Вызывает ObjectPtr_Private::Get<T>(ObjectPtr)
855 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
856   Вызывает check(ObjectPtr.IsResolved())
858 Возвращает (T*&)ObjectPtr.GetHandleRef()
```

<a id="sym-1256993"></a>

## ObjectPtr_Private::Friend::GetPtrTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 895 · function

```
uint32 ObjectPtr_Private::Friend::GetPtrTypeHash(const TObjectPtr<T> & InObjectPtr)
```

Возвращает результат GetTypeHash с аргументами InObjectPtr.ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–898

```
897 Возвращает GetTypeHash(InObjectPtr.ObjectPtr)
```

<a id="sym-1256994"></a>

## ObjectPtr_Private::Friend::Serialize

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 901 · function

```
FArchive & ObjectPtr_Private::Friend::Serialize(FArchive & Ar,TObjectPtr<T> & InObjectPtr)
```

Границы Ctags · строки 901–921

```
903 Операция — Ar << InObjectPtr.ObjectPtr
904 Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
905   Если ( Ar.IsLoading() )
913     Объявляет — const UObject* Resolved = InObjectPtr;
914     Если (Resolved && !(InObjectPtr.template IsA<T>()))
916       Записывает в InObjectPtr значение nullptr
920 Возвращает Ar
```

<a id="sym-1256995"></a>

## ObjectPtr_Private::Friend::SerializePtrStructured

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 924 · function

```
void ObjectPtr_Private::Friend::SerializePtrStructured(FStructuredArchiveSlot Slot,TObjectPtr<T> & InObjectPtr)
```

AST · строки 924–927

```
926 Операция — Slot << InObjectPtr.ObjectPtr
```

<a id="sym-1256996"></a>

## ObjectPtr_Private::Friend::NoAccessTrackingGet

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 930 · function

```
T * ObjectPtr_Private::Friend::NoAccessTrackingGet(const TObjectPtr<T> & Ptr)
```

AST · строки 930–933

```
932 Возвращает reinterpret_cast<T*>(UE::CoreUObject::Private::ResolveObjectHandleNoRead(Ptr.ObjectPtr.GetHandleRef()))
```

<a id="sym-1256997"></a>

## ObjectPtr_Private::Friend::NoAccessTrackingGetNoResolve

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 936 · function

```
T * ObjectPtr_Private::Friend::NoAccessTrackingGetNoResolve(const TObjectPtr<T> & Ptr)
```

AST · строки 936–939

```
938 Возвращает reinterpret_cast<T*>(UE::CoreUObject::Private::NoResolveObjectHandleNoRead(Ptr.ObjectPtr.GetHandleRef()))
```

<a id="sym-1256998"></a>

## ObjectPtr_Private::Friend::GetHandleRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 942 · function

```
UE_REWRITE FObjectHandle & ObjectPtr_Private::Friend::GetHandleRef(FObjectPtr & Ptr)
```

Возвращает результат Ptr.GetHandleRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 942–945

```
944 Возвращает Ptr.GetHandleRef()
```

<a id="sym-1256999"></a>

## ObjectPtr_Private::Friend::GetHandleRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 948 · function

```
UE_REWRITE FObjectHandle & ObjectPtr_Private::Friend::GetHandleRef(TObjectPtr<T> & Ptr)
```

Возвращает результат Ptr.GetHandleRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 948–951

```
950 Возвращает Ptr.GetHandleRef()
```

<a id="sym-1257000"></a>

## ObjectPtr_Private::Friend::GetHandleRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 954 · prototype

```
FObjectHandle & ObjectPtr_Private::Friend::GetHandleRef(TNonAccessTrackedObjectPtr<T> & Ptr)
```

[Разбор связанной реализации](symbols-1258.md#sym-1257015)

