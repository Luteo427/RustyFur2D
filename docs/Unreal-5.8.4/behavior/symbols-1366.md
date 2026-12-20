# Записи 1365001–1366000

[По модулям](README.md) · [Предыдущий том](symbols-1365.md) · [Следующий том](symbols-1367.md)

<a id="sym-1365001"></a>

## IInterface_AnimCurveMetaData::SetCurveMetaDataMorphTarget

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 176 · prototype

```
void IInterface_AnimCurveMetaData::SetCurveMetaDataMorphTarget(FName CurveName,bool bOverrideMorphTarget)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365002"></a>

## IInterface_AnimCurveMetaData::SetCurveMetaDataBoneLinks

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 185 · prototype

```
void IInterface_AnimCurveMetaData::SetCurveMetaDataBoneLinks(FName CurveName,const TArray<FBoneReference> & BoneLinks,uint8 InMaxLOD,USkeleton * InSkeleton)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365003"></a>

## IInterface_AnimCurveMetaData::UnregisterOnCurveMetaDataChanged

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 191 · prototype

```
void IInterface_AnimCurveMetaData::UnregisterOnCurveMetaDataChanged(FDelegateHandle InHandle)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365004"></a>

## UAnimCurveMetaData::GetAssetRegistryTags

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 209 · prototype

```
void UAnimCurveMetaData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313266)

Комментарий исходника

```
UObject interface
```

<a id="sym-1365005"></a>

## UAnimCurveMetaData::GetAssetRegistryTags

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 211 · prototype

```
void UAnimCurveMetaData::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313265)

<a id="sym-1365006"></a>

## UAnimCurveMetaData::ForEachCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 215 · prototype

```
void UAnimCurveMetaData::ForEachCurveMetaData(const TFunctionRef<void (FName,const FCurveMetaData &)> & InFunction) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313268)

Комментарий исходника

```
IInterface_AnimCurveMetaData interface
```

<a id="sym-1365007"></a>

## UAnimCurveMetaData::GetNumCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 216 · function

```
int32 UAnimCurveMetaData::GetNumCurveMetaData() const
```

Возвращает результат CurveMetaData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает CurveMetaData.Num()
```

<a id="sym-1365008"></a>

## UAnimCurveMetaData::GetCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 217 · prototype

```
const FCurveMetaData * UAnimCurveMetaData::GetCurveMetaData(FName InCurveName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313269)

<a id="sym-1365009"></a>

## UAnimCurveMetaData::GetCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 218 · prototype

```
FCurveMetaData * UAnimCurveMetaData::GetCurveMetaData(FName InCurveName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313271)

<a id="sym-1365010"></a>

## UAnimCurveMetaData::AddCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 219 · prototype

```
bool UAnimCurveMetaData::AddCurveMetaData(FName InCurveName,bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313270)

<a id="sym-1365011"></a>

## UAnimCurveMetaData::GetCurveMetaDataNames

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 220 · prototype

```
void UAnimCurveMetaData::GetCurveMetaDataNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313272)

<a id="sym-1365012"></a>

## UAnimCurveMetaData::RefreshBoneIndices

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 221 · prototype

```
void UAnimCurveMetaData::RefreshBoneIndices(USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313273)

<a id="sym-1365013"></a>

## UAnimCurveMetaData::GetVersionNumber

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 222 · prototype

```
uint16 UAnimCurveMetaData::GetVersionNumber() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313274)

<a id="sym-1365014"></a>

## UAnimCurveMetaData::RenameCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 224 · prototype

```
bool UAnimCurveMetaData::RenameCurveMetaData(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313275)

<a id="sym-1365015"></a>

## UAnimCurveMetaData::RemoveCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 225 · prototype

```
bool UAnimCurveMetaData::RemoveCurveMetaData(FName CurveName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313276)

<a id="sym-1365016"></a>

## UAnimCurveMetaData::RemoveCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 226 · prototype

```
bool UAnimCurveMetaData::RemoveCurveMetaData(TArrayView<FName> CurveNames)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313277)

<a id="sym-1365017"></a>

## UAnimCurveMetaData::GetCurveMetaDataMaterial

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 227 · prototype

```
bool UAnimCurveMetaData::GetCurveMetaDataMaterial(FName CurveName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313278)

<a id="sym-1365018"></a>

## UAnimCurveMetaData::GetCurveMetaDataMorphTarget

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 228 · prototype

```
bool UAnimCurveMetaData::GetCurveMetaDataMorphTarget(FName CurveName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313279)

<a id="sym-1365019"></a>

## UAnimCurveMetaData::SetCurveMetaDataMaterial

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 229 · prototype

```
void UAnimCurveMetaData::SetCurveMetaDataMaterial(FName CurveName,bool bOverrideMaterial)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313280)

<a id="sym-1365020"></a>

## UAnimCurveMetaData::SetCurveMetaDataMorphTarget

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 230 · prototype

```
void UAnimCurveMetaData::SetCurveMetaDataMorphTarget(FName CurveName,bool bOverrideMorphTarget)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313281)

<a id="sym-1365021"></a>

## UAnimCurveMetaData::SetCurveMetaDataBoneLinks

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 231 · prototype

```
void UAnimCurveMetaData::SetCurveMetaDataBoneLinks(FName CurveName,const TArray<FBoneReference> & BoneLinks,uint8 InMaxLOD,USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313282)

<a id="sym-1365022"></a>

## UAnimCurveMetaData::RegisterOnCurveMetaDataChanged

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 232 · prototype

```
FDelegateHandle UAnimCurveMetaData::RegisterOnCurveMetaDataChanged(const FSimpleMulticastDelegate::FDelegate & InOnCurveMetaDataChanged)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313283)

<a id="sym-1365023"></a>

## UAnimCurveMetaData::UnregisterOnCurveMetaDataChanged

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 233 · prototype

```
void UAnimCurveMetaData::UnregisterOnCurveMetaDataChanged(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313284)

<a id="sym-1365024"></a>

## UAnimCurveMetaData::IncreaseVersionNumber

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 237 · prototype

```
void UAnimCurveMetaData::IncreaseVersionNumber()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313285)

Комментарий исходника

```
Increase the version number on changes
```

<a id="sym-1365025"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 37 · prototype

```
ENUM_RANGE_BY_COUNT(EAnimCurveType,EAnimCurveType::MaxAnimCurveType)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1365026"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 61 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(EAnimAssetCurveFlags,AACF_DriveMorphTarget_DEPRECATED,AACF_Disabled)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-1365027"></a>

## FAnimCurveParam::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 67 · prototype

```
FAnimCurveParam::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365028"></a>

## FAnimCurveParam::FAnimCurveParam

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 75 · function

```
FAnimCurveParam::FAnimCurveParam()
```

AST · строки 75–77

```
76 Инициализирует — : UID(SmartName::MaxUID)
77 Пустое тело функции.
```

<a id="sym-1365029"></a>

## FAnimCurveParam::Initialize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 80 · function

```
void FAnimCurveParam::Initialize(USkeleton * Skeleton)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1365030"></a>

## FAnimCurveParam::IsValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 83 · function

```
bool FAnimCurveParam::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1365031"></a>

## FAnimCurveParam::IsValidToEvaluate

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 86 · function

```
bool FAnimCurveParam::IsValidToEvaluate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-1365032"></a>

## FAnimCurveBase::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 94 · prototype

```
FAnimCurveBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365033"></a>

## FAnimCurveBase::FAnimCurveBase

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 126 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimCurveBase::FAnimCurveBase()
```

AST · строки 126–132

```
127 Инициализирует — : CurveTypeFlags(0)
129 Ветка препроцессора — #if WITH_EDITORONLY_DATA
130   Записывает в Color значение MakeColor(CurveName)
```

<a id="sym-1365034"></a>

## FAnimCurveBase::FAnimCurveBase

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 134 · function

```
FAnimCurveBase::FAnimCurveBase(FName InName,int32 InCurveTypeFlags)
```

AST · строки 134–141

```
135 Инициализирует — : CurveName(InName) , CurveTypeFlags(InCurveTypeFlags)
138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
139   Записывает в Color значение MakeColor(CurveName)
```

<a id="sym-1365035"></a>

## FAnimCurveBase::FAnimCurveBase

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 144 · function

```
FAnimCurveBase::FAnimCurveBase(FSmartName InName,int32 InCurveTypeFlags)
```

AST · строки 144–151

```
145 Инициализирует — : CurveName(InName.DisplayName) , CurveTypeFlags(InCurveTypeFlags)
148 Ветка препроцессора — #if WITH_EDITORONLY_DATA
149   Записывает в Color значение MakeColor(CurveName)
```

<a id="sym-1365036"></a>

## FAnimCurveBase::PostSerializeFixup

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 155 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAnimCurveBase::PostSerializeFixup(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313286)

Комментарий исходника

```
This allows loading data that was saved between VER_UE4_SKELETON_ADD_SMARTNAMES and FFrameworkObjectVersion::SmartNameRefactor
```

<a id="sym-1365037"></a>

## FAnimCurveBase::Serialize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 157 · prototype

```
bool FAnimCurveBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313287)

<a id="sym-1365038"></a>

## FAnimCurveBase::PostSerialize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 158 · prototype

```
void FAnimCurveBase::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313288)

<a id="sym-1365039"></a>

## FAnimCurveBase::SetCurveTypeFlag

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 163 · prototype

```
void FAnimCurveBase::SetCurveTypeFlag(EAnimAssetCurveFlags InFlag,bool bValue)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313289)

Комментарий исходника

```
Set InFlag to bValue
```

<a id="sym-1365040"></a>

## FAnimCurveBase::ToggleCurveTypeFlag

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 168 · prototype

```
void FAnimCurveBase::ToggleCurveTypeFlag(EAnimAssetCurveFlags InFlag)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313290)

Комментарий исходника

```
Toggle the value of the specified flag
```

<a id="sym-1365041"></a>

## FAnimCurveBase::GetCurveTypeFlag

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 173 · prototype

```
bool FAnimCurveBase::GetCurveTypeFlag(EAnimAssetCurveFlags InFlag) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313291)

Комментарий исходника

```
Return true if InFlag is set, false otherwise
```

<a id="sym-1365042"></a>

## FAnimCurveBase::SetCurveTypeFlags

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 179 · prototype

```
void FAnimCurveBase::SetCurveTypeFlags(int32 NewCurveTypeFlags)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313292)

Комментарий исходника

```
Set CurveTypeFlags to NewCurveTypeFlags
This just overwrites CurveTypeFlags
```

<a id="sym-1365043"></a>

## FAnimCurveBase::GetCurveTypeFlags

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 183 · prototype

```
int32 FAnimCurveBase::GetCurveTypeFlags() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313293)

Комментарий исходника

```
returns CurveTypeFlags
```

<a id="sym-1365044"></a>

## FAnimCurveBase::GetName

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 186 · function

```
FName FAnimCurveBase::GetName() const
```

AST · строки 186–189

```
188 Возвращает CurveName
```

<a id="sym-1365045"></a>

## FAnimCurveBase::SetName

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 192 · function

```
void FAnimCurveBase::SetName(FName InName)
```

Выполняет присваивание CurveName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в CurveName значение InName
```

<a id="sym-1365046"></a>

## FAnimCurveBase::GetColor

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 199 · function

```
FLinearColor FAnimCurveBase::GetColor() const
```

AST · строки 199–199

```
199 Возвращает Color
```

<a id="sym-1365047"></a>

## FAnimCurveBase::MakeColor

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 202 · prototype

```
FLinearColor FAnimCurveBase::MakeColor(const FName & CurveName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313294)

Комментарий исходника

```
Make an initial color
```

<a id="sym-1365048"></a>

## FFloatCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 219 · prototype

```
FFloatCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365049"></a>

## FFloatCurve::FFloatCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 226 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FFloatCurve::FFloatCurve()
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1365050"></a>

## FFloatCurve::FFloatCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 229 · function

```
FFloatCurve::FFloatCurve(FSmartName InName,int32 InCurveTypeFlags)
```

AST · строки 229–232

```
230 Инициализирует — : FAnimCurveBase(InName, InCurveTypeFlags)
231 Пустое тело функции.
```

<a id="sym-1365051"></a>

## FFloatCurve::FFloatCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 234 · function

```
FFloatCurve::FFloatCurve(FName InName,int32 InCurveTypeFlags)
```

AST · строки 234–237

```
235 Инициализирует — : FAnimCurveBase(InName, InCurveTypeFlags)
236 Пустое тело функции.
```

<a id="sym-1365052"></a>

## FFloatCurve::CopyCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 241 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FFloatCurve::CopyCurve(const FFloatCurve & SourceCurve)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313295)

Комментарий исходника

```
we don't want to have = operator. This only copies curves, but leaving naming and everything else intact.
```

<a id="sym-1365053"></a>

## FFloatCurve::Evaluate

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 242 · prototype

```
float FFloatCurve::Evaluate(float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313296)

<a id="sym-1365054"></a>

## FFloatCurve::UpdateOrAddKey

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 243 · prototype

```
void FFloatCurve::UpdateOrAddKey(float NewKey,float CurrentTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313297)

<a id="sym-1365055"></a>

## FFloatCurve::GetKeys

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 244 · prototype

```
void FFloatCurve::GetKeys(TArray<float> & OutTimes,TArray<float> & OutValues) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313298)

<a id="sym-1365056"></a>

## FFloatCurve::Resize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 245 · prototype

```
void FFloatCurve::Resize(float NewLength,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313299)

<a id="sym-1365057"></a>

## FVectorCurve::FVectorCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 275 · function

```
FVectorCurve::FVectorCurve()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1365058"></a>

## FVectorCurve::FVectorCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 277 · function

```
FVectorCurve::FVectorCurve(FName InName,int32 InCurveTypeFlags)
```

AST · строки 277–280

```
278 Инициализирует — : FAnimCurveBase(InName, InCurveTypeFlags)
279 Пустое тело функции.
```

<a id="sym-1365059"></a>

## FVectorCurve::CopyCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 283 · prototype

```
void FVectorCurve::CopyCurve(const FVectorCurve & SourceCurve)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313300)

Комментарий исходника

```
we don't want to have = operator. This only copies curves, but leaving naming and everything else intact.
```

<a id="sym-1365060"></a>

## FVectorCurve::Evaluate

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 284 · prototype

```
FVector FVectorCurve::Evaluate(float CurrentTime,float BlendWeight) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313301)

<a id="sym-1365061"></a>

## FVectorCurve::UpdateOrAddKey

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 285 · prototype

```
void FVectorCurve::UpdateOrAddKey(const FVector & NewKey,float CurrentTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313302)

<a id="sym-1365062"></a>

## FVectorCurve::GetKeys

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 286 · prototype

```
void FVectorCurve::GetKeys(TArray<float> & OutTimes,TArray<FVector> & OutValues) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313303)

<a id="sym-1365063"></a>

## FVectorCurve::DoesContainKey

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 287 · function

```
bool FVectorCurve::DoesContainKey() const
```

AST · строки 287–287

```
287 Возвращает (FloatCurves[0].GetNumKeys() > 0 || FloatCurves[1].GetNumKeys() > 0 || FloatCurves[2].GetNumKeys() > 0)
```

<a id="sym-1365064"></a>

## FVectorCurve::Resize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 288 · prototype

```
void FVectorCurve::Resize(float NewLength,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313304)

<a id="sym-1365065"></a>

## FVectorCurve::GetNumKeys

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 289 · prototype

```
int32 FVectorCurve::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313305)

<a id="sym-1365066"></a>

## FTransformCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 305 · prototype

```
FTransformCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365067"></a>

## FTransformCurve::FTransformCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 321 · function

```
FTransformCurve::FTransformCurve()
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-1365068"></a>

## FTransformCurve::FTransformCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 323 · function

```
FTransformCurve::FTransformCurve(FName InName,int32 InCurveTypeFlags)
```

AST · строки 323–326

```
324 Инициализирует — : FAnimCurveBase(InName, InCurveTypeFlags)
325 Пустое тело функции.
```

<a id="sym-1365069"></a>

## FTransformCurve::CopyCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 329 · prototype

```
void FTransformCurve::CopyCurve(const FTransformCurve & SourceCurve)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313306)

Комментарий исходника

```
we don't want to have = operator. This only copies curves, but leaving naming and everything else intact.
```

<a id="sym-1365070"></a>

## FTransformCurve::Evaluate

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 330 · prototype

```
FTransform FTransformCurve::Evaluate(float CurrentTime,float BlendWeight) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313307)

<a id="sym-1365071"></a>

## FTransformCurve::UpdateOrAddKey

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 331 · prototype

```
void FTransformCurve::UpdateOrAddKey(const FTransform & NewKey,float CurrentTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313308)

<a id="sym-1365072"></a>

## FTransformCurve::GetKeys

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 332 · prototype

```
void FTransformCurve::GetKeys(TArray<float> & OutTimes,TArray<FTransform> & OutValues) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313309)

<a id="sym-1365073"></a>

## FTransformCurve::Resize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 333 · prototype

```
void FTransformCurve::Resize(float NewLength,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313310)

<a id="sym-1365074"></a>

## FTransformCurve::GetVectorCurveByIndex

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 335 · prototype

```
const FVectorCurve * FTransformCurve::GetVectorCurveByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313311)

<a id="sym-1365075"></a>

## FTransformCurve::GetVectorCurveByIndex

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 336 · prototype

```
FVectorCurve * FTransformCurve::GetVectorCurveByIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313312)

<a id="sym-1365076"></a>

## FCachedFloatCurve::IsValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 360 · prototype

```
bool FCachedFloatCurve::IsValid(const UAnimSequenceBase * InAnimSequence) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313313)

<a id="sym-1365077"></a>

## FCachedFloatCurve::GetValueAtPosition

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 361 · prototype

```
float FCachedFloatCurve::GetValueAtPosition(const UAnimSequenceBase * InAnimSequence,const float & InPosition) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313314)

<a id="sym-1365078"></a>

## FCachedFloatCurve::GetFloatCurve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 362 · prototype

```
const FFloatCurve * FCachedFloatCurve::GetFloatCurve(const UAnimSequenceBase * InAnimSequence) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313315)

<a id="sym-1365079"></a>

## FCachedFloatCurve::GetAnimCurveUID

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 366 · function

```
SmartName::UID_Type FCachedFloatCurve::GetAnimCurveUID(const UAnimSequenceBase * InAnimSequence) const
```

AST · строки 366–366

```
366 Возвращает 0
```

<a id="sym-1365080"></a>

## FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 379 · function

```
FCurveElement::FCurveElement(float InValue)
```

AST · строки 379–382

```
380 Инициализирует — : Value(InValue) , bValid (true)
382 Пустое тело функции.
```

<a id="sym-1365081"></a>

## FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 384 · function

```
FCurveElement::FCurveElement()
```

AST · строки 384–387

```
385 Инициализирует — : Value(0.f) , bValid(false)
387 Пустое тело функции.
```

<a id="sym-1365082"></a>

## FCurveElement::IsValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 389 · function

```
bool FCurveElement::IsValid() const
```

AST · строки 389–392

```
391 Возвращает bValid
```

<a id="sym-1365083"></a>

## FCurveElement::SetValue

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 394 · function

```
void FCurveElement::SetValue(float InValue)
```

AST · строки 394–398

```
396 Записывает в Value значение InValue
397 Записывает в bValid значение true
```

<a id="sym-1365084"></a>

## UE::Anim::FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 407 · prototype

```
UE::Anim::FCurveElement::FCurveElement()
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365085"></a>

## UE::Anim::FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 409 · function

```
UE::Anim::FCurveElement::FCurveElement(FName InName)
```

AST · строки 409–411

```
410 Инициализирует — : Name(InName)
411 Пустое тело функции.
```

<a id="sym-1365086"></a>

## UE::Anim::FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 413 · function

```
UE::Anim::FCurveElement::FCurveElement(FName InName,float InValue)
```

AST · строки 413–416

```
414 Инициализирует — : Name(InName) , Value(InValue)
416 Пустое тело функции.
```

<a id="sym-1365087"></a>

## UE::Anim::FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 418 · function

```
UE::Anim::FCurveElement::FCurveElement(FName InName,ECurveElementFlags InFlags)
```

AST · строки 418–421

```
419 Инициализирует — : Name(InName) , Flags(InFlags)
421 Пустое тело функции.
```

<a id="sym-1365088"></a>

## UE::Anim::FCurveElement::FCurveElement

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 423 · function

```
UE::Anim::FCurveElement::FCurveElement(FName InName,float InValue,ECurveElementFlags InFlags)
```

AST · строки 423–427

```
424 Инициализирует — : Name(InName) , Value(InValue) , Flags(InFlags)
427 Пустое тело функции.
```

<a id="sym-1365089"></a>

## UE::Anim::FCurveElementIndexed::FCurveElementIndexed

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 438 · prototype

```
UE::Anim::FCurveElementIndexed::FCurveElementIndexed()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365090"></a>

## UE::Anim::FCurveElementIndexed::FCurveElementIndexed

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 440 · function

```
UE::Anim::FCurveElementIndexed::FCurveElementIndexed(FName InName,int32 InIndex)
```

AST · строки 440–443

```
441 Инициализирует — : UE::Anim::FCurveElement(InName) , Index(InIndex)
443 Пустое тело функции.
```

<a id="sym-1365091"></a>

## TBaseBlendedCurve::InitFrom

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 493 · function

```
void TBaseBlendedCurve::InitFrom(TArray<uint16> const * InUIDToArrayIndexLUT)
```

AST · строки 493–498

```
495 Вызывает Super::Elements.Reset()
496 Записывает в Filter значение nullptr
497 Записывает в Super::bSorted значение false
```

<a id="sym-1365092"></a>

## TBaseBlendedCurve::InitFrom

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 502 · function

```
void TBaseBlendedCurve::InitFrom(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & InCurveToInitFrom)
```

AST · строки 502–512

```
504 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_InitFrom)
506 Если (ensure(&InCurveToInitFrom != this))
508   Вызывает Super::Elements.Reset()
509   Записывает в Super::bSorted значение false
510   Записывает в Filter значение InCurveToInitFrom.Filter
```

<a id="sym-1365093"></a>

## TBaseBlendedCurve::InvalidateCurveWeight

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 515 · function

```
void TBaseBlendedCurve::InvalidateCurveWeight(SmartName::UID_Type InUid)
```

AST · строки 515–517

```
516 Пустое тело функции.
```

<a id="sym-1365094"></a>

## TBaseBlendedCurve::InvalidateCurveWeight

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 520 · function

```
void TBaseBlendedCurve::InvalidateCurveWeight(FName InName)
```

AST · строки 520–527

```
522 Объявляет — const int32 ElementIndex = Super::IndexOf(InName);
523 Если (ElementIndex != INDEX_NONE)
525   Вызывает Super::Elements.RemoveAt(ElementIndex)
```

<a id="sym-1365095"></a>

## TBaseBlendedCurve::Set

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 530 · function

```
void TBaseBlendedCurve::Set(SmartName::UID_Type InUid,float InValue)
```

AST · строки 530–532

```
531 Пустое тело функции.
```

<a id="sym-1365096"></a>

## TBaseBlendedCurve::Set

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 541 · function

```
void TBaseBlendedCurve::Set(FName InName,float InValue)
```

AST · строки 541–551

```
543 Если (ElementType* CurveElement = Super::Find(InName))
545   Записывает в CurveElement->Value значение InValue
547 Иначе
549   Вызывает Super::Add(InName, InValue)
```

<a id="sym-1365097"></a>

## TBaseBlendedCurve::SetFlags

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 561 · function

```
void TBaseBlendedCurve::SetFlags(FName InName,UE::Anim::ECurveElementFlags InFlags)
```

AST · строки 561–571

```
563 Если (ElementType* CurveElement = Super::Find(InName))
565   Записывает в CurveElement->Flags значение InFlags
567 Иначе
569   Вызывает Super::Add(InName, InFlags)
```

<a id="sym-1365098"></a>

## TBaseBlendedCurve::Get

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 574 · function

```
float TBaseBlendedCurve::Get(SmartName::UID_Type InUid) const
```

AST · строки 574–577

```
576 Возвращает 0.f
```

<a id="sym-1365099"></a>

## TBaseBlendedCurve::Get

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 586 · function

```
float TBaseBlendedCurve::Get(FName InName) const
```

AST · строки 586–593

```
588 Если (const ElementType* CurveElement = Super::Find(InName))
590   Возвращает CurveElement->Value
592 Возвращает 0.0f
```

<a id="sym-1365100"></a>

## TBaseBlendedCurve::GetFlags

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 601 · function

```
UE::Anim::ECurveElementFlags TBaseBlendedCurve::GetFlags(FName InName) const
```

AST · строки 601–608

```
603 Если (const ElementType* CurveElement = Super::Find(InName))
605   Возвращает CurveElement->Flags
607 Возвращает UE::Anim::ECurveElementFlags::None
```

<a id="sym-1365101"></a>

## TBaseBlendedCurve::Get

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 611 · function

```
float TBaseBlendedCurve::Get(SmartName::UID_Type InUid,bool & OutIsValid,float InDefaultValue=0.f) const
```

AST · строки 611–614

```
613 Возвращает 0.0f
```

<a id="sym-1365102"></a>

## TBaseBlendedCurve::Get

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 625 · function

```
float TBaseBlendedCurve::Get(FName InName,bool & OutHasElement,float InDefaultValue=0.0f) const
```

AST · строки 625–635

```
627 Если (const ElementType* CurveElement = Super::Find(InName))
629   Записывает в OutHasElement значение true
630   Возвращает CurveElement->Value
633 Записывает в OutHasElement значение false
634 Возвращает InDefaultValue
```

<a id="sym-1365103"></a>

## TBaseBlendedCurve::Mirror

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 644 · function

```
void TBaseBlendedCurve::Mirror(FName InName0,FName InName1)
```

AST · строки 644–667

```
646 Объявляет — ElementType* CurveElement0 = Super::Find(InName0);
647 Объявляет — ElementType* CurveElement1 = Super::Find(InName1);
650 Если (CurveElement0 && CurveElement1)
652   Вызывает Swap(CurveElement0->Value, CurveElement1->Value)
653   Вызывает Swap(CurveElement0->Flags, CurveElement1->Flags)
656 Иначе
656   Если (CurveElement0)
658     Записывает в CurveElement0->Name значение InName1
659     Записывает в Super::bSorted значение false
662   Иначе
662     Если (CurveElement1)
664       Записывает в CurveElement1->Name значение InName0
665       Записывает в Super::bSorted значение false
```

<a id="sym-1365104"></a>

## TBaseBlendedCurve::GetArrayIndexByUID

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 670 · function

```
int32 TBaseBlendedCurve::GetArrayIndexByUID(SmartName::UID_Type InUid) const
```

AST · строки 670–673

```
672 Возвращает INDEX_NONE
```

<a id="sym-1365105"></a>

## TBaseBlendedCurve::IsEnabled

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 676 · function

```
bool TBaseBlendedCurve::IsEnabled(SmartName::UID_Type InUid) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 676–679

```
678 Возвращает false
```

<a id="sym-1365106"></a>

## TBaseBlendedCurve::GetValidElementCount

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 682 · function

```
int32 TBaseBlendedCurve::GetValidElementCount(TArray<uint16> const * InUIDToArrayIndexLUT)
```

AST · строки 682–685

```
684 Возвращает 0
```

<a id="sym-1365107"></a>

## TBaseBlendedCurve::Lerp

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 692 · function

```
void TBaseBlendedCurve::Lerp(const TBaseBlendedCurve<AllocatorA,ElementTypeA> & A,const TBaseBlendedCurve<AllocatorB,ElementTypeB> & B,float Alpha)
```

AST · строки 692–715

```
694 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_Lerp)
696 Если (!FAnimWeight::IsRelevant(FMath::Abs(Alpha)))
699   Вызывает Override(A)
701 Иначе
701   Если (!FAnimWeight::IsRelevant(FMath::Abs(Alpha - 1.0f)))
704     Вызывает Override(B)
706   Иначе
709     Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, A, B, [&Alpha](ElementType& OutResult, const ElementTypeA& InElement0, const ElementTypeB& InElement1, UE::Anim::ENamedValueUnionFlags InFlags) { OutResult.Value = FMath::Lerp(InElement0.Value, InElement1.Value, Alpha); OutResult.Flags = InElement0.Flags | InElement1.Flags; })
```

<a id="sym-1365108"></a>

## TBaseBlendedCurve::Lerp::__anon2d2f888f0502

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 710 · function

```
TBaseBlendedCurve::Lerp::__anon2d2f888f0502(ElementType& OutResult, const ElementTypeA& InElement0, const ElementTypeB& InElement1, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 710–713

```
709 Захват лямбды — [&Alpha]
711 Записывает в OutResult.Value значение FMath::Lerp(InElement0.Value, InElement1.Value, Alpha)
712 Записывает в OutResult.Flags значение InElement0.Flags | InElement1.Flags
```

<a id="sym-1365109"></a>

## TBaseBlendedCurve::LerpTo

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 721 · function

```
void TBaseBlendedCurve::LerpTo(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & Other,float Alpha)
```

AST · строки 721–743

```
723 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_LerpTo)
725 Если (!FAnimWeight::IsRelevant(FMath::Abs(Alpha)))
727   Завершает вызов без значения
729 Иначе
729   Если (!FAnimWeight::IsRelevant(FMath::Abs(Alpha - 1.0f)))
732     Вызывает Override(Other)
734   Иначе
737     Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, Other, [&Alpha](ElementType& InOutThisElement, const OtherElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutThisElement.Value = FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Alpha); InOutThisElement.Flags |= InOtherElement.Flags; })
```

<a id="sym-1365110"></a>

## TBaseBlendedCurve::LerpTo::__anon2d2f888f0602

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 738 · function

```
TBaseBlendedCurve::LerpTo::__anon2d2f888f0602(ElementType& InOutThisElement, const OtherElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 738–741

```
737 Захват лямбды — [&Alpha]
739 Записывает в InOutThisElement.Value значение FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Alpha)
740 Обновляет InOutThisElement.Flags операцией |= с InOtherElement.Flags
```

<a id="sym-1365111"></a>

## TBaseBlendedCurve::LerpValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 749 · function

```
void TBaseBlendedCurve::LerpValid(const TBaseBlendedCurve<AllocatorA,ElementTypeA> & A,const TBaseBlendedCurve<AllocatorB,ElementTypeB> & B,float Alpha)
```

AST · строки 749–772

```
751 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_LerpValid)
754 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, A, B, [&Alpha](UE::Anim::FCurveElement& OutResult, const ElementTypeA& InElement0, const ElementTypeB& InElement1, UE::Anim::ENamedValueUnionFlags InFlags) { if (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid)) { OutResult.Value = FMath::Lerp(InElement0.Value, InElement1.Value, Alpha); OutResult.Flags = InElement0.Flags | InElement1.Flags; } else if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg0)) { OutResult.Value = InElement0.Value; OutResult.Flags = InElement0.Flags; } else if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { OutResult.Value = InElement1.Value; OutResult.Flags = InElement1.Flags; } })
```

<a id="sym-1365112"></a>

## TBaseBlendedCurve::LerpValid::__anon2d2f888f0702

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 755 · function

```
TBaseBlendedCurve::LerpValid::__anon2d2f888f0702(UE::Anim::FCurveElement& OutResult, const ElementTypeA& InElement0, const ElementTypeB& InElement1, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 755–771

```
754 Захват лямбды — [&Alpha]
756 Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid))
758   Записывает в OutResult.Value значение FMath::Lerp(InElement0.Value, InElement1.Value, Alpha)
759   Записывает в OutResult.Flags значение InElement0.Flags | InElement1.Flags
761 Иначе
761   Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg0))
763     Записывает в OutResult.Value значение InElement0.Value
764     Записывает в OutResult.Flags значение InElement0.Flags
766   Иначе
766     Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
768       Записывает в OutResult.Value значение InElement1.Value
769       Записывает в OutResult.Flags значение InElement1.Flags
```

<a id="sym-1365113"></a>

## TBaseBlendedCurve::LerpToValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 778 · function

```
void TBaseBlendedCurve::LerpToValid(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & Other,float Alpha)
```

AST · строки 778–796

```
780 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_LerpToValid)
783 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, Other, [&Alpha](ElementType& InOutThisElement, const OtherElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid)) { InOutThisElement.Value = FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Alpha); InOutThisElement.Flags |= InOtherElement.Flags; } else if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutThisElement.Value = InOtherElement.Value; InOutThisElement.Flags = InOtherElement.Flags; } })
```

<a id="sym-1365114"></a>

## TBaseBlendedCurve::LerpToValid::__anon2d2f888f0802

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 784 · function

```
TBaseBlendedCurve::LerpToValid::__anon2d2f888f0802(ElementType& InOutThisElement, const OtherElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 784–795

```
783 Захват лямбды — [&Alpha]
785 Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid))
787   Записывает в InOutThisElement.Value значение FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Alpha)
788   Обновляет InOutThisElement.Flags операцией |= с InOtherElement.Flags
790 Иначе
790   Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
792     Записывает в InOutThisElement.Value значение InOtherElement.Value
793     Записывает в InOutThisElement.Flags значение InOtherElement.Flags
```

<a id="sym-1365115"></a>

## TBaseBlendedCurve::ConvertToAdditive

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 802 · function

```
void TBaseBlendedCurve::ConvertToAdditive(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & BaseCurve)
```

AST · строки 802–811

```
804 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_ConvertToAdditive)
806 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, BaseCurve, [](ElementType& InOutThisElement, const OtherElementType& InBaseCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutThisElement.Value -= InBaseCurveElement.Value; InOutThisElement.Flags |= InBaseCurveElement.Flags; })
```

<a id="sym-1365116"></a>

## TBaseBlendedCurve::ConvertToAdditive::__anon2d2f888f0902

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 807 · function

```
TBaseBlendedCurve::ConvertToAdditive::__anon2d2f888f0902(ElementType& InOutThisElement, const OtherElementType& InBaseCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 807–810

```
806 Захват лямбды — []
808 Обновляет InOutThisElement.Value операцией -= с InBaseCurveElement.Value
809 Обновляет InOutThisElement.Flags операцией |= с InBaseCurveElement.Flags
```

<a id="sym-1365117"></a>

## TBaseBlendedCurve::Accumulate

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 817 · function

```
void TBaseBlendedCurve::Accumulate(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & AdditiveCurve,float Weight)
```

AST · строки 817–829

```
819 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_Accumulate)
821 Если (FAnimWeight::IsRelevant(Weight))
823   Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, AdditiveCurve, [Weight](ElementType& InOutThisElement, const OtherElementType& InAdditiveCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutThisElement.Value += InAdditiveCurveElement.Value * Weight; InOutThisElement.Flags |= InAdditiveCurveElement.Flags; })
```

<a id="sym-1365118"></a>

## TBaseBlendedCurve::Accumulate::__anon2d2f888f0a02

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 824 · function

```
TBaseBlendedCurve::Accumulate::__anon2d2f888f0a02(ElementType& InOutThisElement, const OtherElementType& InAdditiveCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 824–827

```
823 Захват лямбды — [Weight]
825 Обновляет InOutThisElement.Value операцией += с InAdditiveCurveElement.Value * Weight
826 Обновляет InOutThisElement.Flags операцией |= с InAdditiveCurveElement.Flags
```

<a id="sym-1365119"></a>

## TBaseBlendedCurve::UseMaxValue

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 835 · function

```
void TBaseBlendedCurve::UseMaxValue(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & CurveToCombine)
```

AST · строки 835–852

```
837 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_UseMaxValue)
839 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, CurveToCombine, [](ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid)) { InOutThisElement.Value = FMath::Max(InOutThisElement.Value, InCurveToCombineElement.Value); InOutThisElement.Flags |= InCurveToCombineElement.Flags; } else if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutThisElement.Value = InCurveToCombineElement.Value; InOutThisElement.Flags = InCurveToCombineElement.Flags; } })
```

<a id="sym-1365120"></a>

## TBaseBlendedCurve::UseMaxValue::__anon2d2f888f0b02

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 840 · function

```
TBaseBlendedCurve::UseMaxValue::__anon2d2f888f0b02(ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 840–851

```
839 Захват лямбды — []
841 Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid))
843   Записывает в InOutThisElement.Value значение FMath::Max(InOutThisElement.Value, InCurveToCombineElement.Value)
844   Обновляет InOutThisElement.Flags операцией |= с InCurveToCombineElement.Flags
846 Иначе
846   Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
848     Записывает в InOutThisElement.Value значение InCurveToCombineElement.Value
849     Записывает в InOutThisElement.Flags значение InCurveToCombineElement.Flags
```

<a id="sym-1365121"></a>

## TBaseBlendedCurve::UseMinValue

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 858 · function

```
void TBaseBlendedCurve::UseMinValue(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & CurveToCombine)
```

AST · строки 858–875

```
860 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_UseMinValue)
862 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, CurveToCombine, [](ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid)) { InOutThisElement.Value = FMath::Min(InOutThisElement.Value, InCurveToCombineElement.Value); InOutThisElement.Flags |= InCurveToCombineElement.Flags; } else if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutThisElement.Value = InCurveToCombineElement.Value; InOutThisElement.Flags = InCurveToCombineElement.Flags; } })
```

<a id="sym-1365122"></a>

## TBaseBlendedCurve::UseMinValue::__anon2d2f888f0c02

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 863 · function

```
TBaseBlendedCurve::UseMinValue::__anon2d2f888f0c02(ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 863–874

```
862 Захват лямбды — []
864 Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::BothArgsValid))
866   Записывает в InOutThisElement.Value значение FMath::Min(InOutThisElement.Value, InCurveToCombineElement.Value)
867   Обновляет InOutThisElement.Flags операцией |= с InCurveToCombineElement.Flags
869 Иначе
869   Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
871     Записывает в InOutThisElement.Value значение InCurveToCombineElement.Value
872     Записывает в InOutThisElement.Flags значение InCurveToCombineElement.Flags
```

<a id="sym-1365123"></a>

## TBaseBlendedCurve::CombinePreserved

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 882 · function

```
void TBaseBlendedCurve::CombinePreserved(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & CurveToCombine)
```

AST · строки 882–894

```
884 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_CombinePreserved)
886 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, CurveToCombine, [](ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags) { if(!EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg0)) { InOutThisElement.Value = InCurveToCombineElement.Value; InOutThisElement.Flags = InCurveToCombineElement.Flags; } })
```

<a id="sym-1365124"></a>

## TBaseBlendedCurve::CombinePreserved::__anon2d2f888f0d02

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 887 · function

```
TBaseBlendedCurve::CombinePreserved::__anon2d2f888f0d02(ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 887–893

```
886 Захват лямбды — []
888 Если (!EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg0))
890   Записывает в InOutThisElement.Value значение InCurveToCombineElement.Value
891   Записывает в InOutThisElement.Flags значение InCurveToCombineElement.Flags
```

<a id="sym-1365125"></a>

## TBaseBlendedCurve::Combine

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 901 · function

```
void TBaseBlendedCurve::Combine(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & CurveToCombine)
```

AST · строки 901–913

```
903 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_Combine)
905 Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, CurveToCombine, [](ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutThisElement.Value = InCurveToCombineElement.Value; InOutThisElement.Flags = InCurveToCombineElement.Flags; } })
```

<a id="sym-1365126"></a>

## TBaseBlendedCurve::Combine::__anon2d2f888f0e02

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 906 · function

```
TBaseBlendedCurve::Combine::__anon2d2f888f0e02(ElementType& InOutThisElement, const OtherElementType& InCurveToCombineElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 906–912

```
905 Захват лямбды — []
907 Если (EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
909   Записывает в InOutThisElement.Value значение InCurveToCombineElement.Value
910   Записывает в InOutThisElement.Flags значение InCurveToCombineElement.Flags
```

<a id="sym-1365127"></a>

## TBaseBlendedCurve::Override

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 919 · function

```
void TBaseBlendedCurve::Override(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & CurveToOverrideFrom,float Weight)
```

AST · строки 919–932

```
921 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_Override_Weighted)
923 Вызывает CopyFrom(CurveToOverrideFrom)
925 Если (!FMath::IsNearlyEqual(Weight, 1.0f))
927   Перебор — for (ElementType& Element : Super::Elements)
929     Обновляет Element.Value операцией *= с Weight
```

<a id="sym-1365128"></a>

## TBaseBlendedCurve::Override

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 939 · function

```
void TBaseBlendedCurve::Override(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & CurveToOverrideFrom)
```

AST · строки 939–944

```
941 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_Override)
943 Вызывает CopyFrom(CurveToOverrideFrom)
```

<a id="sym-1365129"></a>

## TBaseBlendedCurve::OverrideMove

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 949 · function

```
void TBaseBlendedCurve::OverrideMove(TBaseBlendedCurve & CurveToOverrideFrom)
```

AST · строки 949–958

```
952 Если (ensure(&CurveToOverrideFrom != this))
954   Записывает в Super::Elements значение MoveTemp(CurveToOverrideFrom.Elements)
955   Записывает в Super::bSorted значение CurveToOverrideFrom.bSorted
956   Записывает в CurveToOverrideFrom.bSorted значение false
```

<a id="sym-1365130"></a>

## TBaseBlendedCurve::NumValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 961 · function

```
int32 TBaseBlendedCurve::NumValid() const
```

Возвращает результат Super::Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–961

```
961 Возвращает Super::Elements.Num()
```

<a id="sym-1365131"></a>

## TBaseBlendedCurve::CopyFrom

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 965 · function

```
void TBaseBlendedCurve::CopyFrom(const TBaseBlendedCurve<OtherAllocator,OtherElementType> & InCurveToCopyFrom)
```

AST · строки 965–987

```
967 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_CopyFrom)
969 Если (std::is_same<ElementType, OtherElementType>::value)
971   Записывает в Super::Elements значение InCurveToCopyFrom.Elements
972   Записывает в Super::bSorted значение InCurveToCopyFrom.bSorted
974 Иначе
976   Вызывает Super::Elements.Reset()
978   Вызывает UE::Anim::FNamedValueArrayUtils::Union(*this, InCurveToCopyFrom, [](ElementType& InOutResultElement, const OtherElementType& InParamElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutResultElement.Value = InParamElement.Value; InOutResultElement.Flags = InParamElement.Flags; })
985   Записывает в Super::bSorted значение InCurveToCopyFrom.bSorted
```

<a id="sym-1365132"></a>

## TBaseBlendedCurve::CopyFrom::__anon2d2f888f0f02

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 980 · function

```
TBaseBlendedCurve::CopyFrom::__anon2d2f888f0f02(ElementType& InOutResultElement, const OtherElementType& InParamElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 980–983

```
979 Захват лямбды — []
981 Записывает в InOutResultElement.Value значение InParamElement.Value
982 Записывает в InOutResultElement.Flags значение InParamElement.Flags
```

<a id="sym-1365133"></a>

## TBaseBlendedCurve::MoveFrom

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 990 · function

```
void TBaseBlendedCurve::MoveFrom(TBaseBlendedCurve & CurveToMoveFrom)
```

AST · строки 990–995

```
992 Записывает в Super::Elements значение MoveTemp(CurveToMoveFrom.Elements)
993 Записывает в Super::bSorted значение CurveToMoveFrom.bSorted
994 Записывает в CurveToMoveFrom.bSorted значение false
```

<a id="sym-1365134"></a>

## TBaseBlendedCurve::Reserve

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 998 · function

```
void TBaseBlendedCurve::Reserve(int32 InNumElements)
```

AST · строки 998–1002

```
1000 Вызывает CURVE_PROFILE_CYCLE_COUNTER(TBaseBlendedCurve_Reserve)
1001 Вызывает Super::Elements.Reserve(InNumElements)
```

<a id="sym-1365135"></a>

## TBaseBlendedCurve::IsValid

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1005 · function

```
bool TBaseBlendedCurve::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1005–1008

```
1007 Возвращает true
```

<a id="sym-1365136"></a>

## TBaseBlendedCurve::SetFilter

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1011 · function

```
void TBaseBlendedCurve::SetFilter(const UE::Anim::FCurveFilter * InFilter)
```

Выполняет присваивание Filter из InFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1011–1014

```
1013 Записывает в Filter значение InFilter
```

<a id="sym-1365137"></a>

## TBaseBlendedCurve::GetFilter

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1017 · function

```
const UE::Anim::FCurveFilter * TBaseBlendedCurve::GetFilter() const
```

AST · строки 1017–1020

```
1019 Возвращает Filter
```

<a id="sym-1365138"></a>

## FBlendedCurve::InitFrom

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1033 · prototype

```
void FBlendedCurve::InitFrom(const FBoneContainer & InBoneContainer)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313336)

Комментарий исходника

```
Initialize from bone container's filtered curves
```

<a id="sym-1365139"></a>

## FBlendedHeapCurve::InitFrom

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1041 · prototype

```
void FBlendedHeapCurve::InitFrom(const FBoneContainer & InBoneContainer)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313337)

Комментарий исходника

```
Initialize from bone container's filtered curves
```

<a id="sym-1365140"></a>

## FRawCurveTracks::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1059 · prototype

```
FRawCurveTracks::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365141"></a>

## FRawCurveTracks::EvaluateCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1084 · prototype

```
void FRawCurveTracks::EvaluateCurveData(FBlendedCurve & Curves,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313316)

Комментарий исходника

```
Evaluate curve data at the time CurrentTime, and add to Instance. It only evaluates Float Curve for now

return true if curve exists, false otherwise
```

<a id="sym-1365142"></a>

## FRawCurveTracks::EvaluateTransformCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1090 · prototype

```
void FRawCurveTracks::EvaluateTransformCurveData(USkeleton * Skeleton,TMap<FName,FTransform> & OutCurves,float CurrentTime,float BlendWeight) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313319)

Комментарий исходника

```
Evaluate transform curves
```

<a id="sym-1365143"></a>

## FRawCurveTracks::AddFloatCurveKey

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1095 · prototype

```
void FRawCurveTracks::AddFloatCurveKey(const FName & NewCurve,int32 CurveFlags,float Time,float Value)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313324)

Комментарий исходника

```
Add new float curve from the given UID if not existing and add the key with time/value
```

<a id="sym-1365144"></a>

## FRawCurveTracks::RemoveRedundantKeys

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1097 · prototype

```
void FRawCurveTracks::RemoveRedundantKeys(float Tolerance=UE_SMALL_NUMBER,FFrameRate SampleRate=FFrameRate (0,0))
```

[Разбор связанной реализации](symbols-1314.md#sym-1313325)

<a id="sym-1365145"></a>

## FRawCurveTracks::GetCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1104 · prototype

```
FAnimCurveBase * FRawCurveTracks::GetCurveData(FName Name,ERawCurveTrackTypes SupportedCurveType=ERawCurveTrackTypes::RCT_Float)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313321)

Комментарий исходника

```
Find curve data based on the curve name
```

<a id="sym-1365146"></a>

## FRawCurveTracks::GetCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1105 · prototype

```
const FAnimCurveBase * FRawCurveTracks::GetCurveData(FName Name,ERawCurveTrackTypes SupportedCurveType=ERawCurveTrackTypes::RCT_Float) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313320)

<a id="sym-1365147"></a>

## FRawCurveTracks::AddCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1111 · prototype

```
bool FRawCurveTracks::AddCurveData(const FName & NewCurve,int32 CurveFlags=AACF_DefaultCurve,ERawCurveTrackTypes SupportedCurveType=ERawCurveTrackTypes::RCT_Float)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313326)

Комментарий исходника

```
Add new curve from the provided name and return true if success
bVectorInterpCurve == true, then it will create FVectorCuve, otherwise, FFloatCurve
```

<a id="sym-1365148"></a>

## FRawCurveTracks::DeleteCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1116 · prototype

```
bool FRawCurveTracks::DeleteCurveData(const FName & CurveToDelete,ERawCurveTrackTypes SupportedCurveType=ERawCurveTrackTypes::RCT_Float)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313322)

Комментарий исходника

```
Delete curve data
```

<a id="sym-1365149"></a>

## FRawCurveTracks::DeleteAllCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1121 · prototype

```
void FRawCurveTracks::DeleteAllCurveData(ERawCurveTrackTypes SupportedCurveType=ERawCurveTrackTypes::RCT_Float)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313323)

Комментарий исходника

```
Delete all curve data
```

<a id="sym-1365150"></a>

## FRawCurveTracks::DuplicateCurveData

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1126 · prototype

```
bool FRawCurveTracks::DuplicateCurveData(const FName & CurveToCopy,const FName & NewCurve,ERawCurveTrackTypes SupportedCurveType=ERawCurveTrackTypes::RCT_Float)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313329)

Комментарий исходника

```
Duplicate curve data
```

<a id="sym-1365151"></a>

## FRawCurveTracks::PostSerializeFixup

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1129 · prototype

```
void FRawCurveTracks::PostSerializeFixup(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313328)

Комментарий исходника

```
This allows loading data that was saved between VER_UE4_SKELETON_ADD_SMARTNAMES and FFrameworkObjectVersion::SmartNameRefactor
```

<a id="sym-1365152"></a>

## FRawCurveTracks::Resize

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1134 · prototype

```
void FRawCurveTracks::Resize(float TotalLength,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313327)

Комментарий исходника

```
resize curve length. If longer, it doesn't do any. If shorter, remove previous keys and add new key to the end of the frame.
```

<a id="sym-1365153"></a>

## FRawCurveTracks::Empty

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1138 · function

```
void FRawCurveTracks::Empty()
```

AST · строки 1138–1145

```
1140 Вызывает FloatCurves.Empty()
1141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1142   Вызывает VectorCurves.Empty()
1143   Вызывает TransformCurves.Empty()
```

<a id="sym-1365154"></a>

## FRawCurveTracks::Reset

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1149 · function

```
void FRawCurveTracks::Reset()
```

AST · строки 1149–1156

```
1151 Вызывает FloatCurves.Reset()
1152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1153   Вызывает VectorCurves.Reset()
1154   Вызывает TransformCurves.Reset()
```

<a id="sym-1365155"></a>

## FRawCurveTracks::GetCurveDataImpl

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1167 · prototype

```
DataType * FRawCurveTracks::GetCurveDataImpl(TArray<DataType> & Curves,FName Name)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313330)

Комментарий исходника

```
Find curve data based on the curve name
```

<a id="sym-1365156"></a>

## FRawCurveTracks::GetCurveDataImpl

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1173 · prototype

```
const DataType * FRawCurveTracks::GetCurveDataImpl(const TArray<DataType> & Curves,FName Name) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313331)

Комментарий исходника

```
Find curve data based on the curve name
```

<a id="sym-1365157"></a>

## FRawCurveTracks::AddCurveDataImpl

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1180 · prototype

```
bool FRawCurveTracks::AddCurveDataImpl(TArray<DataType> & Curves,const FName & NewCurve,int32 CurveFlags)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313333)

Комментарий исходника

```
Add new curve from the provided UID and return true if success
bVectorInterpCurve == true, then it will create FVectorCuve, otherwise, FFloatCurve
```

<a id="sym-1365158"></a>

## FRawCurveTracks::DeleteCurveDataImpl

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1185 · prototype

```
bool FRawCurveTracks::DeleteCurveDataImpl(TArray<DataType> & Curves,const FName & CurveToDelete)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313332)

Комментарий исходника

```
Delete curve data
```

<a id="sym-1365159"></a>

## FRawCurveTracks::DuplicateCurveDataImpl

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1191 · prototype

```
bool FRawCurveTracks::DuplicateCurveDataImpl(TArray<DataType> & Curves,const FName & CurveToCopy,const FName & NewCurve)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313334)

Комментарий исходника

```
Duplicate curve data
```

<a id="sym-1365160"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/AnimCurveTypes.h, строка 1194 · prototype

```
FArchive & operator <<(FArchive & Ar,FRawCurveTracks & D)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313335)

<a id="sym-1365161"></a>

## UE::Anim::FCurveUtils::ElementPassesFilter

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 17 · function

```
bool UE::Anim::FCurveUtils::ElementPassesFilter(ECurveFilterMode InFilterMode,ECurveFilterFlags InFilterFlags)
```

AST · строки 17–37

```
19 Если (EnumHasAnyFlags(InFilterFlags, ECurveFilterFlags::Disallowed))
21   Возвращает false
24 Выбор ветви — switch(InFilterMode)
26   Ветка ECurveFilterMode::None
27     Возвращает true
28   Ветка ECurveFilterMode::DisallowAll
29     Возвращает false
30   Ветка ECurveFilterMode::AllowOnlyFiltered
31     Возвращает EnumHasAnyFlags(InFilterFlags, ECurveFilterFlags::Filtered)
32   Ветка ECurveFilterMode::DisallowFiltered
33     Возвращает !EnumHasAnyFlags(InFilterFlags, ECurveFilterFlags::Filtered)
36 Возвращает false
```

<a id="sym-1365162"></a>

## UE::Anim::FCurveUtils::BuildSortedFiltered

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 42 · function

```
void UE::Anim::FCurveUtils::BuildSortedFiltered(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate,const FCurveFilter & InFilter)
```

AST с фрагментами · строки 42–129

```
45 Если (InFilter.FilterMode == ECurveFilterMode::DisallowAll)
47   Вызывает OutCurve.Empty()
48   Завершает вызов без значения
51 Вызывает InFilter.SortElementsIfRequired()
53 Вызывает OutCurve.Empty()
54 Вызывает OutCurve.Reserve(InNumElements)
56 Объявляет — const int32 NumElements0 = InNumElements;
57 Объявляет — const int32 NumElements1 = InFilter.Elements.Num();
59 Объявляет — int32 ElementIndex0 = 0;
60 Объявляет — int32 ElementIndex1 = 0;
62 Ветка препроцессора — #if DO_ANIM_NAMED_VALUE_SORTING_CHECKS
63   Объявляет — FName LastCurveName;
67 Цикл с условием — while(ElementIndex0 < NumElements0 || ElementIndex1 < NumElements1)
69   Если (ElementIndex0 == NumElements0 && ElementIndex1 < NumElements1)
72     Выходит из ближайшего цикла или switch — break;
74   Иначе
74     Если (ElementIndex1 == NumElements1 && ElementIndex0 < NumElements0)
77       Вызывает OutCurve.Elements.Reserve(OutCurve.Elements.Num() + (NumElements0 - ElementIndex0))
78       Цикл — for( ; ElementIndex0 < NumElements0; ++ElementIndex0)
80         Если (ElementPassesFilter(InFilter.FilterMode, ECurveFilterFlags::None))
82           Вызывает OutCurve.Elements.Emplace(InNamePredicate(ElementIndex0), InValuePredicate(ElementIndex0))
85       Выходит из ближайшего цикла или switch — break;
88   Объявляет — const FName CurveName = InNamePredicate(ElementIndex0);
89   Объявляет — const FCurveFilterElement* RESTRICT Element1 = &InFilter.Elements[ElementIndex1];
91   Ветка препроцессора — #if DO_ANIM_NAMED_VALUE_SORTING_CHECKS
93     Если (ElementIndex0 > 0)
95       Вызывает check(LastCurveName == CurveName || LastCurveName.FastLess(CurveName))
97     Записывает в LastCurveName значение CurveName
100   Если (CurveName == Element1->Name)
103     Если (ElementPassesFilter(InFilter.FilterMode, Element1->Flags))
105       Вызывает OutCurve.Elements.Emplace(CurveName, InValuePredicate(ElementIndex0))
108     Операция — ++ElementIndex0
109     Операция — ++ElementIndex1
111   Иначе
111     Если (CurveName.FastLess(Element1->Name))
114       Если (ElementPassesFilter(InFilter.FilterMode, ECurveFilterFlags::None))
116         Вызывает OutCurve.Elements.Emplace(CurveName, InValuePredicate(ElementIndex0))
119       Операция — ++ElementIndex0
121     Иначе
124       Операция — ++ElementIndex1
128 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365163"></a>

## UE::Anim::FCurveUtils::BuildLinearUnfiltered

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 133 · function

```
void UE::Anim::FCurveUtils::BuildLinearUnfiltered(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate)
```

AST · строки 133–144

```
135 Вызывает OutCurve.Empty()
136 Вызывает OutCurve.Reserve(InNumElements)
138 Цикл — for(int32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
140   Вызывает OutCurve.Elements.Emplace(InNamePredicate(ElementIndex), InValuePredicate(ElementIndex))
143 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365164"></a>

## UE::Anim::FCurveUtils::BuildLinearUnfiltered

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 148 · function

```
void UE::Anim::FCurveUtils::BuildLinearUnfiltered(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate,ValidityPredicateType InValidityPredicate)
```

AST · строки 148–162

```
150 Вызывает OutCurve.Empty()
151 Вызывает OutCurve.Reserve(InNumElements)
153 Цикл — for(int32 ElementIndex = 0; ElementIndex < InNumElements; ++ElementIndex)
155   Если (InValidityPredicate(ElementIndex))
157     Вызывает OutCurve.Elements.Emplace(InNamePredicate(ElementIndex), InValuePredicate(ElementIndex))
161 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365165"></a>

## UE::Anim::FCurveUtils::BuildSorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 168 · function

```
void UE::Anim::FCurveUtils::BuildSorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate,const FCurveFilter * InFilter=nullptr)
```

AST · строки 168–183

```
170 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildSorted)
172 Если (InFilter != nullptr && !InFilter->IsEmpty())
174   Вызывает BuildSortedFiltered(OutCurve, InNumElements, InNamePredicate, InValuePredicate, *InFilter)
176 Иначе
178   Вызывает BuildLinearUnfiltered(OutCurve, InNumElements, InNamePredicate, InValuePredicate)
181 Записывает в OutCurve.bSorted значение true
182 Вызывает OutCurve.CheckSorted()
```

<a id="sym-1365166"></a>

## UE::Anim::FCurveUtils::BuildUnsortedUnfiltered

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 187 · function

```
void UE::Anim::FCurveUtils::BuildUnsortedUnfiltered(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate)
```

AST · строки 187–192

```
189 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsortedUnfiltered)
191 Вызывает BuildLinearUnfiltered(OutCurve, InNumElements, InNamePredicate, InValuePredicate)
```

<a id="sym-1365167"></a>

## UE::Anim::FCurveUtils::BuildUnsorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 196 · function

```
void UE::Anim::FCurveUtils::BuildUnsorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,const TMap<FName,float> & InMap)
```

AST · строки 196–207

```
198 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsortedFromMap)
200 Вызывает OutCurve.Empty()
201 Вызывает OutCurve.Reserve(InMap.Num())
203 Перебор — for(const TPair<FName, float>& NameValuePair : InMap)
205   Вызывает OutCurve.Elements.Emplace(NameValuePair.Key, NameValuePair.Value)
```

<a id="sym-1365168"></a>

## UE::Anim::FCurveUtils::BuildUnsorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 211 · function

```
void UE::Anim::FCurveUtils::BuildUnsorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,TConstArrayView<TTuple<FName,float>> InInputArrayView)
```

AST · строки 211–224

```
213 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsortedFromArrayView)
215 Вызывает OutCurve.Empty()
216 Вызывает OutCurve.Reserve(InInputArrayView.Num())
218 Перебор — for(const TTuple<FName, float>& NameValueTuple : InInputArrayView)
220   Вызывает OutCurve.Elements.Emplace(NameValueTuple.Get<0>(), NameValueTuple.Get<1>())
223 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365169"></a>

## UE::Anim::FCurveUtils::BuildUnsorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 228 · function

```
void UE::Anim::FCurveUtils::BuildUnsorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,std::initializer_list<TTuple<FName,float>> InInputArgs)
```

AST · строки 228–241

```
230 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsortedFromArrayView)
232 Вызывает OutCurve.Empty()
233 Вызывает OutCurve.Reserve(InInputArgs.size())
235 Перебор — for(const TTuple<FName, float>& NameValueTuple : InInputArgs)
237   Вызывает OutCurve.Elements.Emplace(NameValueTuple.Get<0>(), NameValueTuple.Get<1>())
240 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365170"></a>

## UE::Anim::FCurveUtils::BuildUnsorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 245 · function

```
void UE::Anim::FCurveUtils::BuildUnsorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,std::initializer_list<TTuple<FName,UE::Anim::ECurveElementFlags>> InInputArgs)
```

AST · строки 245–258

```
247 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsortedFromArrayView)
249 Вызывает OutCurve.Empty()
250 Вызывает OutCurve.Reserve(InInputArgs.size())
252 Перебор — for(const TTuple<FName, UE::Anim::ECurveElementFlags>& NameFlagTuple : InInputArgs)
254   Вызывает OutCurve.Elements.Emplace(NameFlagTuple.Get<0>(), NameFlagTuple.Get<1>())
257 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365171"></a>

## UE::Anim::FCurveUtils::BuildUnsorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 262 · function

```
void UE::Anim::FCurveUtils::BuildUnsorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,std::initializer_list<TTuple<FName,float,UE::Anim::ECurveElementFlags>> InInputArgs)
```

AST · строки 262–275

```
264 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsortedFromArrayView)
266 Вызывает OutCurve.Empty()
267 Вызывает OutCurve.Reserve(InInputArgs.size())
269 Перебор — for(const TTuple<FName, float, UE::Anim::ECurveElementFlags>& NameValueFlagTuple : InInputArgs)
271   Вызывает OutCurve.Elements.Emplace(NameValueFlagTuple.Get<0>(), NameValueFlagTuple.Get<1>(), NameValueFlagTuple.Get<2>())
274 Вызывает OutCurve.CheckDuplicates()
```

<a id="sym-1365172"></a>

## UE::Anim::FCurveUtils::BuildUnsorted

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 280 · function

```
void UE::Anim::FCurveUtils::BuildUnsorted(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate,const FCurveFilter * InFilter=nullptr)
```

AST · строки 280–319

```
282 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsorted)
284 Если (InFilter != nullptr && !InFilter->IsEmpty())
288   Объявляет — TArray<int32, FAnimStackAllocator> SortedIndices;
289   Вызывает SortedIndices.SetNumUninitialized(InNumElements)
290   Цикл — for(int32 NameIndex = 0; NameIndex < InNumElements; ++NameIndex)
292     Записывает в SortedIndices[NameIndex] значение NameIndex
296   Вызывает SortedIndices.Sort([&InNamePredicate](int32 InLHS, int32 InRHS) { return InNamePredicate(InLHS).FastLess(InNamePredicate(InRHS)); })
301   Объявляет — auto GetSortedName = [&SortedIndices, &InNamePredicate](int32 InIndex) { return InNamePredicate(SortedIndices[InIndex]); };
306   Объявляет — auto GetSortedValue = [&SortedIndices, &InValuePredicate](int32 InIndex) { return InValuePredicate(SortedIndices[InIndex]); };
311   Вызывает BuildSortedFiltered(OutCurve, InNumElements, GetSortedName, GetSortedValue, *InFilter)
312   Записывает в OutCurve.bSorted значение true
313   Вызывает OutCurve.CheckSorted()
315 Иначе
317   Вызывает BuildLinearUnfiltered(OutCurve, InNumElements, InNamePredicate, InValuePredicate)
```

<a id="sym-1365173"></a>

## UE::Anim::FCurveUtils::BuildUnsorted::__anon6e05254b0102

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 297 · function

```
UE::Anim::FCurveUtils::BuildUnsorted::__anon6e05254b0102(int32 InLHS, int32 InRHS)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [&InNamePredicate]
298 Возвращает InNamePredicate(InLHS).FastLess(InNamePredicate(InRHS))
```

<a id="sym-1365174"></a>

## UE::Anim::FCurveUtils::BuildUnsorted::__anon6e05254b0202

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 302 · function

```
UE::Anim::FCurveUtils::BuildUnsorted::__anon6e05254b0202(int32 InIndex)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — [&SortedIndices, &InNamePredicate]
303 Возвращает InNamePredicate(SortedIndices[InIndex])
```

<a id="sym-1365175"></a>

## UE::Anim::FCurveUtils::BuildUnsorted::__anon6e05254b0302

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 307 · function

```
UE::Anim::FCurveUtils::BuildUnsorted::__anon6e05254b0302(int32 InIndex)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [&SortedIndices, &InValuePredicate]
308 Возвращает InValuePredicate(SortedIndices[InIndex])
```

<a id="sym-1365176"></a>

## UE::Anim::FCurveUtils::BuildUnsortedValidated

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 323 · function

```
void UE::Anim::FCurveUtils::BuildUnsortedValidated(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & OutCurve,int32 InNumElements,NamePredicateType InNamePredicate,ValuePredicateType InValuePredicate,ValidityPredicateType InValidityPredicate)
```

AST · строки 323–327

```
325 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BuildUnsorted)
326 Вызывает BuildLinearUnfiltered(OutCurve, InNumElements, InNamePredicate, InValuePredicate, InValidityPredicate)
```

<a id="sym-1365177"></a>

## UE::Anim::FCurveUtils::Filter

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 333 · function

```
void UE::Anim::FCurveUtils::Filter(TBaseBlendedCurve<CurveAllocatorType,CurveElementType> & InOutCurve,const FCurveFilter & InFilter)
```

AST с фрагментами · строки 333–438

```
335 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_Filter)
337 Выбор ветви — switch(InFilter.FilterMode)
339   Ветка ECurveFilterMode::None
341     Завершает вызов без значения
342   Ветка ECurveFilterMode::DisallowAll
344     Вызывает InOutCurve.Elements.Reset()
345     Завершает вызов без значения
346   Ветка ECurveFilterMode::AllowOnlyFiltered
347     Если (InFilter.Num() == 0)
350       Вызывает InOutCurve.Elements.Reset()
351       Завершает вызов без значения
353     Выходит из ближайшего цикла или switch — break;
354   Ветка default
355     Выходит из ближайшего цикла или switch — break;
359 Вызывает InOutCurve.SortElementsIfRequired()
360 Вызывает InFilter.SortElementsIfRequired()
362 Объявляет — int32 NumElements0 = InOutCurve.Num();
363 Объявляет — const int32 NumElements1 = InFilter.Num();
366 Объявляет — int32 ElementIndex0 = 0;
367 Объявляет — int32 ElementIndex1 = 0;
369 Цикл с условием — while(true)
371   Если (ElementIndex0 == NumElements0 && ElementIndex1 < NumElements1)
374     Выходит из ближайшего цикла или switch — break;
376   Иначе
376     Если (ElementIndex1 == NumElements1 && ElementIndex0 < NumElements0)
379       Цикл с условием — while(ElementIndex0 < NumElements0)
381         Если (!ElementPassesFilter(InFilter.FilterMode, ECurveFilterFlags::None))
383           Вызывает InOutCurve.Elements.RemoveAt(ElementIndex0, EAllowShrinking::No)
384           Записывает в NumElements0 значение InOutCurve.Num()
386         Иначе
388           Операция — ++ElementIndex0
391       Выходит из ближайшего цикла или switch — break;
393     Иначе
393       Если (ElementIndex0 == NumElements0 && ElementIndex1 == NumElements1)
396         Выходит из ближайшего цикла или switch — break;
399   Объявляет — const CurveElementType* RESTRICT Element0 = &InOutCurve.Elements[ElementIndex0];
400   Объявляет — const FCurveFilterElement* RESTRICT Element1 = &InFilter.Elements[ElementIndex1];
402   Если (Element0->Name == Element1->Name)
405     Если (!ElementPassesFilter(InFilter.FilterMode, Element1->Flags))
407       Вызывает InOutCurve.Elements.RemoveAt(ElementIndex0, EAllowShrinking::No)
408       Записывает в NumElements0 значение InOutCurve.Num()
409       Операция — ++ElementIndex1
411     Иначе
413       Операция — ++ElementIndex0
414       Операция — ++ElementIndex1
417   Иначе
417     Если (Element0->Name.FastLess(Element1->Name))
420       Если (!ElementPassesFilter(InFilter.FilterMode, ECurveFilterFlags::None))
422         Вызывает InOutCurve.Elements.RemoveAt(ElementIndex0, EAllowShrinking::No)
423         Записывает в NumElements0 значение InOutCurve.Num()
425       Иначе
427         Операция — ++ElementIndex0
430     Иначе
433       Операция — ++ElementIndex1
437 Вызывает InOutCurve.CheckSorted()
```

<a id="sym-1365178"></a>

## UE::Anim::FCurveUtils::BulkGet

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 448 · function

```
void UE::Anim::FCurveUtils::BulkGet(const CurveType0 & InCurve,const CurveType1 & InBulkCurves,ValuePredicateType InValuePredicate)
```

AST · строки 448–457

```
450 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BulkGet)
452 Вызывает FNamedValueArrayUtils::Intersection(InCurve, InBulkCurves, [&InValuePredicate](const typename CurveType0::ElementType& InElement0, const typename CurveType1::ElementType& InElement1) { InValuePredicate(InElement1, InElement0.Value); })
```

<a id="sym-1365179"></a>

## UE::Anim::FCurveUtils::BulkGet::__anon6e05254b0402

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 454 · function

```
UE::Anim::FCurveUtils::BulkGet::__anon6e05254b0402(const typename CurveType0::ElementType& InElement0, const typename CurveType1::ElementType& InElement1)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — [&InValuePredicate]
455 Вызывает InValuePredicate(InElement1, InElement0.Value)
```

<a id="sym-1365180"></a>

## UE::Anim::FCurveUtils::BulkSet

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 467 · function

```
void UE::Anim::FCurveUtils::BulkSet(CurveType0 & InCurve,const CurveType1 & InBulkCurves,ValuePredicateType InValuePredicate)
```

AST · строки 467–479

```
469 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FCurveUtils_BulkSet)
471 Вызывает FNamedValueArrayUtils::Union(InCurve, InBulkCurves, [&InValuePredicate](typename CurveType0::ElementType& InOutElement0, const typename CurveType1::ElementType& InElement1, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutElement0.Value = InValuePredicate(InElement1); } })
```

<a id="sym-1365181"></a>

## UE::Anim::FCurveUtils::BulkSet::__anon6e05254b0502

Source/Runtime/Engine/Public/Animation/AnimCurveUtils.h, строка 473 · function

```
UE::Anim::FCurveUtils::BulkSet::__anon6e05254b0502(typename CurveType0::ElementType& InOutElement0, const typename CurveType1::ElementType& InElement1, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 473–478

```
472 Захват лямбды — [&InValuePredicate]
474 Если (EnumHasAllFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
476   Записывает в InOutElement0.Value значение InValuePredicate(InElement1)
```

<a id="sym-1365182"></a>

## UE::Anim::DataModel::FHasherBase::UpdateBytes

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 36 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateBytes(const uint8 * Data,int32 Size,const TCHAR * Name)
```

AST · строки 36–39

```
38 Вызывает checkf(false, TEXT("Subclass must implement"))
```

<a id="sym-1365183"></a>

## UE::Anim::DataModel::FHasherBase::BeginObject

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 40 · function

```
void UE::Anim::DataModel::FHasherBase::BeginObject(const TCHAR * Name=nullptr)
```

AST · строки 40–43

```
42 Вызывает checkf(false, TEXT("Subclass must implement"))
```

<a id="sym-1365184"></a>

## UE::Anim::DataModel::FHasherBase::EndObject

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 44 · function

```
void UE::Anim::DataModel::FHasherBase::EndObject()
```

AST · строки 44–47

```
46 Вызывает checkf(false, TEXT("Subclass must implement"))
```

<a id="sym-1365185"></a>

## UE::Anim::DataModel::FHasherBase::UpdateData

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 52 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateData(const T & Data,const TCHAR * Name)
```

AST · строки 52–55

```
54 Вызывает TypedThis()->UpdateBytes(reinterpret_cast<const uint8*>(&Data), sizeof(Data), Name)
```

<a id="sym-1365186"></a>

## UE::Anim::DataModel::FHasherBase::UpdateArray

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 57 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateArray(const TArray<T> & Array,const TCHAR * Name)
```

AST · строки 57–60

```
59 Вызывает TypedThis()->UpdateBytes(reinterpret_cast<const uint8*>(Array.GetData()), Array.Num() * Array.GetTypeSize(), Name)
```

<a id="sym-1365187"></a>

## UE::Anim::DataModel::FHasherBase::UpdateArray

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 62 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateArray(TConstArrayView<T> Array,const TCHAR * Name)
```

AST · строки 62–65

```
64 Вызывает TypedThis()->UpdateBytes(reinterpret_cast<const uint8*>(Array.GetData()), Array.Num() * Array.GetTypeSize(), Name)
```

<a id="sym-1365188"></a>

## UE::Anim::DataModel::FHasherBase::UpdateString

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 66 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateString(const FString & Data,const TCHAR * Name)
```

AST · строки 66–69

```
68 Вызывает TypedThis()->UpdateBytes(reinterpret_cast<const uint8*>(*Data), Data.Len() * sizeof((*Data)[0]), Name)
```

<a id="sym-1365189"></a>

## UE::Anim::DataModel::FHasherBase::UpdateLegacyString

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 75 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateLegacyString(const FString & Data,const TCHAR * Name)
```

AST · строки 75–78

```
77 Вызывает TypedThis()->UpdateString(Data, Name)
```

<a id="sym-1365190"></a>

## UE::Anim::DataModel::FHasherBase::UpdateRichCurve

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 80 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateRichCurve(const FRichCurve & Curve,const TCHAR * Name)
```

AST · строки 80–90

```
82 Объявляет — SubClassType& Hasher = *TypedThis();
84 Вызывает Hasher.BeginObject(Name)
85 Вызывает Hasher.UpdateData(Curve.DefaultValue, TEXT("D"))
86 Вызывает Hasher.UpdateArray(Curve.GetConstRefOfKeys(), TEXT("K"))
87 Вызывает Hasher.UpdateData(Curve.PreInfinityExtrap, TEXT("E"))
88 Вызывает Hasher.UpdateData(Curve.PostInfinityExtrap, TEXT("O"))
89 Вызывает Hasher.EndObject()
```

<a id="sym-1365191"></a>

## UE::Anim::DataModel::FHasherBase::UpdateVectorCurve

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 92 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateVectorCurve(const FVectorCurve & VectorCurve,const TCHAR * Name)
```

AST · строки 92–102

```
94 Объявляет — SubClassType& Hasher = *TypedThis();
96 Вызывает Hasher.BeginObject(Name)
97 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
99   Вызывает Hasher.UpdateRichCurve(VectorCurve.FloatCurves[ChannelIndex], TEXT("C"))
101 Вызывает Hasher.EndObject()
```

<a id="sym-1365192"></a>

## UE::Anim::DataModel::FHasherBase::UpdateAnimatedBoneAttributes

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 104 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateAnimatedBoneAttributes(TConstArrayView<FAnimatedBoneAttribute> AnimatedBoneAttributes,const TCHAR * Name)
```

AST · строки 104–140

```
106 Объявляет — SubClassType& Hasher = *TypedThis();
108 Вызывает Hasher.BeginObject(Name)
109 Перебор — for (const FAnimatedBoneAttribute& Attribute : AnimatedBoneAttributes)
111   Объявляет — const UScriptStruct* TypeStruct = Attribute.Identifier.GetType();
112   Объявляет — const uint32 StructSize = TypeStruct->GetPropertiesSize();
113   Объявляет — const bool bHasTypeHash = TypeStruct->GetCppStructOps()->HasGetTypeHash();
115   Вызывает Hasher.BeginObject()
116   Вызывает Hasher.UpdateLegacyString(Attribute.Identifier.GetName().ToString(), TEXT("N"))
117   Вызывает Hasher.UpdateLegacyString(Attribute.Identifier.GetBoneName().ToString(), TEXT("BN"))
118   Вызывает Hasher.UpdateData(Attribute.Identifier.GetBoneIndex(), TEXT("BI"))
119   Вызывает Hasher.UpdateLegacyString(TypeStruct->GetFName().ToString(), TEXT("T"))
120   Вызывает Hasher.BeginObject(TEXT("K"))
121   Перебор — for (const FAttributeKey& Key : Attribute.Curve.GetConstRefOfKeys())
123     Вызывает Hasher.BeginObject()
124     Вызывает Hasher.UpdateData(Key.Time, TEXT("T"))
125     Если (bHasTypeHash)
127       Объявляет — const uint32 KeyHash = TypeStruct->GetStructTypeHash(Key.GetValuePtr<uint8>());
128       Вызывает Hasher.UpdateData(KeyHash, TEXT("H"))
130     Иначе
132       Вызывает Hasher.UpdateBytes(Key.GetValuePtr<uint8>(), StructSize, TEXT("B"))
134     Вызывает Hasher.EndObject()
136   Вызывает Hasher.EndObject()
137   Вызывает Hasher.EndObject()
139 Вызывает Hasher.EndObject()
```

<a id="sym-1365193"></a>

## UE::Anim::DataModel::FHasherBase::UpdateTransformCurves

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 142 · function

```
void UE::Anim::DataModel::FHasherBase::UpdateTransformCurves(TConstArrayView<FTransformCurve> TransformCurves,const TCHAR * Name)
```

AST · строки 142–157

```
144 Объявляет — SubClassType& Hasher = *TypedThis();
146 Вызывает Hasher.BeginObject(Name)
147 Перебор — for (const FTransformCurve& Curve : TransformCurves)
149   Вызывает Hasher.BeginObject()
150   Вызывает Hasher.UpdateLegacyString(Curve.GetName().ToString(), TEXT("N"))
151   Вызывает Hasher.UpdateVectorCurve(Curve.TranslationCurve, TEXT("T"))
152   Вызывает Hasher.UpdateVectorCurve(Curve.RotationCurve, TEXT("R"))
153   Вызывает Hasher.UpdateVectorCurve(Curve.ScaleCurve, TEXT("S"))
154   Вызывает Hasher.EndObject()
156 Вызывает Hasher.EndObject()
```

<a id="sym-1365194"></a>

## UE::Anim::DataModel::FHasherBase::TypedThis

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 160 · function

```
SubClassType * UE::Anim::DataModel::FHasherBase::TypedThis()
```

AST · строки 160–163

```
162 Возвращает static_cast<SubClassType*>(this)
```

<a id="sym-1365195"></a>

## UE::Anim::DataModel::FHasherSha::UpdateBytes

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 171 · function

```
void UE::Anim::DataModel::FHasherSha::UpdateBytes(const uint8 * Data,int32 Size,const TCHAR * Name)
```

Передаёт управление Sha.Update с аргументами Data, Size. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает Sha.Update(Data, Size)
```

<a id="sym-1365196"></a>

## UE::Anim::DataModel::FHasherSha::UpdateString

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 175 · function

```
void UE::Anim::DataModel::FHasherSha::UpdateString(const FString & Data,const TCHAR * Name)
```

AST · строки 175–178

```
177 Вызывает Sha.UpdateWithString(*Data, Data.Len())
```

<a id="sym-1365197"></a>

## UE::Anim::DataModel::FHasherSha::UpdateLegacyString

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 179 · function

```
void UE::Anim::DataModel::FHasherSha::UpdateLegacyString(const FString & Data,const TCHAR * Name)
```

AST · строки 179–182

```
181 Вызывает UpdateArray(Data.GetCharArray(), Name)
```

<a id="sym-1365198"></a>

## UE::Anim::DataModel::FHasherSha::BeginObject

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 183 · function

```
void UE::Anim::DataModel::FHasherSha::BeginObject(const TCHAR * Name=nullptr)
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-1365199"></a>

## UE::Anim::DataModel::FHasherSha::EndObject

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 186 · function

```
void UE::Anim::DataModel::FHasherSha::EndObject()
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-1365200"></a>

## UE::Anim::DataModel::FHasherSha::FinalGuid

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 190 · function

```
FGuid UE::Anim::DataModel::FHasherSha::FinalGuid()
```

AST · строки 190–199

```
192 Вызывает checkf(!bFinalized, TEXT("Calling FinalGuid more than once is not implemented."))
193 Записывает в bFinalized значение true
194 Вызывает Sha.Final()
196 Объявляет — uint32 Hash[5];
197 Вызывает Sha.GetHash(reinterpret_cast<uint8*>(Hash))
198 Возвращает FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
```

<a id="sym-1365201"></a>

## UE::Anim::DataModel::FHasherCopyToText::UpdateBytes

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 211 · function

```
void UE::Anim::DataModel::FHasherCopyToText::UpdateBytes(const uint8 * Data,int32 Size,const TCHAR * Name)
```

AST · строки 211–215

```
213 Операция — Text << Divider << Name << Divider
214 Вызывает UE::String::BytesToHex(TConstArrayView<uint8>(Data, Size), Text)
```

<a id="sym-1365202"></a>

## UE::Anim::DataModel::FHasherCopyToText::UpdateString

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 216 · function

```
void UE::Anim::DataModel::FHasherCopyToText::UpdateString(const FString & Data,const TCHAR * Name)
```

AST · строки 216–219

```
218 Операция — Text << Divider << Name << Divider << Data
```

<a id="sym-1365203"></a>

## UE::Anim::DataModel::FHasherCopyToText::BeginObject

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 220 · function

```
void UE::Anim::DataModel::FHasherCopyToText::BeginObject(const TCHAR * Name=nullptr)
```

AST · строки 220–223

```
222 Операция — Text << Divider << (Name ? Name : TEXT("")) << Open
```

<a id="sym-1365204"></a>

## UE::Anim::DataModel::FHasherCopyToText::EndObject

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 224 · function

```
void UE::Anim::DataModel::FHasherCopyToText::EndObject()
```

AST · строки 224–227

```
226 Операция — Text << Close
```

<a id="sym-1365205"></a>

## UE::Anim::DataModel::FHasherCopyToText::GetStringView

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 229 · function

```
FStringView UE::Anim::DataModel::FHasherCopyToText::GetStringView() const
```

AST · строки 229–232

```
231 Возвращает Text
```

<a id="sym-1365206"></a>

## UE::Anim::DataModel::FHasherCopyToText::GetString

Source/Runtime/Engine/Public/Animation/AnimDataModelHasher.h, строка 233 · function

```
FString UE::Anim::DataModel::FHasherCopyToText::GetString() const
```

Возвращает результат FString с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FString(Text)
```

<a id="sym-1365207"></a>

## UE::Anim::IAnimEventsFilterContext::ShouldFilterNotify

Source/Runtime/Engine/Public/Animation/AnimEventsFilterScope.h, строка 18 · prototype

```
bool UE::Anim::IAnimEventsFilterContext::ShouldFilterNotify(const FAnimNotifyEventReference & InNotifyEventRef) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365208"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 72 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanTakeTransition)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanTakeTransition). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1365209"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 73 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGraphStateChanged,const struct FAnimNode_StateMachine &,int32,int32)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGraphStateChanged,const struct FAnimNode_StateMachine &,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1365210"></a>

## FQueuedDrawDebugItem::FVectorEntry::FVectorEntry

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 97 · function

```
FQueuedDrawDebugItem::FVectorEntry::FVectorEntry(const FVector & InVector)
```

AST · строки 97–99

```
98 Инициализирует — : Value(InVector)
99 Пустое тело функции.
```

<a id="sym-1365211"></a>

## FQueuedDrawDebugItem::FQueuedDrawDebugItem

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 135 · function

```
FQueuedDrawDebugItem::FQueuedDrawDebugItem()
```

AST · строки 135–138

```
136 Инициализирует — : StartLoc(FVector(0.f)) , EndLoc(FVector(0.f))
138 Пустое тело функции.
```

<a id="sym-1365212"></a>

## FAnimInstanceProxy::FAnimInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 150 · prototype

```
FAnimInstanceProxy::FAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313798)

<a id="sym-1365213"></a>

## FAnimInstanceProxy::FAnimInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 151 · prototype

```
FAnimInstanceProxy::FAnimInstanceProxy(UAnimInstance * Instance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313799)

<a id="sym-1365214"></a>

## FAnimInstanceProxy::FAnimInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 153 · prototype

```
FAnimInstanceProxy::FAnimInstanceProxy(const FAnimInstanceProxy &)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313800)

<a id="sym-1365215"></a>

## FAnimInstanceProxy::operator =

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 154 · prototype

```
FAnimInstanceProxy & FAnimInstanceProxy::operator =(FAnimInstanceProxy &&)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313801)

<a id="sym-1365216"></a>

## FAnimInstanceProxy::operator =

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 155 · prototype

```
FAnimInstanceProxy & FAnimInstanceProxy::operator =(const FAnimInstanceProxy &)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313802)

<a id="sym-1365217"></a>

## FAnimInstanceProxy::~FAnimInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 156 · prototype

```
FAnimInstanceProxy::~FAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313803)

<a id="sym-1365218"></a>

## FAnimInstanceProxy::GetAnimClassInterface

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 160 · function

```
IAnimClassInterface * FAnimInstanceProxy::GetAnimClassInterface() const
```

AST · строки 160–163

```
162 Возвращает AnimClassInterface
```

<a id="sym-1365219"></a>

## FAnimInstanceProxy::GetDeltaSeconds

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 166 · function

```
float FAnimInstanceProxy::GetDeltaSeconds() const
```

AST · строки 166–169

```
168 Возвращает CurrentDeltaSeconds
```

<a id="sym-1365220"></a>

## FAnimInstanceProxy::GetTimeDilation

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 172 · function

```
float FAnimInstanceProxy::GetTimeDilation() const
```

AST · строки 172–175

```
174 Возвращает CurrentTimeDilation
```

<a id="sym-1365221"></a>

## FAnimInstanceProxy::IsBeingDebugged

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 179 · function

```
bool FAnimInstanceProxy::IsBeingDebugged() const
```

AST · строки 179–182

```
181 Возвращает bIsBeingDebugged
```

<a id="sym-1365222"></a>

## FAnimInstanceProxy::RecordNodeVisit

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 185 · prototype

```
void FAnimInstanceProxy::RecordNodeVisit(int32 TargetNodeIndex,int32 SourceNodeIndex,float BlendWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313960)

Комментарий исходника

```
Record a visited node in the debugger
```

<a id="sym-1365223"></a>

## FAnimInstanceProxy::RecordNodeAttribute

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 188 · prototype

```
void FAnimInstanceProxy::RecordNodeAttribute(const FAnimInstanceProxy & InSourceProxy,int32 InTargetNodeIndex,int32 InSourceNodeIndex,FName InAttribute)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313961)

Комментарий исходника

```
Record a node attribute in the debugger
```

<a id="sym-1365224"></a>

## FAnimInstanceProxy::RecordNodeSync

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 191 · function

```
void FAnimInstanceProxy::RecordNodeSync(int32 InSourceNodeIndex,FName InSyncGroup)
```

Передаёт управление NodeSyncsThisFrame.FindOrAdd с аргументами InSourceNodeIndex, InSyncGroup. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает NodeSyncsThisFrame.FindOrAdd(InSourceNodeIndex, InSyncGroup)
```

<a id="sym-1365225"></a>

## FAnimInstanceProxy::GetAnimBlueprint

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 196 · function

```
UAnimBlueprint * FAnimInstanceProxy::GetAnimBlueprint() const
```

AST · строки 196–200

```
198 Объявляет — UClass* ActualAnimClass = IAnimClassInterface::GetActualAnimClass(AnimClassInterface);
199 Возвращает ActualAnimClass ? Cast<UAnimBlueprint>(ActualAnimClass->ClassGeneratedBy) : nullptr
```

<a id="sym-1365226"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 204 · prototype

```
void FAnimInstanceProxy::RegisterWatchedPose(const FCompactPose & Pose,const FBlendedCurve & InCurve,int32 LinkID)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313962)

Комментарий исходника

```
Record pose for node of ID LinkID if it is currently being watched
```

<a id="sym-1365227"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 206 · prototype

```
void FAnimInstanceProxy::RegisterWatchedPose(const FCSPose<FCompactPose> & Pose,const FBlendedCurve & InCurve,int32 LinkID)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313963)

<a id="sym-1365228"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 209 · prototype

```
void FAnimInstanceProxy::RegisterWatchedPose(const FPoseContext & Pose,int32 LinkID)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313964)

Комментарий исходника

```
Record pose for node of ID LinkID if it is currently being watched
```

<a id="sym-1365229"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 210 · prototype

```
void FAnimInstanceProxy::RegisterWatchedPose(const FComponentSpacePoseContext & Pose,int32 LinkID)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313965)

<a id="sym-1365230"></a>

## FAnimInstanceProxy::TickSyncGroupWriteIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 214 · function

```
void FAnimInstanceProxy::TickSyncGroupWriteIndex()
```

Передаёт управление FlipBufferWriteIndex без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает FlipBufferWriteIndex()
```

<a id="sym-1365231"></a>

## FAnimInstanceProxy::FlipBufferWriteIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 220 · function

```
void FAnimInstanceProxy::FlipBufferWriteIndex()
```

AST · строки 220–223

```
222 Записывает в BufferWriteIndex значение GetBufferReadIndex()
```

<a id="sym-1365232"></a>

## FAnimInstanceProxy::GetSyncGroupRead

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 226 · function

```
const TArray<FAnimGroupInstance> & FAnimInstanceProxy::GetSyncGroupRead() const
```

Границы Ctags · строки 226–230

```
228 Объявляет — static const TArray<FAnimGroupInstance> Dummy;
229 Возвращает Dummy
```

<a id="sym-1365233"></a>

## FAnimInstanceProxy::GetSyncGroupMapRead

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 233 · function

```
const FSyncGroupMap & FAnimInstanceProxy::GetSyncGroupMapRead() const
```

Возвращает результат Sync.GetSyncGroupMapRead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–236

```
235 Возвращает Sync.GetSyncGroupMapRead()
```

<a id="sym-1365234"></a>

## FAnimInstanceProxy::GetUngroupedActivePlayersRead

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 239 · function

```
const TArray<FAnimTickRecord> & FAnimInstanceProxy::GetUngroupedActivePlayersRead()
```

Возвращает результат Sync.GetUngroupedActivePlayersRead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–242

```
241 Возвращает Sync.GetUngroupedActivePlayersRead()
```

<a id="sym-1365235"></a>

## FAnimInstanceProxy::TickAssetPlayerInstances

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 245 · prototype

```
void FAnimInstanceProxy::TickAssetPlayerInstances(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313836)

<a id="sym-1365236"></a>

## FAnimInstanceProxy::TickAssetPlayerInstances

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 248 · prototype

```
void FAnimInstanceProxy::TickAssetPlayerInstances()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313835)

<a id="sym-1365237"></a>

## FAnimInstanceProxy::AddAnimNotifyFromGeneratedClass

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 251 · prototype

```
void FAnimInstanceProxy::AddAnimNotifyFromGeneratedClass(int32 NotifyIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313840)

Комментарий исходника

```
Queues an Anim Notify from the shared list on our generated class
```

<a id="sym-1365238"></a>

## FAnimInstanceProxy::TriggerAnimNotifies

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 254 · prototype

```
void FAnimInstanceProxy::TriggerAnimNotifies(USkeletalMeshComponent * SkelMeshComp,float DeltaSeconds)
```

Комментарий исходника

```
Trigger any anim notifies
```

<a id="sym-1365239"></a>

## FAnimInstanceProxy::IsSkeletonCompatible

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 257 · function

```
bool FAnimInstanceProxy::IsSkeletonCompatible(USkeleton const * InSkeleton) const
```

AST · строки 257–260

```
259 Возвращает Skeleton != nullptr && InSkeleton != nullptr
```

<a id="sym-1365240"></a>

## FAnimInstanceProxy::ShouldExtractRootMotion

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 263 · function

```
bool FAnimInstanceProxy::ShouldExtractRootMotion() const
```

AST · строки 263–266

```
265 Возвращает bShouldExtractRootMotion
```

<a id="sym-1365241"></a>

## FAnimInstanceProxy::SavePoseSnapshot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 269 · prototype

```
void FAnimInstanceProxy::SavePoseSnapshot(USkeletalMeshComponent * InSkeletalMeshComponent,FName SnapshotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313820)

Комментарий исходника

```
Save a pose snapshot to the internal snapshot cache
```

<a id="sym-1365242"></a>

## FAnimInstanceProxy::AddPoseSnapshot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 272 · prototype

```
FPoseSnapshot & FAnimInstanceProxy::AddPoseSnapshot(FName SnapshotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313966)

Комментарий исходника

```
Add an empty pose snapshot to the internal snapshot cache (or recycle an existing pose snapshot if the name is already in use)
```

<a id="sym-1365243"></a>

## FAnimInstanceProxy::RemovePoseSnapshot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 275 · prototype

```
void FAnimInstanceProxy::RemovePoseSnapshot(FName SnapshotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313968)

Комментарий исходника

```
Remove a previously saved pose snapshot from the internal snapshot cache
```

<a id="sym-1365244"></a>

## FAnimInstanceProxy::GetPoseSnapshot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 278 · prototype

```
const FPoseSnapshot * FAnimInstanceProxy::GetPoseSnapshot(FName SnapshotName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313970)

Комментарий исходника

```
Get a cached pose snapshot by name
```

<a id="sym-1365245"></a>

## FAnimInstanceProxy::GetInitializationCounter

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 281 · function

```
const FGraphTraversalCounter & FAnimInstanceProxy::GetInitializationCounter() const
```

Границы Ctags · строки 281–281

```
281 Возвращает InitializationCounter
```

<a id="sym-1365246"></a>

## FAnimInstanceProxy::GetCachedBonesCounter

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 282 · function

```
const FGraphTraversalCounter & FAnimInstanceProxy::GetCachedBonesCounter() const
```

Границы Ctags · строки 282–282

```
282 Возвращает CachedBonesCounter
```

<a id="sym-1365247"></a>

## FAnimInstanceProxy::GetUpdateCounter

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 283 · function

```
const FGraphTraversalCounter & FAnimInstanceProxy::GetUpdateCounter() const
```

Границы Ctags · строки 283–283

```
283 Возвращает UpdateCounter
```

<a id="sym-1365248"></a>

## FAnimInstanceProxy::GetEvaluationCounter

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 284 · function

```
const FGraphTraversalCounter & FAnimInstanceProxy::GetEvaluationCounter() const
```

Границы Ctags · строки 284–284

```
284 Возвращает EvaluationCounter
```

<a id="sym-1365249"></a>

## FAnimInstanceProxy::GetSlotNodeInitializationCounter

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 285 · function

```
const FGraphTraversalCounter & FAnimInstanceProxy::GetSlotNodeInitializationCounter() const
```

Границы Ctags · строки 285–285

```
285 Возвращает SlotNodeInitializationCounter
```

<a id="sym-1365250"></a>

## FAnimInstanceProxy::ResetUpdateCounter

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 287 · function

```
void FAnimInstanceProxy::ResetUpdateCounter()
```

Передаёт управление UpdateCounter.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 287–287

```
287 Вызывает UpdateCounter.Reset()
```

<a id="sym-1365251"></a>

## FAnimInstanceProxy::GetExtractedRootMotion

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 290 · function

```
FRootMotionMovementParams & FAnimInstanceProxy::GetExtractedRootMotion()
```

Границы Ctags · строки 290–290

```
290 Возвращает ExtractedRootMotion
```

<a id="sym-1365252"></a>

## FAnimInstanceProxy::GetAnimInstanceObject

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 293 · function

```
UObject * FAnimInstanceProxy::GetAnimInstanceObject()
```

AST · строки 293–293

```
293 Возвращает AnimInstanceObject
```

<a id="sym-1365253"></a>

## FAnimInstanceProxy::GetAnimInstanceObject

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 294 · function

```
const UObject * FAnimInstanceProxy::GetAnimInstanceObject() const
```

AST · строки 294–294

```
294 Возвращает AnimInstanceObject
```

<a id="sym-1365254"></a>

## FAnimInstanceProxy::GetMutableNodeFromIndexUntyped

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 297 · prototype

```
FAnimNode_Base * FAnimInstanceProxy::GetMutableNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313859)

Комментарий исходника

```
Gets an unchecked (can return nullptr) node given an index into the node property array
```

<a id="sym-1365255"></a>

## FAnimInstanceProxy::GetNodeFromIndexUntyped

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 300 · prototype

```
const FAnimNode_Base * FAnimInstanceProxy::GetNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313858)

Комментарий исходника

```
Gets an unchecked (can return nullptr) node given an index into the node property array
```

<a id="sym-1365256"></a>

## FAnimInstanceProxy::GetCheckedMutableNodeFromIndexUntyped

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 303 · prototype

```
FAnimNode_Base * FAnimInstanceProxy::GetCheckedMutableNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313857)

Комментарий исходника

```
Gets a checked node given an index into the node property array
```

<a id="sym-1365257"></a>

## FAnimInstanceProxy::GetCheckedNodeFromIndexUntyped

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 306 · prototype

```
const FAnimNode_Base * FAnimInstanceProxy::GetCheckedNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313856)

Комментарий исходника

```
Gets a checked node given an index into the node property array
```

<a id="sym-1365258"></a>

## FAnimInstanceProxy::GetCheckedNodeFromIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 310 · function

```
const NodeType * FAnimInstanceProxy::GetCheckedNodeFromIndex(int32 NodeIdx) const
```

AST · строки 310–313

```
312 Возвращает (NodeType*)GetCheckedNodeFromIndexUntyped(NodeIdx, NodeType::StaticStruct())
```

<a id="sym-1365259"></a>

## FAnimInstanceProxy::GetCheckedMutableNodeFromIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 317 · function

```
NodeType * FAnimInstanceProxy::GetCheckedMutableNodeFromIndex(int32 NodeIdx) const
```

AST · строки 317–320

```
319 Возвращает (NodeType*)GetCheckedMutableNodeFromIndexUntyped(NodeIdx, NodeType::StaticStruct())
```

<a id="sym-1365260"></a>

## FAnimInstanceProxy::GetNodeFromIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 324 · function

```
const NodeType * FAnimInstanceProxy::GetNodeFromIndex(int32 NodeIdx) const
```

AST · строки 324–327

```
326 Возвращает (NodeType*)GetNodeFromIndexUntyped(NodeIdx, NodeType::StaticStruct())
```

<a id="sym-1365261"></a>

## FAnimInstanceProxy::GetMutableNodeFromIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 331 · function

```
NodeType * FAnimInstanceProxy::GetMutableNodeFromIndex(int32 NodeIdx) const
```

AST · строки 331–334

```
333 Возвращает (NodeType*)GetNodeFromIndexUntyped(NodeIdx, NodeType::StaticStruct())
```

<a id="sym-1365262"></a>

## FAnimInstanceProxy::GetRequiredBones

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 337 · function

```
const FBoneContainer & FAnimInstanceProxy::GetRequiredBones() const
```

Границы Ctags · строки 337–340

```
339 Возвращает *RequiredBones
```

<a id="sym-1365263"></a>

## FAnimInstanceProxy::GetRequiredBones

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 343 · function

```
FBoneContainer & FAnimInstanceProxy::GetRequiredBones()
```

Границы Ctags · строки 343–346

```
345 Возвращает *RequiredBones
```

<a id="sym-1365264"></a>

## FAnimInstanceProxy::GetLODLevel

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 349 · function

```
int32 FAnimInstanceProxy::GetLODLevel() const
```

AST · строки 349–352

```
351 Возвращает LODLevel
```

<a id="sym-1365265"></a>

## FAnimInstanceProxy::GetSkelMeshCompLocalToWorld

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 355 · function

```
const FTransform & FAnimInstanceProxy::GetSkelMeshCompLocalToWorld() const
```

Границы Ctags · строки 355–358

```
357 Возвращает ComponentTransform
```

<a id="sym-1365266"></a>

## FAnimInstanceProxy::GetSkelMeshCompOwnerTransform

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 361 · function

```
const FTransform & FAnimInstanceProxy::GetSkelMeshCompOwnerTransform() const
```

Границы Ctags · строки 361–364

```
363 Возвращает ActorTransform
```

<a id="sym-1365267"></a>

## FAnimInstanceProxy::IsSkeletonValid

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 367 · function

```
bool FAnimInstanceProxy::IsSkeletonValid() const
```

Результат определяет оператор != для левого операнда Skeleton и правого операнда nullptr.

AST · строки 367–370

```
369 Возвращает Skeleton != nullptr
```

<a id="sym-1365268"></a>

## FAnimInstanceProxy::GetSkeleton

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 373 · function

```
USkeleton * FAnimInstanceProxy::GetSkeleton()
```

AST · строки 373–379

```
377 Вызывает ensureAlways(Skeleton)
378 Возвращает Skeleton
```

<a id="sym-1365269"></a>

## FAnimInstanceProxy::GetSkelMeshComponent

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 382 · function

```
USkeletalMeshComponent * FAnimInstanceProxy::GetSkelMeshComponent() const
```

AST · строки 382–388

```
386 Вызывает ensureAlways(SkeletalMeshComponent)
387 Возвращает SkeletalMeshComponent
```

<a id="sym-1365270"></a>

## FAnimInstanceProxy::GetMainInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 391 · function

```
FAnimInstanceProxy * FAnimInstanceProxy::GetMainInstanceProxy() const
```

AST · строки 391–395

```
394 Возвращает MainInstanceProxy
```

<a id="sym-1365271"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecord

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 398 · prototype

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecord(int32 GroupIndex,FAnimGroupInstance * & OutSyncGroupPtr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313828)

<a id="sym-1365272"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecordInScope

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 401 · prototype

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecordInScope(int32 GroupIndex,EAnimSyncGroupScope Scope,FAnimGroupInstance * & OutSyncGroupPtr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313829)

<a id="sym-1365273"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecord

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 404 · prototype

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecord(FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313826)

<a id="sym-1365274"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecordInScope

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 407 · prototype

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecordInScope(FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName,EAnimSyncGroupScope Scope)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313827)

<a id="sym-1365275"></a>

## FAnimInstanceProxy::MakeSequenceTickRecord

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 410 · prototype

```
void FAnimInstanceProxy::MakeSequenceTickRecord(FAnimTickRecord & TickRecord,UAnimSequenceBase * Sequence,bool bLooping,float PlayRate,float FinalBlendWeight,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313830)

<a id="sym-1365276"></a>

## FAnimInstanceProxy::MakeBlendSpaceTickRecord

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 413 · prototype

```
void FAnimInstanceProxy::MakeBlendSpaceTickRecord(FAnimTickRecord & TickRecord,UBlendSpace * BlendSpace,const FVector & BlendInput,TArray<FBlendSampleData> & BlendSampleDataCache,FBlendFilter & BlendFilter,bool bLooping,float PlayRate,float FinalBlendWeight,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313831)

<a id="sym-1365277"></a>

## FAnimInstanceProxy::MakePoseAssetTickRecord

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 416 · prototype

```
void FAnimInstanceProxy::MakePoseAssetTickRecord(FAnimTickRecord & TickRecord,class UPoseAsset * PoseAsset,float FinalBlendWeight) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313832)

<a id="sym-1365278"></a>

## FAnimInstanceProxy::AddTickRecord

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 419 · function

```
void FAnimInstanceProxy::AddTickRecord(const FAnimTickRecord & InTickRecord,const UE::Anim::FAnimSyncParams & InSyncParams=UE::Anim::FAnimSyncParams ())
```

Передаёт управление Sync.AddTickRecord с аргументами InTickRecord, InSyncParams. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает Sync.AddTickRecord(InTickRecord, InSyncParams)
```

<a id="sym-1365279"></a>

## FAnimInstanceProxy::GetSlotWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 433 · prototype

```
void FAnimInstanceProxy::GetSlotWeight(const FName & SlotNodeName,float & out_SlotNodeWeight,float & out_SourceWeight,float & out_TotalNodeWeight) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313878)

Комментарий исходника

```
Get Slot Node Weight : this returns new Slot Node Weight, Source Weight, Original TotalNodeWeight
						this 3 values can't be derived from each other

@param SlotNodeName : the name of the slot node you're querying
@param out_SlotNodeWeight : The node weight for this slot node in the range of [0, 1]
@param out_SourceWeight : The Source weight for this node. 
@param out_TotalNodeWeight : Total weight of this node
```

<a id="sym-1365280"></a>

## FAnimInstanceProxy::SlotEvaluatePose

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 437 · prototype

```
void FAnimInstanceProxy::SlotEvaluatePose(const FName & SlotNodeName,const FCompactPose & SourcePose,const FBlendedCurve & SourceCurve,float InSourceWeight,FCompactPose & BlendedPose,FBlendedCurve & BlendedCurve,float InBlendWeight,float InTotalNodeWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313875)

Комментарий исходника

```
Evaluate a pose for a named montage slot
```

<a id="sym-1365281"></a>

## FAnimInstanceProxy::SlotEvaluatePose

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 439 · prototype

```
void FAnimInstanceProxy::SlotEvaluatePose(const FName & SlotNodeName,const FAnimationPoseData & SourceAnimationPoseData,float InSourceWeight,FAnimationPoseData & OutBlendedAnimationPoseData,float InBlendWeight,float InTotalNodeWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313877)

<a id="sym-1365282"></a>

## FAnimInstanceProxy::UpdateSlotNodeWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 442 · prototype

```
void FAnimInstanceProxy::UpdateSlotNodeWeight(const FName & SlotNodeName,float InLocalMontageWeight,float InNodeGlobalWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313847)

Комментарий исходника

```
Allow slot nodes to store off their weight during ticking
```

<a id="sym-1365283"></a>

## FAnimInstanceProxy::GetSlotInertializationRequest

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 445 · prototype

```
bool FAnimInstanceProxy::GetSlotInertializationRequest(const FName & SlotName,UE::Anim::FSlotInertializationRequest & OutRequest)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313848)

<a id="sym-1365284"></a>

## FAnimInstanceProxy::GetSlotInertializationRequestData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 447 · prototype

```
bool FAnimInstanceProxy::GetSlotInertializationRequestData(const FName & SlotName,FInertializationRequest & OutRequest)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313849)

<a id="sym-1365285"></a>

## FAnimInstanceProxy::RegisterSlotNodeWithAnimInstance

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 450 · prototype

```
void FAnimInstanceProxy::RegisterSlotNodeWithAnimInstance(const FName & SlotNodeName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313846)

Комментарий исходника

```
Register a named slot
```

<a id="sym-1365286"></a>

## FAnimInstanceProxy::HasRootNode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 453 · function

```
bool FAnimInstanceProxy::HasRootNode() const
```

Результат определяет оператор != для левого операнда RootNode и правого операнда nullptr.

AST · строки 453–456

```
455 Возвращает RootNode != nullptr
```

<a id="sym-1365287"></a>

## FAnimInstanceProxy::GetRootNode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 459 · function

```
FAnimNode_Base * FAnimInstanceProxy::GetRootNode()
```

AST · строки 459–462

```
461 Возвращает RootNode
```

<a id="sym-1365288"></a>

## FAnimInstanceProxy::GatherDebugData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 465 · prototype

```
void FAnimInstanceProxy::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313881)

Комментарий исходника

```
Gather debug data from this instance proxy and the blend tree for display
```

<a id="sym-1365289"></a>

## FAnimInstanceProxy::GatherDebugData_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 468 · prototype

```
void FAnimInstanceProxy::GatherDebugData_WithRoot(FNodeDebugData & DebugData,FAnimNode_Base * InRootNode,FName InLayerName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313882)

Комментарий исходника

```
Gather debug data from this instance proxy and the specified blend tree root for display
```

<a id="sym-1365290"></a>

## FAnimInstanceProxy::AnimDrawDebugOnScreenMessage

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 473 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugOnScreenMessage(const FString & DebugMessage,const FColor & Color,const FVector2D & TextScale=FVector2D::UnitVector,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365301)

<a id="sym-1365291"></a>

## FAnimInstanceProxy::AnimDrawDebugInWorldMessage

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 474 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugInWorldMessage(const FString & DebugMessage,const FVector & TextLocation,const FColor & Color,float TextScale)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313884)

<a id="sym-1365292"></a>

## FAnimInstanceProxy::AnimDrawDebugLine

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 475 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugLine(const FVector & StartLoc,const FVector & EndLoc,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365303)

<a id="sym-1365293"></a>

## FAnimInstanceProxy::AnimDrawDebugDirectionalArrow

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 476 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365304)

<a id="sym-1365294"></a>

## FAnimInstanceProxy::AnimDrawDebugSphere

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 477 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365305)

<a id="sym-1365295"></a>

## FAnimInstanceProxy::AnimDrawDebugCoordinateSystem

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 478 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugCoordinateSystem(FVector const & AxisLoc,FRotator const & AxisRot,float Scale=1.f,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365306)

<a id="sym-1365296"></a>

## FAnimInstanceProxy::AnimDrawDebugPlane

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 479 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugPlane(const FTransform & BaseTransform,float Radii,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365307)

<a id="sym-1365297"></a>

## FAnimInstanceProxy::AnimDrawDebugPoint

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 480 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugPoint(const FVector & Loc,float Size,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365308)

<a id="sym-1365298"></a>

## FAnimInstanceProxy::AnimDrawDebugCircle

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 481 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugCircle(const FVector & Center,float Radius,int32 Segments,const FColor & Color,const FVector & UpVector=FVector::UpVector,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365309)

<a id="sym-1365299"></a>

## FAnimInstanceProxy::AnimDrawDebugCone

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 482 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugCone(const FVector & Center,float Radius,const FVector & Direction,float AngleWidth,float AngleHeight,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365310)

<a id="sym-1365300"></a>

## FAnimInstanceProxy::AnimDrawDebugCapsule

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 483 · prototype

```
void FAnimInstanceProxy::AnimDrawDebugCapsule(const FVector & Center,float HalfHeight,float Radius,const FRotator & Rotation,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1366.md#sym-1365311)

<a id="sym-1365301"></a>

## FAnimInstanceProxy::AnimDrawDebugOnScreenMessage

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 485 · function

```
void FAnimInstanceProxy::AnimDrawDebugOnScreenMessage(const FString & DebugMessage,const FColor & Color,const FVector2D & TextScale=FVector2D::UnitVector,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-1365302"></a>

## FAnimInstanceProxy::AnimDrawDebugInWorldMessage

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 486 · function

```
void FAnimInstanceProxy::AnimDrawDebugInWorldMessage(const FString & DebugMessage,const FVector & TextLocation,const FColor & Color,float TextScale)
```

AST · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-1365303"></a>

## FAnimInstanceProxy::AnimDrawDebugLine

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 487 · function

```
void FAnimInstanceProxy::AnimDrawDebugLine(const FVector & StartLoc,const FVector & EndLoc,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-1365304"></a>

## FAnimInstanceProxy::AnimDrawDebugDirectionalArrow

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 488 · function

```
void FAnimInstanceProxy::AnimDrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 488–488

```
488 Пустое тело функции.
```

<a id="sym-1365305"></a>

## FAnimInstanceProxy::AnimDrawDebugSphere

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 489 · function

```
void FAnimInstanceProxy::AnimDrawDebugSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 489–489

```
489 Пустое тело функции.
```

<a id="sym-1365306"></a>

## FAnimInstanceProxy::AnimDrawDebugCoordinateSystem

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 490 · function

```
void FAnimInstanceProxy::AnimDrawDebugCoordinateSystem(FVector const & AxisLoc,FRotator const & AxisRot,float Scale=1.f,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 490–490

```
490 Пустое тело функции.
```

<a id="sym-1365307"></a>

## FAnimInstanceProxy::AnimDrawDebugPlane

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 491 · function

```
void FAnimInstanceProxy::AnimDrawDebugPlane(const FTransform & BaseTransform,float Radii,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-1365308"></a>

## FAnimInstanceProxy::AnimDrawDebugPoint

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 492 · function

```
void FAnimInstanceProxy::AnimDrawDebugPoint(const FVector & Loc,float Size,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-1365309"></a>

## FAnimInstanceProxy::AnimDrawDebugCircle

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 493 · function

```
void FAnimInstanceProxy::AnimDrawDebugCircle(const FVector & Center,float Radius,int32 Segments,const FColor & Color,const FVector & UpVector=FVector::UpVector,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.f)
```

AST · строки 493–493

```
493 Пустое тело функции.
```

<a id="sym-1365310"></a>

## FAnimInstanceProxy::AnimDrawDebugCone

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 494 · function

```
void FAnimInstanceProxy::AnimDrawDebugCone(const FVector & Center,float Radius,const FVector & Direction,float AngleWidth,float AngleHeight,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.f)
```

AST · строки 494–494

```
494 Пустое тело функции.
```

<a id="sym-1365311"></a>

## FAnimInstanceProxy::AnimDrawDebugCapsule

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 495 · function

```
void FAnimInstanceProxy::AnimDrawDebugCapsule(const FVector & Center,float HalfHeight,float Radius,const FRotator & Rotation,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-1365312"></a>

## FAnimInstanceProxy::GetActorName

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 499 · function

```
const FString & FAnimInstanceProxy::GetActorName() const
```

Границы Ctags · строки 499–502

```
501 Возвращает ActorName
```

<a id="sym-1365313"></a>

## FAnimInstanceProxy::GetAnimInstanceName

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 505 · function

```
FString FAnimInstanceProxy::GetAnimInstanceName() const
```

Возвращает результат AnimInstanceObject->GetFullName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает AnimInstanceObject->GetFullName()
```

<a id="sym-1365314"></a>

## FAnimInstanceProxy::GetRootMotionMode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 511 · function

```
ERootMotionMode::Type FAnimInstanceProxy::GetRootMotionMode() const
```

AST · строки 511–514

```
513 Возвращает RootMotionMode
```

<a id="sym-1365315"></a>

## FAnimInstanceProxy::GetStateMachineInstanceFromName

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 517 · prototype

```
const FAnimNode_StateMachine * FAnimInstanceProxy::GetStateMachineInstanceFromName(FName MachineName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313943)

Комментарий исходника

```
Gets the runtime instance of the specified state machine by Name
```

<a id="sym-1365316"></a>

## FAnimInstanceProxy::GetStateMachineInstance

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 520 · prototype

```
const FAnimNode_StateMachine * FAnimInstanceProxy::GetStateMachineInstance(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313930)

Комментарий исходника

```
Gets the runtime instance of the specified state machine
```

<a id="sym-1365317"></a>

## FAnimInstanceProxy::GetMachineDescription

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 523 · prototype

```
const FBakedAnimationStateMachine * FAnimInstanceProxy::GetMachineDescription(IAnimClassInterface * AnimBlueprintClass,const FAnimNode_StateMachine * MachineInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313942)

Комментарий исходника

```
Get the machine description for the specified instance. Does not rely on PRIVATE_MachineDescription being initialized
```

<a id="sym-1365318"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 529 · prototype

```
int32 FAnimInstanceProxy::GetInstanceAssetPlayerIndex(FName MachineName,FName StateName,FName InstanceName=NAME_None) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313948)

Комментарий исходника

```
Get the index of the specified instance asset player. Useful to pass to GetInstanceAssetPlayerLength (etc.).
Passing NAME_None to InstanceName will return the first (assumed only) player instance index found.
```

<a id="sym-1365319"></a>

## FAnimInstanceProxy::GetRecordedMachineWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 531 · prototype

```
float FAnimInstanceProxy::GetRecordedMachineWeight(const int32 InMachineClassIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313949)

<a id="sym-1365320"></a>

## FAnimInstanceProxy::RecordMachineWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 532 · prototype

```
void FAnimInstanceProxy::RecordMachineWeight(const int32 InMachineClassIndex,const float InMachineWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313950)

<a id="sym-1365321"></a>

## FAnimInstanceProxy::GetRecordedStateWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 534 · prototype

```
float FAnimInstanceProxy::GetRecordedStateWeight(const int32 InMachineClassIndex,const int32 InStateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313951)

<a id="sym-1365322"></a>

## FAnimInstanceProxy::RecordStateWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 535 · prototype

```
void FAnimInstanceProxy::RecordStateWeight(const int32 InMachineClassIndex,const int32 InStateIndex,const float InStateWeight,const float InElapsedTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313952)

<a id="sym-1365323"></a>

## FAnimInstanceProxy::IsSlotNodeRelevantForNotifies

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 537 · prototype

```
bool FAnimInstanceProxy::IsSlotNodeRelevantForNotifies(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313851)

<a id="sym-1365324"></a>

## FAnimInstanceProxy::ResetDynamics

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 539 · prototype

```
void FAnimInstanceProxy::ResetDynamics(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313953)

Комментарий исходника

```
Reset any dynamics running simulation-style updates (e.g. on teleport, time skip etc.)
```

<a id="sym-1365325"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayers

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 542 · prototype

```
TArray<const FAnimNode_AssetPlayerBase * > FAnimInstanceProxy::GetInstanceAssetPlayers(const FName & GraphName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313956)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerBase class within the specified (named) Animation Graph
```

<a id="sym-1365326"></a>

## FAnimInstanceProxy::GetMutableInstanceAssetPlayers

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 545 · prototype

```
TArray<FAnimNode_AssetPlayerBase * > FAnimInstanceProxy::GetMutableInstanceAssetPlayers(const FName & GraphName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313957)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerBase class within the specified (named) Animation Graph
```

<a id="sym-1365327"></a>

## FAnimInstanceProxy::GetInstanceRelevantAssetPlayers

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 548 · prototype

```
TArray<const FAnimNode_AssetPlayerRelevancyBase * > FAnimInstanceProxy::GetInstanceRelevantAssetPlayers(const FName & GraphName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313958)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerRelevancyBase class within the specified (named) Animation Graph
```

<a id="sym-1365328"></a>

## FAnimInstanceProxy::GetMutableInstanceRelevantAssetPlayers

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 551 · prototype

```
TArray<FAnimNode_AssetPlayerRelevancyBase * > FAnimInstanceProxy::GetMutableInstanceRelevantAssetPlayers(const FName & GraphName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313959)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerRelevancyBase class within the specified (named) Animation Graph
```

<a id="sym-1365329"></a>

## FAnimInstanceProxy::IsSyncGroupValid

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 554 · prototype

```
bool FAnimInstanceProxy::IsSyncGroupValid(FName InSyncGroupName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313844)

Комментарий исходника

```
Returns true if SyncGroupName is valid (exists, and if is based on markers, has valid markers)
```

<a id="sym-1365330"></a>

## FAnimInstanceProxy::ResetDynamics

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 557 · prototype

```
void FAnimInstanceProxy::ResetDynamics()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313954)

<a id="sym-1365331"></a>

## FAnimInstanceProxy::GetComponentRelativeTransform

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 560 · function

```
const FTransform & FAnimInstanceProxy::GetComponentRelativeTransform() const
```

Границы Ctags · строки 560–560

```
560 Возвращает ComponentRelativeTransform
```

<a id="sym-1365332"></a>

## FAnimInstanceProxy::GetComponentTransform

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 563 · function

```
const FTransform & FAnimInstanceProxy::GetComponentTransform() const
```

Границы Ctags · строки 563–563

```
563 Возвращает ComponentTransform
```

<a id="sym-1365333"></a>

## FAnimInstanceProxy::GetActorTransform

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 566 · function

```
const FTransform & FAnimInstanceProxy::GetActorTransform() const
```

Границы Ctags · строки 566–566

```
566 Возвращает ActorTransform
```

<a id="sym-1365334"></a>

## FAnimInstanceProxy::TraceMontageEvaluationData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 569 · prototype

```
void FAnimInstanceProxy::TraceMontageEvaluationData(const FAnimationUpdateContext & InContext,const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313955)

Комментарий исходника

```
Trace montage debug data for the specified slot
```

<a id="sym-1365335"></a>

## FAnimInstanceProxy::GetAnimBlueprintDebugData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 572 · prototype

```
FAnimBlueprintDebugData * FAnimInstanceProxy::GetAnimBlueprintDebugData() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313979)

Комментарий исходника

```
Get the debug data for this instance's anim bp
```

<a id="sym-1365336"></a>

## FAnimInstanceProxy::AddAnimNotifies

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 579 · prototype

```
void FAnimInstanceProxy::AddAnimNotifies(const TArray<FAnimNotifyEventReference> & NewNotifies,const float InstanceWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313837)

Комментарий исходника

```
Add anim notifies to the proxies notify queue
@param NewNotifies		The notifies to add
@param InstanceWeight	The effective weight of the notifies (used for trigger filtering)
```

<a id="sym-1365337"></a>

## FAnimInstanceProxy::SetInterpolationOverride

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 582 · prototype

```
void FAnimInstanceProxy::SetInterpolationOverride(TOptional<EAnimInterpolationType> InterpolationType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313987)

Комментарий исходника

```
Set the optional animation interpolation type override. When not set, it will use the interpolation type set inside the animation asset.
```

<a id="sym-1365338"></a>

## FAnimInstanceProxy::GetInterpolationOverride

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 585 · prototype

```
TOptional<EAnimInterpolationType> FAnimInstanceProxy::GetInterpolationOverride() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313988)

Комментарий исходника

```
Get the interpolation type override. If not set, it will use the iterpolation type set inside the animation asset.
```

<a id="sym-1365339"></a>

## FAnimInstanceProxy::Initialize

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 603 · prototype

```
void FAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313807)

Комментарий исходника

```
Called when our anim instance is being initialized
```

<a id="sym-1365340"></a>

## FAnimInstanceProxy::Uninitialize

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 606 · prototype

```
void FAnimInstanceProxy::Uninitialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313816)

Комментарий исходника

```
Called when our anim instance is being uninitialized
```

<a id="sym-1365341"></a>

## FAnimInstanceProxy::UpdateActiveAnimNotifiesSinceLastTick

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 609 · prototype

```
void FAnimInstanceProxy::UpdateActiveAnimNotifiesSinceLastTick(const FAnimNotifyQueue & AnimInstanceQueue)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313817)

Комментарий исходника

```
Let us copy the full notify queue from the last frame
```

<a id="sym-1365342"></a>

## FAnimInstanceProxy::PreUpdate

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 612 · prototype

```
void FAnimInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313818)

Комментарий исходника

```
Called before update so we can copy any data we need
```

<a id="sym-1365343"></a>

## FAnimInstanceProxy::OnPreUpdateLODChanged

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 615 · prototype

```
void FAnimInstanceProxy::OnPreUpdateLODChanged(const int32 PreviousLODIndex,const int32 NewLODIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313819)

Комментарий исходника

```
Called during PreUpdate, if SkelMesh LOD has changed since last update
```

<a id="sym-1365344"></a>

## FAnimInstanceProxy::Update

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 618 · function

```
void FAnimInstanceProxy::Update(float DeltaSeconds)
```

AST · строки 618–618

```
618 Пустое тело функции.
```

<a id="sym-1365345"></a>

## FAnimInstanceProxy::UpdateAnimationNode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 621 · prototype

```
void FAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313804)

Комментарий исходника

```
Updates the anim graph
```

<a id="sym-1365346"></a>

## FAnimInstanceProxy::UpdateAnimationNode_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 624 · prototype

```
void FAnimInstanceProxy::UpdateAnimationNode_WithRoot(const FAnimationUpdateContext & InContext,FAnimNode_Base * InRootNode,FName InLayerName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313805)

Комментарий исходника

```
Updates the anim graph using a specified root node
```

<a id="sym-1365347"></a>

## FAnimInstanceProxy::PreEvaluateAnimation

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 627 · prototype

```
void FAnimInstanceProxy::PreEvaluateAnimation(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313868)

Комментарий исходника

```
Called on the game thread pre-evaluate.
```

<a id="sym-1365348"></a>

## FAnimInstanceProxy::GetCustomRootNode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 630 · function

```
FAnimNode_Base * FAnimInstanceProxy::GetCustomRootNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 630–633

```
632 Возвращает nullptr
```

<a id="sym-1365349"></a>

## FAnimInstanceProxy::GetCustomNodes

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 636 · function

```
void FAnimInstanceProxy::GetCustomNodes(TArray<FAnimNode_Base * > & OutNodes)
```

AST · строки 636–638

```
637 Пустое тело функции.
```

<a id="sym-1365350"></a>

## FAnimInstanceProxy::CacheBones

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 645 · prototype

```
void FAnimInstanceProxy::CacheBones()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313871)

Комментарий исходника

```
Cache bones override point. You should call CacheBones on any nodes that need it here.
bBoneCachesInvalidated is used to only perform this when needed (e.g. when a LOD changes), 
as it is usually an expensive operation.
```

<a id="sym-1365351"></a>

## FAnimInstanceProxy::CacheBones_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 652 · prototype

```
void FAnimInstanceProxy::CacheBones_WithRoot(FAnimNode_Base * InRootNode)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313872)

Комментарий исходника

```
Cache bones override point. You should call CacheBones on any nodes that need it here.
bBoneCachesInvalidated is used to only perform this when needed (e.g. when a LOD changes), 
as it is usually an expensive operation.
```

<a id="sym-1365352"></a>

## FAnimInstanceProxy::Evaluate

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 659 · function

```
bool FAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 659–659

```
659 Возвращает false
```

<a id="sym-1365353"></a>

## FAnimInstanceProxy::Evaluate_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 666 · function

```
bool FAnimInstanceProxy::Evaluate_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

Возвращает результат Evaluate с аргументами Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–666

```
666 Возвращает Evaluate(Output)
```

<a id="sym-1365354"></a>

## FAnimInstanceProxy::PostUpdate

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 669 · prototype

```
void FAnimInstanceProxy::PostUpdate(UAnimInstance * InAnimInstance) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313821)

Комментарий исходника

```
Called after update so we can copy any data we need
```

<a id="sym-1365355"></a>

## FAnimInstanceProxy::PostEvaluate

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 672 · prototype

```
void FAnimInstanceProxy::PostEvaluate(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313823)

Комментарий исходника

```
Called after evaluate so we can do any game thread work we need to
```

<a id="sym-1365356"></a>

## FAnimInstanceProxy::InitializeObjects

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 675 · prototype

```
void FAnimInstanceProxy::InitializeObjects(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313824)

Комментарий исходника

```
Copy any UObjects we might be using. Called Pre-update and pre-evaluate.
```

<a id="sym-1365357"></a>

## FAnimInstanceProxy::ClearObjects

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 682 · prototype

```
void FAnimInstanceProxy::ClearObjects()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313825)

Комментарий исходника

```
Clear any UObjects we might be using. Called at the end of the post-evaluate phase.
This is to ensure that objects are not used by anything apart from animation nodes.
Please make sure to call the base implementation if this is overridden.
```

<a id="sym-1365358"></a>

## FAnimInstanceProxy::UpdateAnimation

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 685 · prototype

```
void FAnimInstanceProxy::UpdateAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313863)

Комментарий исходника

```
Calls Update(), updates the anim graph, ticks asset players
```

<a id="sym-1365359"></a>

## FAnimInstanceProxy::UpdateAnimation_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 688 · prototype

```
void FAnimInstanceProxy::UpdateAnimation_WithRoot(const FAnimationUpdateContext & InContext,FAnimNode_Base * InRootNode,FName InLayerName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313864)

Комментарий исходника

```
Calls Update(), updates the anim graph from the specified root, ticks asset players
```

<a id="sym-1365360"></a>

## FAnimInstanceProxy::EvaluateAnimation

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 691 · prototype

```
void FAnimInstanceProxy::EvaluateAnimation(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313869)

Комментарий исходника

```
Evaluates the anim graph if Evaluate() returns false
```

<a id="sym-1365361"></a>

## FAnimInstanceProxy::EvaluateAnimation_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 694 · prototype

```
void FAnimInstanceProxy::EvaluateAnimation_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313870)

Комментарий исходника

```
Evaluates the anim graph given the specified root if Evaluate() returns false
```

<a id="sym-1365362"></a>

## FAnimInstanceProxy::EvaluateAnimationNode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 697 · prototype

```
void FAnimInstanceProxy::EvaluateAnimationNode(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313873)

Комментарий исходника

```
Evaluates the anim graph
```

<a id="sym-1365363"></a>

## FAnimInstanceProxy::EvaluateAnimationNode_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 700 · prototype

```
void FAnimInstanceProxy::EvaluateAnimationNode_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313874)

Комментарий исходника

```
Evaluates the anim graph given the specified root
```

<a id="sym-1365364"></a>

## FAnimInstanceProxy::SequenceAdvanceImmediate

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 703 · prototype

```
void FAnimInstanceProxy::SequenceAdvanceImmediate(UAnimSequenceBase * Sequence,bool bLooping,float PlayRate,float DeltaSeconds,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313833)

Комментарий исходника

```
@todo document
```

<a id="sym-1365365"></a>

## FAnimInstanceProxy::BlendSpaceAdvanceImmediate

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 706 · prototype

```
void FAnimInstanceProxy::BlendSpaceAdvanceImmediate(UBlendSpace * BlendSpace,const FVector & BlendInput,TArray<FBlendSampleData> & BlendSampleDataCache,FBlendFilter & BlendFilter,bool bLooping,float PlayRate,float DeltaSeconds,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313834)

Комментарий исходника

```
@todo document
```

<a id="sym-1365366"></a>

## FAnimInstanceProxy::GetSyncGroupReadIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 709 · function

```
int32 FAnimInstanceProxy::GetSyncGroupReadIndex() const
```

Возвращает результат GetBufferReadIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–712

```
711 Возвращает GetBufferReadIndex()
```

<a id="sym-1365367"></a>

## FAnimInstanceProxy::GetSyncGroupWriteIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 715 · function

```
int32 FAnimInstanceProxy::GetSyncGroupWriteIndex() const
```

Возвращает результат GetBufferWriteIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает GetBufferWriteIndex()
```

<a id="sym-1365368"></a>

## FAnimInstanceProxy::GetBufferReadIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 721 · function

```
int32 FAnimInstanceProxy::GetBufferReadIndex() const
```

AST · строки 721–724

```
723 Возвращает 1 - BufferWriteIndex
```

<a id="sym-1365369"></a>

## FAnimInstanceProxy::GetBufferWriteIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 727 · function

```
int32 FAnimInstanceProxy::GetBufferWriteIndex() const
```

AST · строки 727–730

```
729 Возвращает BufferWriteIndex
```

<a id="sym-1365370"></a>

## FAnimInstanceProxy::GetSyncGroupIndexFromName

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 733 · prototype

```
int32 FAnimInstanceProxy::GetSyncGroupIndexFromName(FName SyncGroupName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313838)

Комментарий исходника

```
Returns the baked sync group index from the compile step
```

<a id="sym-1365371"></a>

## FAnimInstanceProxy::GetTimeToClosestMarker

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 735 · prototype

```
bool FAnimInstanceProxy::GetTimeToClosestMarker(FName SyncGroup,FName MarkerName,float & OutMarkerTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313839)

<a id="sym-1365372"></a>

## FAnimInstanceProxy::HasMarkerBeenHitThisFrame

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 737 · prototype

```
bool FAnimInstanceProxy::HasMarkerBeenHitThisFrame(FName SyncGroup,FName MarkerName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313841)

<a id="sym-1365373"></a>

## FAnimInstanceProxy::IsSyncGroupBetweenMarkers

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 739 · prototype

```
bool FAnimInstanceProxy::IsSyncGroupBetweenMarkers(FName InSyncGroupName,FName PreviousMarker,FName NextMarker,bool bRespectMarkerOrder=true) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313842)

<a id="sym-1365374"></a>

## FAnimInstanceProxy::GetSyncGroupPosition

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 741 · prototype

```
FMarkerSyncAnimPosition FAnimInstanceProxy::GetSyncGroupPosition(FName InSyncGroupName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313843)

<a id="sym-1365375"></a>

## FAnimInstanceProxy::SetSyncMirror

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 744 · function

```
void FAnimInstanceProxy::SetSyncMirror(const UMirrorDataTable * MirrorDataTable)
```

Передаёт управление Sync.SetMirror с аргументами MirrorDataTable. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает Sync.SetMirror(MirrorDataTable)
```

<a id="sym-1365376"></a>

## FAnimInstanceProxy::ReinitializeSlotNodes

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 750 · prototype

```
void FAnimInstanceProxy::ReinitializeSlotNodes()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313845)

Комментарий исходника

```
slot node run-time functions
```

<a id="sym-1365377"></a>

## FAnimInstanceProxy::ClearSlotNodeWeights

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 753 · prototype

```
void FAnimInstanceProxy::ClearSlotNodeWeights()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313850)

Комментарий исходника

```
if it doesn't tick, it will keep old weight, so we'll have to clear it in the beginning of tick
```

<a id="sym-1365378"></a>

## FAnimInstanceProxy::GetSlotNodeGlobalWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 757 · prototype

```
float FAnimInstanceProxy::GetSlotNodeGlobalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313852)

Комментарий исходника

```
Get global weight in AnimGraph for this slot node. 
Note: this is the weight of the node, not the weight of any potential montage it is playing.
```

<a id="sym-1365379"></a>

## FAnimInstanceProxy::GetSlotMontageGlobalWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 761 · prototype

```
float FAnimInstanceProxy::GetSlotMontageGlobalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313853)

Комментарий исходника

```
Get Global weight of any montages this slot node is playing. 
If this slot is not currently playing a montage, it will return 0.
```

<a id="sym-1365380"></a>

## FAnimInstanceProxy::GetSlotMontageLocalWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 766 · prototype

```
float FAnimInstanceProxy::GetSlotMontageLocalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313854)

Комментарий исходника

```
Get local weight of any montages this slot node is playing.
If this slot is not currently playing a montage, it will return 0. 
This is double buffered, will return last frame data if called from Update or Evaluate.
```

<a id="sym-1365381"></a>

## FAnimInstanceProxy::CalcSlotMontageLocalWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 771 · prototype

```
float FAnimInstanceProxy::CalcSlotMontageLocalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313855)

Комментарий исходника

```
Get local weight of any montages this slot is playing.
If this slot is not current playing a montage, it will return 0.
This will return up to date data if called during Update or Evaluate.
```

<a id="sym-1365382"></a>

## FAnimInstanceProxy::RecalcRequiredBones

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 778 · prototype

```
void FAnimInstanceProxy::RecalcRequiredBones(USkeletalMeshComponent * Component,UObject * Asset)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313860)

Комментарий исходника

```
Recalculate Required Bones [RequiredBones]
Is called when bRequiredBonesUpToDate = false
The provided asset must be a SkeletalMesh or a Skeleton.
```

<a id="sym-1365383"></a>

## FAnimInstanceProxy::RecalcRequiredCurves

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 783 · prototype

```
void FAnimInstanceProxy::RecalcRequiredCurves(const UE::Anim::FCurveFilterSettings & CurveFilterSettings)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313861)

Комментарий исходника

```
Recalculate required curve list for animation - if you call RecalcRequiredBones, this should already happen
```

<a id="sym-1365384"></a>

## FAnimInstanceProxy::RecalcRequiredCurves

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 786 · prototype

```
void FAnimInstanceProxy::RecalcRequiredCurves(const FCurveEvaluationOption & CurveEvalOption)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313862)

<a id="sym-1365385"></a>

## FAnimInstanceProxy::UpdateCurvesToComponents

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 789 · function

```
void FAnimInstanceProxy::UpdateCurvesToComponents(USkeletalMeshComponent * Component)
```

AST · строки 789–789

```
789 Пустое тело функции.
```

<a id="sym-1365386"></a>

## FAnimInstanceProxy::GetActiveMontageEvaluationState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 793 · prototype

```
const FMontageEvaluationState * FAnimInstanceProxy::GetActiveMontageEvaluationState() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313879)

Комментарий исходника

```
Get Currently active montage evaluation state.
Note that there might be multiple Active at the same time. This will only return the first active one it finds. *
```

<a id="sym-1365387"></a>

## FAnimInstanceProxy::GetSlotGroupInertializationRequestDataMap

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 795 · prototype

```
TMap<FName,FInertializationRequest> & FAnimInstanceProxy::GetSlotGroupInertializationRequestDataMap()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313880)

<a id="sym-1365388"></a>

## FAnimInstanceProxy::GetMontageEvaluationData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 798 · prototype

```
TArray<FMontageEvaluationState> & FAnimInstanceProxy::GetMontageEvaluationData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313910)

Комментарий исходника

```
Access montage array data
```

<a id="sym-1365389"></a>

## FAnimInstanceProxy::GetMontageEvaluationData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 801 · prototype

```
const TArray<FMontageEvaluationState> & FAnimInstanceProxy::GetMontageEvaluationData() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313911)

Комментарий исходника

```
Access montage array data
```

<a id="sym-1365390"></a>

## FAnimInstanceProxy::GetRelevantAssetPlayerFromState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 807 · function

```
const FAnimNode_AssetPlayerBase * FAnimInstanceProxy::GetRelevantAssetPlayerFromState(int32 MachineIndex,int32 StateIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 807–810

```
809 Возвращает nullptr
```

<a id="sym-1365391"></a>

## FAnimInstanceProxy::GetRelevantAssetPlayerInterfaceFromState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 813 · prototype

```
const FAnimNode_AssetPlayerRelevancyBase * FAnimInstanceProxy::GetRelevantAssetPlayerInterfaceFromState(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313929)

Комментарий исходника

```
Gets the most relevant asset player in a specified state
```

<a id="sym-1365392"></a>

## FAnimInstanceProxy::GetNodeFromProperty

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 817 · function

```
NodeType * FAnimInstanceProxy::GetNodeFromProperty(FProperty * Property)
```

AST · строки 817–820

```
819 Возвращает (NodeType*)Property->ContainerPtrToValuePtr<NodeType>(AnimInstanceObject)
```

<a id="sym-1365393"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerLength

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 823 · prototype

```
float FAnimInstanceProxy::GetInstanceAssetPlayerLength(int32 AssetPlayerIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313894)

Комментарий исходника

```
Gets the length in seconds of the asset referenced in an asset player node
```

<a id="sym-1365394"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTime

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 826 · prototype

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTime(int32 AssetPlayerIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313895)

Комментарий исходника

```
Get the current accumulated time in seconds for an asset player node
```

<a id="sym-1365395"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTimeFraction

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 829 · prototype

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTimeFraction(int32 AssetPlayerIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313896)

Комментарий исходника

```
Get the current accumulated time as a fraction for an asset player node
```

<a id="sym-1365396"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEnd

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 832 · prototype

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEnd(int32 AssetPlayerIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313898)

Комментарий исходника

```
Get the time in seconds from the end of an animation in an asset player node
```

<a id="sym-1365397"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEndFraction

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 835 · prototype

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEndFraction(int32 AssetPlayerIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313897)

Комментарий исходника

```
Get the time as a fraction of the asset length of an animation in an asset player node
```

<a id="sym-1365398"></a>

## FAnimInstanceProxy::GetInstanceMachineWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 838 · prototype

```
float FAnimInstanceProxy::GetInstanceMachineWeight(int32 MachineIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313899)

Комментарий исходника

```
Get the blend weight of a specified state
```

<a id="sym-1365399"></a>

## FAnimInstanceProxy::GetInstanceStateWeight

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 841 · prototype

```
float FAnimInstanceProxy::GetInstanceStateWeight(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313900)

Комментарий исходника

```
Get the blend weight of a specified state
```

<a id="sym-1365400"></a>

## FAnimInstanceProxy::GetInstanceCurrentStateElapsedTime

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 844 · prototype

```
float FAnimInstanceProxy::GetInstanceCurrentStateElapsedTime(int32 MachineIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313901)

Комментарий исходника

```
Get the current elapsed time of a state within the specified state machine
```

<a id="sym-1365401"></a>

## FAnimInstanceProxy::GetInstanceTransitionCrossfadeDuration

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 847 · prototype

```
float FAnimInstanceProxy::GetInstanceTransitionCrossfadeDuration(int32 MachineIndex,int32 TransitionIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313902)

Комментарий исходника

```
Get the crossfade duration of a specified transition
```

<a id="sym-1365402"></a>

## FAnimInstanceProxy::GetInstanceTransitionTimeElapsed

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 850 · prototype

```
float FAnimInstanceProxy::GetInstanceTransitionTimeElapsed(int32 MachineIndex,int32 TransitionIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313903)

Комментарий исходника

```
Get the elapsed time in seconds of a specified transition
```

<a id="sym-1365403"></a>

## FAnimInstanceProxy::GetInstanceTransitionTimeElapsedFraction

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 853 · prototype

```
float FAnimInstanceProxy::GetInstanceTransitionTimeElapsedFraction(int32 MachineIndex,int32 TransitionIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313904)

Комментарий исходника

```
Get the elapsed time as a fraction of the crossfade duration of a specified transition
```

<a id="sym-1365404"></a>

## FAnimInstanceProxy::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 856 · prototype

```
float FAnimInstanceProxy::GetRelevantAnimTimeRemaining(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313905)

Комментарий исходника

```
Get the time remaining in seconds for the most relevant animation in the source state
```

<a id="sym-1365405"></a>

## FAnimInstanceProxy::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 859 · prototype

```
float FAnimInstanceProxy::GetRelevantAnimTimeRemainingFraction(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313906)

Комментарий исходника

```
Get the time remaining as a fraction of the duration for the most relevant animation in the source state
```

<a id="sym-1365406"></a>

## FAnimInstanceProxy::GetRelevantAnimLength

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 862 · prototype

```
float FAnimInstanceProxy::GetRelevantAnimLength(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313907)

Комментарий исходника

```
Get the length in seconds of the most relevant animation in the source state
```

<a id="sym-1365407"></a>

## FAnimInstanceProxy::GetRelevantAnimTime

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 865 · prototype

```
float FAnimInstanceProxy::GetRelevantAnimTime(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313908)

Комментарий исходника

```
Get the current accumulated time in seconds for the most relevant animation in the source state
```

<a id="sym-1365408"></a>

## FAnimInstanceProxy::GetRelevantAnimTimeFraction

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 868 · prototype

```
float FAnimInstanceProxy::GetRelevantAnimTimeFraction(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313909)

Комментарий исходника

```
Get the current accumulated time as a fraction of the length of the most relevant animation in the source state
```

<a id="sym-1365409"></a>

## FAnimInstanceProxy::WasAnimNotifyStateActiveInAnyState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 871 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyStateActiveInAnyState(TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313912)

Комментарий исходника

```
Get whether a particular notify state was active in any state machine last tick.
```

<a id="sym-1365410"></a>

## FAnimInstanceProxy::WasAnimNotifyStateActiveInStateMachine

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 874 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyStateActiveInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313913)

Комментарий исходника

```
Get whether a particular notify state is active in a specific state machine last tick.
```

<a id="sym-1365411"></a>

## FAnimInstanceProxy::WasAnimNotifyStateActiveInSourceState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 877 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyStateActiveInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313914)

Комментарий исходника

```
Get whether the most relevant animation was in a particular notify state last tick.
```

<a id="sym-1365412"></a>

## FAnimInstanceProxy::WasAnimNotifyTriggeredInSourceState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 880 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotify> AnimNotifyType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313915)

Комментарий исходника

```
Get whether the most relevant animation triggered the given notify last tick.
```

<a id="sym-1365413"></a>

## FAnimInstanceProxy::WasAnimNotifyNameTriggeredInSourceState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 883 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyNameTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,FName NotifyName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313916)

Комментарий исходника

```
Get whether the most relevant animation triggered the given notify last tick.
```

<a id="sym-1365414"></a>

## FAnimInstanceProxy::WasAnimNotifyTriggeredInStateMachine

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 886 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyTriggeredInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotify> AnimNotifyType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313917)

Комментарий исходника

```
Get whether a particular notify type was active in a specific state machine last tick.
```

<a id="sym-1365415"></a>

## FAnimInstanceProxy::WasAnimNotifyTriggeredInAnyState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 889 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyTriggeredInAnyState(TSubclassOf<UAnimNotify> AnimNotifyType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313918)

Комментарий исходника

```
Get whether an animation notify of a given type was triggered last tick.
```

<a id="sym-1365416"></a>

## FAnimInstanceProxy::WasAnimNotifyNameTriggeredInAnyState

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 892 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyNameTriggeredInAnyState(FName NotifyName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313919)

Комментарий исходника

```
Get whether the animation notify with the specified name triggered last tick.
```

<a id="sym-1365417"></a>

## FAnimInstanceProxy::WasAnimNotifyNameTriggeredInStateMachine

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 895 · prototype

```
bool FAnimInstanceProxy::WasAnimNotifyNameTriggeredInStateMachine(int32 MachineIndex,FName NotifyName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313920)

Комментарий исходника

```
Get whether the given state machine triggered the animation notify with the specified name last tick.
```

<a id="sym-1365418"></a>

## FAnimInstanceProxy::RequestTransitionEvent

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 898 · prototype

```
bool FAnimInstanceProxy::RequestTransitionEvent(const FName & EventName,const double RequestTimeout,const ETransitionRequestQueueMode & QueueMode,const ETransitionRequestOverwriteMode & OverwriteMode)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313921)

Комментарий исходника

```
Attempts to queue a transition request, returns true if successful
```

<a id="sym-1365419"></a>

## FAnimInstanceProxy::ClearTransitionEvents

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 901 · prototype

```
void FAnimInstanceProxy::ClearTransitionEvents(const FName & EventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313924)

Комментарий исходника

```
Removes all queued transition requests with the given event name
```

<a id="sym-1365420"></a>

## FAnimInstanceProxy::ClearAllTransitionEvents

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 904 · prototype

```
void FAnimInstanceProxy::ClearAllTransitionEvents()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313926)

Комментарий исходника

```
Removes all queued transition requests
```

<a id="sym-1365421"></a>

## FAnimInstanceProxy::QueryTransitionEvent

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 907 · prototype

```
bool FAnimInstanceProxy::QueryTransitionEvent(int32 NodeIndex,int32 TransitionIndex,const FName & EventName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313923)

Комментарий исходника

```
Returns whether or not the given event transition request has been queued
```

<a id="sym-1365422"></a>

## FAnimInstanceProxy::QueryAndMarkTransitionEvent

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 910 · prototype

```
bool FAnimInstanceProxy::QueryAndMarkTransitionEvent(int32 NodeIndex,int32 TransitionIndex,const FName & EventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313928)

Комментарий исходника

```
Behaves like QueryTransitionEvent but additionally marks the event for consumption
```

<a id="sym-1365423"></a>

## FAnimInstanceProxy::AddNativeTransitionBinding

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 914 · prototype

```
void FAnimInstanceProxy::AddNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,const FCanTakeTransition & NativeTransitionDelegate,const FName & TransitionName=NAME_None)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313931)

Комментарий исходника

```
Sets up a native transition delegate between states with PrevStateName and NextStateName, in the state machine with name MachineName.
Note that a transition already has to exist for this to succeed
```

<a id="sym-1365424"></a>

## FAnimInstanceProxy::HasNativeTransitionBinding

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 917 · prototype

```
bool FAnimInstanceProxy::HasNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,FName & OutBindingName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313932)

Комментарий исходника

```
Check for whether a native rule is bound to the specified transition
```

<a id="sym-1365425"></a>

## FAnimInstanceProxy::AddNativeStateEntryBinding

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 920 · prototype

```
void FAnimInstanceProxy::AddNativeStateEntryBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeEnteredDelegate,const FName & BindingName=NAME_None)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313933)

Комментарий исходника

```
Sets up a native state entry delegate from state with StateName, in the state machine with name MachineName.
```

<a id="sym-1365426"></a>

## FAnimInstanceProxy::HasNativeStateEntryBinding

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 923 · prototype

```
bool FAnimInstanceProxy::HasNativeStateEntryBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313934)

Комментарий исходника

```
Check for whether a native entry delegate is bound to the specified state
```

<a id="sym-1365427"></a>

## FAnimInstanceProxy::AddNativeStateExitBinding

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 926 · prototype

```
void FAnimInstanceProxy::AddNativeStateExitBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeExitedDelegate,const FName & BindingName=NAME_None)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313935)

Комментарий исходника

```
Sets up a native state exit delegate from state with StateName, in the state machine with name MachineName.
```

<a id="sym-1365428"></a>

## FAnimInstanceProxy::HasNativeStateExitBinding

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 929 · prototype

```
bool FAnimInstanceProxy::HasNativeStateExitBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313936)

Комментарий исходника

```
Check for whether a native exit delegate is bound to the specified state
```

<a id="sym-1365429"></a>

## FAnimInstanceProxy::BindNativeDelegates

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 932 · prototype

```
void FAnimInstanceProxy::BindNativeDelegates()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313937)

Комментарий исходника

```
Bind any native delegates that we have set up
```

<a id="sym-1365430"></a>

## FAnimInstanceProxy::GetStateMachineInstanceDesc

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 935 · prototype

```
const FBakedAnimationStateMachine * FAnimInstanceProxy::GetStateMachineInstanceDesc(FName MachineName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313944)

Комментарий исходника

```
Gets the runtime instance desc of the state machine specified by name
```

<a id="sym-1365431"></a>

## FAnimInstanceProxy::GetStateMachineIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 938 · prototype

```
int32 FAnimInstanceProxy::GetStateMachineIndex(FName MachineName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313945)

Комментарий исходника

```
Gets the node index of the state machine matching MachineName
```

<a id="sym-1365432"></a>

## FAnimInstanceProxy::GetStateMachineIndex

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 941 · prototype

```
int32 FAnimInstanceProxy::GetStateMachineIndex(FAnimNode_StateMachine * StateMachine) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313946)

Комментарий исходника

```
Gets the node index of the state machine
```

<a id="sym-1365433"></a>

## FAnimInstanceProxy::GetStateMachineIndexAndDescription

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 943 · prototype

```
void FAnimInstanceProxy::GetStateMachineIndexAndDescription(FName InMachineName,int32 & OutMachineIndex,const FBakedAnimationStateMachine ** OutMachineDescription) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313947)

<a id="sym-1365434"></a>

## FAnimInstanceProxy::InitializeRootNode

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 946 · prototype

```
void FAnimInstanceProxy::InitializeRootNode(bool bInDeferRootNodeInitialization=false)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313809)

Комментарий исходника

```
Initialize the root node - split into a separate function for backwards compatibility (initialization order) reasons
```

<a id="sym-1365435"></a>

## FAnimInstanceProxy::InitializeRootNode_WithRoot

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 949 · prototype

```
void FAnimInstanceProxy::InitializeRootNode_WithRoot(FAnimNode_Base * InRootNode)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313811)

Комментарий исходника

```
Initialize the specified root node
```

<a id="sym-1365436"></a>

## FAnimInstanceProxy::AddReferencedObjects

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 952 · prototype

```
void FAnimInstanceProxy::AddReferencedObjects(UAnimInstance * InAnimInstance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313806)

Комментарий исходника

```
Manually add object references to GC
```

<a id="sym-1365437"></a>

## FAnimInstanceProxy::LogMessage

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 955 · prototype

```
void FAnimInstanceProxy::LogMessage(FName InLogType,EMessageSeverity::Type InSeverity,const FText & InMessage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313815)

Комментарий исходника

```
Allow nodes to register log messages to be processed on the game thread
```

<a id="sym-1365438"></a>

## FAnimInstanceProxy::LogMessage

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 956 · prototype

```
void FAnimInstanceProxy::LogMessage(FName InLogType,const TSharedRef<FTokenizedMessage> & InMessage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313814)

<a id="sym-1365439"></a>

## FAnimInstanceProxy::GetAnimationCurves

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 959 · function

```
TMap<FName,float> & FAnimInstanceProxy::GetAnimationCurves(EAnimCurveType InCurveType)
```

Границы Ctags · строки 959–959

```
959 Возвращает AnimationCurves[(uint8)InCurveType]
```

<a id="sym-1365440"></a>

## FAnimInstanceProxy::GetAnimationCurves

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 960 · function

```
const TMap<FName,float> & FAnimInstanceProxy::GetAnimationCurves(EAnimCurveType InCurveType) const
```

Границы Ctags · строки 960–960

```
960 Возвращает AnimationCurves[(uint8)InCurveType]
```

<a id="sym-1365441"></a>

## FAnimInstanceProxy::ResetAnimationCurves

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 963 · prototype

```
void FAnimInstanceProxy::ResetAnimationCurves()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313972)

Комментарий исходника

```
Reset Animation Curves
```

<a id="sym-1365442"></a>

## FAnimInstanceProxy::UpdateCurvesToEvaluationContext

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 966 · prototype

```
void FAnimInstanceProxy::UpdateCurvesToEvaluationContext(const FAnimationEvaluationContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313973)

Комментарий исходника

```
Pushes blended heap curve to output curves in the proxy using required bones cached data
```

<a id="sym-1365443"></a>

## FAnimInstanceProxy::UpdateCurvesPostEvaluation

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 969 · prototype

```
void FAnimInstanceProxy::UpdateCurvesPostEvaluation(USkeletalMeshComponent * SkelMeshComp)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313976)

Комментарий исходника

```
Update curves once evaluation has taken place. Mostly pushes curves to materials/morphs
```

<a id="sym-1365444"></a>

## FAnimInstanceProxy::HasActiveCurves

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 972 · prototype

```
bool FAnimInstanceProxy::HasActiveCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313977)

Комментарий исходника

```
Check whether we have any active curves
```

<a id="sym-1365445"></a>

## FAnimInstanceProxy::AddCurveValue

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 976 · prototype

```
void FAnimInstanceProxy::AddCurveValue(const FName & CurveName,float Value,bool bMorphtarget=false,bool bMaterial=false)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313978)

Комментарий исходника

```
Add a curve value
```

<a id="sym-1365446"></a>

## FAnimInstanceProxy::InitializeInputProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 979 · prototype

```
void FAnimInstanceProxy::InitializeInputProxy(FAnimInstanceProxy * InputProxy,UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313980)

Комментарий исходника

```
Custom proxy Init/Cache/Update/Evaluate functions
```

<a id="sym-1365447"></a>

## FAnimInstanceProxy::GatherInputProxyDebugData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 980 · prototype

```
void FAnimInstanceProxy::GatherInputProxyDebugData(FAnimInstanceProxy * InputProxy,FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313981)

<a id="sym-1365448"></a>

## FAnimInstanceProxy::CacheBonesInputProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 981 · prototype

```
void FAnimInstanceProxy::CacheBonesInputProxy(FAnimInstanceProxy * InputProxy)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313982)

<a id="sym-1365449"></a>

## FAnimInstanceProxy::UpdateInputProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 982 · prototype

```
void FAnimInstanceProxy::UpdateInputProxy(FAnimInstanceProxy * InputProxy,const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313983)

<a id="sym-1365450"></a>

## FAnimInstanceProxy::EvaluateInputProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 983 · prototype

```
void FAnimInstanceProxy::EvaluateInputProxy(FAnimInstanceProxy * InputProxy,FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313984)

<a id="sym-1365451"></a>

## FAnimInstanceProxy::ResetCounterInputProxy

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 984 · prototype

```
void FAnimInstanceProxy::ResetCounterInputProxy(FAnimInstanceProxy * InputProxy)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313985)

<a id="sym-1365452"></a>

## FAnimInstanceProxy::ResetSync

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 987 · function

```
void FAnimInstanceProxy::ResetSync()
```

Передаёт управление Sync.ResetAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 987–990

```
989 Вызывает Sync.ResetAll()
```

<a id="sym-1365453"></a>

## FAnimInstanceProxy::FlushQueuedDebugDrawItems

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 994 · prototype

```
void FAnimInstanceProxy::FlushQueuedDebugDrawItems(AActor * InActor,UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313822)

Комментарий исходника

```
Send any queued DrawDebug commands and reset the queue
```

<a id="sym-1365454"></a>

## FAnimInstanceProxy::GetTargetLogNameForCurrentWorldType

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 999 · prototype

```
FName FAnimInstanceProxy::GetTargetLogNameForCurrentWorldType() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313813)

<a id="sym-1365455"></a>

## FAnimInstanceProxy::ForEachStateMachine

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 1002 · prototype

```
void FAnimInstanceProxy::ForEachStateMachine(const TFunctionRef<void (FAnimNode_StateMachine &)> & Functor)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313986)

Комментарий исходника

```
Executes the provided functor on each valid state machine on this anim instance
```

<a id="sym-1365456"></a>

## FAnimInstanceProxy::SlotEvaluatePoseWithBlendProfiles

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 1005 · prototype

```
void FAnimInstanceProxy::SlotEvaluatePoseWithBlendProfiles(const FName & SlotNodeName,const FAnimationPoseData & SourceAnimationPoseData,float InSourceWeight,FAnimationPoseData & OutBlendedAnimationPoseData,float InBlendWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313876)

Комментарий исходника

```
Evaluate the slot when there are blend spaces involved in any of the active anim montages.
```

<a id="sym-1365457"></a>

## FAnimInstanceProxy::InitializeCachedClassData

Source/Runtime/Engine/Public/Animation/AnimInstanceProxy.h, строка 1008 · prototype

```
void FAnimInstanceProxy::InitializeCachedClassData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313808)

Комментарий исходника

```
Initialize cached class data - state machines, pre-update nodes etc.
```

<a id="sym-1365458"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 7 · prototype

```
DO_ANIMSTAT_PROCESSING(PerformAnimEvaluation)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365459"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 8 · prototype

```
DO_ANIMSTAT_PROCESSING(SkeletalComponentAnimEvaluate)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365460"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 9 · prototype

```
DO_ANIMSTAT_PROCESSING(EvaluateAnimGraph)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365461"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 10 · prototype

```
DO_ANIMSTAT_PROCESSING(EvaluateAnimInstance)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365462"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 11 · prototype

```
DO_ANIMSTAT_PROCESSING(DecompressAnimationPose)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365463"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 12 · prototype

```
DO_ANIMSTAT_PROCESSING(BlendPosesInGraph)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365464"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 13 · prototype

```
DO_ANIMSTAT_PROCESSING(EvaluateAnimStateMachine)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365465"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 14 · prototype

```
DO_ANIMSTAT_PROCESSING(FillComponentSpaceTransforms)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365466"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 15 · prototype

```
DO_ANIMSTAT_PROCESSING(ProxyUpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365467"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 16 · prototype

```
DO_ANIMSTAT_PROCESSING(PoseBlendNodeEvaluate)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365468"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 17 · prototype

```
DO_ANIMSTAT_PROCESSING(PoseAssetGetAnimationPose)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365469"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 21 · prototype

```
DO_ANIMSTAT_PROCESSING(BlendSpacePlayer)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365470"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 22 · prototype

```
DO_ANIMSTAT_PROCESSING(Inertialization)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365471"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 23 · prototype

```
DO_ANIMSTAT_PROCESSING(ControlRig)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365472"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 24 · prototype

```
DO_ANIMSTAT_PROCESSING(IKRig)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365473"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 25 · prototype

```
DO_ANIMSTAT_PROCESSING(PreviewRetargetPose)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365474"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 26 · prototype

```
DO_ANIMSTAT_PROCESSING(RemapCurves)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365475"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 27 · prototype

```
DO_ANIMSTAT_PROCESSING(RemapCurvesFromMesh)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365476"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 28 · prototype

```
DO_ANIMSTAT_PROCESSING(CorrectPose)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365477"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 29 · prototype

```
DO_ANIMSTAT_PROCESSING(MotionMatching)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365478"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 30 · prototype

```
DO_ANIMSTAT_PROCESSING(PoseSearchHistoryCollector)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365479"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 31 · prototype

```
DO_ANIMSTAT_PROCESSING(AimOffsetLookAt)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365480"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 32 · prototype

```
DO_ANIMSTAT_PROCESSING(BlendBoneByChannel)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365481"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 33 · prototype

```
DO_ANIMSTAT_PROCESSING(CopyPoseFromMesh)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365482"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 34 · prototype

```
DO_ANIMSTAT_PROCESSING(CurveSource)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365483"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 35 · prototype

```
DO_ANIMSTAT_PROCESSING(MakeDynamicAdditive)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365484"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 36 · prototype

```
DO_ANIMSTAT_PROCESSING(ModifyCurve)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365485"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 37 · prototype

```
DO_ANIMSTAT_PROCESSING(MultiWayBlend)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365486"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 38 · prototype

```
DO_ANIMSTAT_PROCESSING(RandomPlayer)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365487"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 39 · prototype

```
DO_ANIMSTAT_PROCESSING(RotateRootBone)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365488"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 40 · prototype

```
DO_ANIMSTAT_PROCESSING(Slot)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365489"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 41 · prototype

```
DO_ANIMSTAT_PROCESSING(TwoWayBlend)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365490"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 42 · prototype

```
DO_ANIMSTAT_PROCESSING(ScaleChainLength)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365491"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 43 · prototype

```
DO_ANIMSTAT_PROCESSING(ApplyAdditive)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365492"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 44 · prototype

```
DO_ANIMSTAT_PROCESSING(ApplyMeshSpaceAdditive)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365493"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 45 · prototype

```
DO_ANIMSTAT_PROCESSING(ConvertComponentToLocalSpace)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365494"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 46 · prototype

```
DO_ANIMSTAT_PROCESSING(SaveCachedPose)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365495"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 47 · prototype

```
DO_ANIMSTAT_PROCESSING(PoseSearchComponentSpaceHistoryCollector)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365496"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 48 · prototype

```
DO_ANIMSTAT_PROCESSING(MeshSpaceRefPose)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365497"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 49 · prototype

```
DO_ANIMSTAT_PROCESSING(SkeletalControlBase)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365498"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 50 · prototype

```
DO_ANIMSTAT_PROCESSING(ConvertLocalToComponentSpace)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365499"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 51 · prototype

```
DO_ANIMSTAT_PROCESSING(HandIKRetargeting)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365500"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 52 · prototype

```
DO_ANIMSTAT_PROCESSING(StageCoachWheelController)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365501"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 53 · prototype

```
DO_ANIMSTAT_PROCESSING(WheelController)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365502"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 54 · prototype

```
DO_ANIMSTAT_PROCESSING(ApplyLimits)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365503"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 55 · prototype

```
DO_ANIMSTAT_PROCESSING(BoneDrivenController)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365504"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 56 · prototype

```
DO_ANIMSTAT_PROCESSING(CCDIK)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365505"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 57 · prototype

```
DO_ANIMSTAT_PROCESSING(Constraint)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365506"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 58 · prototype

```
DO_ANIMSTAT_PROCESSING(CopyBone)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365507"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 59 · prototype

```
DO_ANIMSTAT_PROCESSING(CopyBoneDelta)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365508"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 60 · prototype

```
DO_ANIMSTAT_PROCESSING(Fabrik)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365509"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 61 · prototype

```
DO_ANIMSTAT_PROCESSING(LookAt)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365510"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 62 · prototype

```
DO_ANIMSTAT_PROCESSING(ModifyBone)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365511"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 63 · prototype

```
DO_ANIMSTAT_PROCESSING(ObserveBone)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365512"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 64 · prototype

```
DO_ANIMSTAT_PROCESSING(ResetRoot)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365513"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 65 · prototype

```
DO_ANIMSTAT_PROCESSING(SplineIK)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365514"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 66 · prototype

```
DO_ANIMSTAT_PROCESSING(SpringBone)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365515"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 67 · prototype

```
DO_ANIMSTAT_PROCESSING(RotationMultiplier)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365516"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 68 · prototype

```
DO_ANIMSTAT_PROCESSING(RemoveCurve)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365517"></a>

## DO_ANIMSTAT_PROCESSING

Source/Runtime/Engine/Public/Animation/AnimMTStats.h, строка 69 · prototype

```
DO_ANIMSTAT_PROCESSING(ModularVehicleController)
```

[Одноимённые определения макроса](macros.md#macro-469)

<a id="sym-1365518"></a>

## FAnimNodeConstantData::GetAnimClassInterface

Source/Runtime/Engine/Public/Animation/AnimNodeConstantData.h, строка 18 · function

```
const IAnimClassInterface & FAnimNodeConstantData::GetAnimClassInterface() const
```

Границы Ctags · строки 18–18

```
18 Вызывает check(AnimClassInterface)
18 Возвращает *AnimClassInterface
```

<a id="sym-1365519"></a>

## FAnimNodeConstantData::GetNodeIndex

Source/Runtime/Engine/Public/Animation/AnimNodeConstantData.h, строка 21 · function

```
int32 FAnimNodeConstantData::GetNodeIndex() const
```

AST · строки 21–21

```
21 Возвращает NodeIndex
```

<a id="sym-1365520"></a>

## UE::Anim::FNodeDataId::IsValid

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 27 · function

```
bool UE::Anim::FNodeDataId::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 27–30

```
29 Возвращает Index != INDEX_NONE
```

<a id="sym-1365521"></a>

## UE::Anim::FNodeDataId::GetStruct

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 34 · function

```
const UScriptStruct * UE::Anim::FNodeDataId::GetStruct() const
```

AST · строки 34–37

```
36 Возвращает Struct
```

<a id="sym-1365522"></a>

## UE::Anim::FNodeDataId::GetProperty

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 40 · function

```
const FProperty * UE::Anim::FNodeDataId::GetProperty() const
```

AST · строки 40–43

```
42 Возвращает Property
```

<a id="sym-1365523"></a>

## UE::Anim::FNodeDataId::FNodeDataId

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 46 · prototype

```
UE::Anim::FNodeDataId::FNodeDataId()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365524"></a>

## UE::Anim::FNodeDataId::FNodeDataId

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 49 · prototype

```
UE::Anim::FNodeDataId::FNodeDataId(FName InPropertyName,const FAnimNode_Base * InNode,const UScriptStruct * InNodeStruct)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314179)

Комментарий исходника

```
Construct from a property name and struct
```

<a id="sym-1365525"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 88 · prototype

```
ENUM_CLASS_FLAGS(EAnimNodeDataFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1365526"></a>

## FAnimNodeData::GetData

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 104 · prototype

```
const void * FAnimNodeData::GetData(UE::Anim::FNodeDataId InId,const FAnimNode_Base * InNode,const UObject * InCurrentObject=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314180)

Комментарий исходника

```
Get the specified data for the specified instance. The data may or may not reside on an anim instance itself as it may have been folded into constants.
@param	InId				The data ID to use
@param	InNode				The anim node that this data is for
@param	InCurrentObject		The object that the node is held on. This is optional as it can be recovered via the node where needed, but can accelerate the operation if supplied.
@return the raw data value, either held on sparse class data or on the instance
```

<a id="sym-1365527"></a>

## FAnimNodeData::GetMutableData

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 111 · prototype

```
void * FAnimNodeData::GetMutableData(UE::Anim::FNodeDataId InId,FAnimNode_Base * InNode,UObject * InCurrentObject=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314181)

Комментарий исходника

```
Get the specified mutable data for the specified instance. The data may or may not reside on an anim instance itself as it may have been folded into constants.
Only available in editor to support patching constant data during compilation. Not for use at runtime.
```

<a id="sym-1365528"></a>

## FAnimNodeData::GetInstanceData

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 115 · prototype

```
void * FAnimNodeData::GetInstanceData(UE::Anim::FNodeDataId InId,FAnimNode_Base * InNode,UObject * InCurrentObject=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314182)

Комментарий исходника

```
Get the specified mutable data for the specified instance. If the data is not held on the instance this will return nullptr.
```

<a id="sym-1365529"></a>

## FAnimNodeData::GetAnimClassInterface

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 118 · function

```
const IAnimClassInterface & FAnimNodeData::GetAnimClassInterface() const
```

Границы Ctags · строки 118–118

```
118 Вызывает check(AnimClassInterface)
118 Возвращает *AnimClassInterface
```

<a id="sym-1365530"></a>

## FAnimNodeData::GetNodeIndex

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 121 · function

```
int32 FAnimNodeData::GetNodeIndex() const
```

AST · строки 121–121

```
121 Возвращает NodeIndex
```

<a id="sym-1365531"></a>

## FAnimNodeData::HasNodeAnyFlags

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 124 · function

```
bool FAnimNodeData::HasNodeAnyFlags(EAnimNodeDataFlags InFlags) const
```

AST · строки 124–124

```
124 Возвращает EnumHasAnyFlags(static_cast<EAnimNodeDataFlags>(Flags), InFlags)
```

<a id="sym-1365532"></a>

## FAnimNodeData::SetNodeFlags

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 131 · function

```
void FAnimNodeData::SetNodeFlags(EAnimNodeDataFlags InFlags)
```

AST · строки 131–131

```
131 Возвращает EnumAddFlags(*reinterpret_cast<EAnimNodeDataFlags*>(&Flags), InFlags)
```

<a id="sym-1365533"></a>

## FAnimNodeStructData::FAnimNodeStructData

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 165 · prototype

```
FAnimNodeStructData::FAnimNodeStructData()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365534"></a>

## FAnimNodeStructData::FAnimNodeStructData

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 167 · prototype

```
FAnimNodeStructData::FAnimNodeStructData(const UScriptStruct * InNodeType)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314183)

<a id="sym-1365535"></a>

## FAnimNodeStructData::GetPropertyIndex

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 169 · prototype

```
int32 FAnimNodeStructData::GetPropertyIndex(FName InPropertyName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314185)

<a id="sym-1365536"></a>

## FAnimNodeStructData::GetNumProperties

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 171 · prototype

```
int32 FAnimNodeStructData::GetNumProperties() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314186)

<a id="sym-1365537"></a>

## FAnimNodeStructData::DoesLayoutMatch

Source/Runtime/Engine/Public/Animation/AnimNodeData.h, строка 177 · prototype

```
bool FAnimNodeStructData::DoesLayoutMatch(const FAnimNodeStructData & InOther) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314187)

Комментарий исходника

```
Verifies the layout of another struct data against this one
Note: uses name + index, so not robust to type/size changes. This is OK however as tagged property serializaton
will deal with those and names/indices are all we need to be consistent at this level (as we inderect by name/index)
```

<a id="sym-1365538"></a>

## UE::Anim::IAnimNotifyEventContextDataInterface::~IAnimNotifyEventContextDataInterface

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 48 · prototype

```
UE::Anim::IAnimNotifyEventContextDataInterface::~IAnimNotifyEventContextDataInterface()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365539"></a>

## UE::Anim::IAnimNotifyEventContextDataInterface::GetStaticTypeName

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 50 · function

```
FName UE::Anim::IAnimNotifyEventContextDataInterface::GetStaticTypeName()
```

AST · строки 50–53

```
52 Возвращает BaseTypeName
```

<a id="sym-1365540"></a>

## UE::Anim::IAnimNotifyEventContextDataInterface::GetTypeName

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 55 · prototype

```
FName UE::Anim::IAnimNotifyEventContextDataInterface::GetTypeName() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365541"></a>

## UE::Anim::IAnimNotifyEventContextDataInterface::Is

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 58 · function

```
bool UE::Anim::IAnimNotifyEventContextDataInterface::Is() const
```

AST · строки 58–61

```
60 Возвращает GetTypeName() == Type::GetStaticTypeName()
```

<a id="sym-1365542"></a>

## UE::Anim::IAnimNotifyEventContextDataInterface::As

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 64 · function

```
const Type & UE::Anim::IAnimNotifyEventContextDataInterface::As() const
```

Границы Ctags · строки 64–67

```
66 Возвращает *static_cast<const Type*>(this)
```

<a id="sym-1365543"></a>

## UE::Anim::IAnimNotifyEventContextDataInterface::As

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 70 · function

```
Type & UE::Anim::IAnimNotifyEventContextDataInterface::As()
```

Границы Ctags · строки 70–73

```
72 Возвращает *static_cast<Type*>(this)
```

<a id="sym-1365544"></a>

## UE::Anim::IGraphMessage::~IGraphMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 83 · prototype

```
UE::Anim::IGraphMessage::~IGraphMessage()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365545"></a>

## UE::Anim::IGraphMessage::GetStaticTypeName

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 87 · function

```
FName UE::Anim::IGraphMessage::GetStaticTypeName()
```

AST · строки 87–90

```
89 Возвращает BaseTypeName
```

<a id="sym-1365546"></a>

## UE::Anim::IGraphMessage::GetTypeName

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 92 · prototype

```
FName UE::Anim::IGraphMessage::GetTypeName() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365547"></a>

## UE::Anim::IGraphMessage::Is

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 95 · function

```
bool UE::Anim::IGraphMessage::Is() const
```

AST · строки 95–98

```
97 Возвращает GetTypeName() == Type::GetStaticTypeName()
```

<a id="sym-1365548"></a>

## UE::Anim::IGraphMessage::As

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 101 · function

```
const Type & UE::Anim::IGraphMessage::As() const
```

Границы Ctags · строки 101–104

```
103 Возвращает *static_cast<const Type*>(this)
```

<a id="sym-1365549"></a>

## UE::Anim::IGraphMessage::As

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 107 · function

```
Type & UE::Anim::IGraphMessage::As()
```

Границы Ctags · строки 107–110

```
109 Возвращает *static_cast<Type*>(this)
```

<a id="sym-1365550"></a>

## UE::Anim::IGraphMessage::MakeEventContextData

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 113 · function

```
TSharedPtr<const IAnimNotifyEventContextDataInterface> UE::Anim::IGraphMessage::MakeEventContextData() const
```

AST · строки 113–117

```
115 Объявляет — TSharedPtr<const IAnimNotifyEventContextDataInterface> NullPtr;
116 Возвращает NullPtr
```

<a id="sym-1365551"></a>

## UE::Anim::IGraphMessage::MakeUniqueEventContextData

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 119 · function

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::IGraphMessage::MakeUniqueEventContextData() const
```

AST · строки 119–122

```
121 Возвращает TUniquePtr<const IAnimNotifyEventContextDataInterface>()
```

<a id="sym-1365552"></a>

## UE::Anim::FScopedGraphTag::FScopedGraphTag

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 131 · prototype

```
UE::Anim::FScopedGraphTag::FScopedGraphTag(const FAnimationBaseContext & InContext,FName InTag)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314196)

<a id="sym-1365553"></a>

## UE::Anim::FScopedGraphTag::~FScopedGraphTag

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 132 · prototype

```
UE::Anim::FScopedGraphTag::~FScopedGraphTag()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314197)

<a id="sym-1365554"></a>

## UE::Anim::FScopedGraphMessage::FScopedGraphMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 146 · prototype

```
UE::Anim::FScopedGraphMessage::FScopedGraphMessage(const FAnimationBaseContext & InContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314198)

<a id="sym-1365555"></a>

## UE::Anim::FScopedGraphMessage::PushMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 149 · prototype

```
void UE::Anim::FScopedGraphMessage::PushMessage(const FAnimationBaseContext & InContext,TSharedRef<IGraphMessage> InMessage,FName InMessageType)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314199)

Комментарий исходника

```
Helper functions
```

<a id="sym-1365556"></a>

## UE::Anim::FScopedGraphMessage::PopMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 150 · prototype

```
void UE::Anim::FScopedGraphMessage::PopMessage()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314200)

<a id="sym-1365557"></a>

## UE::Anim::TScopedGraphMessage::TScopedGraphMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 164 · function

```
UE::Anim::TScopedGraphMessage::TScopedGraphMessage(const FAnimationBaseContext & InContext,TArgs &&...Args)
```

AST · строки 164–172

```
165 Инициализирует — : FScopedGraphMessage(InContext)
167 Операция — static_assert(TIsDerivedFrom<TGraphMessageType, IGraphMessage>::IsDerived, "Argument TGraphMessageType must derive from IGraphMessage");
168 Операция — static_assert(!std::is_same_v<TGraphMessageType, IGraphMessage>, "Argument TGraphMessageType must not be IGraphMessage");
170 Объявляет — TSharedRef<TGraphMessageType> Message = MakeShared<TGraphMessageType>(Forward<TArgs>(Args)...);
171 Вызывает PushMessage(InContext, Message, Message->GetTypeName())
```

<a id="sym-1365558"></a>

## UE::Anim::TScopedGraphMessage::~TScopedGraphMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 174 · function

```
UE::Anim::TScopedGraphMessage::~TScopedGraphMessage()
```

Передаёт управление PopMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает PopMessage()
```

<a id="sym-1365559"></a>

## UE::Anim::TOptionalScopedGraphMessage::TOptionalScopedGraphMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 185 · function

```
UE::Anim::TOptionalScopedGraphMessage::TOptionalScopedGraphMessage(bool bInCondition,const FAnimationBaseContext & InContext,TArgs &&...Args)
```

AST · строки 185–197

```
186 Инициализирует — : FScopedGraphMessage(InContext) , bCondition(bInCondition)
189 Операция — static_assert(TIsDerivedFrom<TGraphMessageType, IGraphMessage>::IsDerived, "Argument TGraphMessageType must derive from IGraphMessage");
190 Операция — static_assert(!std::is_same_v<TGraphMessageType, IGraphMessage>, "Argument TGraphMessageType must not be IGraphMessage");
192 Если (bInCondition)
194   Объявляет — TSharedRef<TGraphMessageType> Message = MakeShared<TGraphMessageType>(Forward<TArgs>(Args)...);
195   Вызывает PushMessage(InContext, Message, Message->GetTypeName())
```

<a id="sym-1365560"></a>

## UE::Anim::TOptionalScopedGraphMessage::~TOptionalScopedGraphMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 199 · function

```
UE::Anim::TOptionalScopedGraphMessage::~TOptionalScopedGraphMessage()
```

AST · строки 199–205

```
201 Если (bCondition)
203   Вызывает PopMessage()
```

<a id="sym-1365561"></a>

## UE::Anim::FMessageStack::FMessageStack

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 219 · prototype

```
UE::Anim::FMessageStack::FMessageStack()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365562"></a>

## UE::Anim::FMessageStack::FMessageStack

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 222 · prototype

```
UE::Anim::FMessageStack::FMessageStack(FMessageStack &)
```

Явное объявление · строки 222–222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1365563"></a>

## UE::Anim::FMessageStack::operator =

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 223 · prototype

```
FMessageStack & UE::Anim::FMessageStack::operator =(const FMessageStack &)
```

Явное объявление · строки 223–223

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1365564"></a>

## UE::Anim::FMessageStack::FMessageStack

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 225 · prototype

```
UE::Anim::FMessageStack::FMessageStack(FMessageStack && InMessageStack)
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365565"></a>

## UE::Anim::FMessageStack::operator =

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 226 · prototype

```
FMessageStack & UE::Anim::FMessageStack::operator =(FMessageStack &&)
```

Явное объявление · строки 226–226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1365566"></a>

## UE::Anim::FMessageStack::ForEachMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 245 · function

```
void UE::Anim::FMessageStack::ForEachMessage(TFunctionRef<EEnumerate (TGraphMessageType &)> InFunction) const
```

AST · строки 245–254

```
247 Операция — static_assert(TIsDerivedFrom<TGraphMessageType, IGraphMessage>::IsDerived, "Argument TGraphMessageType must derive from IGraphMessage");
248 Операция — static_assert(!std::is_same_v<TGraphMessageType, IGraphMessage>, "Argument TGraphMessageType must not be IGraphMessage");
250 Вызывает ForEachMessage(TGraphMessageType::GetStaticTypeName(), [&InFunction](IGraphMessage& InMessage) { return InFunction(static_cast<TGraphMessageType&>(InMessage)); })
```

<a id="sym-1365567"></a>

## UE::Anim::FMessageStack::ForEachMessage::__anon0cdf38f30102

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 251 · function

```
UE::Anim::FMessageStack::ForEachMessage::__anon0cdf38f30102(IGraphMessage& InMessage)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [&InFunction]
252 Возвращает InFunction(static_cast<TGraphMessageType&>(InMessage))
```

<a id="sym-1365568"></a>

## UE::Anim::FMessageStack::TopMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 259 · function

```
void UE::Anim::FMessageStack::TopMessage(TFunctionRef<void (TGraphMessageType &)> InFunction) const
```

AST · строки 259–268

```
261 Операция — static_assert(TIsDerivedFrom<TGraphMessageType, IGraphMessage>::IsDerived, "Argument TGraphMessageType must derive from IGraphMessage");
262 Операция — static_assert(!std::is_same_v<TGraphMessageType, IGraphMessage>, "Argument TGraphMessageType must not be IGraphMessage");
264 Вызывает TopMessage(TGraphMessageType::GetStaticTypeName(), [&InFunction](IGraphMessage& InMessage) { InFunction(static_cast<TGraphMessageType&>(InMessage)); })
```

<a id="sym-1365569"></a>

## UE::Anim::FMessageStack::TopMessage::__anon0cdf38f30202

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 265 · function

```
UE::Anim::FMessageStack::TopMessage::__anon0cdf38f30202(IGraphMessage& InMessage)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [&InFunction]
266 Вызывает InFunction(static_cast<TGraphMessageType&>(InMessage))
```

<a id="sym-1365570"></a>

## UE::Anim::FMessageStack::TopMessageWeakPtr

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 273 · function

```
void UE::Anim::FMessageStack::TopMessageWeakPtr(TFunctionRef<void (TWeakPtr<TGraphMessageType> &)> InFunction)
```

AST · строки 273–284

```
275 Операция — static_assert(TIsDerivedFrom<TGraphMessageType, IGraphMessage>::IsDerived, "Argument TGraphMessageType must derive from IGraphMessage");
276 Операция — static_assert(!std::is_same_v<TGraphMessageType, IGraphMessage>, "Argument TGraphMessageType must not be IGraphMessage");
278 Вызывает TopMessageSharedPtr(TGraphMessageType::GetStaticTypeName(), [&InFunction](TSharedPtr<IGraphMessage>& InMessage) { TSharedPtr<TGraphMessageType> PinPtr = StaticCastSharedPtr<TGraphMessageType>(InMessage); TWeakPtr<TGraphMessageType> WeakPtr(PinPtr); InFunction(WeakPtr); })
```

<a id="sym-1365571"></a>

## UE::Anim::FMessageStack::TopMessageWeakPtr::__anon0cdf38f30302

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 279 · function

```
UE::Anim::FMessageStack::TopMessageWeakPtr::__anon0cdf38f30302(TSharedPtr<IGraphMessage>& InMessage)
```

Лямбда AST · строки 279–283

```
278 Захват лямбды — [&InFunction]
280 Объявляет — TSharedPtr<TGraphMessageType> PinPtr = StaticCastSharedPtr<TGraphMessageType>(InMessage);
281 Объявляет — TWeakPtr<TGraphMessageType> WeakPtr(PinPtr);
282 Вызывает InFunction(WeakPtr)
```

<a id="sym-1365572"></a>

## UE::Anim::FMessageStack::HasMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 288 · function

```
bool UE::Anim::FMessageStack::HasMessage() const
```

AST · строки 288–294

```
290 Операция — static_assert(TIsDerivedFrom<TGraphMessageType, IGraphMessage>::IsDerived, "Argument TGraphMessageType must derive from IGraphMessage");
291 Операция — static_assert(!std::is_same_v<TGraphMessageType, IGraphMessage>, "Argument TGraphMessageType must not be IGraphMessage");
293 Возвращает HasMessage(TGraphMessageType::GetStaticTypeName())
```

<a id="sym-1365573"></a>

## UE::Anim::FMessageStack::ForEachTag

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 299 · prototype

```
void UE::Anim::FMessageStack::ForEachTag(FName InTagId,TFunctionRef<EEnumerate (FNodeInfo)> InFunction) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314210)

Комментарий исходника

```
Call the supplied function with each node tagged with the specified tag
@param	InTagId			The tag to check
@param	InFunction		The function to call with the specified tagged node. Function should return whether to continue or stop the enumeration.
```

<a id="sym-1365574"></a>

## UE::Anim::FMessageStack::CopyForCachedUpdate

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 303 · prototype

```
void UE::Anim::FMessageStack::CopyForCachedUpdate(const FMessageStack & InStack)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314211)

Комментарий исходника

```
Copies the relevant parts of each stack only, ready for cached update.
@param	InStack		The stack to copy from
```

<a id="sym-1365575"></a>

## UE::Anim::FMessageStack::MakeEventContextData

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 307 · prototype

```
void UE::Anim::FMessageStack::MakeEventContextData(TArray<TUniquePtr<const IAnimNotifyEventContextDataInterface>> & ContextData) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314212)

Комментарий исходника

```
Call MakeEventContextData for the top entry of each MessageType, returning interfaces for types that return event data
@param	ContextData		An array of valid IAnimNotifyEventContextDataInterface.  Only one entry will exist per message type
```

<a id="sym-1365576"></a>

## UE::Anim::FMessageStack::PushMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 313 · prototype

```
void UE::Anim::FMessageStack::PushMessage(FName InMessageType,FAnimNode_Base * InNode,const UScriptStruct * InStruct,TSharedRef<IGraphMessage> InMessage)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314201)

Комментарий исходника

```
Push a message onto the stack
@param	InNode		The node that this message was pushed from
@param	InMessage	The message to push
```

<a id="sym-1365577"></a>

## UE::Anim::FMessageStack::PopMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 316 · prototype

```
void UE::Anim::FMessageStack::PopMessage(FName InMessageType)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314202)

Комментарий исходника

```
Pop a message off the stack
```

<a id="sym-1365578"></a>

## UE::Anim::FMessageStack::ForEachMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 319 · prototype

```
void UE::Anim::FMessageStack::ForEachMessage(FName InMessageType,TFunctionRef<EEnumerate (IGraphMessage &)> InFunction) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314203)

Комментарий исходника

```
Helper function for the templated function of the same name above
```

<a id="sym-1365579"></a>

## UE::Anim::FMessageStack::TopMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 322 · prototype

```
void UE::Anim::FMessageStack::TopMessage(FName InMessageType,TFunctionRef<void (IGraphMessage &)> InFunction) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314204)

Комментарий исходника

```
Helper function for the templated function of the same name above
```

<a id="sym-1365580"></a>

## UE::Anim::FMessageStack::TopMessageSharedPtr

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 325 · prototype

```
void UE::Anim::FMessageStack::TopMessageSharedPtr(FName InMessageType,TFunctionRef<void (TSharedPtr<IGraphMessage> &)> InFunction)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314205)

Комментарий исходника

```
Helper function for the templated function of the same name above
```

<a id="sym-1365581"></a>

## UE::Anim::FMessageStack::BottomMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 328 · prototype

```
void UE::Anim::FMessageStack::BottomMessage(FName InMessageType,TFunctionRef<void (IGraphMessage &)> InFunction) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314206)

Комментарий исходника

```
Helper function for the templated function of the same name above
```

<a id="sym-1365582"></a>

## UE::Anim::FMessageStack::HasMessage

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 331 · prototype

```
bool UE::Anim::FMessageStack::HasMessage(FName InMessageType) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314207)

Комментарий исходника

```
@return true if a message of the specified type is present
```

<a id="sym-1365583"></a>

## UE::Anim::FMessageStack::PushTag

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 336 · prototype

```
void UE::Anim::FMessageStack::PushTag(FAnimNode_Base * InNode,const UScriptStruct * InStruct,FName InTag)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314208)

Комментарий исходника

```
Push a tag onto the stack
@param	InNode	The node that this tag was pushed from
@param	InTag	The tag to push
```

<a id="sym-1365584"></a>

## UE::Anim::FMessageStack::PopTag

Source/Runtime/Engine/Public/Animation/AnimNodeMessages.h, строка 340 · prototype

```
void UE::Anim::FMessageStack::PopTag(FName InTag)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314209)

Комментарий исходника

```
Pop a tag off the stack
@param	InTag	The tag to pop
```

<a id="sym-1365585"></a>

## FAnimNode_StateResult::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 19 · prototype

```
FAnimNode_StateResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365586"></a>

## FAnimNode_StateResult::SetStateIndex

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 34 · function

```
void FAnimNode_StateResult::SetStateIndex(int32 InStateIndex)
```

Выполняет присваивание StateIndex из InStateIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в StateIndex значение InStateIndex
```

<a id="sym-1365587"></a>

## FAnimNode_StateResult::GetStateIndex

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 37 · prototype

```
int32 FAnimNode_StateResult::GetStateIndex() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314492)

<a id="sym-1365588"></a>

## FAnimNode_StateResult::GetStateEntryFunction

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 40 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_StateResult::GetStateEntryFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314493)

Комментарий исходника

```
Gets the anim node function called on state entry, state became the current state of its state machine
```

<a id="sym-1365589"></a>

## FAnimNode_StateResult::GetStateFullyBlendedInFunction

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 43 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_StateResult::GetStateFullyBlendedInFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314494)

Комментарий исходника

```
Gets the anim node function called on state fully blended in
```

<a id="sym-1365590"></a>

## FAnimNode_StateResult::GetStateExitFunction

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 46 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_StateResult::GetStateExitFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314495)

Комментарий исходника

```
Gets the anim node function called on state exit, state stopped being the current state of its state machine
```

<a id="sym-1365591"></a>

## FAnimNode_StateResult::GetStateFullyBlendedOutFunction

Source/Runtime/Engine/Public/Animation/AnimNode_StateResult.h, строка 49 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_StateResult::GetStateFullyBlendedOutFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314496)

Комментарий исходника

```
Gets the anim node function called on state fully blended out
```

<a id="sym-1365592"></a>

## UE::Anim::FAnimNotifyEndDataContext::FAnimNotifyEndDataContext

Source/Runtime/Engine/Public/Animation/AnimNotifyEndDataContext.h, строка 16 · prototype

```
UE::Anim::FAnimNotifyEndDataContext::FAnimNotifyEndDataContext(bool bInReachedEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365593"></a>

## UAnimNotifyLibrary::NotifyStateReachedEnd

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 27 · prototype

```
bool UAnimNotifyLibrary::NotifyStateReachedEnd(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314529)

Комментарий исходника

```
Get whether the notify state reached the end (was not cancelled)

@param EventReference		The event to inspect
```

<a id="sym-1365594"></a>

## UAnimNotifyLibrary::GetNotifyStartTime

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 36 · prototype

```
float UAnimNotifyLibrary::GetNotifyStartTime(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314530)

Комментарий исходника

```
Get the start time for this notify. For a notify this is the trigger time.

@param EventReference		The event to inspect
@return the time in at which this notify started, relative to the owning asset i.e. play length.
```

<a id="sym-1365595"></a>

## UAnimNotifyLibrary::GetCurrentAnimationTime

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 45 · prototype

```
float UAnimNotifyLibrary::GetCurrentAnimationTime(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314531)

Комментарий исходника

```
Get the current anim notify time in seconds for when this notify was fired

@param EventReference		The event to inspect
@return the time in seconds through the current animation for when this notify was fired
```

<a id="sym-1365596"></a>

## UAnimNotifyLibrary::GetCurrentAnimationTimeRatio

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 54 · prototype

```
float UAnimNotifyLibrary::GetCurrentAnimationTimeRatio(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314532)

Комментарий исходника

```
Get the current anim notify time as a ratio (0 -> 1) through the animation for when this notify was fired

@param EventReference		The event to inspect
@return the time as a ratio (0 -> 1) through the animation for when this notify was fired
```

<a id="sym-1365597"></a>

## UAnimNotifyLibrary::GetCurrentAnimationNotifyStateTime

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 65 · prototype

```
float UAnimNotifyLibrary::GetCurrentAnimationNotifyStateTime(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314533)

Комментарий исходника

```
Gets the current time in seconds relative to the start of the notify state, clamped to the range of the notify
state

@param EventReference		The event to inspect
@return  the current time in seconds relative to the start of the notify state, clamped to the range of the
		notify state
```

<a id="sym-1365598"></a>

## UAnimNotifyLibrary::GetCurrentAnimationNotifyStateTimeRatio

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 74 · prototype

```
float UAnimNotifyLibrary::GetCurrentAnimationNotifyStateTimeRatio(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314534)

Комментарий исходника

```
Gets the current time as a ratio (0 -> 1) relative to the start of the notify state

@param EventReference		The event to inspect
@return  the current time as a ratio (0 -> 1) relative to the start of the notify state
```

<a id="sym-1365599"></a>

## UAnimNotifyLibrary::IsBlendingOut

Source/Runtime/Engine/Public/Animation/AnimNotifyLibrary.h, строка 83 · prototype

```
bool UAnimNotifyLibrary::IsBlendingOut(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314535)

Комментарий исходника

```
Gets whether this notify comes from a source that is blending out.

@param EventReference		The event to inspect
@return  Whether this notify comes from a source that is blending out.
```

<a id="sym-1365600"></a>

## UAnimNotifyMirrorInspectionLibrary::IsTriggeredByMirroredAnimation

Source/Runtime/Engine/Public/Animation/AnimNotifyMirrorInspectionLibrary.h, строка 26 · prototype

```
bool UAnimNotifyMirrorInspectionLibrary::IsTriggeredByMirroredAnimation(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314536)

Комментарий исходника

```
Get whether the animation which triggered this notify was mirrored.

@param EventReference		The event to inspect
```

<a id="sym-1365601"></a>

## UAnimNotifyMirrorInspectionLibrary::GetMirrorDataTable

Source/Runtime/Engine/Public/Animation/AnimNotifyMirrorInspectionLibrary.h, строка 33 · prototype

```
const UMirrorDataTable * UAnimNotifyMirrorInspectionLibrary::GetMirrorDataTable(const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314537)

Комментарий исходника

```
If the notify is mirrored, return the mirror data table that was active.

@param EventReference		The event to inspect
```

<a id="sym-1365602"></a>

## FAnimNotifyEventReference::FAnimNotifyEventReference

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 25 · prototype

```
FAnimNotifyEventReference::FAnimNotifyEventReference()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365603"></a>

## FAnimNotifyEventReference::FAnimNotifyEventReference

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 27 · function

```
FAnimNotifyEventReference::FAnimNotifyEventReference(const FAnimNotifyEvent * InNotify,const UObject * InNotifySource)
```

AST · строки 27–31

```
28 Инициализирует — : Notify(InNotify) , MirrorTable(nullptr) , NotifySource(InNotifySource)
31 Пустое тело функции.
```

<a id="sym-1365604"></a>

## FAnimNotifyEventReference::FAnimNotifyEventReference

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 33 · function

```
FAnimNotifyEventReference::FAnimNotifyEventReference(const FAnimNotifyEvent * InNotify,const UObject * InNotifySource,const UMirrorDataTable * MirrorDataTable)
```

AST · строки 33–37

```
34 Инициализирует — : Notify(InNotify) , MirrorTable(MirrorDataTable) , NotifySource(InNotifySource)
37 Пустое тело функции.
```

<a id="sym-1365605"></a>

## FAnimNotifyEventReference::GetNotify

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 40 · function

```
const FAnimNotifyEvent * FAnimNotifyEventReference::GetNotify() const
```

Выбирает возвращаемое выражение по условию NotifySource. При истинном условии вычисляется Notify, при ложном — nullptr.

AST · строки 40–43

```
42 Возвращает NotifySource ? Notify : nullptr
```

<a id="sym-1365606"></a>

## FAnimNotifyEventReference::SetNotify

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 45 · function

```
void FAnimNotifyEventReference::SetNotify(const FAnimNotifyEvent * InNotify)
```

AST · строки 45–51

```
47 Если (NotifySource)
49   Записывает в Notify значение InNotify
```

<a id="sym-1365607"></a>

## FAnimNotifyEventReference::GetMirrorDataTable

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 53 · function

```
const UMirrorDataTable * FAnimNotifyEventReference::GetMirrorDataTable() const
```

Возвращает результат MirrorTable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MirrorTable.Get()
```

<a id="sym-1365608"></a>

## operator ==

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 58 · function

```
bool operator ==(const FAnimNotifyEventReference & Lhs,const FAnimNotifyEventReference & Rhs)
```

AST · строки 58–64

```
60 Возвращает ( (Lhs.Notify == Rhs.Notify) || (Lhs.Notify && Rhs.Notify && *Lhs.Notify == *Rhs.Notify) )
```

<a id="sym-1365609"></a>

## FAnimNotifyEventReference::GetContextData

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 69 · function

```
const Type * FAnimNotifyEventReference::GetContextData() const
```

AST · строки 69–82

```
71 Если (ContextData.IsValid())
73   Перебор — for(const TUniquePtr<const UE::Anim::IAnimNotifyEventContextDataInterface>& DataInterface : *ContextData)
75     Если (DataInterface->Is<Type>())
77       Возвращает &(DataInterface->As<Type>())
81 Возвращает nullptr
```

<a id="sym-1365610"></a>

## FAnimNotifyEventReference::GatherTickRecordData

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 85 · prototype

```
UE_API void FAnimNotifyEventReference::GatherTickRecordData(const FAnimTickRecord & InTickRecord)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314539)

Комментарий исходника

```
Pulls relevant data from the tick record
```

<a id="sym-1365611"></a>

## FAnimNotifyEventReference::AddContextData

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 89 · function

```
void FAnimNotifyEventReference::AddContextData(TArgs &&...Args)
```

AST · строки 89–98

```
91 Операция — static_assert(TPointerIsConvertibleFromTo<Type, const UE::Anim::IAnimNotifyEventContextDataInterface>::Value, "'Type' template parameter to MakeContextData must be derived from IAnimNotifyEventContextDataInterface");
92 Если (!ContextData.IsValid())
94   Записывает в ContextData значение MakeShared<TArray<TUniquePtr<const UE::Anim::IAnimNotifyEventContextDataInterface>>>()
97 Вызывает ContextData->Add(MakeUnique<Type>(Forward<TArgs>(Args)...))
```

<a id="sym-1365612"></a>

## FAnimNotifyEventReference::GetSourceObject

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 101 · function

```
const UObject * FAnimNotifyEventReference::GetSourceObject() const
```

AST · строки 101–104

```
103 Возвращает NotifySource
```

<a id="sym-1365613"></a>

## FAnimNotifyEventReference::GetCurrentAnimationTime

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 107 · function

```
float FAnimNotifyEventReference::GetCurrentAnimationTime() const
```

AST · строки 107–110

```
109 Возвращает CurrentAnimTime
```

<a id="sym-1365614"></a>

## FAnimNotifyEventReference::IsActiveContext

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 113 · function

```
bool FAnimNotifyEventReference::IsActiveContext() const
```

AST · строки 113–116

```
115 Возвращает bActiveContext
```

<a id="sym-1365615"></a>

## FAnimNotifyEventReference::GetNotifyInstanceID

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 120 · function

```
int32 FAnimNotifyEventReference::GetNotifyInstanceID() const
```

AST · строки 120–120

```
120 Возвращает NotifyInstanceID
```

<a id="sym-1365616"></a>

## FAnimNotifyEventReference::SetNotifyInstanceID

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 121 · function

```
void FAnimNotifyEventReference::SetNotifyInstanceID(int32 InNewInstanceID)
```

Выполняет присваивание NotifyInstanceID из InNewInstanceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в NotifyInstanceID значение InNewInstanceID
```

<a id="sym-1365617"></a>

## FAnimNotifyContext::FAnimNotifyContext

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 160 · function

```
FAnimNotifyContext::FAnimNotifyContext()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1365618"></a>

## FAnimNotifyContext::FAnimNotifyContext

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 161 · function

```
FAnimNotifyContext::FAnimNotifyContext(const FAnimTickRecord & InTickRecord)
```

AST · строки 161–163

```
162 Инициализирует — : TickRecord(&InTickRecord)
163 Пустое тело функции.
```

<a id="sym-1365619"></a>

## FAnimNotifyQueue::FAnimNotifyQueue

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 173 · function

```
FAnimNotifyQueue::FAnimNotifyQueue()
```

AST · строки 173–177

```
174 Инициализирует — : PredictedLODLevel(-1)
176 Вызывает RandomStream.Initialize(0x05629063)
```

<a id="sym-1365620"></a>

## FAnimNotifyQueue::PassesFiltering

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 180 · prototype

```
bool FAnimNotifyQueue::PassesFiltering(const FAnimNotifyEvent * Notify) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314540)

Комментарий исходника

```
Should the notifies current filtering mode stop it from triggering
```

<a id="sym-1365621"></a>

## FAnimNotifyQueue::PassesChanceOfTriggering

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 183 · prototype

```
bool FAnimNotifyQueue::PassesChanceOfTriggering(const FAnimNotifyEvent * Event) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314541)

Комментарий исходника

```
Work out whether this notify should be triggered based on its chance of triggering value
```

<a id="sym-1365622"></a>

## FAnimNotifyQueue::AddAnimNotify

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 186 · prototype

```
void FAnimNotifyQueue::AddAnimNotify(const FAnimNotifyEvent * Notify,const UObject * NotifySource)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314544)

Комментарий исходника

```
Add notify to queue
```

<a id="sym-1365623"></a>

## FAnimNotifyQueue::AddAnimNotifies

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 189 · prototype

```
UE_API void FAnimNotifyQueue::AddAnimNotifies(bool bSrcIsLeader,const TArray<FAnimNotifyEventReference> & NewNotifies,const float InstanceWeight)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314545)

Комментарий исходника

```
Add anim notifies *
```

<a id="sym-1365624"></a>

## FAnimNotifyQueue::AddAnimNotifies

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 192 · prototype

```
void FAnimNotifyQueue::AddAnimNotifies(bool bSrcIsLeader,const TMap<FName,TArray<FAnimNotifyEventReference>> & NewNotifies,const float InstanceWeight)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314546)

Комментарий исходника

```
Add anim notifies from montage*
```

<a id="sym-1365625"></a>

## FAnimNotifyQueue::AddAnimNotifies

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 195 · function

```
void FAnimNotifyQueue::AddAnimNotifies(const TArray<FAnimNotifyEventReference> & NewNotifies,const float InstanceWeight)
```

Передаёт управление AddAnimNotifies с аргументами true, NewNotifies, InstanceWeight. Сам вызов записан как отдельная инструкция.

AST · строки 195–195

```
195 Вызывает AddAnimNotifies(true, NewNotifies, InstanceWeight)
```

<a id="sym-1365626"></a>

## FAnimNotifyQueue::AddAnimNotifies

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 196 · function

```
void FAnimNotifyQueue::AddAnimNotifies(const TMap<FName,TArray<FAnimNotifyEventReference>> & NewNotifies,const float InstanceWeight)
```

Передаёт управление AddAnimNotifies с аргументами true, NewNotifies, InstanceWeight. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает AddAnimNotifies(true, NewNotifies, InstanceWeight)
```

<a id="sym-1365627"></a>

## FAnimNotifyQueue::Reset

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 199 · prototype

```
void FAnimNotifyQueue::Reset(USkeletalMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314547)

Комментарий исходника

```
Reset queue & update LOD level
```

<a id="sym-1365628"></a>

## FAnimNotifyQueue::Append

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 202 · prototype

```
void FAnimNotifyQueue::Append(const FAnimNotifyQueue & Queue)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314548)

Комментарий исходника

```
Append one queue to another
```

<a id="sym-1365629"></a>

## FAnimNotifyQueue::ApplyMontageNotifies

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 222 · prototype

```
void FAnimNotifyQueue::ApplyMontageNotifies(const FAnimInstanceProxy & Proxy)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314549)

Комментарий исходника

```
Takes the cached notifies from playing montages and adds them if they pass a slot weight check
```

<a id="sym-1365630"></a>

## FAnimNotifyQueue::AddAnimNotifiesToDest

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 225 · prototype

```
void FAnimNotifyQueue::AddAnimNotifiesToDest(bool bSrcIsLeader,const TArray<FAnimNotifyEventReference> & NewNotifies,TArray<FAnimNotifyEventReference> & DestArray,const float InstanceWeight)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314542)

Комментарий исходника

```
Implementation for adding notifies
```

<a id="sym-1365631"></a>

## FAnimNotifyQueue::AddAnimNotifiesToDestNoFiltering

Source/Runtime/Engine/Public/Animation/AnimNotifyQueue.h, строка 228 · prototype

```
void FAnimNotifyQueue::AddAnimNotifiesToDestNoFiltering(const TArray<FAnimNotifyEventReference> & NewNotifies,TArray<FAnimNotifyEventReference> & DestArray) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314543)

Комментарий исходника

```
Adds the contents of the NewNotifies array to the DestArray (maintaining uniqueness of notify states
```

<a id="sym-1365632"></a>

## UAnimNotifyStateMachineInspectionLibrary::IsTriggeredByStateMachine

Source/Runtime/Engine/Public/Animation/AnimNotifyStateMachineInspectionLibrary.h, строка 27 · prototype

```
bool UAnimNotifyStateMachineInspectionLibrary::IsTriggeredByStateMachine(const FAnimNotifyEventReference & EventReference,UAnimInstance * AnimInstance,FName StateMachineName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314565)

Комментарий исходника

```
Get whether the notify was triggered from the specified state machine

@param EventReference		The event to inspect
@param MeshComp			The skeletal mesh that contains the animation instance that produced the event
@param StateMachineName	The Name of a state machine to test
```

<a id="sym-1365633"></a>

## UAnimNotifyStateMachineInspectionLibrary::IsTriggeredByStateInStateMachine

Source/Runtime/Engine/Public/Animation/AnimNotifyStateMachineInspectionLibrary.h, строка 37 · prototype

```
bool UAnimNotifyStateMachineInspectionLibrary::IsTriggeredByStateInStateMachine(const FAnimNotifyEventReference & EventReference,UAnimInstance * AnimInstance,FName StateMachineName,FName StateName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314566)

Комментарий исходника

```
Get whether a particular state in a specific state machine triggered the notify

@param EventReference		The event to inspect
@param MeshComp			The skeletal mesh that contains the animation instance that produced the event
@param StateMachineName	The name of a state machine to test
@param StateName			The name of a state to test
```

<a id="sym-1365634"></a>

## UAnimNotifyStateMachineInspectionLibrary::IsTriggeredByState

Source/Runtime/Engine/Public/Animation/AnimNotifyStateMachineInspectionLibrary.h, строка 46 · prototype

```
bool UAnimNotifyStateMachineInspectionLibrary::IsTriggeredByState(const FAnimNotifyEventReference & EventReference,UAnimInstance * AnimInstance,FName StateName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314567)

Комментарий исходника

```
Get whether a state with the given name in any state machine triggered the notify

@param EventReference		The event to inspect
@param MeshComp			The skeletal mesh that contains the animation instance that produced the event
@param StateName			The name of a state to test
```

<a id="sym-1365635"></a>

## UAnimNotifyStateMachineInspectionLibrary::IsStateMachineInEventContext

Source/Runtime/Engine/Public/Animation/AnimNotifyStateMachineInspectionLibrary.h, строка 53 · prototype

```
bool UAnimNotifyStateMachineInspectionLibrary::IsStateMachineInEventContext(const FAnimNotifyEventReference & Reference,int32 StateMachineIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314563)

Комментарий исходника

```
Get whether the Reference ContextData has the given machine index in a UAnimNotifyStateMachineContext.  This function should not be exposed to blueprint

@param Reference		The event to inspect
@param StateMachineIndex	The MachineIndex as defined in UAnimInstance
```

<a id="sym-1365636"></a>

## UAnimNotifyStateMachineInspectionLibrary::IsStateInStateMachineInEventContext

Source/Runtime/Engine/Public/Animation/AnimNotifyStateMachineInspectionLibrary.h, строка 61 · prototype

```
bool UAnimNotifyStateMachineInspectionLibrary::IsStateInStateMachineInEventContext(const FAnimNotifyEventReference & Reference,int32 StateMachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314564)

Комментарий исходника

```
Get whether the Reference ContextData has the given state and machine index in a UAnimNotifyStateMachineContext.

@param Reference			The event to inspect
@param StateIndex			Index of a state inside a state machine as defined in UAnimInstance
@param StateMachineIndex	The MachineIndex as defined in UAnimInstance
```

<a id="sym-1365637"></a>

## FAnimPhysShape::MakeBox

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 88 · prototype

```
FAnimPhysShape FAnimPhysShape::MakeBox(const FVector & Extents)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314625)

Комментарий исходника

```
Makes a box with the given extents
 @param Extents Extents of the resulting box
```

<a id="sym-1365638"></a>

## FAnimPhysShape::FAnimPhysShape

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 90 · prototype

```
FAnimPhysShape::FAnimPhysShape()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314623)

<a id="sym-1365639"></a>

## FAnimPhysShape::FAnimPhysShape

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 91 · prototype

```
FAnimPhysShape::FAnimPhysShape(TArray<FVector> & InVertices,TArray<FIntVector> & InTriangles)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314624)

<a id="sym-1365640"></a>

## FAnimPhysShape::TransformVerts

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 96 · prototype

```
void FAnimPhysShape::TransformVerts(FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314626)

Комментарий исходника

```
Transforms each vertex in the shape
 @param InTransform Transform to apply to the verts
```

<a id="sym-1365641"></a>

## FAnimPhysPose::FAnimPhysPose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 120 · function

```
FAnimPhysPose::FAnimPhysPose(const FVector & InPosition,const FQuat & InOrient)
```

AST · строки 120–124

```
121 Инициализирует — : Position(InPosition) , Orientation(InOrient) , Scale(1.0)
124 Пустое тело функции.
```

<a id="sym-1365642"></a>

## FAnimPhysPose::FAnimPhysPose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 126 · function

```
FAnimPhysPose::FAnimPhysPose(const FVector & InPosition,const FQuat & InOrient,const float & InScale)
```

AST · строки 126–130

```
127 Инициализирует — : Position(InPosition) , Orientation(InOrient) , Scale(InScale)
130 Пустое тело функции.
```

<a id="sym-1365643"></a>

## FAnimPhysPose::FAnimPhysPose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 132 · function

```
FAnimPhysPose::FAnimPhysPose()
```

AST · строки 132–138

```
133 Инициализирует — : Position(FVector::ZeroVector) , Orientation(FQuat::Identity) , Scale(1.0)
136 Пустое тело функции.
```

<a id="sym-1365644"></a>

## FAnimPhysPose::Inverse

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 140 · function

```
FAnimPhysPose FAnimPhysPose::Inverse() const
```

AST · строки 140–145

```
142 Объявляет — FQuat InverseOrient = Orientation.Inverse();
143 Объявляет — FVector InversePosition = InverseOrient * Position;
144 Возвращает FAnimPhysPose(InversePosition, InverseOrient)
```

<a id="sym-1365645"></a>

## FAnimPhysPose::Matrix

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 147 · function

```
FMatrix FAnimPhysPose::Matrix() const
```

AST · строки 147–150

```
149 Возвращает FTransform(Orientation, Position).ToMatrixNoScale()
```

<a id="sym-1365646"></a>

## FAnimPhysPose::operator *

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 152 · function

```
FVector FAnimPhysPose::operator *(const FVector & InPoint) const
```

AST · строки 152–155

```
154 Возвращает Position + (Orientation * InPoint)
```

<a id="sym-1365647"></a>

## FAnimPhysPose::operator *

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 157 · function

```
FAnimPhysPose FAnimPhysPose::operator *(const FAnimPhysPose & InPose) const
```

Возвращает результат FAnimPhysPose с аргументами *this *InPose.Position, Orientation * InPose.Orientation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FAnimPhysPose(*this *InPose.Position, Orientation * InPose.Orientation)
```

<a id="sym-1365648"></a>

## FAnimPhysPose::TransformPlane

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 162 · function

```
FPlane FAnimPhysPose::TransformPlane(const FPlane & InPlane)
```

AST · строки 162–167

```
164 Объявляет — FVector NewNormal(InPlane.X, InPlane.Y, InPlane.Z);
165 Записывает в NewNormal значение Orientation * NewNormal
166 Возвращает FPlane(NewNormal, InPlane.W - FVector::DotProduct(Position, NewNormal))
```

<a id="sym-1365649"></a>

## FAnimPhysState::FAnimPhysState

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 176 · prototype

```
FAnimPhysState::FAnimPhysState()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314627)

<a id="sym-1365650"></a>

## FAnimPhysState::FAnimPhysState

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 177 · prototype

```
FAnimPhysState::FAnimPhysState(const FVector & InPosition,const FQuat & InOrient,const FVector & InLinearMomentum,const FVector & InAngularMomentum)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314628)

<a id="sym-1365651"></a>

## FAnimPhysState::GetPose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 184 · function

```
FAnimPhysPose & FAnimPhysState::GetPose()
```

Границы Ctags · строки 184–184

```
184 Возвращает Pose
```

<a id="sym-1365652"></a>

## FAnimPhysState::GetPose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 185 · function

```
const FAnimPhysPose & FAnimPhysState::GetPose() const
```

Границы Ctags · строки 185–185

```
185 Возвращает Pose
```

<a id="sym-1365653"></a>

## FAnimPhysState::GetState

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 187 · function

```
FAnimPhysState & FAnimPhysState::GetState()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 187–187

```
187 Возвращает *this
```

<a id="sym-1365654"></a>

## FAnimPhysState::GetState

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 188 · function

```
const FAnimPhysState & FAnimPhysState::GetState() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 188–188

```
188 Возвращает *this
```

<a id="sym-1365655"></a>

## FAnimPhysRigidBody::FAnimPhysRigidBody

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 216 · prototype

```
FAnimPhysRigidBody::FAnimPhysRigidBody(TArray<FAnimPhysShape> & InShapes,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314629)

<a id="sym-1365656"></a>

## FAnimPhysRigidBody::Spin

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 219 · prototype

```
FVector FAnimPhysRigidBody::Spin()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314630)

Комментарий исходника

```
Spin / Omega for the body
```

<a id="sym-1365657"></a>

## FAnimPhysLimit::FAnimPhysLimit

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 290 · prototype

```
FAnimPhysLimit::FAnimPhysLimit(FAnimPhysRigidBody * InFirstBody,FAnimPhysRigidBody * InSecondBody)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314631)

<a id="sym-1365658"></a>

## FAnimPhysAngularLimit::FAnimPhysAngularLimit

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 318 · prototype

```
FAnimPhysAngularLimit::FAnimPhysAngularLimit()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314632)

<a id="sym-1365659"></a>

## FAnimPhysAngularLimit::FAnimPhysAngularLimit

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 319 · prototype

```
FAnimPhysAngularLimit::FAnimPhysAngularLimit(FAnimPhysRigidBody * InFirstBody,FAnimPhysRigidBody * InSecondBody,const FVector & InWorldSpaceAxis,float InTargetSpin=0,float InMinimumTorque=-MAX_flt,float InMaximumTorque=MAX_flt)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314633)

<a id="sym-1365660"></a>

## FAnimPhysAngularLimit::RemoveBias

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 323 · prototype

```
void FAnimPhysAngularLimit::RemoveBias()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314634)

Комментарий исходника

```
Remove bias added to solve the limit
```

<a id="sym-1365661"></a>

## FAnimPhysAngularLimit::Iter

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 327 · prototype

```
void FAnimPhysAngularLimit::Iter(float DeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314635)

Комментарий исходника

```
Solve the limit
```

<a id="sym-1365662"></a>

## FAnimPhysAngularLimit::UpdateCachedData

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 329 · prototype

```
void FAnimPhysAngularLimit::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314636)

<a id="sym-1365663"></a>

## FAnimPhysLinearLimit::FAnimPhysLinearLimit

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 369 · prototype

```
FAnimPhysLinearLimit::FAnimPhysLinearLimit()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314637)

<a id="sym-1365664"></a>

## FAnimPhysLinearLimit::FAnimPhysLinearLimit

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 370 · prototype

```
FAnimPhysLinearLimit::FAnimPhysLinearLimit(FAnimPhysRigidBody * InFirstBody,FAnimPhysRigidBody * InSecondBody,const FVector & InFirstPosition,const FVector & InSecondPosition,const FVector & InNormal=FVector (0.0f,0.0f,1.0f),float InTargetSpeed=0.0f,float InTargetSpeedWithoutBias=0.0f,const FVector2D & InForceRange=FVector2D (-MAX_flt,MAX_flt))
```

[Разбор связанной реализации](symbols-1315.md#sym-1314638)

<a id="sym-1365665"></a>

## FAnimPhysLinearLimit::RemoveBias

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 375 · prototype

```
void FAnimPhysLinearLimit::RemoveBias()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314639)

Комментарий исходника

```
Remove bias added to solve the limit
```

<a id="sym-1365666"></a>

## FAnimPhysLinearLimit::Iter

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 379 · prototype

```
void FAnimPhysLinearLimit::Iter(float DetlaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314640)

Комментарий исходника

```
Solve the limit
```

<a id="sym-1365667"></a>

## FAnimPhysLinearLimit::UpdateCachedData

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 381 · prototype

```
void FAnimPhysLinearLimit::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314641)

<a id="sym-1365668"></a>

## FAnimPhysSpring::ApplyForces

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 417 · prototype

```
void FAnimPhysSpring::ApplyForces(float DeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314667)

Комментарий исходника

```
Applies forces to the bound bodies
```

<a id="sym-1365669"></a>

## FAnimPhys::CalculateVolume

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 447 · prototype

```
float FAnimPhys::CalculateVolume(const TArray<FVector> & InVertices,const TArray<FIntVector> & InTriangles)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314642)

Комментарий исходника

```
Calculates the volume of a shape
 @param InVertices Verts in the shape
 @param InTriangles Triangles represented in InVertices
```

<a id="sym-1365670"></a>

## FAnimPhys::CalculateVolume

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 452 · prototype

```
float FAnimPhys::CalculateVolume(const TArray<FAnimPhysShape> & InShapes)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314643)

Комментарий исходника

```
Calculates the volume of a collection of shapes
 @param InShapes Collection of shapes to use
```

<a id="sym-1365671"></a>

## FAnimPhys::CalculateCenterOfMass

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 458 · prototype

```
FVector FAnimPhys::CalculateCenterOfMass(const TArray<FVector> & InVertices,const TArray<FIntVector> & InTriangles)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314644)

Комментарий исходника

```
Calculates the center of mass of a shape
 @param InVertices Verts in the shape
 @param InTriangles Triangles represented in InVertices
```

<a id="sym-1365672"></a>

## FAnimPhys::CalculateCenterOfMass

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 463 · prototype

```
FVector FAnimPhys::CalculateCenterOfMass(const TArray<FAnimPhysShape> & InShapes)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314645)

Комментарий исходника

```
Calculates the centre of mass of a collection of shapes
 @param InShapes Collection of shapes to use
```

<a id="sym-1365673"></a>

## FAnimPhys::CalculateInertia

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 470 · prototype

```
FMatrix FAnimPhys::CalculateInertia(const TArray<FVector> & InVertices,const TArray<FIntVector> & InTriangles,const FVector & InCenterOfMass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314646)

Комментарий исходника

```
Calculate the inertia tensor of a shape
 @param InVertices Verts in the shape
 @param InTriangles Triangles represented in InVertices
 @param InCenterOfMass Center of mass of the shape
```

<a id="sym-1365674"></a>

## FAnimPhys::CalculateInertia

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 476 · prototype

```
FMatrix FAnimPhys::CalculateInertia(const TArray<FAnimPhysShape> & InShapes,const FVector & InCenterOfMass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314647)

Комментарий исходника

```
Calculate the inertia tensor of a collection of shapes
 @param InShapes Shapes to use
 @param InCenterOfMass Center of mass of the collection
```

<a id="sym-1365675"></a>

## FAnimPhys::ScaleRigidBodyMass

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 482 · prototype

```
void FAnimPhys::ScaleRigidBodyMass(FAnimPhysRigidBody * InOutRigidBody,float Scale)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314648)

Комментарий исходника

```
Scale the mass and inertia properties of a rigid body
 @param InOutRigidBody Body to modify
 @param Scale Scale to use
```

<a id="sym-1365676"></a>

## FAnimPhys::RigidBodyShapeScaleUpdate

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 488 · prototype

```
void FAnimPhys::RigidBodyShapeScaleUpdate(FAnimPhysRigidBody * InOutRigidBody,float Scale)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314649)

Комментарий исходника

```
Update the inertial properties based on a scale change to the underlying shapes of the bodies independent of mass scaling
 @param InOutRigidBody Body to modify
 @param Scale Scale to use
```

<a id="sym-1365677"></a>

## FAnimPhys::ApplyImpulse

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 496 · prototype

```
void FAnimPhys::ApplyImpulse(FAnimPhysRigidBody * InOutRigidBody,const FVector & InWorldOrientedImpactPoint,const FVector & InImpulse)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314652)

Комментарий исходника

```
Apply an impulse to a body
 @param InOutRigidBody Body to apply the impulse to
 @param InWorldOrientedImpactPoint Location of the impulse
 @param InImpulse Impulse to apply
```

<a id="sym-1365678"></a>

## FAnimPhys::PhysicsUpdate

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 508 · prototype

```
void FAnimPhys::PhysicsUpdate(float DeltaTime,TArray<FAnimPhysRigidBody * > & Bodies,TArray<FAnimPhysLinearLimit> & LinearLimits,TArray<FAnimPhysAngularLimit> & AngularLimits,TArray<FAnimPhysSpring> & Springs,const FVector & GravityDirection,const FVector & ExternalForce,const FVector & ExternalLinearAcc,const FVector & ExternalAngularAcc,const FVector & ExternalAngularVelocity,int32 NumPreIterations=8,int32 NumPostIterations=2)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314666)

Комментарий исходника

```
Performs a physics update on the provided state objects
 @param DeltaTime Time for the frame / update
 @param Bodies Bodies to integrate
 @param LinearLimits Linear limits to apply to the bodies
 @param AngularLimits Angular limits to apply to the bodies
 @param Springs Linear/Angular springs to apply to the bodies prior to solving
 @param NumPreIterations Number of times to iterate the limits before performing the integration
 @param NumPostIterations Number of times to iterae the limits after performing the integration
```

<a id="sym-1365679"></a>

## FAnimPhys::ConstrainAlongDirection

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 524 · prototype

```
void FAnimPhys::ConstrainAlongDirection(float DeltaTime,TArray<FAnimPhysLinearLimit> & LimitContainer,FAnimPhysRigidBody * FirstBody,const FVector & FirstPosition,FAnimPhysRigidBody * SecondBody,const FVector & SecondPosition,const FVector & AxisToConstrain,const FVector2D Limits,float MinimumForce=-MAX_flt,float MaximumForce=MAX_flt)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314653)

Комментарий исходника

```
Constrain bodies along a provided axis
 @param LimitContainer Container to add limits to
 @param FirstBody First body in constraint (or nullptr for world)
 @param FirstPosition Local position on first body to apply constraint
 @param SecondBody Second body in constraint
 @param SecondPosition Local position on second body to apply constraint
 @param AxisToConstrain Axis to constrain between bodies
 @param Limits Limit on the provided axis so that Limits.X(min) < Final Position < Limits.Y(max)
 @param MinimumForce Minimum force that can be applied to satisfy the maximum limit (default -MAX_flt)
 @param MaximumForce Maximum force that can be applied to satisfy the minimum limit (default MAX_flt)
```

<a id="sym-1365680"></a>

## FAnimPhys::ConstrainPositionNailed

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 533 · prototype

```
void FAnimPhys::ConstrainPositionNailed(float DeltaTime,TArray<FAnimPhysLinearLimit> & LimitContainer,FAnimPhysRigidBody * FirstBody,const FVector & FirstPosition,FAnimPhysRigidBody * SecondBody,const FVector & SecondPosition)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314654)

Комментарий исходника

```
Constrain bodies together as if fixed or nailed (linear only, bodies can still rotate)
 @param LimitContainer Container to add limits to
 @param FirstBody First body in constraint (or nullptr for world)
 @param FirstPosition Local position on first body to apply constraint
 @param SecondBody Second body in constraint
 @param SecondPosition Local position on second body to apply constraint
```

<a id="sym-1365681"></a>

## FAnimPhys::ConstrainPositionPrismatic

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 545 · prototype

```
void FAnimPhys::ConstrainPositionPrismatic(float DeltaTime,TArray<FAnimPhysLinearLimit> & LimitContainer,FAnimPhysRigidBody * FirstBody,const FVector & FirstPosition,FAnimPhysRigidBody * SecondBody,const FVector & SecondPosition,const FQuat & PrismRotation,const FVector & LimitsMin,const FVector & LimitsMax)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314655)

Комментарий исходника

```
Constrain bodies together with linear limits forming a box or prism around the constraint
 @param LimitContainer Container to add limits to
 @param FirstBody First body in the constraint (or nullptr for world)
 @param FirstPosition Local position on first body to apply constraint
 @param SecondBody Second body in the constraint
 @param SecondPosition Local position on the second body to apply constraint
 @param PrismRotation Rotation to apply to the prism axes, only necessary when constraining to world, otherwise the rotation of the first body is used
 @param LimitsMin Minimum limits along axes
 @param LimitsMax Maximum limits along axes
```

<a id="sym-1365682"></a>

## FAnimPhys::ConstrainAngularRange

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 558 · prototype

```
void FAnimPhys::ConstrainAngularRange(float DeltaTime,TArray<FAnimPhysAngularLimit> & LimitContainer,FAnimPhysRigidBody * FirstBody,FAnimPhysRigidBody * SecondBody,const FQuat & JointFrame,AnimPhysTwistAxis TwistAxis,const FVector & JointLimitMin,const FVector & JointLimitMax,float InJointBias)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314657)

Комментарий исходника

```
Constraint two bodies together with angular limits, limiting the relative rotation between them.
 Note that this allows TWO axes to rotate, the twist axis will always be locked
 @param LimitContainer Container to add limits to
 @param FirstBody First body in the constraint (or nullptr for world)
 @param SecondBody Second body in constraint
 @param JointFrame Frame/Rotation of the joint
 @param TwistAxis The axis to regard as the twist axis
 @param JointLimitMin Minimum limits along each axis (twist axis ignored)
 @param JointLimitMax Maximum limits along each axis (twist axis ignored)
 @param InJointBias Bias towards second body's forces (1.0f = 100%)
```

<a id="sym-1365683"></a>

## FAnimPhys::ConstrainConeAngle

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 569 · prototype

```
void FAnimPhys::ConstrainConeAngle(float DeltaTime,TArray<FAnimPhysAngularLimit> & LimitContainer,FAnimPhysRigidBody * FirstBody,const FVector & Normal0,FAnimPhysRigidBody * SecondBody,const FVector & Normal1,float LimitAngle,float InJointBias)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314658)

Комментарий исходника

```
Constraints the rotation between two bodies into a cone
 @param LimitContainer Container to add limits to
 @param FirstBody First body in the constraint (or nullptr for world)
 @param Normal0 Normal for the first side of the constraint
 @param SecondBody Second body in the constraint
 @param Normal1 Normal for the second side of the constraint
 @param LimitAngle Angle to limit the cone to
 @param InJointBias Bias towards second body's forces (1.0f = 100%)
```

<a id="sym-1365684"></a>

## FAnimPhys::ConstrainPlanar

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 576 · prototype

```
void FAnimPhys::ConstrainPlanar(float DeltaTime,TArray<FAnimPhysLinearLimit> & LimitContainer,FAnimPhysRigidBody * Body,const FTransform & PlaneTransform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314659)

Комментарий исходника

```
Constrains the position of a body to one side of a plane placed at PlaneTransform (plane normal is Z axis)
 @param LimitContainer Container to add limits to
 @param Body The body to constrain to the plane
 @param PlaneTransform Transform of the plane, with the normal facing along the Z axis of the orientation
```

<a id="sym-1365685"></a>

## FAnimPhys::ConstrainSphericalInner

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 579 · prototype

```
void FAnimPhys::ConstrainSphericalInner(float DeltaTime,TArray<FAnimPhysLinearLimit> & LimitContainer,FAnimPhysRigidBody * Body,const FTransform & SphereTransform,float SphereRadius)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314660)

Комментарий исходника

```
Constrains the position of a body within the requested sphere
```

<a id="sym-1365686"></a>

## FAnimPhys::ConstrainSphericalOuter

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 582 · prototype

```
void FAnimPhys::ConstrainSphericalOuter(float DeltaTime,TArray<FAnimPhysLinearLimit> & LimitContainer,FAnimPhysRigidBody * Body,const FTransform & SphereTransform,float SphereRadius)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314661)

Комментарий исходника

```
Constrains the position of a body outside of the requested sphere
```

<a id="sym-1365687"></a>

## FAnimPhys::CreateSpring

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 586 · prototype

```
void FAnimPhys::CreateSpring(TArray<FAnimPhysSpring> & SpringContainer,FAnimPhysRigidBody * Body0,FVector Position0,FAnimPhysRigidBody * Body1,FVector Position1)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314662)

Комментарий исходника

```

Spring creation methods
```

<a id="sym-1365688"></a>

## FAnimPhys::DiffQ

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 595 · prototype

```
FQuat FAnimPhys::DiffQ(const FQuat & InOrientation,const FMatrix & InInverseTensor,const FVector & InAngularMomentum)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314650)

Комментарий исходника

```
Calculate differentiated orientation quaternion
 @param InOrientation Orientation of the body
 @param InInverseTensor Inverse inertia tensor for the body
 @param InAngularMomentum Current angular momentum of the body
```

<a id="sym-1365689"></a>

## FAnimPhys::UpdateOrientRK

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 603 · prototype

```
FQuat FAnimPhys::UpdateOrientRK(const FQuat & InOrient,const FMatrix & InInverseTensor,const FVector & InAngularMomentum,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314651)

Комментарий исходника

```
Perform an RK update of the provided orientation
 @param InOrient Orientation to update
 @param InInverseTensor Inverse inertia tensor of the body
 @param InAngularMomentum Angular momentum of the body
 @param InDeltaTime Delta time to process the update over
```

<a id="sym-1365690"></a>

## FAnimPhys::InitializeBodyVelocity

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 608 · prototype

```
void FAnimPhys::InitializeBodyVelocity(float DeltaTime,FAnimPhysRigidBody * InBody,const FVector & GravityDirection)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314663)

Комментарий исходника

```
Initialize the velocity for a given body
 @param InBody Body to initialize
```

<a id="sym-1365691"></a>

## FAnimPhys::CalculateNextPose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 613 · prototype

```
void FAnimPhys::CalculateNextPose(float DeltaTime,FAnimPhysRigidBody * InBody)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314664)

Комментарий исходника

```
Using calculated linear and angular momentum, integrate the position and orientation of a body
 @param InBody Body to integrate
```

<a id="sym-1365692"></a>

## FAnimPhys::UpdatePose

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 618 · prototype

```
void FAnimPhys::UpdatePose(FAnimPhysRigidBody * InBody)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314665)

Комментарий исходника

```
Update previous and current pose state
 @param InBody Body to update
```

<a id="sym-1365693"></a>

## FAnimPhys::ConstrainAngularRangeInternal

Source/Runtime/Engine/Public/Animation/AnimPhysicsSolver.h, строка 630 · prototype

```
void FAnimPhys::ConstrainAngularRangeInternal(float DeltaTime,TArray<FAnimPhysAngularLimit> & LimitContainer,FAnimPhysRigidBody * FirstBody,const FQuat & JointFrame0,FAnimPhysRigidBody * SecondBody,const FQuat & JointFrame1,AnimPhysTwistAxis TwistAxis,const FVector & InJointLimitMin,const FVector & InJointLimitMax,float InJointBias)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314656)

Комментарий исходника

```
Internal version of constrain angular. ConstrainAngularRange can work out some of these params so wraps this
 @param LimitContainer Container to add limits to
 @param FirstBody First body in the constraint (or nullptr for world)
 @param JointFrame0 Frame/Rotation of the first side of the joint
 @param SecondBody Second body in the constraint
 @param JointFrame1 Frame/Rotation of the second side of the joint
 @param TwistAxis Axis to consider as the twist axis
 @param InJointLimitMin Minimum limits for the joint (twist axis ignored, always locked)
 @param InJointLimitMax Maximum limits for the joint (twist axis ignored, always locked)
```

<a id="sym-1365694"></a>

## UE::Anim::IPoseSearchProvider::~IPoseSearchProvider

Source/Runtime/Engine/Public/Animation/AnimPoseSearchProvider.h, строка 21 · prototype

```
UE::Anim::IPoseSearchProvider::~IPoseSearchProvider()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365695"></a>

## UE::Anim::IPoseSearchProvider::GetModularFeatureName

Source/Runtime/Engine/Public/Animation/AnimPoseSearchProvider.h, строка 23 · prototype

```
UE_API FName UE::Anim::IPoseSearchProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314668)

<a id="sym-1365696"></a>

## UE::Anim::IPoseSearchProvider::IsAvailable

Source/Runtime/Engine/Public/Animation/AnimPoseSearchProvider.h, строка 24 · prototype

```
UE_API bool UE::Anim::IPoseSearchProvider::IsAvailable()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314670)

<a id="sym-1365697"></a>

## UE::Anim::IPoseSearchProvider::Get

Source/Runtime/Engine/Public/Animation/AnimPoseSearchProvider.h, строка 25 · prototype

```
UE_API IPoseSearchProvider * UE::Anim::IPoseSearchProvider::Get()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314669)

<a id="sym-1365698"></a>

## UE::Anim::IPoseSearchProvider::Search

Source/Runtime/Engine/Public/Animation/AnimPoseSearchProvider.h, строка 64 · prototype

```
FSearchResult UE::Anim::IPoseSearchProvider::Search(const FAnimationBaseContext & GraphContext,TArrayView<const UObject * > AssetsToSearch,const FSearchPlayingAsset & PlayingAsset,const FSearchFutureAsset & FutureAsset) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365699"></a>

## UE::Anim::RetargetHelpers::CheckRetargetSourceAssetData

Source/Runtime/Engine/Public/Animation/AnimRetargetHelpers.h, строка 23 · prototype

```
ERetargetSourceAssetStatus UE::Anim::RetargetHelpers::CheckRetargetSourceAssetData(const UAnimSequence * InAsset)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314675)

Комментарий исходника

```
Warning, calling this on PostLoad generates asset dependenciy check failures
```

<a id="sym-1365700"></a>

## UE::Anim::RetargetHelpers::CheckRetargetSourceAssetData

Source/Runtime/Engine/Public/Animation/AnimRetargetHelpers.h, строка 26 · prototype

```
ERetargetSourceAssetStatus UE::Anim::RetargetHelpers::CheckRetargetSourceAssetData(const UPoseAsset * InAsset)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314676)

Комментарий исходника

```
Warning, calling this on PostLoad generates asset dependenciy check failures
```

<a id="sym-1365701"></a>

## UE::Anim::IAnimRootMotionProvider::~IAnimRootMotionProvider

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 25 · prototype

```
UE::Anim::IAnimRootMotionProvider::~IAnimRootMotionProvider()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365702"></a>

## UE::Anim::IAnimRootMotionProvider::IsAvailable

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 27 · prototype

```
bool UE::Anim::IAnimRootMotionProvider::IsAvailable()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314678)

<a id="sym-1365703"></a>

## UE::Anim::IAnimRootMotionProvider::Get

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 28 · prototype

```
const IAnimRootMotionProvider * UE::Anim::IAnimRootMotionProvider::Get()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314677)

<a id="sym-1365704"></a>

## UE::Anim::IAnimRootMotionProvider::SampleRootMotion

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 31 · prototype

```
void UE::Anim::IAnimRootMotionProvider::SampleRootMotion(const FDeltaTimeRecord & SampleRange,const UAnimSequence & Sequence,bool bLoopingSequence,FStackAttributeContainer & OutAttributes) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365705"></a>

## UE::Anim::IAnimRootMotionProvider::SetRootMotion

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 34 · function

```
bool UE::Anim::IAnimRootMotionProvider::SetRootMotion(const FTransform & RootMotionDelta,FStackAttributeContainer & OutAttributes) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1365706"></a>

## UE::Anim::IAnimRootMotionProvider::OverrideRootMotion

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 37 · prototype

```
bool UE::Anim::IAnimRootMotionProvider::OverrideRootMotion(const FTransform & RootMotionDelta,FStackAttributeContainer & OutAttributes) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365707"></a>

## UE::Anim::IAnimRootMotionProvider::ExtractRootMotion

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 40 · prototype

```
bool UE::Anim::IAnimRootMotionProvider::ExtractRootMotion(const FStackAttributeContainer & Attributes,FTransform & OutRootMotionDelta) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365708"></a>

## UE::Anim::IAnimRootMotionProvider::HasRootMotion

Source/Runtime/Engine/Public/Animation/AnimRootMotionProvider.h, строка 43 · prototype

```
bool UE::Anim::IAnimRootMotionProvider::HasRootMotion(const FStackAttributeContainer & Attributes) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365709"></a>

## FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 16 · function

```
FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext(float SequenceLength_,EAnimInterpolationType Interpolation_,const FName & AnimName_,const ICompressedAnimData & CompressedAnimData_)
```

AST · строки 16–23

```
17 Инициализирует — : PRAGMA_DISABLE_DEPRECATION_WARNINGS SequenceLength(SequenceLength_), PRAGMA_ENABLE_DEPRECATION_WARNINGS Interpolation(Interpolation_), AnimName(AnimName_), CompressedAnimData(CompressedAnimData_)
22 Пустое тело функции.
```

<a id="sym-1365710"></a>

## FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 26 · function

```
FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext(float SequenceLength_,EAnimInterpolationType Interpolation_,const FName & AnimName_,const ICompressedAnimData & CompressedAnimData_,const TArray<FTransform> & RefPoses_,const TArray<FTrackToSkeletonMap> & TrackToSkeletonMap_)
```

AST · строки 26–35

```
28 Инициализирует — : PRAGMA_DISABLE_DEPRECATION_WARNINGS SequenceLength(SequenceLength_), PRAGMA_ENABLE_DEPRECATION_WARNINGS Interpolation(Interpolation_), AnimName(AnimName_), CompressedAnimData(CompressedAnimData_), RefPoses(RefPoses_.GetData(), RefPoses_.Num()), TrackToSkeletonMap(TrackToSkeletonMap_.GetData(), TrackToSkeletonMap_.Num())
34 Пустое тело функции.
```

<a id="sym-1365711"></a>

## FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 38 · function

```
FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext(const FFrameRate & InSamplingRate,const int32 InNumberOfFrames,EAnimInterpolationType Interpolation_,const FName & AnimName_,const ICompressedAnimData & CompressedAnimData_,const TArray<FTransform> & RefPoses_,const TArray<FTrackToSkeletonMap> & TrackToSkeletonMap_,const USkeleton * InSourceSkeleton,bool bIsBakedAdditive)
```

AST · строки 38–50

```
39 Инициализирует — : PRAGMA_DISABLE_DEPRECATION_WARNINGS SequenceLength(static_cast<float>(InSamplingRate.AsSeconds(InNumberOfFrames))), PRAGMA_ENABLE_DEPRECATION_WARNINGS Interpolation(Interpolation_), AnimName(AnimName_), CompressedAnimData(CompressedAnimData_), RefPoses(RefPoses_.GetData(), RefPoses_.Num()), TrackToSkeletonMap(TrackToSkeletonMap_.GetData(), TrackToSkeletonMap_.Num()), SamplingRate(InSamplingRate), SamplingTime(0), NumberOfFrames(InNumberOfFrames), SourceSkeleton(InSourceSkeleton), bAdditiveAnimation(bIsBakedAdditive)
50 Пустое тело функции.
```

<a id="sym-1365712"></a>

## FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 52 · function

```
FAnimSequenceDecompressionContext::FAnimSequenceDecompressionContext(const FFrameRate & InSamplingRate,const int32 InNumberOfFrames,EAnimInterpolationType InInterpolation,const FName & InAnimName,const ICompressedAnimData & InCompressedAnimData,const TArray<FTransform> & InRefPoses,const TArray<FTrackToSkeletonMap> & InTrackToSkeletonMap,const USkeleton * InSourceSkeleton,bool bIsBakedAdditive,EAdditiveAnimationType InAdditiveType)
```

AST · строки 52–75

```
63 Инициализирует — : PRAGMA_DISABLE_DEPRECATION_WARNINGS SequenceLength(static_cast<float>(InSamplingRate.AsSeconds(InNumberOfFrames))), PRAGMA_ENABLE_DEPRECATION_WARNINGS Interpolation(InInterpolation), AnimName(InAnimName), CompressedAnimData(InCompressedAnimData), RefPoses(InRefPoses.GetData(), InRefPoses.Num()), TrackToSkeletonMap(InTrackToSkeletonMap.GetData(), InTrackToSkeletonMap.Num()), SamplingRate(InSamplingRate), SamplingTime(0), NumberOfFrames(InNumberOfFrames), SourceSkeleton(InSourceSkeleton), AdditiveType(InAdditiveType), bAdditiveAnimation(bIsBakedAdditive)
75 Пустое тело функции.
```

<a id="sym-1365713"></a>

## FAnimSequenceDecompressionContext::GetPlayableLength

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 92 · function

```
double FAnimSequenceDecompressionContext::GetPlayableLength() const
```

Возвращает результат SamplingRate.AsSeconds с аргументами NumberOfFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает SamplingRate.AsSeconds(NumberOfFrames)
```

<a id="sym-1365714"></a>

## FAnimSequenceDecompressionContext::GetEvaluationTime

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 96 · function

```
double FAnimSequenceDecompressionContext::GetEvaluationTime() const
```

Возвращает результат SamplingRate.AsSeconds с аргументами SamplingTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SamplingRate.AsSeconds(SamplingTime)
```

<a id="sym-1365715"></a>

## FAnimSequenceDecompressionContext::GetRelativePosition

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 100 · function

```
double FAnimSequenceDecompressionContext::GetRelativePosition() const
```

AST · строки 100–103

```
102 Возвращает FMath::Min(SamplingTime.AsDecimal() / static_cast<double>(NumberOfFrames), 1.0)
```

<a id="sym-1365716"></a>

## FAnimSequenceDecompressionContext::GetInterpolatedEvaluationTime

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 105 · function

```
double FAnimSequenceDecompressionContext::GetInterpolatedEvaluationTime() const
```

AST · строки 105–109

```
107 Объявляет — const FFrameTime InterpolationTime = Interpolation == EAnimInterpolationType::Step ? SamplingTime.FloorToFrame() : SamplingTime;
108 Возвращает SamplingRate.AsSeconds(InterpolationTime)
```

<a id="sym-1365717"></a>

## FAnimSequenceDecompressionContext::Seek

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 112 · function

```
void FAnimSequenceDecompressionContext::Seek(float SampleAtTime)
```

AST · строки 112–115

```
114 Вызывает Seek(static_cast<double>(SampleAtTime))
```

<a id="sym-1365718"></a>

## FAnimSequenceDecompressionContext::Seek

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 117 · function

```
void FAnimSequenceDecompressionContext::Seek(double SampleAtTime)
```

AST · строки 117–125

```
119 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Time = static_cast<float>(SampleAtTime);
121 Записывает в RelativePos значение SequenceLength != 0.f ? static_cast<float>(SampleAtTime) / SequenceLength : 0.f
122 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SamplingTime = SamplingRate.AsFrameTime(SampleAtTime);
```

<a id="sym-1365719"></a>

## FAnimSequenceDecompressionContext::GetSourceSkeleton

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 127 · function

```
const USkeleton * FAnimSequenceDecompressionContext::GetSourceSkeleton() const
```

AST · строки 127–127

```
127 Возвращает SourceSkeleton
```

<a id="sym-1365720"></a>

## FAnimSequenceDecompressionContext::IsAdditiveAnimation

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 128 · function

```
bool FAnimSequenceDecompressionContext::IsAdditiveAnimation() const
```

AST · строки 128–128

```
128 Возвращает bAdditiveAnimation
```

<a id="sym-1365721"></a>

## FAnimSequenceDecompressionContext::GetAdditiveType

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 129 · function

```
EAdditiveAnimationType FAnimSequenceDecompressionContext::GetAdditiveType() const
```

AST · строки 129–129

```
129 Возвращает AdditiveType
```

<a id="sym-1365722"></a>

## FAnimSequenceDecompressionContext::GetRefLocalPoses

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 131 · function

```
const TArrayView<const FTransform> & FAnimSequenceDecompressionContext::GetRefLocalPoses() const
```

Границы Ctags · строки 131–134

```
133 Возвращает RefPoses
```

<a id="sym-1365723"></a>

## FAnimSequenceDecompressionContext::GetTrackToSkeletonMap

Source/Runtime/Engine/Public/Animation/AnimSequenceDecompressionContext.h, строка 136 · function

```
const TArrayView<const FTrackToSkeletonMap> & FAnimSequenceDecompressionContext::GetTrackToSkeletonMap() const
```

Границы Ctags · строки 136–139

```
138 Возвращает TrackToSkeletonMap
```

<a id="sym-1365724"></a>

## FAnimNode_SingleNode::Evaluate_AnyThread

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 34 · prototype

```
void FAnimNode_SingleNode::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315236)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1365725"></a>

## FAnimNode_SingleNode::Update_AnyThread

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 35 · prototype

```
void FAnimNode_SingleNode::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315237)

<a id="sym-1365726"></a>

## FAnimSingleNodeInstanceProxy::FAnimSingleNodeInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 52 · function

```
FAnimSingleNodeInstanceProxy::FAnimSingleNodeInstanceProxy()
```

AST · строки 52–59

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Записывает в bCanProcessAdditiveAnimations значение false
56   Записывает в bIgnoreRootLock значение false
57   Записывает в bIgnoreRootMotion значение false
```

<a id="sym-1365727"></a>

## FAnimSingleNodeInstanceProxy::FAnimSingleNodeInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 61 · function

```
FAnimSingleNodeInstanceProxy::FAnimSingleNodeInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 61–83

```
62 Инициализирует — : FAnimInstanceProxy(InAnimInstance) , CurrentAsset(nullptr) , MirrorDataTable(nullptr) , BlendSpacePosition(0.0f, 0.0f, 0.0f) , CurrentTime(0.0f) , DeltaTimeRecord() #if WITH_EDITORONLY_DATA , PreviewPoseCurrentTime(0.0f) #endif , PlayRate(1.f) , bLooping(true) , bPlaying(true) , bReverse(false)
76 Записывает в SingleNode.Proxy значение this
78 Ветка препроцессора — #if WITH_EDITOR
79   Записывает в bCanProcessAdditiveAnimations значение false
80   Записывает в bIgnoreRootLock значение false
81   Записывает в bIgnoreRootMotion значение false
```

<a id="sym-1365728"></a>

## FAnimSingleNodeInstanceProxy::~FAnimSingleNodeInstanceProxy

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 85 · prototype

```
FAnimSingleNodeInstanceProxy::~FAnimSingleNodeInstanceProxy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315215)

<a id="sym-1365729"></a>

## FAnimSingleNodeInstanceProxy::Initialize

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 87 · prototype

```
void FAnimSingleNodeInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315216)

<a id="sym-1365730"></a>

## FAnimSingleNodeInstanceProxy::Evaluate

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 88 · prototype

```
bool FAnimSingleNodeInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315217)

<a id="sym-1365731"></a>

## FAnimSingleNodeInstanceProxy::UpdateAnimationNode

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 89 · prototype

```
void FAnimSingleNodeInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315221)

<a id="sym-1365732"></a>

## FAnimSingleNodeInstanceProxy::PostUpdate

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 90 · prototype

```
void FAnimSingleNodeInstanceProxy::PostUpdate(UAnimInstance * InAnimInstance) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315222)

<a id="sym-1365733"></a>

## FAnimSingleNodeInstanceProxy::PreUpdate

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 91 · prototype

```
void FAnimSingleNodeInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315223)

<a id="sym-1365734"></a>

## FAnimSingleNodeInstanceProxy::InitializeObjects

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 92 · prototype

```
void FAnimSingleNodeInstanceProxy::InitializeObjects(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315224)

<a id="sym-1365735"></a>

## FAnimSingleNodeInstanceProxy::ClearObjects

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 93 · prototype

```
void FAnimSingleNodeInstanceProxy::ClearObjects()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315225)

<a id="sym-1365736"></a>

## FAnimSingleNodeInstanceProxy::SetPlaying

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 95 · function

```
void FAnimSingleNodeInstanceProxy::SetPlaying(bool bIsPlaying)
```

Выполняет присваивание bPlaying из bIsPlaying. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bPlaying значение bIsPlaying
```

<a id="sym-1365737"></a>

## FAnimSingleNodeInstanceProxy::IsPlaying

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 100 · function

```
bool FAnimSingleNodeInstanceProxy::IsPlaying() const
```

AST · строки 100–103

```
102 Возвращает bPlaying
```

<a id="sym-1365738"></a>

## FAnimSingleNodeInstanceProxy::IsReverse

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 105 · function

```
bool FAnimSingleNodeInstanceProxy::IsReverse() const
```

AST · строки 105–108

```
107 Возвращает bReverse
```

<a id="sym-1365739"></a>

## FAnimSingleNodeInstanceProxy::SetLooping

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 110 · function

```
void FAnimSingleNodeInstanceProxy::SetLooping(bool bIsLooping)
```

Выполняет присваивание bLooping из bIsLooping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в bLooping значение bIsLooping
```

<a id="sym-1365740"></a>

## FAnimSingleNodeInstanceProxy::IsLooping

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 115 · function

```
bool FAnimSingleNodeInstanceProxy::IsLooping() const
```

AST · строки 115–118

```
117 Возвращает bLooping
```

<a id="sym-1365741"></a>

## FAnimSingleNodeInstanceProxy::ResetWeightInfo

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 120 · function

```
void FAnimSingleNodeInstanceProxy::ResetWeightInfo()
```

Передаёт управление WeightInfo.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает WeightInfo.Reset()
```

<a id="sym-1365742"></a>

## FAnimSingleNodeInstanceProxy::SetAnimationAsset

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 125 · prototype

```
void FAnimSingleNodeInstanceProxy::SetAnimationAsset(UAnimationAsset * NewAsset,USkeletalMeshComponent * MeshComponent,bool bIsLooping,float InPlayRate)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315230)

<a id="sym-1365743"></a>

## FAnimSingleNodeInstanceProxy::UpdateBlendspaceSamples

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 127 · prototype

```
void FAnimSingleNodeInstanceProxy::UpdateBlendspaceSamples(FVector InBlendInput)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315231)

<a id="sym-1365744"></a>

## FAnimSingleNodeInstanceProxy::SetCurrentTime

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 129 · function

```
void FAnimSingleNodeInstanceProxy::SetCurrentTime(float InCurrentTime)
```

AST · строки 129–138

```
131 Если (InCurrentTime != CurrentTime)
135   Вызывает MarkerTickRecord.Reset()
137 Записывает в CurrentTime значение InCurrentTime
```

<a id="sym-1365745"></a>

## FAnimSingleNodeInstanceProxy::GetCurrentTime

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 140 · function

```
float FAnimSingleNodeInstanceProxy::GetCurrentTime() const
```

AST · строки 140–143

```
142 Возвращает CurrentTime
```

<a id="sym-1365746"></a>

## FAnimSingleNodeInstanceProxy::GetPlayRate

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 145 · function

```
float FAnimSingleNodeInstanceProxy::GetPlayRate() const
```

AST · строки 145–148

```
147 Возвращает PlayRate
```

<a id="sym-1365747"></a>

## FAnimSingleNodeInstanceProxy::SetPlayRate

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 150 · function

```
void FAnimSingleNodeInstanceProxy::SetPlayRate(float InPlayRate)
```

Выполняет присваивание PlayRate из InPlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в PlayRate значение InPlayRate
```

<a id="sym-1365748"></a>

## FAnimSingleNodeInstanceProxy::GetFilterLastOutput

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 155 · function

```
FVector FAnimSingleNodeInstanceProxy::GetFilterLastOutput()
```

Возвращает результат BlendFilter.GetFilterLastOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает BlendFilter.GetFilterLastOutput()
```

<a id="sym-1365749"></a>

## FAnimSingleNodeInstanceProxy::SetReverse

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 160 · prototype

```
void FAnimSingleNodeInstanceProxy::SetReverse(bool bInReverse)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315232)

<a id="sym-1365750"></a>

## FAnimSingleNodeInstanceProxy::SetBlendSpacePosition

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 163 · prototype

```
void FAnimSingleNodeInstanceProxy::SetBlendSpacePosition(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315233)

Комментарий исходника

```
Sets the target blend space position
```

<a id="sym-1365751"></a>

## FAnimSingleNodeInstanceProxy::GetBlendSpaceState

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 168 · prototype

```
void FAnimSingleNodeInstanceProxy::GetBlendSpaceState(FVector & OutPosition,FVector & OutFilteredPosition) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315234)

Комментарий исходника

```
Returns the current target/requested blend space position, and the filtered (smoothed) position.
```

<a id="sym-1365752"></a>

## FAnimSingleNodeInstanceProxy::GetBlendSpaceLength

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 174 · prototype

```
float FAnimSingleNodeInstanceProxy::GetBlendSpaceLength() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315235)

Комментарий исходника

```
Returns the length (seconds), not including any rate multipliers, calculated by 
weighting the currently active samples
```

<a id="sym-1365753"></a>

## FAnimSingleNodeInstanceProxy::CanProcessAdditiveAnimations

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 177 · function

```
bool FAnimSingleNodeInstanceProxy::CanProcessAdditiveAnimations() const
```

AST · строки 177–180

```
179 Возвращает bCanProcessAdditiveAnimations
```

<a id="sym-1365754"></a>

## FAnimSingleNodeInstanceProxy::SetMirrorDataTable

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 183 · prototype

```
void FAnimSingleNodeInstanceProxy::SetMirrorDataTable(const UMirrorDataTable * InMirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315218)

<a id="sym-1365755"></a>

## FAnimSingleNodeInstanceProxy::GetMirrorDataTable

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 185 · prototype

```
const UMirrorDataTable * FAnimSingleNodeInstanceProxy::GetMirrorDataTable()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315219)

<a id="sym-1365756"></a>

## FAnimSingleNodeInstanceProxy::PropagatePreviewCurve

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 188 · prototype

```
void FAnimSingleNodeInstanceProxy::PropagatePreviewCurve(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315220)

<a id="sym-1365757"></a>

## FAnimSingleNodeInstanceProxy::SetPreviewCurveOverride

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 191 · prototype

```
void FAnimSingleNodeInstanceProxy::SetPreviewCurveOverride(const FName & PoseName,float Value,bool bRemoveIfZero)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315226)

<a id="sym-1365758"></a>

## FAnimSingleNodeInstanceProxy::UpdateMontageWeightForSlot

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 194 · prototype

```
void FAnimSingleNodeInstanceProxy::UpdateMontageWeightForSlot(const FName CurrentSlotNodeName,float InGlobalNodeWeight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315227)

Комментарий исходника

```
Update internal weight structures for supplied slot name
```

<a id="sym-1365759"></a>

## FAnimSingleNodeInstanceProxy::SetMontagePreviewSlot

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 197 · prototype

```
void FAnimSingleNodeInstanceProxy::SetMontagePreviewSlot(FName PreviewSlot)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315228)

Комментарий исходника

```
Set the montage slot to preview
```

<a id="sym-1365760"></a>

## FAnimSingleNodeInstanceProxy::InternalBlendSpaceEvaluatePose

Source/Runtime/Engine/Public/Animation/AnimSingleNodeInstanceProxy.h, строка 200 · prototype

```
void FAnimSingleNodeInstanceProxy::InternalBlendSpaceEvaluatePose(class UBlendSpace * BlendSpace,TArray<FBlendSampleData> & BlendSampleDataCache,FPoseContext & OutContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315229)

<a id="sym-1365761"></a>

## FAnimSubsystemContext::FAnimSubsystemContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 15 · function

```
FAnimSubsystemContext::FAnimSubsystemContext(const FAnimSubsystem & InSubsystem,const UScriptStruct * InSubsystemStruct)
```

AST · строки 15–18

```
16 Инициализирует — : Subsystem(InSubsystem) , SubsystemStruct(InSubsystemStruct)
18 Пустое тело функции.
```

<a id="sym-1365762"></a>

## FAnimSubsystemInstanceContext::FAnimSubsystemInstanceContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 26 · function

```
FAnimSubsystemInstanceContext::FAnimSubsystemInstanceContext(const FAnimSubsystem & InSubsystem,const UScriptStruct * InSubsystemStruct,FAnimSubsystemInstance & InSubsystemInstance,const UScriptStruct * InSubsystemInstanceStruct)
```

AST · строки 26–31

```
27 Инициализирует — : Subsystem(InSubsystem) , SubsystemStruct(InSubsystemStruct) , SubsystemInstance(InSubsystemInstance) , SubsystemInstanceStruct(InSubsystemInstanceStruct)
31 Пустое тело функции.
```

<a id="sym-1365763"></a>

## FAnimSubsystemUpdateContext::FAnimSubsystemUpdateContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 41 · function

```
FAnimSubsystemUpdateContext::FAnimSubsystemUpdateContext(const FAnimSubsystemInstanceContext & InContext,UAnimInstance * InAnimInstance,float InDeltaTime)
```

AST · строки 41–45

```
42 Инициализирует — : InnerContext(InContext) , AnimInstance(InAnimInstance) , DeltaTime(InDeltaTime)
45 Пустое тело функции.
```

<a id="sym-1365764"></a>

## FAnimSubsystemParallelUpdateContext::FAnimSubsystemParallelUpdateContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 54 · function

```
FAnimSubsystemParallelUpdateContext::FAnimSubsystemParallelUpdateContext(const FAnimSubsystemInstanceContext & InContext,FAnimInstanceProxy & InProxy,float InDeltaTime)
```

AST · строки 54–58

```
55 Инициализирует — : InnerContext(InContext) , Proxy(InProxy) , DeltaTime(InDeltaTime)
58 Пустое тело функции.
```

<a id="sym-1365765"></a>

## FAnimSubsystemPostLoadContext::FAnimSubsystemPostLoadContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 67 · function

```
FAnimSubsystemPostLoadContext::FAnimSubsystemPostLoadContext(const FAnimSubsystemContext & InContext,IAnimClassInterface & InAnimClassInterface)
```

AST · строки 67–70

```
68 Инициализирует — : InnerContext(InContext) , AnimClassInterface(InAnimClassInterface)
70 Пустое тело функции.
```

<a id="sym-1365766"></a>

## FAnimSubsystemPostLoadDefaultsContext::FAnimSubsystemPostLoadDefaultsContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 78 · function

```
FAnimSubsystemPostLoadDefaultsContext::FAnimSubsystemPostLoadDefaultsContext(const FAnimSubsystemInstanceContext & InContext,UObject * InDefaultAnimInstance)
```

AST · строки 78–81

```
79 Инициализирует — : InnerContext(InContext) , DefaultAnimInstance(InDefaultAnimInstance)
81 Пустое тело функции.
```

<a id="sym-1365767"></a>

## FAnimSubsystemLinkContext::FAnimSubsystemLinkContext

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 89 · function

```
FAnimSubsystemLinkContext::FAnimSubsystemLinkContext(const FAnimSubsystemContext & InContext,IAnimClassInterface & InAnimClassInterface)
```

AST · строки 89–92

```
90 Инициализирует — : InnerContext(InContext) , AnimClassInterface(InAnimClassInterface)
92 Пустое тело функции.
```

<a id="sym-1365768"></a>

## FAnimSubsystem::~FAnimSubsystem

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 105 · prototype

```
FAnimSubsystem::~FAnimSubsystem()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365769"></a>

## FAnimSubsystem::OnPreUpdate_GameThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 108 · function

```
void FAnimSubsystem::OnPreUpdate_GameThread(FAnimSubsystemUpdateContext & InContext) const
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1365770"></a>

## FAnimSubsystem::OnPostUpdate_GameThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 111 · function

```
void FAnimSubsystem::OnPostUpdate_GameThread(FAnimSubsystemUpdateContext & InContext) const
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1365771"></a>

## FAnimSubsystem::OnPreUpdate_WorkerThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 114 · function

```
void FAnimSubsystem::OnPreUpdate_WorkerThread(FAnimSubsystemParallelUpdateContext & InContext) const
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1365772"></a>

## FAnimSubsystem::OnPostUpdate_WorkerThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 117 · function

```
void FAnimSubsystem::OnPostUpdate_WorkerThread(FAnimSubsystemParallelUpdateContext & InContext) const
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1365773"></a>

## FAnimSubsystem::OnPostLoadDefaults

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 120 · function

```
void FAnimSubsystem::OnPostLoadDefaults(FAnimSubsystemPostLoadDefaultsContext & InContext)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1365774"></a>

## FAnimSubsystem::OnPostLoad

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 123 · function

```
void FAnimSubsystem::OnPostLoad(FAnimSubsystemPostLoadContext & InContext)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1365775"></a>

## FAnimSubsystem::OnLink

Source/Runtime/Engine/Public/Animation/AnimSubsystem.h, строка 127 · function

```
void FAnimSubsystem::OnLink(FAnimSubsystemLinkContext & InContext)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1365776"></a>

## FAnimSubsystemInstance::~FAnimSubsystemInstance

Source/Runtime/Engine/Public/Animation/AnimSubsystemInstance.h, строка 13 · prototype

```
FAnimSubsystemInstance::~FAnimSubsystemInstance()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365777"></a>

## FAnimSubsystemInstance::Initialize_WorkerThread

Source/Runtime/Engine/Public/Animation/AnimSubsystemInstance.h, строка 16 · function

```
void FAnimSubsystemInstance::Initialize_WorkerThread()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1365778"></a>

## FAnimSubsystem_Base::FAnimSubsystem_Base

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Base.h, строка 19 · prototype

```
FAnimSubsystem_Base::FAnimSubsystem_Base()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365779"></a>

## FAnimSubsystem_Base::FAnimSubsystem_Base

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Base.h, строка 20 · prototype

```
FAnimSubsystem_Base::FAnimSubsystem_Base(const FAnimSubsystem_Base & Other)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315269)

<a id="sym-1365780"></a>

## FAnimSubsystem_Base::operator =

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Base.h, строка 21 · prototype

```
FAnimSubsystem_Base & FAnimSubsystem_Base::operator =(const FAnimSubsystem_Base & Other)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315270)

<a id="sym-1365781"></a>

## FAnimSubsystem_Base::OnPostLoadDefaults

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Base.h, строка 24 · prototype

```
void FAnimSubsystem_Base::OnPostLoadDefaults(FAnimSubsystemPostLoadDefaultsContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315267)

Комментарий исходника

```
FAnimSubsystem interface
```

<a id="sym-1365782"></a>

## FAnimSubsystem_Base::GetExposedValueHandlers

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Base.h, строка 26 · function

```
const TArray<FExposedValueHandler> & FAnimSubsystem_Base::GetExposedValueHandlers() const
```

Границы Ctags · строки 26–26

```
26 Возвращает ExposedValueHandlers
```

<a id="sym-1365783"></a>

## FAnimSubsystem_Base::PatchValueHandlers

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Base.h, строка 28 · prototype

```
void FAnimSubsystem_Base::PatchValueHandlers(UClass * InClass)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315268)

<a id="sym-1365784"></a>

## FAnimSubsystem_BlendSpaceGraph::GetBlendSpaces

Source/Runtime/Engine/Public/Animation/AnimSubsystem_BlendSpaceGraph.h, строка 20 · function

```
TArrayView<const TObjectPtr<UBlendSpace>> FAnimSubsystem_BlendSpaceGraph::GetBlendSpaces() const
```

AST · строки 20–20

```
20 Возвращает BlendSpaces
```

<a id="sym-1365785"></a>

## FAnimNodeRelevancyStatus::GetCurrentWeight

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 18 · prototype

```
float FAnimNodeRelevancyStatus::GetCurrentWeight() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315271)

Комментарий исходника

```
Get the current weight
```

<a id="sym-1365786"></a>

## FAnimNodeRelevancyStatus::GetPreviousWeight

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 21 · prototype

```
float FAnimNodeRelevancyStatus::GetPreviousWeight() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315272)

Комментарий исходника

```
Get the previous weight
```

<a id="sym-1365787"></a>

## FAnimNodeRelevancyStatus::HasFullyBlendedOut

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 24 · prototype

```
bool FAnimNodeRelevancyStatus::HasFullyBlendedOut() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315278)

Комментарий исходника

```
Node has zero weight
```

<a id="sym-1365788"></a>

## FAnimNodeRelevancyStatus::HasJustBecomeRelevant

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 27 · function

```
bool FAnimNodeRelevancyStatus::HasJustBecomeRelevant() const
```

Возвращает результат IsStartingBlendingIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает IsStartingBlendingIn()
```

<a id="sym-1365789"></a>

## FAnimNodeRelevancyStatus::IsStartingBlendingIn

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 30 · prototype

```
bool FAnimNodeRelevancyStatus::IsStartingBlendingIn() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315274)

Комментарий исходника

```
Node has weight and had zero weight last update
```

<a id="sym-1365790"></a>

## FAnimNodeRelevancyStatus::IsFinishingBlendingIn

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 33 · prototype

```
bool FAnimNodeRelevancyStatus::IsFinishingBlendingIn() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315275)

Комментарий исходника

```
Node has full weight and had non-full weight last update
```

<a id="sym-1365791"></a>

## FAnimNodeRelevancyStatus::HasFullyBlendedIn

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 36 · prototype

```
bool FAnimNodeRelevancyStatus::HasFullyBlendedIn() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315277)

Комментарий исходника

```
Node has full weight and had full weight last update
```

<a id="sym-1365792"></a>

## FAnimNodeRelevancyStatus::IsStartingBlendingOut

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 39 · prototype

```
bool FAnimNodeRelevancyStatus::IsStartingBlendingOut() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315273)

Комментарий исходника

```
Node has non-full weight and had full weight last update
```

<a id="sym-1365793"></a>

## FAnimNodeRelevancyStatus::IsFinishingBlendingOut

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 42 · prototype

```
bool FAnimNodeRelevancyStatus::IsFinishingBlendingOut() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315276)

Комментарий исходника

```
Node has zero weight and had non-zero weight last update
```

<a id="sym-1365794"></a>

## FAnimSubsystemInstance_NodeRelevancy::Initialize_WorkerThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 71 · prototype

```
void FAnimSubsystemInstance_NodeRelevancy::Initialize_WorkerThread()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315279)

Комментарий исходника

```
FAnimSubsystemInstance interface
```

<a id="sym-1365795"></a>

## FAnimSubsystemInstance_NodeRelevancy::UpdateNodeRelevancy

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 74 · prototype

```
FAnimNodeRelevancyStatus FAnimSubsystemInstance_NodeRelevancy::UpdateNodeRelevancy(const FAnimationUpdateContext & InContext,const FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315280)

Комментарий исходника

```
Update the relevancy of the passed-in node using the supplied context
```

<a id="sym-1365796"></a>

## FAnimSubsystemInstance_NodeRelevancy::GetNodeRelevancy

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 77 · prototype

```
FAnimNodeRelevancyStatus FAnimSubsystemInstance_NodeRelevancy::GetNodeRelevancy(const FAnimNode_Base & InNode) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315281)

Комментарий исходника

```
Get the tracked relevancy of the passed-in node. If the node is not tracked the relevancy will be default (zero weighted).
```

<a id="sym-1365797"></a>

## FAnimSubsystemInstance_NodeRelevancy::UpdateNodeInitializationStatus

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 80 · prototype

```
EAnimNodeInitializationStatus FAnimSubsystemInstance_NodeRelevancy::UpdateNodeInitializationStatus(const FAnimationUpdateContext & InContext,const FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315282)

Комментарий исходника

```
Update the initialization state of the passed-in node using the supplied context
```

<a id="sym-1365798"></a>

## FAnimSubsystemInstance_NodeRelevancy::GetNodeInitializationStatus

Source/Runtime/Engine/Public/Animation/AnimSubsystem_NodeRelevancy.h, строка 83 · prototype

```
EAnimNodeInitializationStatus FAnimSubsystemInstance_NodeRelevancy::GetNodeInitializationStatus(const FAnimNode_Base & InNode) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315283)

Комментарий исходника

```
Get the tracked initialization state of the passed-in node. If the node is not tracked the initialization state will be default (NotUpdated)
```

<a id="sym-1365799"></a>

## FAnimSubsystem_PropertyAccess::OnPreUpdate_GameThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 38 · prototype

```
void FAnimSubsystem_PropertyAccess::OnPreUpdate_GameThread(FAnimSubsystemUpdateContext & InContext) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315284)

Комментарий исходника

```
FAnimSubsystem interface
```

<a id="sym-1365800"></a>

## FAnimSubsystem_PropertyAccess::OnPostUpdate_GameThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 39 · prototype

```
void FAnimSubsystem_PropertyAccess::OnPostUpdate_GameThread(FAnimSubsystemUpdateContext & InContext) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315285)

<a id="sym-1365801"></a>

## FAnimSubsystem_PropertyAccess::OnPreUpdate_WorkerThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 40 · prototype

```
void FAnimSubsystem_PropertyAccess::OnPreUpdate_WorkerThread(FAnimSubsystemParallelUpdateContext & InContext) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315286)

<a id="sym-1365802"></a>

## FAnimSubsystem_PropertyAccess::OnPostUpdate_WorkerThread

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 41 · prototype

```
void FAnimSubsystem_PropertyAccess::OnPostUpdate_WorkerThread(FAnimSubsystemParallelUpdateContext & InContext) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315287)

<a id="sym-1365803"></a>

## FAnimSubsystem_PropertyAccess::OnPostLoad

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 42 · prototype

```
void FAnimSubsystem_PropertyAccess::OnPostLoad(FAnimSubsystemPostLoadContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315288)

<a id="sym-1365804"></a>

## FAnimSubsystem_PropertyAccess::OnLink

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 44 · prototype

```
void FAnimSubsystem_PropertyAccess::OnLink(FAnimSubsystemLinkContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315289)

<a id="sym-1365805"></a>

## FAnimSubsystem_PropertyAccess::GetLibrary

Source/Runtime/Engine/Public/Animation/AnimSubsystem_PropertyAccess.h, строка 48 · function

```
const FPropertyAccessLibrary & FAnimSubsystem_PropertyAccess::GetLibrary() const
```

Границы Ctags · строки 48–48

```
48 Возвращает Library
```

<a id="sym-1365806"></a>

## FLinkedAnimLayerInstanceData::FLinkedAnimLayerInstanceData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 22 · function

```
GENERATED_USTRUCT_BODY () FLinkedAnimLayerInstanceData::FLinkedAnimLayerInstanceData()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1365807"></a>

## FLinkedAnimLayerInstanceData::FLinkedAnimLayerInstanceData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 23 · function

```
FLinkedAnimLayerInstanceData::FLinkedAnimLayerInstanceData(UAnimInstance * AnimInstance,bool bInIsPersistent)
```

AST · строки 23–23

```
23 Записывает в Instance значение AnimInstance
23 Записывает в bIsPersistent значение bInIsPersistent
```

<a id="sym-1365808"></a>

## FLinkedAnimLayerInstanceData::IsPersistent

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 25 · function

```
bool FLinkedAnimLayerInstanceData::IsPersistent() const
```

AST · строки 25–25

```
25 Возвращает bIsPersistent
```

<a id="sym-1365809"></a>

## FLinkedAnimLayerInstanceData::SetPersistence

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 26 · function

```
void FLinkedAnimLayerInstanceData::SetPersistence(bool bInIsPersistent)
```

Выполняет присваивание bIsPersistent из bInIsPersistent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в bIsPersistent значение bInIsPersistent
```

<a id="sym-1365810"></a>

## FLinkedAnimLayerInstanceData::AddLinkedFunction

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 29 · prototype

```
void FLinkedAnimLayerInstanceData::AddLinkedFunction(FName Function,UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315291)

Комментарий исходника

```
Mark a function as linked
```

<a id="sym-1365811"></a>

## FLinkedAnimLayerInstanceData::RemoveLinkedFunction

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 31 · prototype

```
void FLinkedAnimLayerInstanceData::RemoveLinkedFunction(FName Function)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315292)

Комментарий исходника

```
Unmark a function as linked
```

<a id="sym-1365812"></a>

## FLinkedAnimLayerInstanceData::GetLinkedFunctions

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 34 · function

```
const TMap<FName,TWeakObjectPtr<UAnimInstance>> & FLinkedAnimLayerInstanceData::GetLinkedFunctions() const
```

Границы Ctags · строки 34–34

```
34 Возвращает LinkedFunctions
```

<a id="sym-1365813"></a>

## FLinkedAnimLayerClassData::FLinkedAnimLayerClassData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 54 · function

```
FLinkedAnimLayerClassData::FLinkedAnimLayerClassData()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1365814"></a>

## FLinkedAnimLayerClassData::FLinkedAnimLayerClassData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 55 · function

```
FLinkedAnimLayerClassData::FLinkedAnimLayerClassData(TSubclassOf<UAnimInstance> AnimClass,bool bInIsPersistent)
```

AST · строки 55–55

```
55 Записывает в Class значение AnimClass
55 Записывает в bIsPersistent значение bInIsPersistent
```

<a id="sym-1365815"></a>

## FLinkedAnimLayerClassData::IsPersistent

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 57 · function

```
bool FLinkedAnimLayerClassData::IsPersistent() const
```

AST · строки 57–57

```
57 Возвращает bIsPersistent
```

<a id="sym-1365816"></a>

## FLinkedAnimLayerClassData::SetPersistence

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 58 · prototype

```
void FLinkedAnimLayerClassData::SetPersistence(bool bInIsPersistent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315299)

<a id="sym-1365817"></a>

## FLinkedAnimLayerClassData::FindInstanceData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 61 · prototype

```
FLinkedAnimLayerInstanceData * FLinkedAnimLayerClassData::FindInstanceData(const UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315293)

Комментарий исходника

```
Find instance data for given instance if it exists, returns nullptr otherwise
```

<a id="sym-1365818"></a>

## FLinkedAnimLayerClassData::FindOrAddInstanceForLinking

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 64 · prototype

```
UAnimInstance * FLinkedAnimLayerClassData::FindOrAddInstanceForLinking(UAnimInstance * OwningInstance,FName Function,bool & IsNewInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315295)

Комментарий исходника

```
Find an existing instance to link given function if one is available, creates one otherwise
```

<a id="sym-1365819"></a>

## FLinkedAnimLayerClassData::GetClass

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 66 · function

```
TSubclassOf<UAnimInstance> FLinkedAnimLayerClassData::GetClass() const
```

AST · строки 66–66

```
66 Возвращает Class
```

<a id="sym-1365820"></a>

## FLinkedAnimLayerClassData::GetInstancesData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 67 · function

```
const TArray<FLinkedAnimLayerInstanceData> & FLinkedAnimLayerClassData::GetInstancesData() const
```

Границы Ctags · строки 67–67

```
67 Возвращает InstancesData
```

<a id="sym-1365821"></a>

## FLinkedAnimLayerClassData::RemoveLinkedFunction

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 69 · prototype

```
void FLinkedAnimLayerClassData::RemoveLinkedFunction(UAnimInstance * AnimInstance,FName Function)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315297)

<a id="sym-1365822"></a>

## FLinkedAnimLayerClassData::AddInstance

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 73 · prototype

```
FLinkedAnimLayerInstanceData & FLinkedAnimLayerClassData::AddInstance(UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315296)

Комментарий исходника

```
Add given instance
```

<a id="sym-1365823"></a>

## FLinkedAnimLayerClassData::RemoveInstance

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 75 · prototype

```
void FLinkedAnimLayerClassData::RemoveInstance(UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315298)

Комментарий исходника

```
Remove given instance
```

<a id="sym-1365824"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::GetFromMesh

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 93 · prototype

```
FAnimSubsystem_SharedLinkedAnimLayers * FAnimSubsystem_SharedLinkedAnimLayers::GetFromMesh(USkeletalMeshComponent * SkelMesh)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315301)

Комментарий исходника

```
Retrieve subsystem from skeletal mesh component
```

<a id="sym-1365825"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::Reset

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 96 · prototype

```
void FAnimSubsystem_SharedLinkedAnimLayers::Reset()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315302)

Комментарий исходника

```
Clear all linked layers data
```

<a id="sym-1365826"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::IsSharedInstance

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 99 · function

```
bool FAnimSubsystem_SharedLinkedAnimLayers::IsSharedInstance(const UAnimInstance * AnimInstance)
```

AST · строки 99–99

```
99 Возвращает FindInstanceData(AnimInstance) != nullptr
```

<a id="sym-1365827"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::GetClassesData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 101 · function

```
const TArray<FLinkedAnimLayerClassData> & FAnimSubsystem_SharedLinkedAnimLayers::GetClassesData() const
```

Границы Ctags · строки 101–101

```
101 Возвращает ClassesData
```

<a id="sym-1365828"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::AddPersistentAnimLayerClass

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 104 · function

```
void FAnimSubsystem_SharedLinkedAnimLayers::AddPersistentAnimLayerClass(TSubclassOf<UAnimInstance> AnimInstanceClass)
```

Передаёт управление PersistentClasses.AddUnique с аргументами AnimInstanceClass. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает PersistentClasses.AddUnique(AnimInstanceClass)
```

<a id="sym-1365829"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::RemovePersistentAnimLayerClass

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 107 · prototype

```
void FAnimSubsystem_SharedLinkedAnimLayers::RemovePersistentAnimLayerClass(TSubclassOf<UAnimInstance> AnimInstanceClass)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315307)

Комментарий исходника

```
Remove a class from the persistent class array.
```

<a id="sym-1365830"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::AddLinkedFunction

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 110 · prototype

```
UAnimInstance * FAnimSubsystem_SharedLinkedAnimLayers::AddLinkedFunction(UAnimInstance * OwningInstance,TSubclassOf<UAnimInstance> AnimClass,FName Function,bool & bIsNewInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315309)

Комментарий исходника

```
Add a linked function to be managed by a shared anim instance. Returns the instance to bind to the function
```

<a id="sym-1365831"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::RemoveLinkedFunction

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 113 · prototype

```
void FAnimSubsystem_SharedLinkedAnimLayers::RemoveLinkedFunction(UAnimInstance * AnimInstance,FName Function)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315310)

Комментарий исходника

```
Remove a linked function, cleaning the instance if it's not used anymore and not persistent
```

<a id="sym-1365832"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindInstanceData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 117 · prototype

```
FLinkedAnimLayerInstanceData * FAnimSubsystem_SharedLinkedAnimLayers::FindInstanceData(const UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315303)

Комментарий исходника

```
Find instance data for given instance if it exists, returns nullptr otherwise
```

<a id="sym-1365833"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindClassData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 120 · prototype

```
FLinkedAnimLayerClassData * FAnimSubsystem_SharedLinkedAnimLayers::FindClassData(TSubclassOf<UAnimInstance> AnimClass)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315304)

Комментарий исходника

```
Find class data for given anim class if it exists, returns nullptr otherwise
```

<a id="sym-1365834"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindOrAddClassData

Source/Runtime/Engine/Public/Animation/AnimSubsystem_SharedLinkedAnimLayers.h, строка 123 · prototype

```
FLinkedAnimLayerClassData & FAnimSubsystem_SharedLinkedAnimLayers::FindOrAddClassData(TSubclassOf<UAnimInstance> AnimClass)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315306)

Комментарий исходника

```
Find or add ClassData for given AnimClass
```

<a id="sym-1365835"></a>

## FAnimSubsystem_Tag::FindNodeIndexByTag

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Tag.h, строка 23 · prototype

```
int32 FAnimSubsystem_Tag::FindNodeIndexByTag(FName InTag) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315312)

Комментарий исходника

```
Find a node's index by tag.
@param	InTag		The name tag for the node to find
@return INDEX_NONE if the tagged node was not found
```

<a id="sym-1365836"></a>

## FAnimSubsystem_Tag::FindNodeByTag

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Tag.h, строка 32 · function

```
NodeType * FAnimSubsystem_Tag::FindNodeByTag(FName InTag,UAnimInstance * InInstance) const
```

AST · строки 32–35

```
34 Возвращает static_cast<NodeType*>(FindNodeByTag_Internal(InTag, InInstance, NodeType::StaticStruct()))
```

<a id="sym-1365837"></a>

## FAnimSubsystem_Tag::FindNodeByTag

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Tag.h, строка 44 · function

```
const NodeType * FAnimSubsystem_Tag::FindNodeByTag(FName InTag,const UAnimInstance * InInstance) const
```

AST · строки 44–47

```
46 Возвращает static_cast<const NodeType*>(FindNodeByTag_Internal(InTag, const_cast<UAnimInstance*>(InInstance), NodeType::StaticStruct()))
```

<a id="sym-1365838"></a>

## FAnimSubsystem_Tag::OnPostLoadDefaults

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Tag.h, строка 51 · prototype

```
void FAnimSubsystem_Tag::OnPostLoadDefaults(FAnimSubsystemPostLoadDefaultsContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315314)

Комментарий исходника

```
FAnimSubsystem interface
```

<a id="sym-1365839"></a>

## FAnimSubsystem_Tag::FindNodeByTag_Internal

Source/Runtime/Engine/Public/Animation/AnimSubsystem_Tag.h, строка 54 · prototype

```
FAnimNode_Base * FAnimSubsystem_Tag::FindNodeByTag_Internal(FName InTag,UAnimInstance * InInstance,UScriptStruct * InNodeType) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315313)

Комментарий исходника

```
Internal impl for FindNodeByTag
```

<a id="sym-1365840"></a>

## UE::Anim::FAnimSyncParams::FAnimSyncParams

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 19 · function

```
UE::Anim::FAnimSyncParams::FAnimSyncParams(FName InGroupName=NAME_None,EAnimGroupRole::Type InRole=EAnimGroupRole::CanBeLeader,EAnimSyncMethod InMethod=EAnimSyncMethod::DoNotSync,bool InOverridePositionWhenJoiningSyncGroupAsLeader=false)
```

AST · строки 19–24

```
20 Инициализирует — : GroupName(InGroupName) , Role(InRole) , Method(InMethod) , bOverridePositionWhenJoiningSyncGroupAsLeader(InOverridePositionWhenJoiningSyncGroupAsLeader)
24 Пустое тело функции.
```

<a id="sym-1365841"></a>

## UE::Anim::FAnimSync::Reset

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 40 · prototype

```
void UE::Anim::FAnimSync::Reset()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315315)

Комментарий исходника

```
Reset internal buffers ready for writing
```

<a id="sym-1365842"></a>

## UE::Anim::FAnimSync::ResetAll

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 43 · prototype

```
void UE::Anim::FAnimSync::ResetAll()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315316)

Комментарий исходника

```
Completely reset the sync system back to its starting state
```

<a id="sym-1365843"></a>

## UE::Anim::FAnimSync::AddTickRecord

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 46 · prototype

```
void UE::Anim::FAnimSync::AddTickRecord(const FAnimTickRecord & InTickRecord,const FAnimSyncParams & InSyncParams=FAnimSyncParams ())
```

[Разбор связанной реализации](symbols-1316.md#sym-1315317)

Комментарий исходника

```
Adds a tick record in the list for the correct group or the ungrouped array.
```

<a id="sym-1365844"></a>

## UE::Anim::FAnimSync::SetMirror

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 48 · prototype

```
void UE::Anim::FAnimSync::SetMirror(const UMirrorDataTable * MirrorTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315318)

<a id="sym-1365845"></a>

## UE::Anim::FAnimSync::TickAssetPlayerInstances

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 51 · prototype

```
void UE::Anim::FAnimSync::TickAssetPlayerInstances(FAnimInstanceProxy & InProxy,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315319)

Комментарий исходника

```
Tick all of the asset player tick records that are registered with us
```

<a id="sym-1365846"></a>

## UE::Anim::FAnimSync::GetTimeToClosestMarker

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 53 · prototype

```
bool UE::Anim::FAnimSync::GetTimeToClosestMarker(FName SyncGroup,FName MarkerName,float & OutMarkerTime) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315321)

<a id="sym-1365847"></a>

## UE::Anim::FAnimSync::HasMarkerBeenHitThisFrame

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 55 · prototype

```
bool UE::Anim::FAnimSync::HasMarkerBeenHitThisFrame(FName SyncGroup,FName MarkerName) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315322)

<a id="sym-1365848"></a>

## UE::Anim::FAnimSync::IsSyncGroupBetweenMarkers

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 57 · prototype

```
bool UE::Anim::FAnimSync::IsSyncGroupBetweenMarkers(FName InSyncGroupName,FName PreviousMarker,FName NextMarker,bool bRespectMarkerOrder=true) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315324)

<a id="sym-1365849"></a>

## UE::Anim::FAnimSync::GetSyncGroupPosition

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 59 · prototype

```
FMarkerSyncAnimPosition UE::Anim::FAnimSync::GetSyncGroupPosition(FName InSyncGroupName) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315325)

<a id="sym-1365850"></a>

## UE::Anim::FAnimSync::IsSyncGroupValid

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 61 · prototype

```
bool UE::Anim::FAnimSync::IsSyncGroupValid(FName InSyncGroupName) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315326)

<a id="sym-1365851"></a>

## UE::Anim::FAnimSync::TickSyncGroupWriteIndex

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 64 · function

```
void UE::Anim::FAnimSync::TickSyncGroupWriteIndex()
```

AST · строки 64–67

```
66 Записывает в SyncGroupWriteIndex значение GetSyncGroupReadIndex()
```

<a id="sym-1365852"></a>

## UE::Anim::FAnimSync::GetSyncGroupReadIndex

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 70 · function

```
int32 UE::Anim::FAnimSync::GetSyncGroupReadIndex() const
```

AST · строки 70–73

```
72 Возвращает 1 - SyncGroupWriteIndex
```

<a id="sym-1365853"></a>

## UE::Anim::FAnimSync::GetSyncGroupWriteIndex

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 76 · function

```
int32 UE::Anim::FAnimSync::GetSyncGroupWriteIndex() const
```

AST · строки 76–79

```
78 Возвращает SyncGroupWriteIndex
```

<a id="sym-1365854"></a>

## UE::Anim::FAnimSync::GetSyncGroupMapRead

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 82 · function

```
const FSyncGroupMap & UE::Anim::FAnimSync::GetSyncGroupMapRead() const
```

Границы Ctags · строки 82–85

```
84 Возвращает SyncGroupMaps[GetSyncGroupReadIndex()]
```

<a id="sym-1365855"></a>

## UE::Anim::FAnimSync::GetUngroupedActivePlayersRead

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 88 · function

```
const TArray<FAnimTickRecord> & UE::Anim::FAnimSync::GetUngroupedActivePlayersRead()
```

Границы Ctags · строки 88–91

```
90 Возвращает UngroupedActivePlayerArrays[GetSyncGroupReadIndex()]
```

<a id="sym-1365856"></a>

## UE::Anim::FAnimSync::CreateUninitializedTickRecord

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 94 · prototype

```
FAnimTickRecord & UE::Anim::FAnimSync::CreateUninitializedTickRecord(FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315327)

<a id="sym-1365857"></a>

## UE::Anim::FAnimSync::CreateUninitializedTickRecordInScope

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 97 · prototype

```
FAnimTickRecord & UE::Anim::FAnimSync::CreateUninitializedTickRecordInScope(FAnimInstanceProxy & InProxy,FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName,EAnimSyncGroupScope Scope)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315328)

<a id="sym-1365858"></a>

## UE::Anim::FAnimSync::AddReferencedObjects

Source/Runtime/Engine/Public/Animation/AnimSync.h, строка 100 · prototype

```
void UE::Anim::FAnimSync::AddReferencedObjects(UAnimInstance * InAnimInstance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315329)

Комментарий исходника

```
GC support
```

<a id="sym-1365859"></a>

## UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo

Source/Runtime/Engine/Public/Animation/AnimSyncScope.h, строка 18 · prototype

```
UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365860"></a>

## UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo

Source/Runtime/Engine/Public/Animation/AnimSyncScope.h, строка 20 · prototype

```
UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo(const FAnimationBaseContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315331)

<a id="sym-1365861"></a>

## UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo

Source/Runtime/Engine/Public/Animation/AnimSyncScope.h, строка 22 · function

```
UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo(FAnimInstanceProxy & InSourceProxy,int32 InSourceNodeId)
```

AST · строки 22–25

```
23 Инициализирует — : SourceProxy(&InSourceProxy) , SourceNodeId(InSourceNodeId)
25 Пустое тело функции.
```

<a id="sym-1365862"></a>

## UE::Anim::FAnimSyncGroupScope::FAnimSyncGroupScope

Source/Runtime/Engine/Public/Animation/AnimSyncScope.h, строка 37 · prototype

```
UE::Anim::FAnimSyncGroupScope::FAnimSyncGroupScope(const FAnimationBaseContext & InContext,FName InSyncGroup=NAME_None,EAnimGroupRole::Type InGroupRole=EAnimGroupRole::CanBeLeader)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315332)

<a id="sym-1365863"></a>

## UE::Anim::FAnimSyncGroupScope::AddTickRecord

Source/Runtime/Engine/Public/Animation/AnimSyncScope.h, строка 40 · prototype

```
void UE::Anim::FAnimSyncGroupScope::AddTickRecord(const FAnimTickRecord & InTickRecord,const FAnimSyncParams & InSyncParams=FAnimSyncParams (),const FAnimSyncDebugInfo & InDebugInfo=FAnimSyncDebugInfo ())
```

[Разбор связанной реализации](symbols-1316.md#sym-1315333)

Комментарий исходника

```
Adds a tick record in the list for the correct group or the ungrouped array.
```

<a id="sym-1365864"></a>

## UE::Anim::FAnimSyncGroupScope::SetMirror

Source/Runtime/Engine/Public/Animation/AnimSyncScope.h, строка 43 · prototype

```
void UE::Anim::FAnimSyncGroupScope::SetMirror(const UMirrorDataTable * MirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315334)

Комментарий исходника

```
Set a mirror table that any tick records added to the group will use
```

<a id="sym-1365865"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 75 · prototype

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FAnimationInitializeContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315340)

<a id="sym-1365866"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 76 · prototype

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315341)

<a id="sym-1365867"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 77 · prototype

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FAnimationCacheBonesContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315342)

<a id="sym-1365868"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 78 · prototype

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FPoseContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315343)

<a id="sym-1365869"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 79 · prototype

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FComponentSpacePoseContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315344)

<a id="sym-1365870"></a>

## FAnimTrace::FScopedAnimNodeTrace::~FScopedAnimNodeTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 81 · prototype

```
FAnimTrace::FScopedAnimNodeTrace::~FScopedAnimNodeTrace()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315345)

<a id="sym-1365871"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 89 · prototype

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FAnimationInitializeContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315346)

<a id="sym-1365872"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 90 · prototype

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315347)

<a id="sym-1365873"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 91 · prototype

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FAnimationCacheBonesContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315348)

<a id="sym-1365874"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 92 · prototype

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FPoseContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315349)

<a id="sym-1365875"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 93 · prototype

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FComponentSpacePoseContext & InContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315350)

<a id="sym-1365876"></a>

## FAnimTrace::FScopedAnimGraphTrace::~FScopedAnimGraphTrace

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 95 · prototype

```
FAnimTrace::FScopedAnimGraphTrace::~FScopedAnimGraphTrace()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315351)

<a id="sym-1365877"></a>

## FAnimTrace::FScopedAnimNodeTraceSuspend::FScopedAnimNodeTraceSuspend

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 105 · prototype

```
FAnimTrace::FScopedAnimNodeTraceSuspend::FScopedAnimNodeTraceSuspend()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315338)

<a id="sym-1365878"></a>

## FAnimTrace::FScopedAnimNodeTraceSuspend::~FScopedAnimNodeTraceSuspend

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 106 · prototype

```
FAnimTrace::FScopedAnimNodeTraceSuspend::~FScopedAnimNodeTraceSuspend()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315339)

<a id="sym-1365879"></a>

## FAnimTrace::FDebugLine::FDebugLine

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 112 · function

```
FAnimTrace::FDebugLine::FDebugLine(const FVector & InStartLocation,const FVector & InEndLocation,const FColor & InColor,bool bInPersistentLines=false,float InLifeTime=-1.0f,float InThickness=0.0f)
```

AST · строки 112–119

```
113 Инициализирует — : StartLocation(InStartLocation) , EndLocation(InEndLocation) , Color(InColor) , LifeTime(InLifeTime) , Thickness(InThickness) , bPersistentLines(bInPersistentLines)
119 Пустое тело функции.
```

<a id="sym-1365880"></a>

## FAnimTrace::Reset

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 130 · prototype

```
void FAnimTrace::Reset()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315336)

Комментарий исходника

```
Reset Caches so a new trace can be started
```

<a id="sym-1365881"></a>

## FAnimTrace::OutputAnimTickRecord

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 133 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimTickRecord(const FAnimationBaseContext & InContext,const FAnimTickRecord & InTickRecord)
```

Комментарий исходника

```
Helper function to output a tick record
```

<a id="sym-1365882"></a>

## FAnimTrace::OutputSkeletalMesh

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 136 · prototype

```
FORCENOINLINE void FAnimTrace::OutputSkeletalMesh(const USkeletalMesh * InMesh)
```

Комментарий исходника

```
Helper function to output a skeletal mesh
```

<a id="sym-1365883"></a>

## FAnimTrace::OutputSkeletalMeshComponent

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 139 · prototype

```
FORCENOINLINE void FAnimTrace::OutputSkeletalMeshComponent(const USkeletalMeshComponent * InComponent)
```

Комментарий исходника

```
Helper function to output a skeletal mesh pose, curves etc.
```

<a id="sym-1365884"></a>

## FAnimTrace::OutputSkeletalMeshFrame

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 142 · prototype

```
FORCENOINLINE void FAnimTrace::OutputSkeletalMeshFrame(const USkeletalMeshComponent * InComponent)
```

Комментарий исходника

```
Helper function to output a skeletal mesh frame marker
```

<a id="sym-1365885"></a>

## FAnimTrace::OutputAnimGraph

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 145 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimGraph(const FAnimationBaseContext & InContext,uint64 InStartCycle,uint64 InEndCycle,uint8 InPhase)
```

Комментарий исходника

```
Helper function to output an anim graph's execution event
```

<a id="sym-1365886"></a>

## FAnimTrace::OutputAnimNodeStart

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 148 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeStart(const FAnimationBaseContext & InContext,uint64 InStartCycle,int32 InPreviousNodeId,int32 InNodeId,float InBlendWeight,float InRootMotionWeight,uint8 InPhase)
```

Комментарий исходника

```
Helper function to output an anim node's execution event
```

<a id="sym-1365887"></a>

## FAnimTrace::OutputAnimNodeEnd

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 149 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeEnd(const FAnimationBaseContext & InContext,uint64 InEndCycle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365888"></a>

## FAnimTrace::OutputAnimNodeAttribute

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 152 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeAttribute(const FAnimInstanceProxy & InTargetProxy,const FAnimInstanceProxy & InSourceProxy,int32 InTargetNodeId,int32 InSourceNodeId,FName InAttribute)
```

Комментарий исходника

```
Output the current set of attributes in the supplied context
```

<a id="sym-1365889"></a>

## FAnimTrace::OutputAnimNodeBlendableAttributes

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 156 · function

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeBlendableAttributes(const ContextType & InContext,int32 InTargetNodeId,int32 InSourceNodeId)
```

AST · строки 156–167

```
158 Если (InContext.CustomAttributes.ContainsData())
160   Вызывает OutputAnimNodeAttribute(*InContext.AnimInstanceProxy, *InContext.AnimInstanceProxy, InTargetNodeId, InSourceNodeId, UE::Anim::FAttributes::Attributes)
163 Если (InContext.Curve.Num() > 0)
165   Вызывает OutputAnimNodeAttribute(*InContext.AnimInstanceProxy, *InContext.AnimInstanceProxy, InTargetNodeId, InSourceNodeId, UE::Anim::FAttributes::Curves)
```

<a id="sym-1365890"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 170 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,bool InValue)
```

Комментарий исходника

```
Helper function to output a tracked value for an anim node
```

<a id="sym-1365891"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 171 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,int32 InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365892"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 172 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,float InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365893"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 173 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FVector2D & InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365894"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 174 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FVector & InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365895"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 175 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FRotator & InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365896"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 176 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FName & InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365897"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 177 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const TCHAR * InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365898"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 178 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const UClass * InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365899"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 179 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const UObject * InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365900"></a>

## FAnimTrace::OutputAnimNodeValueAnimNode

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 180 · prototype

```
FORCENOINLINE void FAnimTrace::OutputAnimNodeValueAnimNode(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,int32 InValue,const UObject * InValueAnimInstanceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365901"></a>

## FAnimTrace::OutputAnimSequencePlayer

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 183 · prototype

```
void FAnimTrace::OutputAnimSequencePlayer(const FAnimationBaseContext & InContext,const FAnimNode_SequencePlayerBase & InNode)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315372)

Комментарий исходника

```
Helper function to output debug info for sequence player nodes
```

<a id="sym-1365902"></a>

## FAnimTrace::OutputName

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 189 · prototype

```
uint32 FAnimTrace::OutputName(const FName & InName)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315354)

Комментарий исходника

```
Helper function to output a name to the trace stream, referenced by ID. 
@return the ID used to reference the name
```

<a id="sym-1365903"></a>

## FAnimTrace::OutputStateMachineState

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 192 · prototype

```
void FAnimTrace::OutputStateMachineState(const FAnimationBaseContext & InContext,int32 InStateMachineIndex,int32 InStateIndex,float InStateWeight,float InElapsedTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315373)

Комментарий исходника

```
Helper function to output a state machine state's info
```

<a id="sym-1365904"></a>

## FAnimTrace::OutputAnimNotify

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 195 · prototype

```
void FAnimTrace::OutputAnimNotify(UAnimInstance * InAnimInstance,const FAnimNotifyEvent & InNotifyEvent,ENotifyEventType InEventType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315374)

Комментарий исходника

```
Helper function to output an anim notify event
```

<a id="sym-1365905"></a>

## FAnimTrace::OutputAnimSyncMarker

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 198 · prototype

```
void FAnimTrace::OutputAnimSyncMarker(UAnimInstance * InAnimInstance,const FPassedMarker & InPassedSyncMarker)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315375)

Комментарий исходника

```
Helper function to output an anim sync marker event
```

<a id="sym-1365906"></a>

## FAnimTrace::OutputMontage

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 201 · prototype

```
void FAnimTrace::OutputMontage(UAnimInstance * InAnimInstance,const FAnimMontageInstance & InMontageInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315376)

Комментарий исходника

```
Helper function to output a montage instance's info
```

<a id="sym-1365907"></a>

## FAnimTrace::OutputSync

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 204 · prototype

```
void FAnimTrace::OutputSync(const FAnimInstanceProxy & InSourceProxy,int32 InSourceNodeId,FName InGroupName)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315377)

Комментарий исходника

```
Helper function to output a sync record
```

<a id="sym-1365908"></a>

## FAnimTrace::OutputPoseWatch

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 207 · prototype

```
void FAnimTrace::OutputPoseWatch(const FAnimInstanceProxy & InSourceProxy,UPoseWatchPoseElement * InPoseWatchElement,int32 InPoseWatchId,const TArray<FTransform> & BoneTransforms,const FBlendedHeapCurve & InCurves,const TArray<FBoneIndexType> & RequiredBones,const FTransform & WorldTransform,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315378)

Комментарий исходника

```
Helper function to output a pose watch record
```

<a id="sym-1365909"></a>

## FAnimTrace::OutputInertialization

Source/Runtime/Engine/Public/Animation/AnimTrace.h, строка 210 · prototype

```
void FAnimTrace::OutputInertialization(const FAnimInstanceProxy & InSourceProxy,int32 InNodeId,float InWeight,EInertializationType InType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315380)

Комментарий исходника

```
Helper function to output inertialization state
```

<a id="sym-1365910"></a>

## GetTriggerTimeOffsetForType

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 45 · prototype

```
float GetTriggerTimeOffsetForType(EAnimEventTriggerOffsets::Type OffsetType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315381)

<a id="sym-1365911"></a>

## FPerBoneBlendWeight::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 114 · prototype

```
FPerBoneBlendWeight::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365912"></a>

## FPerBoneBlendWeight::FPerBoneBlendWeight

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 123 · function

```
FPerBoneBlendWeight::FPerBoneBlendWeight()
```

AST · строки 123–127

```
124 Инициализирует — : SourceIndex(0) , BlendWeight(0.0f)
126 Пустое тело функции.
```

<a id="sym-1365913"></a>

## FPerBoneBlendWeights::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 133 · prototype

```
FPerBoneBlendWeights::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365914"></a>

## FPerBoneBlendWeights::FPerBoneBlendWeights

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 139 · function

```
FPerBoneBlendWeights::FPerBoneBlendWeights()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1365915"></a>

## FGraphTraversalCounter::FGraphTraversalCounter

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 157 · function

```
FGraphTraversalCounter::FGraphTraversalCounter()
```

AST · строки 157–162

```
158 Инициализирует — : LastSyncronizedFrame(INDEX_NONE) , Counter(INDEX_NONE) , SkipFrames(0)
162 Пустое тело функции.
```

<a id="sym-1365916"></a>

## FGraphTraversalCounter::Get

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 164 · function

```
int16 FGraphTraversalCounter::Get() const
```

AST · строки 164–167

```
166 Возвращает Counter
```

<a id="sym-1365917"></a>

## FGraphTraversalCounter::HasEverBeenUpdated

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 169 · function

```
bool FGraphTraversalCounter::HasEverBeenUpdated() const
```

AST · строки 169–172

```
171 Возвращает (Counter != INDEX_NONE) && (LastSyncronizedFrame != INDEX_NONE)
```

<a id="sym-1365918"></a>

## FGraphTraversalCounter::Increment

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 175 · function

```
void FGraphTraversalCounter::Increment()
```

AST · строки 175–185

```
177 Операция — Counter++
178 Записывает в LastSyncronizedFrame значение GFrameCounter
181 Если (Counter == INDEX_NONE)
183   Операция — Counter++
```

<a id="sym-1365919"></a>

## FGraphTraversalCounter::SetMaxSkippedFrames

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 188 · function

```
void FGraphTraversalCounter::SetMaxSkippedFrames(int16 InMaxSkippedFrames)
```

Выполняет присваивание SkipFrames из InMaxSkippedFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в SkipFrames значение InMaxSkippedFrames
```

<a id="sym-1365920"></a>

## FGraphTraversalCounter::GetMaxSkippedFrames

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 194 · function

```
int16 FGraphTraversalCounter::GetMaxSkippedFrames() const
```

AST · строки 194–197

```
196 Возвращает SkipFrames
```

<a id="sym-1365921"></a>

## FGraphTraversalCounter::Reset

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 200 · function

```
void FGraphTraversalCounter::Reset()
```

AST · строки 200–205

```
202 Записывает в Counter значение INDEX_NONE
203 Записывает в LastSyncronizedFrame значение INDEX_NONE
204 Записывает в SkipFrames значение 0
```

<a id="sym-1365922"></a>

## FGraphTraversalCounter::SynchronizeWith

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 208 · function

```
void FGraphTraversalCounter::SynchronizeWith(const FGraphTraversalCounter & InMasterCounter)
```

AST · строки 208–213

```
210 Записывает в Counter значение InMasterCounter.Counter
211 Записывает в LastSyncronizedFrame значение InMasterCounter.LastSyncronizedFrame
212 Записывает в SkipFrames значение InMasterCounter.SkipFrames
```

<a id="sym-1365923"></a>

## FGraphTraversalCounter::IsSynchronized_Counter

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 216 · function

```
bool FGraphTraversalCounter::IsSynchronized_Counter(const FGraphTraversalCounter & InOtherCounter) const
```

AST · строки 216–219

```
218 Возвращает HasEverBeenUpdated() && Counter == InOtherCounter.Counter
```

<a id="sym-1365924"></a>

## FGraphTraversalCounter::IsSynchronized_Frame

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 222 · function

```
bool FGraphTraversalCounter::IsSynchronized_Frame(const FGraphTraversalCounter & InOtherCounter) const
```

AST · строки 222–225

```
224 Возвращает HasEverBeenUpdated() && LastSyncronizedFrame == InOtherCounter.LastSyncronizedFrame
```

<a id="sym-1365925"></a>

## FGraphTraversalCounter::IsSynchronized_All

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 228 · function

```
bool FGraphTraversalCounter::IsSynchronized_All(const FGraphTraversalCounter & InOtherCounter) const
```

AST · строки 228–231

```
230 Возвращает HasEverBeenUpdated() && Counter == InOtherCounter.Counter && LastSyncronizedFrame == InOtherCounter.LastSyncronizedFrame
```

<a id="sym-1365926"></a>

## FGraphTraversalCounter::WasSynchronizedCounter

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 234 · function

```
bool FGraphTraversalCounter::WasSynchronizedCounter(const FGraphTraversalCounter & InOtherCounter) const
```

AST · строки 234–247

```
237 Если (IsSynchronized_Counter(InOtherCounter))
239   Возвращает true
243 Объявляет — FGraphTraversalCounter TestCounter(*this);
244 Вызывает TestCounter.Increment()
246 Возвращает TestCounter.IsSynchronized_Counter(InOtherCounter)
```

<a id="sym-1365927"></a>

## FGraphTraversalCounter::WasSynchronizedLastFrame

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 258 · function

```
bool FGraphTraversalCounter::WasSynchronizedLastFrame(const FGraphTraversalCounter & InOtherCounter) const
```

AST · строки 258–268

```
261 Если (IsSynchronized_Frame(InOtherCounter))
263   Возвращает true
267 Возвращает LastSyncronizedFrame >= (GFrameCounter - SkipFrames) - 1
```

<a id="sym-1365928"></a>

## FAnimNotifyEvent::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 278 · prototype

```
FAnimNotifyEvent::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365929"></a>

## FAnimNotifyEvent::FAnimNotifyEvent

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 366 · function

```
FAnimNotifyEvent::FAnimNotifyEvent()
```

AST · строки 366–392

```
367 Инициализирует — : FAnimLinkableElement() #if WITH_EDITORONLY_DATA , DisplayTime_DEPRECATED(0) #endif , TriggerTimeOffset(0) , EndTriggerTimeOffset(0) , TriggerWeightThreshold(ZERO_ANIMWEIGHT_THRESH) , Notify(nullptr) , NotifyStateClass(nullptr) , Duration(0) , bConvertedFromBranchingPoint(false) , MontageTickType(EMontageNotifyTickType::Queued) , NotifyTriggerChance(1.f) , NotifyFilterType(ENotifyFilterType::NoFiltering) , NotifyFilterLOD(0) , bCanBeFilteredViaRequest(true) , bTriggerOnDedicatedServer(true) , bTriggerOnFollower(false) #if WITH_EDITORONLY_DATA , NotifyColor(FColor::Black) #endif // WITH_EDITORONLY_DATA , TrackIndex(0) , CachedNotifyEventName(NAME_None) , CachedNotifyEventBaseName(NAME_None)
391 Пустое тело функции.
```

<a id="sym-1365930"></a>

## FAnimNotifyEvent::~FAnimNotifyEvent

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 394 · prototype

```
FAnimNotifyEvent::~FAnimNotifyEvent()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1365931"></a>

## FAnimNotifyEvent::Serialize

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 397 · prototype

```
bool FAnimNotifyEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315382)

<a id="sym-1365932"></a>

## FAnimNotifyEvent::PostSerialize

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 398 · prototype

```
void FAnimNotifyEvent::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315383)

<a id="sym-1365933"></a>

## FAnimNotifyEvent::RefreshTriggerOffset

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 402 · prototype

```
void FAnimNotifyEvent::RefreshTriggerOffset(EAnimEventTriggerOffsets::Type PredictedOffsetType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315384)

Комментарий исходника

```
Updates trigger offset based on a combination of predicted offset and current offset
```

<a id="sym-1365934"></a>

## FAnimNotifyEvent::RefreshEndTriggerOffset

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 405 · prototype

```
void FAnimNotifyEvent::RefreshEndTriggerOffset(EAnimEventTriggerOffsets::Type PredictedOffsetType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315385)

Комментарий исходника

```
Updates end trigger offset based on a combination of predicted offset and current offset
```

<a id="sym-1365935"></a>

## FAnimNotifyEvent::GetTriggerTime

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 408 · prototype

```
float FAnimNotifyEvent::GetTriggerTime() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315386)

Комментарий исходника

```
Returns the actual trigger time for this notify. In some cases this may be different to the DisplayTime that has been set
```

<a id="sym-1365936"></a>

## FAnimNotifyEvent::GetEndTriggerTime

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 411 · prototype

```
float FAnimNotifyEvent::GetEndTriggerTime() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315387)

Комментарий исходника

```
Returns the actual end time for a state notify. In some cases this may be different from DisplayTime + Duration
```

<a id="sym-1365937"></a>

## FAnimNotifyEvent::GetDuration

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 413 · prototype

```
float FAnimNotifyEvent::GetDuration() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315388)

<a id="sym-1365938"></a>

## FAnimNotifyEvent::SetDuration

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 415 · prototype

```
void FAnimNotifyEvent::SetDuration(float NewDuration)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315389)

<a id="sym-1365939"></a>

## FAnimNotifyEvent::IsBranchingPoint

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 418 · prototype

```
bool FAnimNotifyEvent::IsBranchingPoint() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315390)

Комментарий исходника

```
Returns true is this AnimNotify is a BranchingPoint
```

<a id="sym-1365940"></a>

## FAnimNotifyEvent::IsBlueprintNotify

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 421 · function

```
bool FAnimNotifyEvent::IsBlueprintNotify() const
```

AST · строки 421–424

```
423 Возвращает Notify != nullptr || NotifyStateClass != nullptr
```

<a id="sym-1365941"></a>

## FAnimNotifyEvent::operator ==

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 426 · function

```
bool FAnimNotifyEvent::operator ==(const FAnimNotifyEvent & Other) const
```

AST · строки 426–433

```
428 Возвращает ( (Notify && Notify == Other.Notify) || (NotifyStateClass && NotifyStateClass == Other.NotifyStateClass) || (!IsBlueprintNotify() && NotifyName == Other.NotifyName) )
```

<a id="sym-1365942"></a>

## FAnimNotifyEvent::operator <

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 436 · prototype

```
bool FAnimNotifyEvent::operator <(const FAnimNotifyEvent & Other) const
```

[Разбор связанной реализации](symbols-1366.md#sym-1365946)

Комментарий исходника

```
This can be used with the Sort() function on a TArray of FAnimNotifyEvents to sort the notifies array by time, earliest first.
```

<a id="sym-1365943"></a>

## FAnimNotifyEvent::SetTime

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 438 · prototype

```
void FAnimNotifyEvent::SetTime(float NewTime,EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315391)

<a id="sym-1365944"></a>

## FAnimNotifyEvent::GetNotifyEventName

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 441 · prototype

```
FName FAnimNotifyEvent::GetNotifyEventName() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315392)

Комментарий исходника

```
Get the NotifyName pre-appended to "AnimNotify_", for calling the event
```

<a id="sym-1365945"></a>

## FAnimNotifyEvent::GetNotifyEventName

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 444 · prototype

```
FName FAnimNotifyEvent::GetNotifyEventName(const UMirrorDataTable * MirrorDataTable) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315393)

Комментарий исходника

```
Get the mirrored NotifyName pre-appended to "AnimNotify_", for calling the event. If Notify is not mirrored returns result of GetNotifyEventName()
```

<a id="sym-1365946"></a>

## FAnimNotifyEvent::operator <

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 459 · function

```
bool FAnimNotifyEvent::operator <(const FAnimNotifyEvent & Other) const
```

AST · строки 459–476

```
461 Объявляет — float ATime = GetTriggerTime();
462 Объявляет — float BTime = Other.GetTriggerTime();
468 Если (FMath::IsNearlyEqual(ATime, BTime, UE_SMALL_NUMBER))
470   Возвращает TrackIndex < Other.TrackIndex
472 Иначе
474   Возвращает ATime < BTime
```

<a id="sym-1365947"></a>

## FAnimSyncMarker::FAnimSyncMarker

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 483 · function

```
FAnimSyncMarker::FAnimSyncMarker()
```

AST · строки 483–489

```
484 Инициализирует — : MarkerName(NAME_None) , Time(0.0f) #if WITH_EDITORONLY_DATA , TrackIndex(0)
489 Пустое тело функции.
```

<a id="sym-1365948"></a>

## FAnimSyncMarker::Serialize

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 509 · prototype

```
bool FAnimSyncMarker::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315394)

<a id="sym-1365949"></a>

## FAnimSyncMarker::operator <

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 513 · function

```
bool FAnimSyncMarker::operator <(const FAnimSyncMarker & Other) const
```

Результат определяет оператор < для левого операнда Time и правого операнда Other.Time.

AST · строки 513–513

```
513 Возвращает Time < Other.Time
```

<a id="sym-1365950"></a>

## FAnimSyncMarker::operator ==

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 515 · function

```
bool FAnimSyncMarker::operator ==(const FAnimSyncMarker & Other) const
```

AST с фрагментами · строки 515–523

```
517 Фрагмент с неоднозначным синтаксисом — return MarkerName == Other.MarkerName &&
518 Ветка препроцессора — #if WITH_EDITORONLY_DATA
519   Операция — TrackIndex == Other.TrackIndex && Guid == Other.Guid && #endif Time == Other.Time
```

<a id="sym-1365951"></a>

## FAnimNotifyTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 543 · prototype

```
FAnimNotifyTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365952"></a>

## FAnimNotifyTrack::FAnimNotifyTrack

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 555 · function

```
FAnimNotifyTrack::FAnimNotifyTrack()
```

AST · строки 555–559

```
556 Инициализирует — : TrackName(TEXT("")) , TrackColor(FLinearColor::White)
558 Пустое тело функции.
```

<a id="sym-1365953"></a>

## FAnimNotifyTrack::FAnimNotifyTrack

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 561 · function

```
FAnimNotifyTrack::FAnimNotifyTrack(FName InTrackName,FLinearColor InTrackColor)
```

AST · строки 561–565

```
562 Инициализирует — : TrackName(InTrackName) , TrackColor(InTrackColor)
564 Пустое тело функции.
```

<a id="sym-1365954"></a>

## FSlotNodeWeightInfo::FSlotNodeWeightInfo

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 620 · function

```
FSlotNodeWeightInfo::FSlotNodeWeightInfo()
```

AST · строки 620–624

```
621 Инициализирует — : SourceWeight(0.f) , SlotNodeWeight(0.f) , TotalNodeWeight(0.f)
624 Пустое тело функции.
```

<a id="sym-1365955"></a>

## FSlotNodeWeightInfo::Reset

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 626 · function

```
void FSlotNodeWeightInfo::Reset()
```

AST · строки 626–631

```
628 Записывает в SourceWeight значение 0.f
629 Записывает в SlotNodeWeight значение 0.f
630 Записывает в TotalNodeWeight значение 0.f
```

<a id="sym-1365956"></a>

## FMarkerSyncData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 637 · prototype

```
FMarkerSyncData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365957"></a>

## FMarkerSyncData::GetMarkerIndicesForTime

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 646 · prototype

```
void FMarkerSyncData::GetMarkerIndicesForTime(float CurrentTime,bool bLooping,const TArray<FName> & ValidMarkerNames,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker,float SequenceLength) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315395)

<a id="sym-1365958"></a>

## FMarkerSyncData::GetMarkerSyncPositionFromMarkerIndicies

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 648 · prototype

```
FMarkerSyncAnimPosition FMarkerSyncData::GetMarkerSyncPositionFromMarkerIndicies(int32 PrevMarker,int32 NextMarker,float CurrentTime,float SequenceLength,const UMirrorDataTable * MirrorTable=nullptr) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315396)

<a id="sym-1365959"></a>

## FMarkerSyncData::CollectUniqueNames

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 650 · prototype

```
void FMarkerSyncData::CollectUniqueNames()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315397)

<a id="sym-1365960"></a>

## FMarkerSyncData::CollectMarkersInRange

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 653 · prototype

```
void FMarkerSyncData::CollectMarkersInRange(float PrevPosition,float NewPosition,TArray<FPassedMarker> & OutMarkersPassedThisTick,float TotalDeltaMove)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315398)

<a id="sym-1365961"></a>

## FMarkerSyncData::CollectMarkersInRange

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 654 · prototype

```
void FMarkerSyncData::CollectMarkersInRange(float PrevPosition,float NewPosition,TArray<FPassedMarker> & OutMarkersPassedThisTick,float TotalDeltaMove,const UMirrorDataTable * MirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315400)

<a id="sym-1365962"></a>

## FAnimWeight::IsRelevant

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 666 · function

```
bool FAnimWeight::IsRelevant(float InWeight)
```

AST · строки 666–669

```
668 Возвращает (InWeight > ZERO_ANIMWEIGHT_THRESH)
```

<a id="sym-1365963"></a>

## FAnimWeight::IsFullWeight

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 672 · function

```
bool FAnimWeight::IsFullWeight(float InWeight)
```

AST · строки 672–675

```
674 Возвращает (InWeight >= (1.f - ZERO_ANIMWEIGHT_THRESH))
```

<a id="sym-1365964"></a>

## FAnimWeight::GetSmallestRelevantWeight

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 678 · function

```
float FAnimWeight::GetSmallestRelevantWeight()
```

AST · строки 678–681

```
680 Возвращает 2.f * ZERO_ANIMWEIGHT_THRESH
```

<a id="sym-1365965"></a>

## FAnimKeyHelper::FAnimKeyHelper

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 717 · function

```
FAnimKeyHelper::FAnimKeyHelper(float InLength,int32 InNumKeys)
```

AST · строки 717–720

```
718 Инициализирует — : Length(InLength) , NumKeys(InNumKeys)
720 Пустое тело функции.
```

<a id="sym-1365966"></a>

## FAnimKeyHelper::TimePerKey

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 722 · function

```
float FAnimKeyHelper::TimePerKey() const
```

AST · строки 722–725

```
724 Возвращает (NumKeys > 1) ? Length / (float)(NumKeys - 1) : MINIMUM_ANIMATION_LENGTH
```

<a id="sym-1365967"></a>

## FAnimKeyHelper::KeysPerSecond

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 728 · function

```
float FAnimKeyHelper::KeysPerSecond() const
```

AST · строки 728–731

```
730 Возвращает NumKeys > 0 ? (float(NumKeys - 1) / Length) : 0.0f
```

<a id="sym-1365968"></a>

## FAnimKeyHelper::LastKey

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 733 · function

```
int32 FAnimKeyHelper::LastKey() const
```

AST · строки 733–736

```
735 Возвращает (NumKeys > 1) ? NumKeys - 1 : 0
```

<a id="sym-1365969"></a>

## FAnimKeyHelper::GetLength

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 738 · function

```
float FAnimKeyHelper::GetLength() const
```

AST · строки 738–741

```
740 Возвращает Length
```

<a id="sym-1365970"></a>

## FAnimKeyHelper::GetNumKeys

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 743 · function

```
int32 FAnimKeyHelper::GetNumKeys() const
```

AST · строки 743–746

```
745 Возвращает NumKeys
```

<a id="sym-1365971"></a>

## FAxisOption::GetAxisVector

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 770 · function

```
FVector FAxisOption::GetAxisVector(const TEnumAsByte<EAxisOption::Type> InAxis,const FVector & CustomAxis)
```

AST · строки 770–791

```
772 Выбор ветви — switch (InAxis)
774   Ветка EAxisOption::X
775     Возвращает FVector::ForwardVector
776   Ветка EAxisOption::X_Neg
777     Возвращает -FVector::ForwardVector
778   Ветка EAxisOption::Y
779     Возвращает FVector::RightVector
780   Ветка EAxisOption::Y_Neg
781     Возвращает -FVector::RightVector
782   Ветка EAxisOption::Z
783     Возвращает FVector::UpVector
784   Ветка EAxisOption::Z_Neg
785     Возвращает -FVector::UpVector
786   Ветка EAxisOption::Custom
787     Возвращает CustomAxis
790 Возвращает FVector::ForwardVector
```

<a id="sym-1365972"></a>

## FAxisOption::GetAxisVector

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 793 · function

```
FVector FAxisOption::GetAxisVector(const TEnumAsByte<EAxisOption::Type> InAxis)
```

Возвращает результат GetAxisVector с аргументами InAxis, FVector::ForwardVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает GetAxisVector(InAxis, FVector::ForwardVector)
```

<a id="sym-1365973"></a>

## FTrackToSkeletonMap::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 823 · prototype

```
FTrackToSkeletonMap::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365974"></a>

## FTrackToSkeletonMap::FTrackToSkeletonMap

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 830 · function

```
FTrackToSkeletonMap::FTrackToSkeletonMap()
```

AST · строки 830–833

```
831 Инициализирует — : BoneTreeIndex(0)
832 Пустое тело функции.
```

<a id="sym-1365975"></a>

## FTrackToSkeletonMap::FTrackToSkeletonMap

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 835 · function

```
FTrackToSkeletonMap::FTrackToSkeletonMap(int32 InBoneTreeIndex)
```

AST · строки 835–838

```
836 Инициализирует — : BoneTreeIndex(InBoneTreeIndex)
837 Пустое тело функции.
```

<a id="sym-1365976"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 840 · function

```
FArchive & operator <<(FArchive & Ar,FTrackToSkeletonMap & Item)
```

Границы Ctags · строки 840–843

```
842 Возвращает Ar << Item.BoneTreeIndex
```

<a id="sym-1365977"></a>

## FRawAnimSequenceTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 854 · prototype

```
FRawAnimSequenceTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1365978"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 869 · function

```
FArchive & operator <<(FArchive & Ar,FRawAnimSequenceTrack & T)
```

Границы Ctags · строки 869–880

```
871 Вызывает T.PosKeys.BulkSerialize(Ar)
872 Вызывает T.RotKeys.BulkSerialize(Ar)
874 Если (Ar.UEVer() >= VER_UE4_ANIM_SUPPORT_NONUNIFORM_SCALE_ANIMATION)
876   Вызывает T.ScaleKeys.BulkSerialize(Ar)
879 Возвращает Ar
```

<a id="sym-1365979"></a>

## FRawAnimSequenceTrack::ContainsNaN

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 882 · function

```
bool FRawAnimSequenceTrack::ContainsNaN() const
```

AST · строки 882–907

```
884 Объявляет — bool bContainsNaN = false;
886 Объявляет — auto CheckForNan = [&bContainsNaN](const auto& Keys) -> bool { if (!bContainsNaN) { for (const auto& Key : Keys) { if (Key.ContainsNaN()) return true; } return false; } return true; };
902 Записывает в bContainsNaN значение CheckForNan(PosKeys)
903 Записывает в bContainsNaN значение CheckForNan(RotKeys)
904 Записывает в bContainsNaN значение CheckForNan(ScaleKeys)
906 Возвращает bContainsNaN
```

<a id="sym-1365980"></a>

## FRawAnimSequenceTrack::ContainsNaN::__anon1913662a0302

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 887 · function

```
bool FRawAnimSequenceTrack::ContainsNaN::__anon1913662a0302(const auto& Keys)
```

Лямбда AST · строки 887–900

```
886 Захват лямбды — [&bContainsNaN]
888 Если (!bContainsNaN)
890   Перебор — for (const auto& Key : Keys)
892     Если (Key.ContainsNaN())
893       Возвращает true
896   Возвращает false
899 Возвращает true
```

<a id="sym-1365981"></a>

## FRawAnimSequenceTrack::Serialize

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 909 · function

```
bool FRawAnimSequenceTrack::Serialize(FArchive & Ar)
```

AST · строки 909–922

```
911 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
914 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RawAnimSequenceTrackSerializer)
916   Возвращает false
919 Операция — Ar << *this
921 Возвращает true
```

<a id="sym-1365982"></a>

## URawAnimSequenceTrackExtensions::GetPositionalKeys

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 943 · function

```
TArray<FVector> URawAnimSequenceTrackExtensions::GetPositionalKeys(const FRawAnimSequenceTrack & Track)
```

AST · строки 943–952

```
945 Объявляет — TArray<FVector> Keys;
946 Вызывает Algo::Transform(Track.PosKeys, Keys, [](FVector3f FloatKey) { return FVector(FloatKey); })
951 Возвращает Keys
```

<a id="sym-1365983"></a>

## URawAnimSequenceTrackExtensions::GetPositionalKeys::__anon1913662a0502

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 947 · function

```
URawAnimSequenceTrackExtensions::GetPositionalKeys::__anon1913662a0502(FVector3f FloatKey)
```

Лямбда AST · строки 947–949

```
946 Захват лямбды — []
948 Возвращает FVector(FloatKey)
```

<a id="sym-1365984"></a>

## URawAnimSequenceTrackExtensions::GetRotationalKeys

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 958 · function

```
TArray<FQuat> URawAnimSequenceTrackExtensions::GetRotationalKeys(const FRawAnimSequenceTrack & Track)
```

AST · строки 958–967

```
960 Объявляет — TArray<FQuat> Keys;
961 Вызывает Algo::Transform(Track.RotKeys, Keys, [](FQuat4f FloatKey) { return FQuat(FloatKey); })
966 Возвращает Keys
```

<a id="sym-1365985"></a>

## URawAnimSequenceTrackExtensions::GetRotationalKeys::__anon1913662a0602

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 962 · function

```
URawAnimSequenceTrackExtensions::GetRotationalKeys::__anon1913662a0602(FQuat4f FloatKey)
```

Лямбда AST · строки 962–964

```
961 Захват лямбды — []
963 Возвращает FQuat(FloatKey)
```

<a id="sym-1365986"></a>

## URawAnimSequenceTrackExtensions::GetScaleKeys

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 973 · function

```
TArray<FVector> URawAnimSequenceTrackExtensions::GetScaleKeys(const FRawAnimSequenceTrack & Track)
```

AST · строки 973–982

```
975 Объявляет — TArray<FVector> Keys;
976 Вызывает Algo::Transform(Track.ScaleKeys, Keys, [](FVector3f FloatKey) { return FVector(FloatKey); })
981 Возвращает Keys
```

<a id="sym-1365987"></a>

## URawAnimSequenceTrackExtensions::GetScaleKeys::__anon1913662a0702

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 977 · function

```
URawAnimSequenceTrackExtensions::GetScaleKeys::__anon1913662a0702(FVector3f FloatKey)
```

Лямбда AST · строки 977–979

```
976 Захват лямбды — []
978 Возвращает FVector(FloatKey)
```

<a id="sym-1365988"></a>

## FBoneData::GetParent

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 1020 · function

```
int32 FBoneData::GetParent() const
```

AST · строки 1020–1023

```
1022 Возвращает GetDepth() ? BonesToRoot[0] : -1
```

<a id="sym-1365989"></a>

## FBoneData::GetDepth

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 1026 · function

```
int32 FBoneData::GetDepth() const
```

Возвращает результат BonesToRoot.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1026–1029

```
1028 Возвращает BonesToRoot.Num()
```

<a id="sym-1365990"></a>

## FBoneData::IsEndEffector

Source/Runtime/Engine/Public/Animation/AnimTypes.h, строка 1032 · function

```
bool FBoneData::IsEndEffector() const
```

AST · строки 1032–1035

```
1034 Возвращает Children.Num() == 0
```

<a id="sym-1365991"></a>

## UE::Anim::Decompression::DecompressPose

Source/Runtime/Engine/Public/Animation/AnimationDecompression.h, строка 15 · prototype

```
void UE::Anim::Decompression::DecompressPose(FCompactPose & OutPose,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,const TArray<FTransform> & RetargetTransforms,const FRootMotionReset & RootMotionReset)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315439)

<a id="sym-1365992"></a>

## UE::Anim::Decompression::DecompressPose

Source/Runtime/Engine/Public/Animation/AnimationDecompression.h, строка 22 · prototype

```
void UE::Anim::Decompression::DecompressPose(FCompactPose & OutPose,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,FName RetargetSource,const FRootMotionReset & RootMotionReset)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315438)

<a id="sym-1365993"></a>

## UE::Anim::FAnimNotifyAssetPlayerInstanceContext::FAnimNotifyAssetPlayerInstanceContext

Source/Runtime/Engine/Public/Animation/AnimationInstanceScope.h, строка 16 · prototype

```
UE::Anim::FAnimNotifyAssetPlayerInstanceContext::FAnimNotifyAssetPlayerInstanceContext(const uint32 InAssetPlayerInstanceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1365994"></a>

## FLoadedAnimationChunk::FLoadedAnimationChunk

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 32 · function

```
FLoadedAnimationChunk::FLoadedAnimationChunk()
```

AST · строки 32–39

```
33 Инициализирует — : CompressedAnimData(nullptr) , IORequest(nullptr) , RequestStart(-1.0) , Index(0) , bOwnsCompressedData(false)
38 Пустое тело функции.
```

<a id="sym-1365995"></a>

## FLoadedAnimationChunk::~FLoadedAnimationChunk

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 41 · function

```
FLoadedAnimationChunk::~FLoadedAnimationChunk()
```

AST · строки 41–44

```
43 Вызывает checkf(CompressedAnimData == nullptr, TEXT("Animation chunk compressed data ptr not null (%p), Index: %u"), CompressedAnimData.Load(), Index)
```

<a id="sym-1365996"></a>

## FLoadedAnimationChunk::CleanUpIORequest

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 46 · prototype

```
void FLoadedAnimationChunk::CleanUpIORequest()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315614)

<a id="sym-1365997"></a>

## FStreamingAnimationData::FStreamingAnimationData

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 54 · prototype

```
FStreamingAnimationData::FStreamingAnimationData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315615)

<a id="sym-1365998"></a>

## FStreamingAnimationData::~FStreamingAnimationData

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 55 · prototype

```
FStreamingAnimationData::~FStreamingAnimationData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315616)

<a id="sym-1365999"></a>

## FStreamingAnimationData::FreeResources

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 58 · prototype

```
void FStreamingAnimationData::FreeResources()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315617)

Комментарий исходника

```
Frees streaming animation data resources, blocks pending async IO requests
```

<a id="sym-1366000"></a>

## FStreamingAnimationData::Initialize

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 65 · prototype

```
bool FStreamingAnimationData::Initialize(UAnimStreamable * InStreamableAnim,FAnimationStreamingManager * InAnimationStreamingManager)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315618)

Комментарий исходника

```
Sets up the streaming wave data and loads the first chunk of animation for instant play

@param Anim	The streamable animation we are managing
```

