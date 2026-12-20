# Записи 1299001–1300000

[По модулям](README.md) · [Предыдущий том](symbols-1299.md) · [Следующий том](symbols-1301.md)

<a id="sym-1299001"></a>

## FTTEventTrack::GetFunctionName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 103 · function

```
FName FTTEventTrack::GetFunctionName() const
```

AST · строки 103–103

```
103 Возвращает FunctionName
```

<a id="sym-1299002"></a>

## FTTEventTrack::SetTrackName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 104 · prototype

```
void FTTEventTrack::SetTrackName(FName NewTrackName,UTimelineTemplate * OwningTimeline)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358198)

<a id="sym-1299003"></a>

## FTTEventTrack::FTTEventTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 106 · function

```
FTTEventTrack::FTTEventTrack()
```

AST · строки 106–109

```
107 Инициализирует — : FTTTrackBase() , CurveKeys(nullptr)
109 Пустое тело функции.
```

<a id="sym-1299004"></a>

## FTTPropertyTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 115 · function

```
FTTPropertyTrack::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 115–117

```
117 Возвращает PropertyName
```

<a id="sym-1299005"></a>

## FTTPropertyTrack::SetTrackName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 118 · prototype

```
void FTTPropertyTrack::SetTrackName(FName NewTrackName,UTimelineTemplate * OwningTimeline)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358199)

<a id="sym-1299006"></a>

## FTTFloatTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 129 · prototype

```
FTTFloatTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1299007"></a>

## FTTFloatTrack::operator ==

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 136 · prototype

```
bool FTTFloatTrack::operator ==(const FTTFloatTrack & T2) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358202)

Комментарий исходника

```
Determine if Tracks are the same
```

<a id="sym-1299008"></a>

## FTTFloatTrack::FTTFloatTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 138 · function

```
FTTFloatTrack::FTTFloatTrack()
```

AST · строки 138–141

```
139 Инициализирует — : FTTPropertyTrack() , CurveFloat(nullptr)
141 Пустое тело функции.
```

<a id="sym-1299009"></a>

## FTTVectorTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 149 · prototype

```
FTTVectorTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1299010"></a>

## FTTVectorTrack::operator ==

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 156 · prototype

```
bool FTTVectorTrack::operator ==(const FTTVectorTrack & T2) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358203)

Комментарий исходника

```
Determine if Tracks are the same
```

<a id="sym-1299011"></a>

## FTTVectorTrack::FTTVectorTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 158 · function

```
FTTVectorTrack::FTTVectorTrack()
```

AST · строки 158–161

```
159 Инициализирует — : FTTPropertyTrack() , CurveVector(nullptr)
161 Пустое тело функции.
```

<a id="sym-1299012"></a>

## FTTLinearColorTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 169 · prototype

```
FTTLinearColorTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1299013"></a>

## FTTLinearColorTrack::operator ==

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 176 · prototype

```
bool FTTLinearColorTrack::operator ==(const FTTLinearColorTrack & T2) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358204)

Комментарий исходника

```
Determine if Tracks are the same
```

<a id="sym-1299014"></a>

## FTTLinearColorTrack::FTTLinearColorTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 178 · function

```
FTTLinearColorTrack::FTTLinearColorTrack()
```

AST · строки 178–181

```
179 Инициализирует — : FTTPropertyTrack() , CurveLinearColor(nullptr)
181 Пустое тело функции.
```

<a id="sym-1299015"></a>

## UTimelineTemplate::FindFloatTrackIndex

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 242 · prototype

```
int32 UTimelineTemplate::FindFloatTrackIndex(FName FloatTrackName) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358175)

Комментарий исходника

```
Find the index of a float track
```

<a id="sym-1299016"></a>

## UTimelineTemplate::FindVectorTrackIndex

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 245 · prototype

```
int32 UTimelineTemplate::FindVectorTrackIndex(FName VectorTrackName) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358176)

Комментарий исходника

```
Find the index of a vector track
```

<a id="sym-1299017"></a>

## UTimelineTemplate::FindEventTrackIndex

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 248 · prototype

```
int32 UTimelineTemplate::FindEventTrackIndex(FName EventTrackName) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358177)

Комментарий исходника

```
Find the index of an event track
```

<a id="sym-1299018"></a>

## UTimelineTemplate::FindLinearColorTrackIndex

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 251 · prototype

```
int32 UTimelineTemplate::FindLinearColorTrackIndex(FName ColorTrackName) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358178)

Комментарий исходника

```
Find the index of a linear color track
```

<a id="sym-1299019"></a>

## UTimelineTemplate::IsNewTrackNameValid

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 254 · prototype

```
bool UTimelineTemplate::IsNewTrackNameValid(FName NewTrackName) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358179)

Комментарий исходника

```
@return true if a name is valid for a new track (it isn't already in use)
```

<a id="sym-1299020"></a>

## UTimelineTemplate::GetUpdateFunctionName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 257 · function

```
FName UTimelineTemplate::GetUpdateFunctionName() const
```

AST · строки 257–257

```
257 Возвращает UpdateFunctionName
```

<a id="sym-1299021"></a>

## UTimelineTemplate::GetFinishedFunctionName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 260 · function

```
FName UTimelineTemplate::GetFinishedFunctionName() const
```

AST · строки 260–260

```
260 Возвращает FinishedFunctionName
```

<a id="sym-1299022"></a>

## UTimelineTemplate::SetMetaData

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 263 · prototype

```
void UTimelineTemplate::SetMetaData(FName Key,FString Value)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358182)

Комментарий исходника

```
Set a metadata value on the timeline
```

<a id="sym-1299023"></a>

## UTimelineTemplate::GetMetaData

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 266 · prototype

```
const FString & UTimelineTemplate::GetMetaData(FName Key) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358181)

Комментарий исходника

```
Gets a metadata value on the timeline; asserts if the value isn't present.  Check for validiy using FindMetaDataEntryIndexForKey.
```

<a id="sym-1299024"></a>

## UTimelineTemplate::RemoveMetaData

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 269 · prototype

```
void UTimelineTemplate::RemoveMetaData(FName Key)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358183)

Комментарий исходника

```
Clear metadata value on the timeline
```

<a id="sym-1299025"></a>

## UTimelineTemplate::FindMetaDataEntryIndexForKey

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 272 · prototype

```
int32 UTimelineTemplate::FindMetaDataEntryIndexForKey(FName Key) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358180)

Комментарий исходника

```
Find the index in the array of a timeline entry
```

<a id="sym-1299026"></a>

## UTimelineTemplate::GetVariableName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 275 · function

```
FName UTimelineTemplate::GetVariableName() const
```

AST · строки 275–275

```
275 Возвращает VariableName
```

<a id="sym-1299027"></a>

## UTimelineTemplate::GetDirectionPropertyName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 278 · function

```
FName UTimelineTemplate::GetDirectionPropertyName() const
```

AST · строки 278–278

```
278 Возвращает DirectionPropertyName
```

<a id="sym-1299028"></a>

## UTimelineTemplate::MakeUniqueCurveName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 281 · prototype

```
FString UTimelineTemplate::MakeUniqueCurveName(UObject * Obj,UObject * InOuter)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358184)

Комментарий исходника

```
Create a new unique name for a curve
```

<a id="sym-1299029"></a>

## UTimelineTemplate::TimelineVariableNameToTemplateName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 283 · prototype

```
FString UTimelineTemplate::TimelineVariableNameToTemplateName(FName Name)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358185)

<a id="sym-1299030"></a>

## UTimelineTemplate::GetAllCurves

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 285 · prototype

```
void UTimelineTemplate::GetAllCurves(TSet<class UCurveBase * > & InOutCurves) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358191)

<a id="sym-1299031"></a>

## UTimelineTemplate::GetDisplayTrackId

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 287 · prototype

```
FTTTrackId UTimelineTemplate::GetDisplayTrackId(int32 DisplayTrackIndex)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358192)

<a id="sym-1299032"></a>

## UTimelineTemplate::GetNumDisplayTracks

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 288 · prototype

```
int32 UTimelineTemplate::GetNumDisplayTracks() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358193)

<a id="sym-1299033"></a>

## UTimelineTemplate::RemoveDisplayTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 289 · prototype

```
void UTimelineTemplate::RemoveDisplayTrack(int32 DisplayTrackIndex)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358194)

<a id="sym-1299034"></a>

## UTimelineTemplate::MoveDisplayTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 290 · prototype

```
void UTimelineTemplate::MoveDisplayTrack(int32 DisplayTrackIndex,int32 DirectionDelta)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358195)

<a id="sym-1299035"></a>

## UTimelineTemplate::AddDisplayTrack

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 291 · prototype

```
void UTimelineTemplate::AddDisplayTrack(FTTTrackId NewTrackId)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358196)

<a id="sym-1299036"></a>

## UTimelineTemplate::PostDuplicate

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 295 · prototype

```
void UTimelineTemplate::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358190)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1299037"></a>

## UTimelineTemplate::PostEditImport

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 296 · prototype

```
void UTimelineTemplate::PostEditImport()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358189)

<a id="sym-1299038"></a>

## UTimelineTemplate::PostLoad

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 297 · prototype

```
void UTimelineTemplate::PostLoad()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358187)

<a id="sym-1299039"></a>

## UTimelineTemplate::Rename

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 298 · prototype

```
bool UTimelineTemplate::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358188)

<a id="sym-1299040"></a>

## UTimelineTemplate::Serialize

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 299 · prototype

```
void UTimelineTemplate::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358186)

<a id="sym-1299041"></a>

## UTimelineTemplate::PostInitProperties

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 300 · prototype

```
void UTimelineTemplate::PostInitProperties()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358173)

<a id="sym-1299042"></a>

## UTimelineTemplate::UpdateCachedNames

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 305 · prototype

```
void UTimelineTemplate::UpdateCachedNames()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358174)

Комментарий исходника

```
Helper function to make sure all the cached FNames for the timeline template are updated relative to the current name of the template.
```

<a id="sym-1299043"></a>

## FUpdateTimelineCachedNames::Execute

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 338 · function

```
void FUpdateTimelineCachedNames::Execute(UTimelineTemplate * TimelineTemplate)
```

Передаёт управление TimelineTemplate->UpdateCachedNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает TimelineTemplate->UpdateCachedNames()
```

<a id="sym-1299044"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 7 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FTimerDynamicDelegate)
```

Явное объявление · строки 7–7

```
Объявляет одноадресный делегат. Аргументы объявления — (FTimerDynamicDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1299045"></a>

## FTimerHandle::FTimerHandle

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 18 · function

```
FTimerHandle::FTimerHandle()
```

AST · строки 18–21

```
19 Инициализирует — : Handle(0)
20 Пустое тело функции.
```

<a id="sym-1299046"></a>

## FTimerHandle::IsValid

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 24 · function

```
bool FTimerHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда 0.

AST · строки 24–27

```
26 Возвращает Handle != 0
```

<a id="sym-1299047"></a>

## FTimerHandle::Invalidate

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 30 · function

```
void FTimerHandle::Invalidate()
```

Выполняет присваивание Handle из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Handle значение 0
```

<a id="sym-1299048"></a>

## FTimerHandle::operator ==

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 35 · function

```
bool FTimerHandle::operator ==(const FTimerHandle & Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 35–38

```
37 Возвращает Handle == Other.Handle
```

<a id="sym-1299049"></a>

## FTimerHandle::operator !=

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 40 · function

```
bool FTimerHandle::operator !=(const FTimerHandle & Other) const
```

Результат определяет оператор != для левого операнда Handle и правого операнда Other.Handle.

AST · строки 40–43

```
42 Возвращает Handle != Other.Handle
```

<a id="sym-1299050"></a>

## FTimerHandle::ToString

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 45 · function

```
FString FTimerHandle::ToString() const
```

AST · строки 45–48

```
47 Возвращает FString::Printf(TEXT("%llx"), Handle)
```

<a id="sym-1299051"></a>

## FTimerHandle::SetIndexAndSerialNumber

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 59 · function

```
void FTimerHandle::SetIndexAndSerialNumber(int32 Index,uint64 SerialNumber)
```

AST · строки 59–64

```
61 Вызывает check(Index >= 0 && Index < MaxIndex)
62 Вызывает check(SerialNumber < MaxSerialNumber)
63 Записывает в Handle значение (SerialNumber << IndexBits) | (uint64)(uint32)Index
```

<a id="sym-1299052"></a>

## FTimerHandle::GetIndex

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 66 · function

```
int32 FTimerHandle::GetIndex() const
```

AST · строки 66–69

```
68 Возвращает (int32)(Handle & (uint64)(MaxIndex - 1))
```

<a id="sym-1299053"></a>

## FTimerHandle::GetSerialNumber

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 71 · function

```
uint64 FTimerHandle::GetSerialNumber() const
```

AST · строки 71–74

```
73 Возвращает Handle >> IndexBits
```

<a id="sym-1299054"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Engine/TimerHandle.h, строка 79 · function

```
uint32 GetTypeHash(const FTimerHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает GetTypeHash(InHandle.Handle)
```

<a id="sym-1299055"></a>

## FTitleSafeZoneArea::FTitleSafeZoneArea

Source/Runtime/Engine/Classes/Engine/TitleSafeZone.h, строка 35 · function

```
FTitleSafeZoneArea::FTitleSafeZoneArea()
```

AST · строки 35–41

```
36 Инициализирует — : MaxPercentX(0) , MaxPercentY(0) , RecommendedPercentX(0) , RecommendedPercentY(0)
40 Пустое тело функции.
```

<a id="sym-1299056"></a>

## FToonProfileStruct::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 26 · prototype

```
FToonProfileStruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1299057"></a>

## FToonProfileStruct::FToonProfileStruct

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 140 · prototype

```
FToonProfileStruct::FToonProfileStruct()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348708)

<a id="sym-1299058"></a>

## FToonProfileStruct::Invalidate

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 142 · function

```
void FToonProfileStruct::Invalidate()
```

AST · строки 142–145

```
144 Записывает в *this значение FToonProfileStruct()
```

<a id="sym-1299059"></a>

## FToonProfileStruct::GetShadowExtinctionCoefficientInInvCentimeter

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 147 · function

```
float FToonProfileStruct::GetShadowExtinctionCoefficientInInvCentimeter() const
```

AST · строки 147–151

```
150 Возвращает ShadowExtinctionCoefficient * (1.0f / 100.0f)
```

<a id="sym-1299060"></a>

## UToonProfile::BeginDestroy

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 170 · prototype

```
void UToonProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348712)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1299061"></a>

## UToonProfile::PostDuplicate

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 171 · prototype

```
void UToonProfile::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348717)

<a id="sym-1299062"></a>

## UToonProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 173 · prototype

```
void UToonProfile::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348714)

<a id="sym-1299063"></a>

## UToonProfile::CanEditChange

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 174 · prototype

```
bool UToonProfile::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348716)

<a id="sym-1299064"></a>

## ToonProfile::UpdateToonProfileTextureAtlas

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 182 · prototype

```
void ToonProfile::UpdateToonProfileTextureAtlas(FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348723)

Комментарий исходника

```
Atlas - Initializes or updates the contents of the toon profile texture.
```

<a id="sym-1299065"></a>

## ToonProfile::GetToonProfileTextureAtlas

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 185 · prototype

```
FRHITexture * ToonProfile::GetToonProfileTextureAtlas()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348721)

Комментарий исходника

```
Atlas - Returns the toon profile texture if it exists, or null.
```

<a id="sym-1299066"></a>

## ToonProfile::GetToonProfileTextureAtlasWithFallback

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 188 · prototype

```
FRHITexture * ToonProfile::GetToonProfileTextureAtlasWithFallback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348722)

Комментарий исходника

```
Atlas - Returns the toon profile texture if it exists, or black.
```

<a id="sym-1299067"></a>

## ToonProfile::AddOrUpdateProfile

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 191 · prototype

```
int32 ToonProfile::AddOrUpdateProfile(const UToonProfile * InProfile,const FGuid & InGuid,const FToonProfileStruct InSettings)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348720)

Комментарий исходника

```
Profile - Initializes or updates the contents of the toon profile texture.
```

<a id="sym-1299068"></a>

## ToonProfile::GetToonProfileParameterName

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 194 · prototype

```
FName ToonProfile::GetToonProfileParameterName(const UToonProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348718)

Комментарий исходника

```
Profile - Returns the toon profile ID shader parameter name
```

<a id="sym-1299069"></a>

## ToonProfile::GetToonProfileId

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 197 · prototype

```
float ToonProfile::GetToonProfileId(const UToonProfile * In)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348719)

Комментарий исходника

```
Profile - Returns the toon profile ID for a given toon Profile object in [0, 255]
```

<a id="sym-1299070"></a>

## ToonProfile::CreateToonProfileParameterName

Source/Runtime/Engine/Classes/Engine/ToonProfile.h, строка 200 · prototype

```
FName ToonProfile::CreateToonProfileParameterName(UToonProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348725)

Комментарий исходника

```
Profile - Returns the shader parameter name for a toon profile.
```

<a id="sym-1299071"></a>

## ATriggerBase::GetCollisionComponent

Source/Runtime/Engine/Classes/Engine/TriggerBase.h, строка 32 · function

```
UShapeComponent * ATriggerBase::GetCollisionComponent() const
```

AST · строки 32–32

```
32 Возвращает CollisionComponent
```

<a id="sym-1299072"></a>

## ATriggerBase::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/TriggerBase.h, строка 36 · function

```
UBillboardComponent * ATriggerBase::GetSpriteComponent() const
```

AST · строки 36–36

```
36 Возвращает SpriteComponent
```

<a id="sym-1299073"></a>

## ATriggerBox::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/TriggerBox.h, строка 20 · prototype

```
void ATriggerBox::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358349)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1299074"></a>

## ATriggerCapsule::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/TriggerCapsule.h, строка 20 · prototype

```
void ATriggerCapsule::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358346)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1299075"></a>

## ATriggerSphere::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/TriggerSphere.h, строка 20 · prototype

```
void ATriggerSphere::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358352)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1299076"></a>

## ATriggerVolume::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Engine/TriggerVolume.h, строка 18 · prototype

```
void ATriggerVolume::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358356)

<a id="sym-1299077"></a>

## UTwitterIntegrationBase::Init

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 45 · prototype

```
void UTwitterIntegrationBase::Init()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349558)

Комментарий исходника

```
Perform any needed initialization
```

<a id="sym-1299078"></a>

## UTwitterIntegrationBase::CanShowTweetUI

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 51 · prototype

```
bool UTwitterIntegrationBase::CanShowTweetUI()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349562)

Комментарий исходника

```
@return true if the user is allowed to use the Tweet UI
```

<a id="sym-1299079"></a>

## UTwitterIntegrationBase::ShowTweetUI

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 64 · prototype

```
bool UTwitterIntegrationBase::ShowTweetUI(const FString & InitialMessage=TEXT (""),const FString & URL=TEXT (""),const FString & Picture=TEXT (""))
```

[Разбор связанной реализации](symbols-1350.md#sym-1349563)

Комментарий исходника

```
Kicks off a tweet, using the platform to show the UI. If this returns false, or you are on a platform that doesn't support the UI,
you can use the TwitterRequest method to perform a manual tweet using the Twitter API

@param InitialMessage [optional] Initial message to show
@param URL [optional] URL to attach to the tweet
@param Picture [optional] Name of a picture (stored locally, platform subclass will do the searching for it) to add to the tweet

@return true if a UI was displayed for the user to interact with, and a TID_TweetUIComplete will be sent
```

<a id="sym-1299080"></a>

## UTwitterIntegrationBase::AuthorizeAccounts

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 73 · prototype

```
bool UTwitterIntegrationBase::AuthorizeAccounts()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349559)

Комментарий исходника

```
Starts the process of authorizing the local user(s). When TID_AuthorizeComplete is called, then GetNumAccounts() 
will return a valid number of accounts

@return true if the authorization process started, and TID_AuthorizeComplete delegates will be called
```

<a id="sym-1299081"></a>

## UTwitterIntegrationBase::GetNumAccounts

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 79 · prototype

```
int32 UTwitterIntegrationBase::GetNumAccounts()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349560)

Комментарий исходника

```
@return The number of accounts that were authorized
```

<a id="sym-1299082"></a>

## UTwitterIntegrationBase::GetAccountName

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 85 · prototype

```
FString UTwitterIntegrationBase::GetAccountName(int32 AccountIndex)
```

Комментарий исходника

```
@return the display name of the given Twitter account
```

<a id="sym-1299083"></a>

## UTwitterIntegrationBase::TwitterRequest

Source/Runtime/Engine/Classes/Engine/TwitterIntegrationBase.h, строка 98 · prototype

```
bool UTwitterIntegrationBase::TwitterRequest(const FString & URL,const TArray<FString> & ParamKeysAndValues,enum ETwitterRequestMethod RequestMethod,int32 AccountIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349564)

Комментарий исходника

```
Kicks off a generic twitter request

@param URL The URL for the twitter request
@param KeysAndValues The extra parameters to pass to the request (request specific). Separate keys and values: < "key1", "value1", "key2", "value2" >
@param Method The method for this request (get, post, delete)
@param AccountIndex A user index if an account is needed, or -1 if an account isn't needed for the request

@return true the request was sent off, and a TID_RequestComplete
```

<a id="sym-1299084"></a>

## UUserDefinedEnum::Serialize

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 46 · prototype

```
void UUserDefinedEnum::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359309)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1299085"></a>

## UUserDefinedEnum::GenerateFullEnumName

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 56 · prototype

```
FString UUserDefinedEnum::GenerateFullEnumName(const TCHAR * InEnumName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359310)

Комментарий исходника

```
Generates full enum name give enum name.
For UUserDefinedEnum full enumerator name has form: '<enumeration path>::<short, user defined enumerator name>'

@param InEnumName Enum name.
@return Full enum name.
```

<a id="sym-1299086"></a>

## UUserDefinedEnum::ResolveEnumerator

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 64 · prototype

```
int64 UUserDefinedEnum::ResolveEnumerator(FArchive & Ar,int64 EnumeratorValue) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359321)

Комментарий исходника

```
Try to update value in enum variable after an enum's change.

@param EnumeratorIndex	old index
@return	new index
```

<a id="sym-1299087"></a>

## UUserDefinedEnum::GetDisplayNameTextByIndex

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 67 · prototype

```
FText UUserDefinedEnum::GetDisplayNameTextByIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359322)

Комментарий исходника

```
Overridden to read DisplayNameMap
```

<a id="sym-1299088"></a>

## UUserDefinedEnum::GetAuthoredNameStringByIndex

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 68 · prototype

```
FString UUserDefinedEnum::GetAuthoredNameStringByIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359323)

<a id="sym-1299089"></a>

## UUserDefinedEnum::SetEnums

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 70 · prototype

```
bool UUserDefinedEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,ECppForm InCppForm,UEnum::EUnderlyingType InUnderlyingType,EEnumFlags InFlags,EAddMaxKeyIfMissing bAddMaxKeyIfMissing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1299090"></a>

## UUserDefinedEnum::Rename

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 74 · prototype

```
bool UUserDefinedEnum::Rename(const TCHAR * NewName=NULL,UObject * NewOuter=NULL,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359311)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1299091"></a>

## UUserDefinedEnum::PostDuplicate

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 75 · prototype

```
void UUserDefinedEnum::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359312)

<a id="sym-1299092"></a>

## UUserDefinedEnum::PostLoad

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 76 · prototype

```
void UUserDefinedEnum::PostLoad()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359314)

<a id="sym-1299093"></a>

## UUserDefinedEnum::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 77 · prototype

```
bool UUserDefinedEnum::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359313)

<a id="sym-1299094"></a>

## UUserDefinedEnum::PostEditUndo

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 78 · prototype

```
void UUserDefinedEnum::PostEditUndo()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359315)

<a id="sym-1299095"></a>

## UUserDefinedEnum::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 79 · prototype

```
void UUserDefinedEnum::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359316)

<a id="sym-1299096"></a>

## UUserDefinedEnum::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 80 · prototype

```
void UUserDefinedEnum::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359317)

<a id="sym-1299097"></a>

## UUserDefinedEnum::PreSaveRoot

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 81 · prototype

```
void UUserDefinedEnum::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359318)

<a id="sym-1299098"></a>

## UUserDefinedEnum::PostSaveRoot

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 82 · prototype

```
void UUserDefinedEnum::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359319)

<a id="sym-1299099"></a>

## UUserDefinedEnum::GenerateNewEnumeratorName

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 85 · prototype

```
FString UUserDefinedEnum::GenerateNewEnumeratorName()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359320)

<a id="sym-1299100"></a>

## UUserDefinedEnum::GetCookedMetaDataClass

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 90 · prototype

```
TSubclassOf<UEnumCookedMetaData> UUserDefinedEnum::GetCookedMetaDataClass() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359325)

<a id="sym-1299101"></a>

## UUserDefinedEnum::NewCookedMetaData

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 93 · prototype

```
UEnumCookedMetaData * UUserDefinedEnum::NewCookedMetaData()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359326)

<a id="sym-1299102"></a>

## UUserDefinedEnum::FindCookedMetaData

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 94 · prototype

```
const UEnumCookedMetaData * UUserDefinedEnum::FindCookedMetaData()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359327)

<a id="sym-1299103"></a>

## UUserDefinedEnum::PurgeCookedMetaData

Source/Runtime/Engine/Classes/Engine/UserDefinedEnum.h, строка 95 · prototype

```
void UUserDefinedEnum::PurgeCookedMetaData()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359328)

<a id="sym-1299104"></a>

## UUserInterfaceSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 218 · prototype

```
void UUserInterfaceSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359765)

<a id="sym-1299105"></a>

## UUserInterfaceSettings::ForceLoadResources

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 221 · prototype

```
void UUserInterfaceSettings::ForceLoadResources(bool bForceLoadEverything=false) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359775)

Комментарий исходника

```
Loads assets, if bForceLoadEverything is true it will load despite environment
```

<a id="sym-1299106"></a>

## UUserInterfaceSettings::GetDPIScaleBasedOnSize

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 224 · prototype

```
float UUserInterfaceSettings::GetDPIScaleBasedOnSize(FIntPoint Size) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359766)

Комментарий исходника

```
Gets the current scale of the UI based on the size of a viewport
```

<a id="sym-1299107"></a>

## UUserInterfaceSettings::ConvertFontSizeFromNativeToDisplay

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 227 · prototype

```
float UUserInterfaceSettings::ConvertFontSizeFromNativeToDisplay(float FontSize) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359770)

Комментарий исходника

```
Convert font size from the editor render DPI to the project FontResolution DPI
```

<a id="sym-1299108"></a>

## UUserInterfaceSettings::ConvertFontSizeFromDisplayToNative

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 230 · prototype

```
float UUserInterfaceSettings::ConvertFontSizeFromDisplayToNative(float FontSize) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359771)

Комментарий исходника

```
Convert font size from the project FontResolution DPI to the editor render DPI
```

<a id="sym-1299109"></a>

## UUserInterfaceSettings::GetFontDisplayDPI

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 233 · prototype

```
uint32 UUserInterfaceSettings::GetFontDisplayDPI() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359768)

Комментарий исходника

```
Gets the Font DPI that should be used for display
```

<a id="sym-1299110"></a>

## UUserInterfaceSettings::GetFontDPIDisplayString

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 240 · prototype

```
FText UUserInterfaceSettings::GetFontDPIDisplayString() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359772)

Комментарий исходника

```
Gets the string to use when we need detailed info about the DPI.
It will take into account the defined presets to give more context.
```

<a id="sym-1299111"></a>

## UUserInterfaceSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 242 · prototype

```
void UUserInterfaceSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359774)

<a id="sym-1299112"></a>

## UUserInterfaceSettings::CalculateScale

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 246 · prototype

```
float UUserInterfaceSettings::CalculateScale(FIntPoint Size,bool & bError) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359767)

<a id="sym-1299113"></a>

## UUserInterfaceSettings::ConvertToFontDPI

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 249 · prototype

```
uint32 UUserInterfaceSettings::ConvertToFontDPI(EFontDPI inFontDPIEntry)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359769)

Комментарий исходника

```
Convert from an entry in the EFontDPI enum to an int
```

<a id="sym-1299114"></a>

## UUserInterfaceSettings::ConvertToEFontDPI

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 253 · prototype

```
EFontDPI UUserInterfaceSettings::ConvertToEFontDPI(uint32 inFontDPI)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359773)

Комментарий исходника

```
Convert from an int to an entry in the EFontDPI enum. Will return the 'Unset' entry if no match is found
```

<a id="sym-1299115"></a>

## UUserInterfaceSettings::ShouldDisplayDistanceFieldFontSettings

Source/Runtime/Engine/Classes/Engine/UserInterfaceSettings.h, строка 275 · prototype

```
bool UUserInterfaceSettings::ShouldDisplayDistanceFieldFontSettings()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359776)

<a id="sym-1299116"></a>

## FPerPlayerSplitscreenData::FPerPlayerSplitscreenData

Source/Runtime/Engine/Classes/Engine/ViewportSplitScreen.h, строка 61 · function

```
FPerPlayerSplitscreenData::FPerPlayerSplitscreenData()
```

AST · строки 61–67

```
62 Инициализирует — : SizeX(0) , SizeY(0) , OriginX(0) , OriginY(0)
66 Пустое тело функции.
```

<a id="sym-1299117"></a>

## FPerPlayerSplitscreenData::FPerPlayerSplitscreenData

Source/Runtime/Engine/Classes/Engine/ViewportSplitScreen.h, строка 69 · function

```
FPerPlayerSplitscreenData::FPerPlayerSplitscreenData(float NewSizeX,float NewSizeY,float NewOriginX,float NewOriginY)
```

AST · строки 69–75

```
70 Инициализирует — : SizeX(NewSizeX) , SizeY(NewSizeY) , OriginX(NewOriginX) , OriginY(NewOriginY)
74 Пустое тело функции.
```

<a id="sym-1299118"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 17 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FViewportDisplayCallback,FText &,OutText,FLinearColor &,OutColor)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FViewportDisplayCallback,FText &,OutText,FLinearColor &,OutColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1299119"></a>

## FViewportDisplayDelegate::FViewportDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 24 · prototype

```
FViewportDisplayDelegate::FViewportDisplayDelegate()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1299120"></a>

## FViewportDisplayDelegate::FViewportDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 26 · function

```
FViewportDisplayDelegate::FViewportDisplayDelegate(FViewportDisplayCallback const & D)
```

AST · строки 26–28

```
27 Инициализирует — : FuncDynDelegate(D)
28 Пустое тело функции.
```

<a id="sym-1299121"></a>

## FViewportDisplayDelegate::FViewportDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 30 · function

```
FViewportDisplayDelegate::FViewportDisplayDelegate(FShouldDisplayFunc && Callback)
```

AST · строки 30–32

```
31 Инициализирует — : FuncCallback(MoveTemp(Callback))
32 Пустое тело функции.
```

<a id="sym-1299122"></a>

## FViewportDisplayDelegate::Execute

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 37 · prototype

```
bool FViewportDisplayDelegate::Execute(FText & OutText,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326786)

<a id="sym-1299123"></a>

## FViewportDisplayDelegate::IsBound

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 39 · function

```
bool FViewportDisplayDelegate::IsBound() const
```

AST · строки 39–39

```
39 Возвращает FuncDynDelegate.IsBound() || FuncCallback
```

<a id="sym-1299124"></a>

## FViewportDisplayDelegate::Unbind

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 41 · prototype

```
void FViewportDisplayDelegate::Unbind()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326787)

<a id="sym-1299125"></a>

## FViewportDisplayDelegate::FViewportDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 44 · prototype

```
FViewportDisplayDelegate::FViewportDisplayDelegate(FViewportDisplayDelegate &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1299126"></a>

## FViewportDisplayDelegate::FViewportDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 45 · prototype

```
FViewportDisplayDelegate::FViewportDisplayDelegate(const FViewportDisplayDelegate &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1299127"></a>

## FViewportDisplayDelegate::operator =

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 46 · prototype

```
FViewportDisplayDelegate & FViewportDisplayDelegate::operator =(FViewportDisplayDelegate &&)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1299128"></a>

## FViewportDisplayDelegate::operator =

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 47 · prototype

```
FViewportDisplayDelegate & FViewportDisplayDelegate::operator =(const FViewportDisplayDelegate &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1299129"></a>

## UViewportStatsSubsystem::Draw

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 83 · prototype

```
void UViewportStatsSubsystem::Draw(FViewport * Viewport,FCanvas * Canvas,UCanvas * CanvasObject,float MessageStartY)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326789)

Комментарий исходника

```
Draw the messages in this subsystem to the given viewport
```

<a id="sym-1299130"></a>

## UViewportStatsSubsystem::AddTimedDisplay

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 94 · prototype

```
void UViewportStatsSubsystem::AddTimedDisplay(FText Text,FLinearColor Color=FLinearColor::White,float Duration=0.0f,const FVector2D & DisplayOffset=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326793)

Комментарий исходника

```
Add a message to be displayed on the viewport of this world

@param Text		The text to be displayed
@param Color		Color of the text to be displayed
@param Duration	How long the text will be on screen, if 0 then it will stay indefinitely
@param DisplayOffset	A position offset that the message should use when displayed.
```

<a id="sym-1299131"></a>

## UViewportStatsSubsystem::AddDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 103 · prototype

```
int32 UViewportStatsSubsystem::AddDisplayDelegate(FViewportDisplayCallback const & Delegate)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326790)

Комментарий исходника

```
Add a dynamic delegate to the display subsystem.

@param Callback	The callback the subsystem will use to determine if a message should be displayed or not
				Signature of callbacks should be: bool(FText& OutTest, FLinearColor& OutColor)
```

<a id="sym-1299132"></a>

## UViewportStatsSubsystem::AddDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 111 · prototype

```
int32 UViewportStatsSubsystem::AddDisplayDelegate(FShouldDisplayFunc && Callback)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326791)

Комментарий исходника

```
Add a callback function to the display subsystem.

@param Callback	The callback the subsystem will use to determine if a message should be displayed or not
				Signature of callbacks should be: bool(FText& OutTest, FLinearColor& OutColor)
```

<a id="sym-1299133"></a>

## UViewportStatsSubsystem::RemoveDisplayDelegate

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 120 · prototype

```
void UViewportStatsSubsystem::RemoveDisplayDelegate(const int32 IndexToRemove)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326792)

Комментарий исходника

```
Remove a callback function from the display subsystem

@param IndexToRemove	The index in the DisplayDelegates array to remove. 
					This is the value returned from AddDisplayDelegate.
```

<a id="sym-1299134"></a>

## UViewportStatsSubsystem::Deinitialize

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 125 · prototype

```
void UViewportStatsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326788)

Комментарий исходника

```
~USubsystem interface
```

<a id="sym-1299135"></a>

## UViewportStatsSubsystem::FUniqueDisplayData::FUniqueDisplayData

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 130 · prototype

```
UViewportStatsSubsystem::FUniqueDisplayData::FUniqueDisplayData()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1299136"></a>

## UViewportStatsSubsystem::FUniqueDisplayData::FUniqueDisplayData

Source/Runtime/Engine/Classes/Engine/ViewportStatsSubsystem.h, строка 132 · function

```
UViewportStatsSubsystem::FUniqueDisplayData::FUniqueDisplayData(const FText & Text,const FLinearColor & Col,const FVector2D & Offset=FVector2D::ZeroVector)
```

AST · строки 132–136

```
133 Инициализирует — : DisplayText(Text) , DisplayColor(Col) , DisplayOffset(Offset)
136 Пустое тело функции.
```

<a id="sym-1299137"></a>

## FVirtualTextureCollectionResource::FVirtualTextureCollectionResource

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 24 · prototype

```
FVirtualTextureCollectionResource::FVirtualTextureCollectionResource(UVirtualTextureCollection * InParent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360410)

<a id="sym-1299138"></a>

## FVirtualTextureCollectionResource::~FVirtualTextureCollectionResource

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 25 · prototype

```
FVirtualTextureCollectionResource::~FVirtualTextureCollectionResource()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1299139"></a>

## FVirtualTextureCollectionResource::InitRHI

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 28 · prototype

```
void FVirtualTextureCollectionResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360416)

<a id="sym-1299140"></a>

## FVirtualTextureCollectionResource::ReleaseRHI

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 29 · prototype

```
void FVirtualTextureCollectionResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360417)

<a id="sym-1299141"></a>

## FVirtualTextureCollectionResource::GetVirtualPackedUniform

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 54 · prototype

```
UE::HLSL::FIndirectVirtualTextureUniform FVirtualTextureCollectionResource::GetVirtualPackedUniform() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360423)

<a id="sym-1299142"></a>

## FVirtualTextureCollectionResource::GetVirtualCollectionRHI

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 56 · function

```
FRHIShaderResourceView * FVirtualTextureCollectionResource::GetVirtualCollectionRHI() const
```

AST · строки 56–60

```
58 Вызывает check(VirtualCollectionRHISRV)
59 Возвращает VirtualCollectionRHISRV
```

<a id="sym-1299143"></a>

## FVirtualTextureCollectionResource::GetVirtualPageTable

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 62 · function

```
FRHITexture * FVirtualTextureCollectionResource::GetVirtualPageTable() const
```

AST · строки 62–65

```
64 Возвращает PageTable
```

<a id="sym-1299144"></a>

## FVirtualTextureCollectionResource::GetVirtualPhysicalTextureSRV

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 67 · function

```
FRHIShaderResourceView * FVirtualTextureCollectionResource::GetVirtualPhysicalTextureSRV() const
```

AST · строки 67–70

```
69 Возвращает PhysicalTextureSRV
```

<a id="sym-1299145"></a>

## FVirtualTextureCollectionResource::GetProducerHandle

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 72 · function

```
FVirtualTextureProducerHandle FVirtualTextureCollectionResource::GetProducerHandle() const
```

AST · строки 72–75

```
74 Возвращает ProducerHandle
```

<a id="sym-1299146"></a>

## FVirtualTextureCollectionResource::FindFirstFormat

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 79 · prototype

```
void FVirtualTextureCollectionResource::FindFirstFormat()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360421)

Комментарий исходника

```
Find the first applicable format
```

<a id="sym-1299147"></a>

## FVirtualTextureCollectionResource::FindConservativeFormat

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 82 · prototype

```
void FVirtualTextureCollectionResource::FindConservativeFormat()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360422)

Комментарий исходника

```
Find a conservative format for the collection
```

<a id="sym-1299148"></a>

## FVirtualTextureCollectionResource::ComputeLayout

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 85 · prototype

```
void FVirtualTextureCollectionResource::ComputeLayout(FTextureCollectionProducerData & Data)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360411)

Комментарий исходника

```
Compute the texture block layout
```

<a id="sym-1299149"></a>

## FVirtualTextureCollectionResource::CreateIndexTable

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 88 · prototype

```
void FVirtualTextureCollectionResource::CreateIndexTable(FTextureCollectionProducerData & Data)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360415)

Комментарий исходника

```
Create the host side index table
```

<a id="sym-1299150"></a>

## FVirtualTextureCollectionResource::FormatCollectionError

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 91 · prototype

```
void FVirtualTextureCollectionResource::FormatCollectionError(const TCHAR * Reason,uint32 TextureIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360424)

Комментарий исходника

```
Helper for error formatting
```

<a id="sym-1299151"></a>

## UVirtualTextureCollection::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 146 · prototype

```
void UVirtualTextureCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360427)

<a id="sym-1299152"></a>

## UVirtualTextureCollection::BeginDestroy

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 148 · prototype

```
void UVirtualTextureCollection::BeginDestroy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360428)

<a id="sym-1299153"></a>

## UVirtualTextureCollection::CreateResource

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 151 · prototype

```
FTextureCollectionResource * UVirtualTextureCollection::CreateResource()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360429)

Комментарий исходника

```
UTextureCollection
```

<a id="sym-1299154"></a>

## UVirtualTextureCollection::IsVirtualCollection

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 152 · function

```
bool UVirtualTextureCollection::IsVirtualCollection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–152

```
152 Возвращает true
```

<a id="sym-1299155"></a>

## UVirtualTextureCollection::ValidateVirtualCollection

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 158 · prototype

```
void UVirtualTextureCollection::ValidateVirtualCollection()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360425)

<a id="sym-1299156"></a>

## UVirtualTextureCollection::FormatCollectionError

Source/Runtime/Engine/Classes/Engine/VirtualTextureCollection.h, строка 159 · prototype

```
void UVirtualTextureCollection::FormatCollectionError(const TCHAR * Reason,uint32 TextureIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360426)

<a id="sym-1299157"></a>

## UVoiceChannel::UVoiceChannel

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 31 · function

```
UVoiceChannel::UVoiceChannel(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 31–35

```
32 Инициализирует — : UChannel(ObjectInitializer)
34 Записывает в ChName значение NAME_Voice
```

<a id="sym-1299158"></a>

## UVoiceChannel::CleanUp

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 43 · prototype

```
bool UVoiceChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360602)

Комментарий исходника

```
Cleans up any voice data remaining in the queue
```

<a id="sym-1299159"></a>

## UVoiceChannel::ReceivedBunch

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 50 · prototype

```
void UVoiceChannel::ReceivedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360603)

Комментарий исходника

```
Processes the in bound bunch to extract the voice data

@param Bunch the voice data to process
```

<a id="sym-1299160"></a>

## UVoiceChannel::Tick

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 55 · prototype

```
void UVoiceChannel::Tick()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360604)

Комментарий исходника

```
Performs any per tick update of the VoIP state
```

<a id="sym-1299161"></a>

## UVoiceChannel::CanStopTicking

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 58 · function

```
bool UVoiceChannel::CanStopTicking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1299162"></a>

## UVoiceChannel::Describe

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 61 · function

```
FString UVoiceChannel::Describe()
```

AST · строки 61–64

```
63 Возвращает FString("VoIP: ") + UChannel::Describe()
```

<a id="sym-1299163"></a>

## UVoiceChannel::AddVoicePacket

Source/Runtime/Engine/Classes/Engine/VoiceChannel.h, строка 73 · prototype

```
void UVoiceChannel::AddVoicePacket(TSharedPtr<class FVoicePacket> VoicePacket)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360605)

Комментарий исходника

```
Adds the voice packet to the list to send for this channel

@param VoicePacket the voice packet to send
```

<a id="sym-1299164"></a>

## UVolumeTexture::SetPlatformData

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 26 · prototype

```
void UVolumeTexture::SetPlatformData(FTexturePlatformData * PlatformData)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360659)

Комментарий исходника

```
Set the derived data for this texture on this platform.
```

<a id="sym-1299165"></a>

## UVolumeTexture::GetPlatformData

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 28 · prototype

```
FTexturePlatformData * UVolumeTexture::GetPlatformData()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360661)

Комментарий исходника

```
Get the derived data for this texture on this platform.
```

<a id="sym-1299166"></a>

## UVolumeTexture::GetPlatformData

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 30 · prototype

```
const FTexturePlatformData * UVolumeTexture::GetPlatformData() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360660)

Комментарий исходника

```
Get the const derived data for this texture on this platform.
```

<a id="sym-1299167"></a>

## UVolumeTexture::UpdateSourceFromSourceTexture

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 56 · prototype

```
bool UVolumeTexture::UpdateSourceFromSourceTexture()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360662)

<a id="sym-1299168"></a>

## UVolumeTexture::UpdateSourceFromFunction

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 68 · prototype

```
bool UVolumeTexture::UpdateSourceFromFunction(TFunction<void (int32,int32,int32,void *)> Func,int32 SizeX,int32 SizeY,int32 SizeZ,ETextureSourceFormat Format)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360663)

Комментарий исходника

```
Updates a volume texture from a user function, which allows for arbitrary UVolumeTexture objects to be filled.
The pointer passed to the user function is owned by UVolumeTexture and should be cast to the required type
before being filled up with the new voxel data.
@param	Func	A function taking the x, y, z position as input and returning the texture data for this position.
@param	SizeX	The width of the volume texture.
@param	SizeY	The height of the volume texture.
@param	SizeZ	The depth of the volume texture.
@param	Format	The input volume texture format.
```

<a id="sym-1299169"></a>

## UVolumeTexture::Serialize

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 71 · prototype

```
void UVolumeTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360664)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1299170"></a>

## UVolumeTexture::PostLoad

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 72 · prototype

```
void UVolumeTexture::PostLoad()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360665)

<a id="sym-1299171"></a>

## UVolumeTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 73 · prototype

```
void UVolumeTexture::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360667)

<a id="sym-1299172"></a>

## UVolumeTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 75 · prototype

```
void UVolumeTexture::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360666)

<a id="sym-1299173"></a>

## UVolumeTexture::GetDesc

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 76 · prototype

```
FString UVolumeTexture::GetDesc()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360669)

<a id="sym-1299174"></a>

## UVolumeTexture::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 77 · prototype

```
void UVolumeTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360678)

<a id="sym-1299175"></a>

## UVolumeTexture::GetSizeX

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 80 · prototype

```
int32 UVolumeTexture::GetSizeX() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360672)

<a id="sym-1299176"></a>

## UVolumeTexture::GetSizeY

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 81 · prototype

```
int32 UVolumeTexture::GetSizeY() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360673)

<a id="sym-1299177"></a>

## UVolumeTexture::GetSizeZ

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 82 · prototype

```
int32 UVolumeTexture::GetSizeZ() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360674)

<a id="sym-1299178"></a>

## UVolumeTexture::GetNumMips

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 83 · prototype

```
int32 UVolumeTexture::GetNumMips() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360675)

<a id="sym-1299179"></a>

## UVolumeTexture::GetPixelFormat

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 84 · prototype

```
EPixelFormat UVolumeTexture::GetPixelFormat() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360676)

<a id="sym-1299180"></a>

## UVolumeTexture::GetTextureClass

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 87 · function

```
ETextureClass UVolumeTexture::GetTextureClass() const
```

AST · строки 87–87

```
87 Возвращает ETextureClass::Volume
```

<a id="sym-1299181"></a>

## UVolumeTexture::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 88 · function

```
float UVolumeTexture::GetSurfaceWidth() const
```

AST · строки 88–88

```
88 Возвращает static_cast<float>(GetSizeX())
```

<a id="sym-1299182"></a>

## UVolumeTexture::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 89 · function

```
float UVolumeTexture::GetSurfaceHeight() const
```

AST · строки 89–89

```
89 Возвращает static_cast<float>(GetSizeY())
```

<a id="sym-1299183"></a>

## UVolumeTexture::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 90 · function

```
float UVolumeTexture::GetSurfaceDepth() const
```

AST · строки 90–90

```
90 Возвращает static_cast<float>(GetSizeZ())
```

<a id="sym-1299184"></a>

## UVolumeTexture::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 91 · function

```
uint32 UVolumeTexture::GetSurfaceArraySize() const
```

AST · строки 91–91

```
91 Возвращает 0
```

<a id="sym-1299185"></a>

## UVolumeTexture::GetTextureAddressX

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 92 · function

```
TextureAddress UVolumeTexture::GetTextureAddressX() const
```

AST · строки 92–92

```
92 Возвращает AddressMode
```

<a id="sym-1299186"></a>

## UVolumeTexture::GetTextureAddressY

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 93 · function

```
TextureAddress UVolumeTexture::GetTextureAddressY() const
```

AST · строки 93–93

```
93 Возвращает AddressMode
```

<a id="sym-1299187"></a>

## UVolumeTexture::GetTextureAddressZ

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 94 · function

```
TextureAddress UVolumeTexture::GetTextureAddressZ() const
```

AST · строки 94–94

```
94 Возвращает AddressMode
```

<a id="sym-1299188"></a>

## UVolumeTexture::CreateResource

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 95 · prototype

```
FTextureResource * UVolumeTexture::CreateResource()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360677)

<a id="sym-1299189"></a>

## UVolumeTexture::SetDefaultSource2DTileSize

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 97 · prototype

```
void UVolumeTexture::SetDefaultSource2DTileSize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360680)

<a id="sym-1299190"></a>

## UVolumeTexture::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 98 · prototype

```
void UVolumeTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360681)

<a id="sym-1299191"></a>

## UVolumeTexture::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 100 · prototype

```
void UVolumeTexture::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360668)

<a id="sym-1299192"></a>

## UVolumeTexture::GetMaterialType

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 101 · function

```
EMaterialValueType UVolumeTexture::GetMaterialType() const
```

AST · строки 101–101

```
101 Возвращает MCT_VolumeTexture
```

<a id="sym-1299193"></a>

## UVolumeTexture::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 102 · prototype

```
FTexturePlatformData ** UVolumeTexture::GetRunningPlatformData()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360658)

<a id="sym-1299194"></a>

## UVolumeTexture::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 104 · prototype

```
bool UVolumeTexture::IsDefaultTexture() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360679)

<a id="sym-1299195"></a>

## UVolumeTexture::GetCookedPlatformData

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 105 · function

```
TMap<FString,FTexturePlatformData * > * UVolumeTexture::GetCookedPlatformData()
```

Применяет унарный оператор & к CookedPlatformData и возвращает результат.

AST · строки 105–105

```
105 Возвращает &CookedPlatformData
```

<a id="sym-1299196"></a>

## UVolumeTexture::CreateTransient

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 110 · prototype

```
class:UVolumeTexture * UVolumeTexture::CreateTransient(int32 InSizeX,int32 InSizeY,int32 InSizeZ,EPixelFormat InFormat=PF_B8G8R8A8,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360655)

Комментарий исходника

```
Creates and initializes a new VolumeTexture with the requested settings
```

<a id="sym-1299197"></a>

## UVolumeTexture::CalcTextureMemorySize

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 118 · prototype

```
uint32 UVolumeTexture::CalcTextureMemorySize(int32 MipCount) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360670)

Комментарий исходника

```
Calculates the size of this texture in bytes if it had MipCount miplevels streamed in.

@param	MipCount	Number of mips to calculate size for, counting from the smallest 1x1 mip-level and up.
@return	Size of MipCount mips in bytes
```

<a id="sym-1299198"></a>

## UVolumeTexture::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 126 · prototype

```
uint32 UVolumeTexture::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360671)

Комментарий исходника

```
Calculates the size of this texture if it had MipCount miplevels streamed in.

@param	Enum	Which mips to calculate size for.
@return	Total size of all specified mips, in bytes
```

<a id="sym-1299199"></a>

## UVolumeTexture::GetMaximumDimension

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 132 · prototype

```
uint32 UVolumeTexture::GetMaximumDimension() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360682)

Комментарий исходника

```
Return maximum dimension for this texture type.
```

<a id="sym-1299200"></a>

## UVolumeTexture::CalcCumulativeLODSize

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 137 · function

```
int32 UVolumeTexture::CalcCumulativeLODSize(int32 NumLODs) const
```

Возвращает результат CalcTextureMemorySize с аргументами NumLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает CalcTextureMemorySize(NumLODs)
```

<a id="sym-1299201"></a>

## UVolumeTexture::StreamOut

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 138 · prototype

```
bool UVolumeTexture::StreamOut(int32 NewMipCount)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360683)

<a id="sym-1299202"></a>

## UVolumeTexture::StreamIn

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 139 · prototype

```
bool UVolumeTexture::StreamIn(int32 NewMipCount,bool bHighPrio)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360684)

<a id="sym-1299203"></a>

## UVolumeTexture::UpdateMipGenSettings

Source/Runtime/Engine/Classes/Engine/VolumeTexture.h, строка 145 · prototype

```
void UVolumeTexture::UpdateMipGenSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1299204"></a>

## AWindDirectionalSource::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Engine/WindDirectionalSource.h, строка 17 · function

```
bool AWindDirectionalSource::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1299205"></a>

## AWindDirectionalSource::GetComponent

Source/Runtime/Engine/Classes/Engine/WindDirectionalSource.h, строка 30 · function

```
class:UWindDirectionalSourceComponent * AWindDirectionalSource::GetComponent() const
```

AST · строки 30–30

```
30 Возвращает Component
```

<a id="sym-1299206"></a>

## AWindDirectionalSource::GetArrowComponent

Source/Runtime/Engine/Classes/Engine/WindDirectionalSource.h, строка 34 · function

```
class:UArrowComponent * AWindDirectionalSource::GetArrowComponent() const
```

AST · строки 34–34

```
34 Возвращает ArrowComponent
```

<a id="sym-1299207"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Engine/World.h, строка 98 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpawn,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1299208"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 100 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorSpawned,AActor *)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorSpawned,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299209"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 101 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorDestroyed,AActor *)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorDestroyed,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299210"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 102 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostRegisterAllActorComponents,AActor *)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostRegisterAllActorComponents,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299211"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 103 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreUnregisterAllActorComponents,AActor *)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreUnregisterAllActorComponents,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299212"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 104 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorRemovedFromWorld,AActor *)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorRemovedFromWorld,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299213"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 105 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnFeatureLevelChanged,ERHIFeatureLevel::Type)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFeatureLevelChanged,ERHIFeatureLevel::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299214"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 106 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieSceneSequenceTick,float)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieSceneSequenceTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299215"></a>

## UWorldProxy::UWorldProxy

Source/Runtime/Engine/Classes/Engine/World.h, строка 113 · function

```
UWorldProxy::UWorldProxy()
```

AST · строки 113–115

```
113 Инициализирует — : World(NULL)
115 Пустое тело функции.
```

<a id="sym-1299216"></a>

## UWorldProxy::operator ->

Source/Runtime/Engine/Classes/Engine/World.h, строка 117 · function

```
UWorld * UWorldProxy::operator ->()
```

AST · строки 117–123

```
121 Вызывает checkSlow(IsInGameThread())
122 Возвращает World
```

<a id="sym-1299217"></a>

## UWorldProxy::operator ->

Source/Runtime/Engine/Classes/Engine/World.h, строка 125 · function

```
const UWorld * UWorldProxy::operator ->() const
```

AST · строки 125–129

```
127 Вызывает checkSlow(IsInGameThread())
128 Возвращает World
```

<a id="sym-1299218"></a>

## UWorldProxy::operator *

Source/Runtime/Engine/Classes/Engine/World.h, строка 131 · function

```
UWorld & UWorldProxy::operator *()
```

Границы Ctags · строки 131–135

```
133 Вызывает checkSlow(IsInGameThread())
134 Возвращает *World
```

<a id="sym-1299219"></a>

## UWorldProxy::operator *

Source/Runtime/Engine/Classes/Engine/World.h, строка 137 · function

```
const UWorld & UWorldProxy::operator *() const
```

Границы Ctags · строки 137–141

```
139 Вызывает checkSlow(IsInGameThread())
140 Возвращает *World
```

<a id="sym-1299220"></a>

## UWorldProxy::operator =

Source/Runtime/Engine/Classes/Engine/World.h, строка 143 · function

```
UWorldProxy & UWorldProxy::operator =(UWorld * InWorld)
```

Границы Ctags · строки 143–147

```
145 Записывает в World значение InWorld
146 Возвращает *this
```

<a id="sym-1299221"></a>

## UWorldProxy::operator =

Source/Runtime/Engine/Classes/Engine/World.h, строка 149 · function

```
UWorldProxy & UWorldProxy::operator =(const UWorldProxy & InProxy)
```

Границы Ctags · строки 149–153

```
151 Записывает в World значение InProxy.World
152 Возвращает *this
```

<a id="sym-1299222"></a>

## UWorldProxy::operator ==

Source/Runtime/Engine/Classes/Engine/World.h, строка 155 · function

```
bool UWorldProxy::operator ==(const UWorldProxy & Other) const
```

Результат определяет оператор == для левого операнда World и правого операнда Other.World.

AST · строки 155–158

```
157 Возвращает World == Other.World
```

<a id="sym-1299223"></a>

## UWorldProxy::operator UWorld*

Source/Runtime/Engine/Classes/Engine/World.h, строка 160 · function

```
UWorldProxy::operator UWorld*() const
```

Границы Ctags · строки 160–164

```
162 Вызывает checkSlow(IsInGameThread())
163 Возвращает World
```

<a id="sym-1299224"></a>

## UWorldProxy::GetReference

Source/Runtime/Engine/Classes/Engine/World.h, строка 166 · function

```
UWorld * UWorldProxy::GetReference()
```

AST · строки 166–170

```
168 Вызывает checkSlow(IsInGameThread())
169 Возвращает World
```

<a id="sym-1299225"></a>

## FAudioDeviceWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 184 · prototype

```
FAudioDeviceWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWorldRegisteredToAudioDevice,const UWorld *,Audio::FDeviceId)
```

Явное объявление · строки 184–184

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldRegisteredToAudioDevice,const UWorld *,Audio::FDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299226"></a>

## FAudioDeviceWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 190 · prototype

```
FAudioDeviceWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWorldUnregisteredWithAudioDevice,const UWorld *,Audio::FDeviceId)
```

Явное объявление · строки 190–190

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldUnregisteredWithAudioDevice,const UWorld *,Audio::FDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299227"></a>

## FSeamlessTravelHandler::CopyWorldData

Source/Runtime/Engine/Classes/Engine/World.h, строка 220 · prototype

```
void FSeamlessTravelHandler::CopyWorldData()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361035)

Комментарий исходника

```
copy data between the old world and the new world
```

<a id="sym-1299228"></a>

## FSeamlessTravelHandler::SeamlessTravelLoadCallback

Source/Runtime/Engine/Classes/Engine/World.h, строка 223 · prototype

```
void FSeamlessTravelHandler::SeamlessTravelLoadCallback(const FName & PackageName,UPackage * LevelPackage,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361029)

Комментарий исходника

```
callback sent to async loading code to inform us when the level package is complete
```

<a id="sym-1299229"></a>

## FSeamlessTravelHandler::SetHandlerLoadedData

Source/Runtime/Engine/Classes/Engine/World.h, строка 225 · prototype

```
void FSeamlessTravelHandler::SetHandlerLoadedData(UObject * InLevelPackage,UWorld * InLoadedWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361028)

<a id="sym-1299230"></a>

## FSeamlessTravelHandler::StartLoadingMap

Source/Runtime/Engine/Classes/Engine/World.h, строка 228 · prototype

```
bool FSeamlessTravelHandler::StartLoadingMap(FString MapPackageToLoadFrom)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361033)

Комментарий исходника

```
Wrapper for loading transition or destination map, returns false if not found
```

<a id="sym-1299231"></a>

## FSeamlessTravelHandler::StartLoadingDestination

Source/Runtime/Engine/Classes/Engine/World.h, строка 231 · prototype

```
void FSeamlessTravelHandler::StartLoadingDestination()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361034)

Комментарий исходника

```
called to kick off async loading of the destination map and any other packages it requires
```

<a id="sym-1299232"></a>

## FSeamlessTravelHandler::FSeamlessTravelHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 234 · function

```
FSeamlessTravelHandler::FSeamlessTravelHandler()
```

AST · строки 234–243

```
235 Инициализирует — : PendingTravelURL(NoInit) , LoadedPackage(NULL) , CurrentWorld(NULL) , LoadedWorld(NULL) , bTransitionInProgress(false) , bSwitchedToDefaultMap(false) , bPauseAtMidpoint(false) , bNeedCancelCleanUp(false)
243 Пустое тело функции.
```

<a id="sym-1299233"></a>

## FSeamlessTravelHandler::StartTravel

Source/Runtime/Engine/Classes/Engine/World.h, строка 249 · prototype

```
bool FSeamlessTravelHandler::StartTravel(UWorld * InCurrentWorld,const FURL & InURL)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361030)

Комментарий исходника

```
starts traveling to the given URL. The required packages will be loaded async and Tick() will perform the transition once we are ready
@param InURL the URL to travel to
@return whether or not we succeeded in starting the travel
```

<a id="sym-1299234"></a>

## FSeamlessTravelHandler::IsInTransition

Source/Runtime/Engine/Classes/Engine/World.h, строка 252 · function

```
bool FSeamlessTravelHandler::IsInTransition() const
```

AST · строки 252–255

```
254 Возвращает bTransitionInProgress
```

<a id="sym-1299235"></a>

## FSeamlessTravelHandler::HasSwitchedToDefaultMap

Source/Runtime/Engine/Classes/Engine/World.h, строка 257 · function

```
bool FSeamlessTravelHandler::HasSwitchedToDefaultMap() const
```

AST · строки 257–260

```
259 Возвращает IsInTransition() && bSwitchedToDefaultMap
```

<a id="sym-1299236"></a>

## FSeamlessTravelHandler::GetDestinationMapName

Source/Runtime/Engine/Classes/Engine/World.h, строка 263 · function

```
FString FSeamlessTravelHandler::GetDestinationMapName() const
```

AST · строки 263–266

```
265 Возвращает (IsInTransition() ? PendingTravelURL.Map : TEXT(""))
```

<a id="sym-1299237"></a>

## FSeamlessTravelHandler::GetLoadedWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 269 · function

```
const UWorld * FSeamlessTravelHandler::GetLoadedWorld() const
```

AST · строки 269–272

```
271 Возвращает LoadedWorld
```

<a id="sym-1299238"></a>

## FSeamlessTravelHandler::CancelTravel

Source/Runtime/Engine/Classes/Engine/World.h, строка 275 · prototype

```
void FSeamlessTravelHandler::CancelTravel()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361031)

Комментарий исходника

```
cancels transition in progress
```

<a id="sym-1299239"></a>

## FSeamlessTravelHandler::SetPauseAtMidpoint

Source/Runtime/Engine/Classes/Engine/World.h, строка 281 · prototype

```
void FSeamlessTravelHandler::SetPauseAtMidpoint(bool bNowPaused)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361032)

Комментарий исходника

```
turns on/off pausing after loading the transition map
only valid during travel, before we've started loading the final destination
@param bNowPaused - whether the transition should now be paused
```

<a id="sym-1299240"></a>

## FSeamlessTravelHandler::Tick

Source/Runtime/Engine/Classes/Engine/World.h, строка 288 · prototype

```
UWorld * FSeamlessTravelHandler::Tick()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361039)

Комментарий исходника

```
Ticks the transition; handles performing the world switch once the required packages have been loaded 

@returns	The new primary world if the world has changed, null if it has not
```

<a id="sym-1299241"></a>

## FLevelViewportInfo::FLevelViewportInfo

Source/Runtime/Engine/Classes/Engine/World.h, строка 314 · function

```
FLevelViewportInfo::FLevelViewportInfo()
```

AST · строки 314–320

```
315 Инициализирует — : CamPosition(FVector::ZeroVector) , CamRotation(FRotator::ZeroRotator) , CamOrthoZoom(DEFAULT_ORTHOZOOM) , CamUpdated(false)
319 Пустое тело функции.
```

<a id="sym-1299242"></a>

## FLevelViewportInfo::FLevelViewportInfo

Source/Runtime/Engine/Classes/Engine/World.h, строка 322 · function

```
FLevelViewportInfo::FLevelViewportInfo(const FVector & InCamPosition,const FRotator & InCamRotation,float InCamOrthoZoom)
```

AST · строки 322–328

```
323 Инициализирует — : CamPosition(InCamPosition) , CamRotation(InCamRotation) , CamOrthoZoom(InCamOrthoZoom) , CamUpdated(false)
327 Пустое тело функции.
```

<a id="sym-1299243"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/World.h, строка 331 · function

```
FArchive & operator <<(FArchive & Ar,FLevelViewportInfo & I)
```

Границы Ctags · строки 331–348

```
333 Операция — Ar << I.CamPosition
334 Операция — Ar << I.CamRotation
335 Операция — Ar << I.CamOrthoZoom
337 Если ( Ar.IsLoading() )
339   Записывает в I.CamUpdated значение true
341   Если ( I.CamOrthoZoom < MIN_ORTHOZOOM || I.CamOrthoZoom > MAX_ORTHOZOOM )
343     Записывает в I.CamOrthoZoom значение DEFAULT_ORTHOZOOM
347 Возвращает Ar
```

<a id="sym-1299244"></a>

## FStartPhysicsTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Engine/World.h, строка 369 · prototype

```
void FStartPhysicsTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345531)

Комментарий исходника

```
Abstract function actually execute the tick. 
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completetion of this task until certain child tasks are complete.
```

<a id="sym-1299245"></a>

## FStartPhysicsTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Engine/World.h, строка 371 · prototype

```
FString FStartPhysicsTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345532)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph *
```

<a id="sym-1299246"></a>

## FStartPhysicsTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Engine/World.h, строка 373 · prototype

```
FName FStartPhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345533)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-1299247"></a>

## FEndPhysicsTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Engine/World.h, строка 403 · prototype

```
void FEndPhysicsTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345534)

Комментарий исходника

```
Abstract function actually execute the tick. 
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completetion of this task until certain child tasks are complete.
```

<a id="sym-1299248"></a>

## FEndPhysicsTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Engine/World.h, строка 405 · prototype

```
FString FEndPhysicsTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345535)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph *
```

<a id="sym-1299249"></a>

## FEndPhysicsTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Engine/World.h, строка 407 · prototype

```
FName FEndPhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345536)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-1299250"></a>

## FActorSpawnParameters::FActorSpawnParameters

Source/Runtime/Engine/Classes/Engine/World.h, строка 422 · prototype

```
UE_API FActorSpawnParameters::FActorSpawnParameters()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360738)

<a id="sym-1299251"></a>

## FActorSpawnParameters::IsRemoteOwned

Source/Runtime/Engine/Classes/Engine/World.h, строка 470 · function

```
bool FActorSpawnParameters::IsRemoteOwned() const
```

AST · строки 470–470

```
470 Возвращает bRemoteOwned
```

<a id="sym-1299252"></a>

## FActorSpawnUtils::MakeUniqueActorName

Source/Runtime/Engine/Classes/Engine/World.h, строка 535 · prototype

```
UE_API FName FActorSpawnUtils::MakeUniqueActorName(ULevel * Level,const UClass * Class,FName BaseName,bool bGloballyUnique)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331389)

Комментарий исходника

```
Function to generate a locally or globally unique actor name. To generate a globally unique name, we store an epoch number
in the name number (while maintaining compatibility with fast path name generation, see GFastPathUniqueNameGeneration) and
also append a unique user id to the name.

@param	Level			the new actor level
@param	Class			the new actor class
@param	BaseName		optional base name
@param	bGloballyUnique	whether to create a globally unique name
@return	generated actor name
```

<a id="sym-1299253"></a>

## FActorSpawnUtils::IsGloballyUniqueName

Source/Runtime/Engine/Classes/Engine/World.h, строка 543 · prototype

```
UE_API bool FActorSpawnUtils::IsGloballyUniqueName(FName Name)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331390)

Комментарий исходника

```
Determine if an actor name is globally unique or not.

@param	Name			the name to check
@return true if the provided name is globally unique
```

<a id="sym-1299254"></a>

## FActorSpawnUtils::GetBaseName

Source/Runtime/Engine/Classes/Engine/World.h, строка 548 · prototype

```
UE_API FName FActorSpawnUtils::GetBaseName(FName Name)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331391)

Комментарий исходника

```
Return the base name (without any number of globally unique identifier).
```

<a id="sym-1299255"></a>

## FActorsInitializedParams::FActorsInitializedParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 553 · function

```
FActorsInitializedParams::FActorsInitializedParams(UWorld * InWorld,bool InResetTime)
```

AST · строки 553–553

```
553 Инициализирует — : World(InWorld), ResetTime(InResetTime)
553 Пустое тело функции.
```

<a id="sym-1299256"></a>

## FWorldAsyncTraceState::FWorldAsyncTraceState

Source/Runtime/Engine/Classes/Engine/World.h, строка 569 · prototype

```
UE_API FWorldAsyncTraceState::FWorldAsyncTraceState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319685)

<a id="sym-1299257"></a>

## FWorldAsyncTraceState::GetBufferForFrame

Source/Runtime/Engine/Classes/Engine/World.h, строка 572 · function

```
AsyncTraceData & FWorldAsyncTraceState::GetBufferForFrame(int32 Frame)
```

Границы Ctags · строки 572–572

```
572 Возвращает DataBuffer[ Frame % 2]
```

<a id="sym-1299258"></a>

## FWorldAsyncTraceState::GetBufferForCurrentFrame

Source/Runtime/Engine/Classes/Engine/World.h, строка 574 · function

```
AsyncTraceData & FWorldAsyncTraceState::GetBufferForCurrentFrame()
```

Границы Ctags · строки 574–574

```
574 Возвращает DataBuffer[ CurrentFrame % 2]
```

<a id="sym-1299259"></a>

## FWorldAsyncTraceState::GetBufferForPreviousFrame

Source/Runtime/Engine/Classes/Engine/World.h, строка 576 · function

```
AsyncTraceData & FWorldAsyncTraceState::GetBufferForPreviousFrame()
```

Границы Ctags · строки 576–576

```
576 Возвращает DataBuffer[(CurrentFrame + 1) % 2]
```

<a id="sym-1299260"></a>

## FAsyncPreRegisterDDCRequest::FAsyncPreRegisterDDCRequest

Source/Runtime/Engine/Classes/Engine/World.h, строка 608 · function

```
FAsyncPreRegisterDDCRequest::FAsyncPreRegisterDDCRequest(const FString & InKey,uint32 InHandle)
```

AST · строки 608–611

```
609 Инициализирует — : DDCKey(InKey) , Handle(InHandle)
611 Пустое тело функции.
```

<a id="sym-1299261"></a>

## FAsyncPreRegisterDDCRequest::~FAsyncPreRegisterDDCRequest

Source/Runtime/Engine/Classes/Engine/World.h, строка 614 · prototype

```
UE_API FAsyncPreRegisterDDCRequest::~FAsyncPreRegisterDDCRequest()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361151)

Комментарий исходника

```
destructor
```

<a id="sym-1299262"></a>

## FAsyncPreRegisterDDCRequest::PollAsynchronousCompletion

Source/Runtime/Engine/Classes/Engine/World.h, строка 617 · prototype

```
UE_API bool FAsyncPreRegisterDDCRequest::PollAsynchronousCompletion()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361152)

Комментарий исходника

```
returns true if the request is complete
```

<a id="sym-1299263"></a>

## FAsyncPreRegisterDDCRequest::WaitAsynchronousCompletion

Source/Runtime/Engine/Classes/Engine/World.h, строка 620 · prototype

```
UE_API void FAsyncPreRegisterDDCRequest::WaitAsynchronousCompletion()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361153)

Комментарий исходника

```
waits until the request is complete
```

<a id="sym-1299264"></a>

## FAsyncPreRegisterDDCRequest::GetAsynchronousResults

Source/Runtime/Engine/Classes/Engine/World.h, строка 623 · prototype

```
UE_API bool FAsyncPreRegisterDDCRequest::GetAsynchronousResults(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361154)

Комментарий исходника

```
returns true if the DDC returned the results requested. Must only be called once.
```

<a id="sym-1299265"></a>

## FAsyncPreRegisterDDCRequest::GetKey

Source/Runtime/Engine/Classes/Engine/World.h, строка 626 · function

```
const FString & FAsyncPreRegisterDDCRequest::GetKey() const
```

Границы Ctags · строки 626–626

```
626 Возвращает DDCKey
```

<a id="sym-1299266"></a>

## FLevelCollection::FLevelCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 639 · prototype

```
UE_API FLevelCollection::FLevelCollection()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360739)

<a id="sym-1299267"></a>

## FLevelCollection::FLevelCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 641 · prototype

```
FLevelCollection::FLevelCollection(const FLevelCollection &)
```

Явное объявление · строки 641–641

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1299268"></a>

## FLevelCollection::operator =

Source/Runtime/Engine/Classes/Engine/World.h, строка 642 · prototype

```
FLevelCollection & FLevelCollection::operator =(const FLevelCollection &)
```

Явное объявление · строки 642–642

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1299269"></a>

## FLevelCollection::FLevelCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 644 · prototype

```
UE_API FLevelCollection::FLevelCollection(FLevelCollection && Other)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360741)

<a id="sym-1299270"></a>

## FLevelCollection::operator =

Source/Runtime/Engine/Classes/Engine/World.h, строка 645 · prototype

```
UE_API FLevelCollection & FLevelCollection::operator =(FLevelCollection && Other)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360742)

<a id="sym-1299271"></a>

## FLevelCollection::~FLevelCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 648 · prototype

```
UE_API FLevelCollection::~FLevelCollection()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360740)

Комментарий исходника

```
The destructor will clear the cached collection pointers in this collection's levels.
```

<a id="sym-1299272"></a>

## FLevelCollection::GetType

Source/Runtime/Engine/Classes/Engine/World.h, строка 651 · function

```
ELevelCollectionType FLevelCollection::GetType() const
```

AST · строки 651–651

```
651 Возвращает CollectionType
```

<a id="sym-1299273"></a>

## FLevelCollection::SetType

Source/Runtime/Engine/Classes/Engine/World.h, строка 654 · function

```
void FLevelCollection::SetType(const ELevelCollectionType InType)
```

Выполняет присваивание CollectionType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 654–654

```
654 Записывает в CollectionType значение InType
```

<a id="sym-1299274"></a>

## FLevelCollection::GetGameState

Source/Runtime/Engine/Classes/Engine/World.h, строка 657 · function

```
AGameStateBase * FLevelCollection::GetGameState() const
```

AST · строки 657–657

```
657 Возвращает GameState
```

<a id="sym-1299275"></a>

## FLevelCollection::SetGameState

Source/Runtime/Engine/Classes/Engine/World.h, строка 660 · function

```
void FLevelCollection::SetGameState(AGameStateBase * const InGameState)
```

Выполняет присваивание GameState из InGameState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–660

```
660 Записывает в GameState значение InGameState
```

<a id="sym-1299276"></a>

## FLevelCollection::GetNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 663 · function

```
UNetDriver * FLevelCollection::GetNetDriver() const
```

AST · строки 663–663

```
663 Возвращает NetDriver
```

<a id="sym-1299277"></a>

## FLevelCollection::SetNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 666 · function

```
void FLevelCollection::SetNetDriver(UNetDriver * const InNetDriver)
```

Выполняет присваивание NetDriver из InNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–666

```
666 Записывает в NetDriver значение InNetDriver
```

<a id="sym-1299278"></a>

## FLevelCollection::GetDemoNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 669 · function

```
UDemoNetDriver * FLevelCollection::GetDemoNetDriver() const
```

AST · строки 669–669

```
669 Возвращает DemoNetDriver
```

<a id="sym-1299279"></a>

## FLevelCollection::SetDemoNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 672 · function

```
void FLevelCollection::SetDemoNetDriver(UDemoNetDriver * const InDemoNetDriver)
```

Выполняет присваивание DemoNetDriver из InDemoNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 672–672

```
672 Записывает в DemoNetDriver значение InDemoNetDriver
```

<a id="sym-1299280"></a>

## FLevelCollection::GetLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 675 · function

```
const TSet<TObjectPtr<ULevel>> & FLevelCollection::GetLevels() const
```

Границы Ctags · строки 675–675

```
675 Возвращает Levels
```

<a id="sym-1299281"></a>

## FLevelCollection::AddLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 678 · prototype

```
UE_API void FLevelCollection::AddLevel(ULevel * const Level)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360744)

Комментарий исходника

```
Adds a level to this collection and caches the collection pointer on the level for fast access.
```

<a id="sym-1299282"></a>

## FLevelCollection::RemoveLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 681 · prototype

```
UE_API void FLevelCollection::RemoveLevel(ULevel * const Level)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360745)

Комментарий исходника

```
Removes a level from this collection and clears the cached collection pointer on the level.
```

<a id="sym-1299283"></a>

## FLevelCollection::SetPersistentLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 684 · prototype

```
UE_API void FLevelCollection::SetPersistentLevel(ULevel * const Level)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360743)

Комментарий исходника

```
Sets this collection's PersistentLevel and adds it to the Levels set.
```

<a id="sym-1299284"></a>

## FLevelCollection::GetPersistentLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 687 · function

```
ULevel * FLevelCollection::GetPersistentLevel() const
```

AST · строки 687–687

```
687 Возвращает PersistentLevel
```

<a id="sym-1299285"></a>

## FLevelCollection::IsVisible

Source/Runtime/Engine/Classes/Engine/World.h, строка 690 · function

```
bool FLevelCollection::IsVisible() const
```

AST · строки 690–690

```
690 Возвращает bIsVisible
```

<a id="sym-1299286"></a>

## FLevelCollection::SetIsVisible

Source/Runtime/Engine/Classes/Engine/World.h, строка 693 · function

```
void FLevelCollection::SetIsVisible(const bool bInIsVisible)
```

Выполняет присваивание bIsVisible из bInIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 693–693

```
693 Записывает в bIsVisible значение bInIsVisible
```

<a id="sym-1299287"></a>

## FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch

Source/Runtime/Engine/Classes/Engine/World.h, строка 764 · prototype

```
UE_API FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch(const FLevelCollection * const InLevelCollection,UWorld * const InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360746)

Комментарий исходника

```
Constructor that will save the current relevant values of InWorld
and set the collection's context values for InWorld.
The constructor that takes an index is preferred, but this one
still exists for backwards compatibility.

@param InLevelCollection The collection's context to use
@param InWorld The world on which to set the context.
```

<a id="sym-1299288"></a>

## FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch

Source/Runtime/Engine/Classes/Engine/World.h, строка 773 · prototype

```
UE_API FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch(int32 InLevelCollectionIndex,UWorld * const InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360748)

Комментарий исходника

```
Constructor that will save the current relevant values of InWorld
and set the collection's context values for InWorld.

@param InLevelCollectionIndex The index of the collection to use
@param InWorld The world on which to set the context.
```

<a id="sym-1299289"></a>

## FScopedLevelCollectionContextSwitch::~FScopedLevelCollectionContextSwitch

Source/Runtime/Engine/Classes/Engine/World.h, строка 776 · prototype

```
UE_API FScopedLevelCollectionContextSwitch::~FScopedLevelCollectionContextSwitch()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360749)

Комментарий исходника

```
The destructor restores the context on the world that was saved in the constructor.
```

<a id="sym-1299290"></a>

## FStreamingLevelsToConsider::FStreamingLevelsToConsider

Source/Runtime/Engine/Classes/Engine/World.h, строка 788 · function

```
FStreamingLevelsToConsider::FStreamingLevelsToConsider()
```

AST · строки 788–790

```
789 Инициализирует — : StreamingLevelsBeingConsidered(0)
790 Пустое тело функции.
```

<a id="sym-1299291"></a>

## FStreamingLevelsToConsider::Add_Internal

Source/Runtime/Engine/Classes/Engine/World.h, строка 814 · prototype

```
UE_API void FStreamingLevelsToConsider::Add_Internal(ULevelStreaming * StreamingLevel,bool bGuaranteedNotInContainer)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360860)

Комментарий исходника

```
Add an element to the container. 
If bGuaranteedRemoved is true, Contains check to avoid duplicates will not be used. This should only be used immediately after calling Remove.
```

<a id="sym-1299292"></a>

## FStreamingLevelsToConsider::GetStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 818 · function

```
const TArray<TObjectPtr<ULevelStreaming>> & FStreamingLevelsToConsider::GetStreamingLevels() const
```

Границы Ctags · строки 818–818

```
818 Возвращает StreamingLevels
```

<a id="sym-1299293"></a>

## FStreamingLevelsToConsider::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/World.h, строка 820 · prototype

```
UE_API void FStreamingLevelsToConsider::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360869)

<a id="sym-1299294"></a>

## FStreamingLevelsToConsider::BeginConsideration

Source/Runtime/Engine/Classes/Engine/World.h, строка 822 · prototype

```
UE_API void FStreamingLevelsToConsider::BeginConsideration()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360867)

<a id="sym-1299295"></a>

## FStreamingLevelsToConsider::EndConsideration

Source/Runtime/Engine/Classes/Engine/World.h, строка 823 · prototype

```
UE_API void FStreamingLevelsToConsider::EndConsideration()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360868)

<a id="sym-1299296"></a>

## FStreamingLevelsToConsider::AreStreamingLevelsBeingConsidered

Source/Runtime/Engine/Classes/Engine/World.h, строка 824 · function

```
bool FStreamingLevelsToConsider::AreStreamingLevelsBeingConsidered()
```

Результат определяет оператор > для левого операнда StreamingLevelsBeingConsidered и правого операнда 0.

AST · строки 824–824

```
824 Возвращает StreamingLevelsBeingConsidered > 0
```

<a id="sym-1299297"></a>

## FStreamingLevelsToConsider::Add

Source/Runtime/Engine/Classes/Engine/World.h, строка 827 · function

```
void FStreamingLevelsToConsider::Add(ULevelStreaming * StreamingLevel)
```

Передаёт управление Add_Internal с аргументами StreamingLevel, false. Сам вызов записан как отдельная инструкция.

AST · строки 827–827

```
827 Вызывает Add_Internal(StreamingLevel, false)
```

<a id="sym-1299298"></a>

## FStreamingLevelsToConsider::Remove

Source/Runtime/Engine/Classes/Engine/World.h, строка 830 · prototype

```
UE_API bool FStreamingLevelsToConsider::Remove(ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360862)

Комментарий исходника

```
Remove an element from the container.
```

<a id="sym-1299299"></a>

## FStreamingLevelsToConsider::RemoveAt

Source/Runtime/Engine/Classes/Engine/World.h, строка 833 · prototype

```
UE_API void FStreamingLevelsToConsider::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360863)

Комментарий исходника

```
Remove the element at a given index from the container.
```

<a id="sym-1299300"></a>

## FStreamingLevelsToConsider::Contains

Source/Runtime/Engine/Classes/Engine/World.h, строка 836 · prototype

```
UE_API bool FStreamingLevelsToConsider::Contains(ULevelStreaming * StreamingLevel) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360865)

Комментарий исходника

```
Returns if an element is in the container.
```

<a id="sym-1299301"></a>

## FStreamingLevelsToConsider::Reset

Source/Runtime/Engine/Classes/Engine/World.h, строка 839 · prototype

```
UE_API void FStreamingLevelsToConsider::Reset()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360866)

Комментарий исходника

```
Resets the container to an empty state without freeing array memory.
```

<a id="sym-1299302"></a>

## FStreamingLevelsToConsider::Reevaluate

Source/Runtime/Engine/Classes/Engine/World.h, строка 842 · prototype

```
UE_API void FStreamingLevelsToConsider::Reevaluate(ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360864)

Комментарий исходника

```
Instructs the container that state changed such that the position in the priority sorted array the level may no longer be correct.
```

<a id="sym-1299303"></a>

## FWorldPartitionEvents::BroadcastWorldPartitionInitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 861 · prototype

```
void FWorldPartitionEvents::BroadcastWorldPartitionInitialized(UWorld * InWorld,UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360750)

<a id="sym-1299304"></a>

## FWorldPartitionEvents::BroadcastWorldPartitionUninitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 862 · prototype

```
void FWorldPartitionEvents::BroadcastWorldPartitionUninitialized(UWorld * InWorld,UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360751)

<a id="sym-1299305"></a>

## FDeferredComponentMoveData::FDeferredComponentMoveData

Source/Runtime/Engine/Classes/Engine/World.h, строка 881 · prototype

```
FDeferredComponentMoveData::FDeferredComponentMoveData()
```

Явное объявление · строки 881–881

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1299306"></a>

## FWorldSubsystemCollection::FWorldSubsystemCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 911 · prototype

```
FWorldSubsystemCollection::FWorldSubsystemCollection()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360752)

<a id="sym-1299307"></a>

## FWorldSubsystemCollection::~FWorldSubsystemCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 912 · prototype

```
FWorldSubsystemCollection::~FWorldSubsystemCollection()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360753)

<a id="sym-1299308"></a>

## FWorldSubsystemCollection::OnSubsystemAdded

Source/Runtime/Engine/Classes/Engine/World.h, строка 914 · prototype

```
void FWorldSubsystemCollection::OnSubsystemAdded(TNonNullPtr<USubsystem> Subsystem)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360754)

<a id="sym-1299309"></a>

## UWorld::~UWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 935 · prototype

```
UE_API UWorld::~UWorld()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360756)

<a id="sym-1299310"></a>

## UWorld::GetLineBatcher

Source/Runtime/Engine/Classes/Engine/World.h, строка 1023 · prototype

```
UE_API ULineBatchComponent * UWorld::GetLineBatcher(ELineBatcherType Type) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360833)

Комментарий исходника

```
Returns a pointer to the specified line batcher type
```

<a id="sym-1299311"></a>

## UWorld::FlushLineBatchers

Source/Runtime/Engine/Classes/Engine/World.h, строка 1026 · prototype

```
UE_API void UWorld::FlushLineBatchers(const TArrayView<const UWorld::ELineBatcherType> & TypesToFlush)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360834)

Комментарий исходника

```
Flush the specified Line Batcher types
```

<a id="sym-1299312"></a>

## UWorld::SupportsMakingVisibleTransactionRequests

Source/Runtime/Engine/Classes/Engine/World.h, строка 1029 · prototype

```
UE_API bool UWorld::SupportsMakingVisibleTransactionRequests() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360835)

Комментарий исходника

```
Returns whether the world supports for a client to use "making visible" transaction requests to the server.
```

<a id="sym-1299313"></a>

## UWorld::SupportsMakingInvisibleTransactionRequests

Source/Runtime/Engine/Classes/Engine/World.h, строка 1032 · prototype

```
UE_API bool UWorld::SupportsMakingInvisibleTransactionRequests() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360836)

Комментарий исходника

```
Returns whether the world supports for a client to use "making invisible" transaction requests to the server.
```

<a id="sym-1299314"></a>

## UWorld::InvalidateVisiblityTransactionRequestCachedVariables

Source/Runtime/Engine/Classes/Engine/World.h, строка 1036 · prototype

```
UWorld::InvalidateVisiblityTransactionRequestCachedVariables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1299315"></a>

## UWorld::GetServerStreamingLevelsVisibility

Source/Runtime/Engine/Classes/Engine/World.h, строка 1039 · prototype

```
UE_API const AServerStreamingLevelsVisibility * UWorld::GetServerStreamingLevelsVisibility() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360838)

Комментарий исходника

```
Returns the object used to query server streaming level visibility.
```

<a id="sym-1299316"></a>

## UWorld::GetStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1042 · function

```
const TArray<ULevelStreaming * > & UWorld::GetStreamingLevels() const
```

Границы Ctags · строки 1042–1042

```
1042 Возвращает StreamingLevels
```

<a id="sym-1299317"></a>

## UWorld::GetNumStreamingLevelsBeingLoaded

Source/Runtime/Engine/Classes/Engine/World.h, строка 1044 · function

```
uint16 UWorld::GetNumStreamingLevelsBeingLoaded() const
```

AST · строки 1044–1044

```
1044 Возвращает NumStreamingLevelsBeingLoaded
```

<a id="sym-1299318"></a>

## UWorld::IsStreamingLevelBeingConsidered

Source/Runtime/Engine/Classes/Engine/World.h, строка 1047 · function

```
bool UWorld::IsStreamingLevelBeingConsidered(ULevelStreaming * StreamingLevel) const
```

Возвращает результат StreamingLevelsToConsider.Contains с аргументами StreamingLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1047

```
1047 Возвращает StreamingLevelsToConsider.Contains(StreamingLevel)
```

<a id="sym-1299319"></a>

## UWorld::HasStreamingLevelsToConsider

Source/Runtime/Engine/Classes/Engine/World.h, строка 1050 · function

```
bool UWorld::HasStreamingLevelsToConsider() const
```

AST · строки 1050–1050

```
1050 Возвращает StreamingLevelsToConsider.GetStreamingLevels().Num() > 0
```

<a id="sym-1299320"></a>

## UWorld::GetCurrentLevelPendingVisibility

Source/Runtime/Engine/Classes/Engine/World.h, строка 1054 · function

```
ULevel * UWorld::GetCurrentLevelPendingVisibility() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1054–1054

```
1054 Возвращает nullptr
```

<a id="sym-1299321"></a>

## UWorld::IsLevelMakingVisible

Source/Runtime/Engine/Classes/Engine/World.h, строка 1057 · prototype

```
UE_API bool UWorld::IsLevelMakingVisible(const ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360841)

Комментарий исходника

```
Returns true if the level is in the process of being made visible
```

<a id="sym-1299322"></a>

## UWorld::HasAnyLevelMakingVisible

Source/Runtime/Engine/Classes/Engine/World.h, строка 1060 · prototype

```
UE_API bool UWorld::HasAnyLevelMakingVisible() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360839)

Комментарий исходника

```
Returns true if any level is in the process of being made visible
```

<a id="sym-1299323"></a>

## UWorld::GetCurrentLevelPendingInvisibility

Source/Runtime/Engine/Classes/Engine/World.h, строка 1064 · function

```
ULevel * UWorld::GetCurrentLevelPendingInvisibility() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1064–1064

```
1064 Возвращает nullptr
```

<a id="sym-1299324"></a>

## UWorld::IsLevelMakingInvisible

Source/Runtime/Engine/Classes/Engine/World.h, строка 1067 · prototype

```
UE_API bool UWorld::IsLevelMakingInvisible(const ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360842)

Комментарий исходника

```
Returns true if the level is in the process of being made invisible
```

<a id="sym-1299325"></a>

## UWorld::HasAnyLevelMakingInvisible

Source/Runtime/Engine/Classes/Engine/World.h, строка 1070 · prototype

```
UE_API bool UWorld::HasAnyLevelMakingInvisible() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360840)

Комментарий исходника

```
Returns true if any level is in the process of being made invisible
```

<a id="sym-1299326"></a>

## UWorld::AddStreamingLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1073 · prototype

```
UE_API void UWorld::AddStreamingLevel(ULevelStreaming * StreamingLevelToAdd)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360885)

Комментарий исходника

```
Add a streaming level to the list of streamed levels to consider.
```

<a id="sym-1299327"></a>

## UWorld::AddStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1076 · prototype

```
UE_API void UWorld::AddStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevelsToAdd)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360886)

Комментарий исходника

```
Add multiple streaming levels to the list of streamed levels to consider.
```

<a id="sym-1299328"></a>

## UWorld::AddUniqueStreamingLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1079 · prototype

```
UE_API void UWorld::AddUniqueStreamingLevel(ULevelStreaming * StreamingLevelToAdd)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360887)

Комментарий исходника

```
Add a streaming level to the list of streamed levels to consider. If this streaming level is in the array already then it won't be added again.
```

<a id="sym-1299329"></a>

## UWorld::AddUniqueStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1082 · prototype

```
UE_API void UWorld::AddUniqueStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevelsToAdd)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360888)

Комментарий исходника

```
Add multiple streaming levels to the list of streamed levels to consider.  If any of these streaming levels are in the array already then they won't be added again.
```

<a id="sym-1299330"></a>

## UWorld::SetStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1085 · prototype

```
UE_API void UWorld::SetStreamingLevels(TArray<ULevelStreaming * > && StreamingLevels)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360890)

Комментарий исходника

```
Replace the streaming levels array
```

<a id="sym-1299331"></a>

## UWorld::SetStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1088 · prototype

```
UE_API void UWorld::SetStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevels)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360889)

Комментарий исходника

```
Replace the streaming levels array
```

<a id="sym-1299332"></a>

## UWorld::RemoveStreamingLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1093 · prototype

```
UE_API bool UWorld::RemoveStreamingLevel(ULevelStreaming * StreamingLevelToRemove)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360892)

Комментарий исходника

```
Remove a streaming level to the list of streamed levels to consider.
 Returns true if the specified level was in the streaming levels list.
```

<a id="sym-1299333"></a>

## UWorld::RemoveStreamingLevelAt

Source/Runtime/Engine/Classes/Engine/World.h, строка 1098 · prototype

```
UE_API bool UWorld::RemoveStreamingLevelAt(int32 IndexToRemove)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360891)

Комментарий исходника

```
Remove a streaming level to the list of streamed levels to consider.
 Returns true if the specified index was a valid index for removal.
```

<a id="sym-1299334"></a>

## UWorld::RemoveStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1103 · prototype

```
UE_API int32 UWorld::RemoveStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevelsToRemove)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360893)

Комментарий исходника

```
Remove multiple streaming levels to the list of streamed levels to consider. 
Returns a count of how many of the specified levels were in the streaming levels list
```

<a id="sym-1299335"></a>

## UWorld::ClearStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1106 · prototype

```
UE_API void UWorld::ClearStreamingLevels()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360894)

Комментарий исходника

```
Reset the streaming levels array
```

<a id="sym-1299336"></a>

## UWorld::UpdateStreamingLevelShouldBeConsidered

Source/Runtime/Engine/Classes/Engine/World.h, строка 1109 · prototype

```
UE_API void UWorld::UpdateStreamingLevelShouldBeConsidered(ULevelStreaming * StreamingLevelToConsider)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360896)

Комментарий исходника

```
Inform the world that a streaming level has had a potentially state changing modification made to it so that it needs to be in the StreamingLevelsToConsider list.
```

<a id="sym-1299337"></a>

## UWorld::UpdateStreamingLevelPriority

Source/Runtime/Engine/Classes/Engine/World.h, строка 1112 · prototype

```
UE_API void UWorld::UpdateStreamingLevelPriority(ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360897)

Комментарий исходника

```
Inform the world that the streaming level has had its priority change and may need to be resorted if under consideration.
```

<a id="sym-1299338"></a>

## UWorld::PopulateStreamingLevelsToConsider

Source/Runtime/Engine/Classes/Engine/World.h, строка 1115 · prototype

```
UE_API void UWorld::PopulateStreamingLevelsToConsider()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360895)

Комментарий исходника

```
Examine all streaming levels and determine which ones should be considered.
```

<a id="sym-1299339"></a>

## UWorld::GetIsInBlockTillLevelStreamingCompleted

Source/Runtime/Engine/Classes/Engine/World.h, строка 1118 · function

```
bool UWorld::GetIsInBlockTillLevelStreamingCompleted() const
```

Результат определяет оператор > для левого операнда IsInBlockTillLevelStreamingCompleted и правого операнда 0.

AST · строки 1118–1118

```
1118 Возвращает IsInBlockTillLevelStreamingCompleted > 0
```

<a id="sym-1299340"></a>

## UWorld::GetBlockTillLevelStreamingCompletedEpoch

Source/Runtime/Engine/Classes/Engine/World.h, строка 1121 · function

```
int32 UWorld::GetBlockTillLevelStreamingCompletedEpoch() const
```

AST · строки 1121–1121

```
1121 Возвращает BlockTillLevelStreamingCompletedEpoch
```

<a id="sym-1299341"></a>

## UWorld::EnableActorTickAndUserCallbacks

Source/Runtime/Engine/Classes/Engine/World.h, строка 1138 · prototype

```
UE_API void UWorld::EnableActorTickAndUserCallbacks(bool bEnable)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360843)

Комментарий исходника

```
Enable/disable actor ticking and any user callbacks.

Applies to the following callbacks:
	BeginPlay()
	EndPlay()
	BeginComponentOverlap()
	EndComponentOverlap()
		Actor::Destroyed() and related ones found in the flow of UWorld::DestroyActor().
```

<a id="sym-1299342"></a>

## UWorld::IsActorTickAndUserCallbacksEnabled

Source/Runtime/Engine/Classes/Engine/World.h, строка 1139 · function

```
bool UWorld::IsActorTickAndUserCallbacksEnabled() const
```

AST · строки 1139–1139

```
1139 Возвращает bEnableActorTickAndUserCallbacks
```

<a id="sym-1299343"></a>

## UWorld::PushComponentGroupMove

Source/Runtime/Engine/Classes/Engine/World.h, строка 1150 · prototype

```
UE_API void UWorld::PushComponentGroupMove(const FScopedMovementUpdate * Scope)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360844)

Комментарий исходника

```
Experimental.

Adds the given scene component and movement data to be applied later in the frame (ProcessPendingGroupMoves)

@param SceneComp The Scene component to move later 
@param Scope The scoped movement update which represents the movement state to be applied later.
```

<a id="sym-1299344"></a>

## UWorld::ProcessPendingGroupMoves

Source/Runtime/Engine/Classes/Engine/World.h, строка 1159 · prototype

```
UE_API void UWorld::ProcessPendingGroupMoves(bool bProcessAllMoves=true)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360845)

Комментарий исходника

```
Experimental.

Processes any currently pending grouped move updates.

@param bProcessAllMoves if true, always process all pending moves. False for incremental partial updates
```

<a id="sym-1299345"></a>

## UWorld::SetLevelPendingVisibilityState

Source/Runtime/Engine/Classes/Engine/World.h, строка 1174 · prototype

```
UE_API void UWorld::SetLevelPendingVisibilityState(ULevel * InLevel,ELevelPendingVisibilityState InState)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360846)

Комментарий исходника

```
Sets level's PendingVisibilityState
```

<a id="sym-1299346"></a>

## UWorld::CanAddLoadedLevelToWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 1177 · prototype

```
UE_API bool UWorld::CanAddLoadedLevelToWorld(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360875)

Комментарий исходника

```
Returns whether AddToWorld should be skipped on a given level
```

<a id="sym-1299347"></a>

## UWorld::SpawnAndSetNoPawnPlayerController

Source/Runtime/Engine/Classes/Engine/World.h, строка 1180 · prototype

```
void UWorld::SpawnAndSetNoPawnPlayerController(UNetConnection * Connection,uint8 NetPlayerIndex,int32 LocalPlayerIdentifier)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360876)

Комментарий исходника

```
Spawn an instance of ANoPawnPlayerController and set it as the value of Connection::PlayerController.
```

<a id="sym-1299348"></a>

## UWorld::GetDemoNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 1209 · function

```
UDemoNetDriver * UWorld::GetDemoNetDriver() const
```

AST · строки 1209–1209

```
1209 Возвращает DemoNetDriver
```

<a id="sym-1299349"></a>

## UWorld::SetDemoNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 1212 · function

```
void UWorld::SetDemoNetDriver(UDemoNetDriver * const InDemoNetDriver)
```

Выполняет присваивание DemoNetDriver из InDemoNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1212–1212

```
1212 Записывает в DemoNetDriver значение InDemoNetDriver
```

<a id="sym-1299350"></a>

## UWorld::GetFeatureLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1229 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ERHIFeatureLevel::Type UWorld::GetFeatureLevel() const
```

AST · строки 1229–1229

```
1229 Возвращает FeatureLevel
```

<a id="sym-1299351"></a>

## UWorld::SetFeatureLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1230 · function

```
void UWorld::SetFeatureLevel(ERHIFeatureLevel::Type InFeatureLevel)
```

Выполняет присваивание FeatureLevel из InFeatureLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1230–1230

```
1230 Записывает в FeatureLevel значение InFeatureLevel
```

<a id="sym-1299352"></a>

## UWorld::SetBegunPlay

Source/Runtime/Engine/Classes/Engine/World.h, строка 1325 · prototype

```
UE_API void UWorld::SetBegunPlay(bool bHasBegunPlay)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360877)

Комментарий исходника

```
Sets whether BeginPlay has been called for actors in the world. Use BeginPlay and EndPlay below to start the process of changing this.
```

<a id="sym-1299353"></a>

## UWorld::GetBegunPlay

Source/Runtime/Engine/Classes/Engine/World.h, строка 1328 · prototype

```
UE_API bool UWorld::GetBegunPlay() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360878)

Комментарий исходника

```
Returns true if BeginPlay has been called on actors in the world (and EndPlay has not)
```

<a id="sym-1299354"></a>

## UWorld::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 1330 · prototype

```
UWorld::DECLARE_EVENT_OneParam(UWorld,FOnBeginPlay,bool)
```

Явное объявление · строки 1330–1330

```
Объявляет событие. Аргументы объявления — (UWorld,FOnBeginPlay,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1299355"></a>

## UWorld::GetOnBeginPlayEvent

Source/Runtime/Engine/Classes/Engine/World.h, строка 1332 · function

```
FOnBeginPlay & UWorld::GetOnBeginPlayEvent()
```

Границы Ctags · строки 1332–1332

```
1332 Возвращает OnBeginPlay
```

<a id="sym-1299356"></a>

## UWorld::ConditionallyCreateDefaultLevelCollections

Source/Runtime/Engine/Classes/Engine/World.h, строка 1451 · prototype

```
UE_API void UWorld::ConditionallyCreateDefaultLevelCollections()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360800)

Комментарий исходника

```
Creates the dynamic source and static level collections if they don't already exist.
```

<a id="sym-1299357"></a>

## UWorld::HandleTimelineScrubbed

Source/Runtime/Engine/Classes/Engine/World.h, строка 1469 · prototype

```
UE_API void UWorld::HandleTimelineScrubbed()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360908)

Комментарий исходника

```
Called from DemoNetDriver when playing back a replay and the timeline is successfully scrubbed
```

<a id="sym-1299358"></a>

## UWorld::SetNavigationSystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 1501 · prototype

```
UE_API void UWorld::SetNavigationSystem(UNavigationSystemBase * InNavigationSystem)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361082)

Комментарий исходника

```
Set the pointer to the Navigation System instance.
```

<a id="sym-1299359"></a>

## UWorld::SetCurrentLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1517 · prototype

```
UE_API bool UWorld::SetCurrentLevel(class ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361083)

Комментарий исходника

```
Set the CurrentLevel for this world. 
@return true if the current level changed.
```

<a id="sym-1299360"></a>

## UWorld::GetCurrentLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1521 · prototype

```
UE_API class ULevel * UWorld::GetCurrentLevel() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361084)

Комментарий исходника

```
Get the CurrentLevel for this world. *
```

<a id="sym-1299361"></a>

## UWorld::GetBlueprintObjectsBeingDebugged

Source/Runtime/Engine/Classes/Engine/World.h, строка 1531 · function

```
const FBlueprintToDebuggedObjectMap & UWorld::GetBlueprintObjectsBeingDebugged() const
```

Границы Ctags · строки 1531–1531

```
1531 Возвращает BlueprintObjectsBeingDebugged
```

<a id="sym-1299362"></a>

## UWorld::CreateFXSystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 1535 · prototype

```
UE_API void UWorld::CreateFXSystem()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361095)

Комментарий исходника

```
Creates a new FX system for this world
```

<a id="sym-1299363"></a>

## UWorld::InitializeSubsystems

Source/Runtime/Engine/Classes/Engine/World.h, строка 1538 · prototype

```
UE_API void UWorld::InitializeSubsystems()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361128)

Комментарий исходника

```
Initialize all world subsystems
```

<a id="sym-1299364"></a>

## UWorld::PostInitializeSubsystems

Source/Runtime/Engine/Classes/Engine/World.h, строка 1541 · prototype

```
UE_API void UWorld::PostInitializeSubsystems()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361129)

Комментарий исходника

```
Finalize initialization of all world subsystems
```

<a id="sym-1299365"></a>

## UWorld::ChangeFeatureLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 1547 · prototype

```
UE_API void UWorld::ChangeFeatureLevel(ERHIFeatureLevel::Type InFeatureLevel,bool bShowSlowProgressDialog=true,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361107)

Комментарий исходника

```
Change the feature level that this world is current rendering with
```

<a id="sym-1299366"></a>

## UWorld::ShaderPlatformChanged

Source/Runtime/Engine/Classes/Engine/World.h, строка 1549 · prototype

```
UE_API void UWorld::ShaderPlatformChanged(EShaderPlatform InShaderPlatform=EShaderPlatform::SP_NumPlatforms,bool bShowSlowProgressDialog=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361108)

<a id="sym-1299367"></a>

## UWorld::RecreateScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 1551 · prototype

```
UE_API void UWorld::RecreateScene(ERHIFeatureLevel::Type InFeatureLevel,bool bBroadcastChange=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361109)

<a id="sym-1299368"></a>

## UWorld::PurgeScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 1554 · prototype

```
UE_API void UWorld::PurgeScene()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361110)

Комментарий исходника

```
Recreate the editor world's FScene with a null scene interface to drop extra GPU memory during PIE
```

<a id="sym-1299369"></a>

## UWorld::RestoreScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 1557 · prototype

```
UE_API void UWorld::RestoreScene()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361111)

Комментарий исходника

```
Restore the purged editor world FScene back to the proper GPU representation
```

<a id="sym-1299370"></a>

## UWorld::OnAddExtraObjectsToDelete

Source/Runtime/Engine/Classes/Engine/World.h, строка 1559 · prototype

```
UE_API void UWorld::OnAddExtraObjectsToDelete(const TArray<UObject * > & InObjectsToDelete,TSet<UObject * > & OutSecondaryObjects)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361112)

<a id="sym-1299371"></a>

## UWorld::SetShouldTick

Source/Runtime/Engine/Classes/Engine/World.h, строка 1569 · function

```
void UWorld::SetShouldTick(const bool bInShouldTick)
```

Выполняет присваивание bShouldTick из bInShouldTick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1569–1569

```
1569 Записывает в bShouldTick значение bInShouldTick
```

<a id="sym-1299372"></a>

## UWorld::ShouldTick

Source/Runtime/Engine/Classes/Engine/World.h, строка 1572 · function

```
bool UWorld::ShouldTick() const
```

AST · строки 1572–1572

```
1572 Возвращает bShouldTick
```

<a id="sym-1299373"></a>

## UWorld::GetChaosEventRelay

Source/Runtime/Engine/Classes/Engine/World.h, строка 1606 · prototype

```
UE_API UChaosEventRelay * UWorld::GetChaosEventRelay()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360792)

Комментарий исходника

```
Access to the ChaosEventRelay to access all registered events.
```

<a id="sym-1299374"></a>

## UWorld::GetStateStream

Source/Runtime/Engine/Classes/Engine/World.h, строка 1615 · function

```
T & UWorld::GetStateStream()
```

Границы Ctags · строки 1615–1615

```
1615 Возвращает *static_cast<T*>(InternalGetStateStream(T::Id))
```

<a id="sym-1299375"></a>

## UWorld::GetStateStreamManager

Source/Runtime/Engine/Classes/Engine/World.h, строка 1618 · function

```
IStateStreamManager * UWorld::GetStateStreamManager()
```

AST · строки 1618–1618

```
1618 Возвращает StateStreamManager
```

<a id="sym-1299376"></a>

## UWorld::GetLaneId

Source/Runtime/Engine/Classes/Engine/World.h, строка 1619 · function

```
uint32 UWorld::GetLaneId()
```

AST · строки 1619–1619

```
1619 Возвращает LaneId
```

<a id="sym-1299377"></a>

## UWorld::GetComponentsThatNeedEndOfFrameUpdate

Source/Runtime/Engine/Classes/Engine/World.h, строка 1630 · function

```
TArray<TObjectPtr<UActorComponent>> & UWorld::GetComponentsThatNeedEndOfFrameUpdate(UActorComponent * Component)
```

Границы Ctags · строки 1630–1633

```
1632 Возвращает Component->IsReadyForEarlyEndOfFrameUpdate() ? ComponentsThatNeedEndOfFrameUpdate_AsyncTick : ComponentsThatNeedEndOfFrameUpdate
```

<a id="sym-1299378"></a>

## UWorld::GetComponentsThatNeedEndOfFrameUpdate

Source/Runtime/Engine/Classes/Engine/World.h, строка 1635 · function

```
const TArray<TObjectPtr<UActorComponent>> & UWorld::GetComponentsThatNeedEndOfFrameUpdate(UActorComponent * Component) const
```

Границы Ctags · строки 1635–1638

```
1637 Возвращает Component->IsReadyForEarlyEndOfFrameUpdate() ? ComponentsThatNeedEndOfFrameUpdate_AsyncTick : ComponentsThatNeedEndOfFrameUpdate
```

<a id="sym-1299379"></a>

## UWorld::GetComponentsThatNeedEndOfFrameSync

Source/Runtime/Engine/Classes/Engine/World.h, строка 1640 · function

```
TSet<TObjectPtr<UActorComponent>> & UWorld::GetComponentsThatNeedEndOfFrameSync(UActorComponent * Component)
```

Границы Ctags · строки 1640–1643

```
1642 Возвращает Component->IsReadyForEarlyEndOfFrameUpdate() ? ComponentsThatNeedPreEndOfFrameSync_AsyncTick : ComponentsThatNeedPreEndOfFrameSync
```

<a id="sym-1299380"></a>

## UWorld::SendAllEndOfFrameUpdatesInternal

Source/Runtime/Engine/Classes/Engine/World.h, строка 1674 · prototype

```
void UWorld::SendAllEndOfFrameUpdatesInternal(EEndOfFrameUpdateLocation Location)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332135)

<a id="sym-1299381"></a>

## UWorld::ResetAsyncTrace

Source/Runtime/Engine/Classes/Engine/World.h, строка 1725 · prototype

```
UE_API void UWorld::ResetAsyncTrace()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319702)

Комментарий исходника

```
Reset Async Trace Buffer *
```

<a id="sym-1299382"></a>

## UWorld::WaitForAllAsyncTraceTasks

Source/Runtime/Engine/Classes/Engine/World.h, строка 1728 · prototype

```
UE_API void UWorld::WaitForAllAsyncTraceTasks()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319701)

Комментарий исходника

```
Wait for all Async Trace Buffer to be done *
```

<a id="sym-1299383"></a>

## UWorld::FinishAsyncTrace

Source/Runtime/Engine/Classes/Engine/World.h, строка 1731 · prototype

```
UE_API void UWorld::FinishAsyncTrace()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319703)

Комментарий исходника

```
Finish Async Trace Buffer *
```

<a id="sym-1299384"></a>

## UWorld::RepairSingletonActorOfClass

Source/Runtime/Engine/Classes/Engine/World.h, строка 1734 · prototype

```
UE_API void UWorld::RepairSingletonActorOfClass(TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360794)

Комментарий исходника

```
Utility function that is used to ensure that a World has the correct singleton actor of the provided class
```

<a id="sym-1299385"></a>

## UWorld::RepairSingletonActorOfClass

Source/Runtime/Engine/Classes/Engine/World.h, строка 1735 · function

```
void UWorld::RepairSingletonActorOfClass()
```

AST · строки 1735–1735

```
1735 Вызывает RepairSingletonActorOfClass(T::StaticClass())
```

<a id="sym-1299386"></a>

## UWorld::RepairWorldSettings

Source/Runtime/Engine/Classes/Engine/World.h, строка 1738 · prototype

```
UE_API void UWorld::RepairWorldSettings()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360795)

Комментарий исходника

```
Utility function that is used to ensure that a World has the correct WorldSettings
```

<a id="sym-1299387"></a>

## UWorld::RepairSingletonActors

Source/Runtime/Engine/Classes/Engine/World.h, строка 1741 · prototype

```
UE_API void UWorld::RepairSingletonActors()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360796)

Комментарий исходника

```
Utility function that is used to ensure that a World has the correct singleton actors
```

<a id="sym-1299388"></a>

## UWorld::RepairStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1744 · prototype

```
UE_API void UWorld::RepairStreamingLevels()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360793)

Комментарий исходника

```
Utility function to cleanup streaming levels that point to invalid level packages
```

<a id="sym-1299389"></a>

## UWorld::RepairChaosActors

Source/Runtime/Engine/Classes/Engine/World.h, строка 1747 · prototype

```
UE_API void UWorld::RepairChaosActors()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360791)

Комментарий исходника

```
Utility function that is used to ensure that a World has the correct ChaosActor
```

<a id="sym-1299390"></a>

## UWorld::RepairDefaultBrush

Source/Runtime/Engine/Classes/Engine/World.h, строка 1751 · prototype

```
UE_API void UWorld::RepairDefaultBrush()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360797)

Комментарий исходника

```
Utility function to make sure there is a valid default builder brush
```

<a id="sym-1299391"></a>

## UWorld::BroadcastTickDispatch

Source/Runtime/Engine/Classes/Engine/World.h, строка 1787 · prototype

```
UE_API void UWorld::BroadcastTickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361144)

Комментарий исходника

```
All registered net drivers TickDispatch()
```

<a id="sym-1299392"></a>

## UWorld::BroadcastPostTickDispatch

Source/Runtime/Engine/Classes/Engine/World.h, строка 1790 · prototype

```
UE_API void UWorld::BroadcastPostTickDispatch()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361145)

Комментарий исходника

```
All registered net drivers PostTickDispatch()
```

<a id="sym-1299393"></a>

## UWorld::BroadcastPreTickFlush

Source/Runtime/Engine/Classes/Engine/World.h, строка 1793 · prototype

```
UE_API void UWorld::BroadcastPreTickFlush(float DeltaTime)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361146)

Комментарий исходника

```
PreTickFlush
```

<a id="sym-1299394"></a>

## UWorld::BroadcastTickFlush

Source/Runtime/Engine/Classes/Engine/World.h, строка 1796 · prototype

```
UE_API void UWorld::BroadcastTickFlush(float DeltaTime)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361147)

Комментарий исходника

```
All registered net drivers TickFlush()
```

<a id="sym-1299395"></a>

## UWorld::BroadcastPostTickFlush

Source/Runtime/Engine/Classes/Engine/World.h, строка 1799 · prototype

```
UE_API void UWorld::BroadcastPostTickFlush(float DeltaTime)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361148)

Комментарий исходника

```
All registered net drivers PostTickFlush()
```

<a id="sym-1299396"></a>

## UWorld::DECLARE_EVENT

Source/Runtime/Engine/Classes/Engine/World.h, строка 1802 · prototype

```
UWorld::DECLARE_EVENT(UWorld,FOnLevelsChangedEvent)
```

Явное объявление · строки 1802–1802

```
Объявляет событие. Аргументы объявления — (UWorld,FOnLevelsChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1299397"></a>

## UWorld::DECLARE_EVENT

Source/Runtime/Engine/Classes/Engine/World.h, строка 1808 · prototype

```
UWorld::DECLARE_EVENT(UWorld,FOnAllLevelsChangedEvent)
```

Явное объявление · строки 1808–1808

```
Объявляет событие. Аргументы объявления — (UWorld,FOnAllLevelsChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1299398"></a>

## UWorld::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 1814 · prototype

```
UWorld::DECLARE_EVENT_OneParam(UWorld,FWorldPartitionInitializedEvent,UWorldPartition *)
```

Явное объявление · строки 1814–1814

```
Объявляет событие. Аргументы объявления — (UWorld,FWorldPartitionInitializedEvent,UWorldPartition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1299399"></a>

## UWorld::BroadcastWorldPartitionInitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 1818 · function

```
void UWorld::BroadcastWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление OnWorldPartitionInitializedEvent.Broadcast с аргументами InWorldPartition. Сам вызов записан как отдельная инструкция.

AST · строки 1818–1821

```
1820 Вызывает OnWorldPartitionInitializedEvent.Broadcast(InWorldPartition)
```

<a id="sym-1299400"></a>

## UWorld::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 1824 · prototype

```
UWorld::DECLARE_EVENT_OneParam(UWorld,FWorldPartitionUninitializedEvent,UWorldPartition *)
```

Явное объявление · строки 1824–1824

```
Объявляет событие. Аргументы объявления — (UWorld,FWorldPartitionUninitializedEvent,UWorldPartition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1299401"></a>

## UWorld::BroadcastWorldPartitionUninitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 1828 · function

```
void UWorld::BroadcastWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление OnWorldPartitionUninitializedEvent.Broadcast с аргументами InWorldPartition. Сам вызов записан как отдельная инструкция.

AST · строки 1828–1831

```
1830 Вызывает OnWorldPartitionUninitializedEvent.Broadcast(InWorldPartition)
```

<a id="sym-1299402"></a>

## UWorld::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 1836 · prototype

```
UWorld::DECLARE_EVENT_ThreeParams(UWorld,FAddLevelToWorldExtensionEvent,ULevel *,const bool,bool &)
```

Явное объявление · строки 1836–1836

```
Объявляет событие. Аргументы объявления — (UWorld,FAddLevelToWorldExtensionEvent,ULevel *,const bool,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299403"></a>

## UWorld::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 1842 · prototype

```
UWorld::DECLARE_EVENT_ThreeParams(UWorld,FRemoveLevelFromWorldExtensionEvent,ULevel *,const bool,bool &)
```

Явное объявление · строки 1842–1842

```
Объявляет событие. Аргументы объявления — (UWorld,FRemoveLevelFromWorldExtensionEvent,ULevel *,const bool,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299404"></a>

## UWorld::BroadcastSelectedLevelsChanged

Source/Runtime/Engine/Classes/Engine/World.h, строка 1851 · prototype

```
UE_API void UWorld::BroadcastSelectedLevelsChanged()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361071)

Комментарий исходника

```
Broadcasts that selected levels have changed.
```

<a id="sym-1299405"></a>

## UWorld::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/World.h, строка 1857 · prototype

```
UWorld::DECLARE_TS_MULTICAST_DELEGATE(FOnSelectedLevelsChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Called when selected level list changes.
```

<a id="sym-1299406"></a>

## UWorld::GetShouldForceUnloadStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1893 · function

```
bool UWorld::GetShouldForceUnloadStreamingLevels() const
```

AST · строки 1893–1893

```
1893 Возвращает bShouldForceUnloadStreamingLevels
```

<a id="sym-1299407"></a>

## UWorld::SetShouldForceUnloadStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1894 · prototype

```
UE_API void UWorld::SetShouldForceUnloadStreamingLevels(bool bInShouldForceUnloadStreamingLevels)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360883)

<a id="sym-1299408"></a>

## UWorld::GetShouldForceVisibleStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1896 · function

```
bool UWorld::GetShouldForceVisibleStreamingLevels() const
```

AST · строки 1896–1896

```
1896 Возвращает bShouldForceVisibleStreamingLevels
```

<a id="sym-1299409"></a>

## UWorld::SetShouldForceVisibleStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 1897 · prototype

```
UE_API void UWorld::SetShouldForceVisibleStreamingLevels(bool bInShouldForceVisibleStreamingLevels)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360884)

<a id="sym-1299410"></a>

## UWorld::DebugDrawSceneQueries

Source/Runtime/Engine/Classes/Engine/World.h, строка 1906 · function

```
bool UWorld::DebugDrawSceneQueries(const FName & UsedTraceTag) const
```

AST · строки 1906–1909

```
1908 Возвращает (bDebugDrawAllTraceTags || ((DebugDrawTraceTag != NAME_None) && (DebugDrawTraceTag == UsedTraceTag))) && IsInGameThread()
```

<a id="sym-1299411"></a>

## UWorld::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 1913 · prototype

```
UWorld::DECLARE_EVENT_TwoParams(UWorld,FOnBeginPostProcessSettings,FVector,FSceneView *)
```

Явное объявление · строки 1913–1913

```
Объявляет событие. Аргументы объявления — (UWorld,FOnBeginPostProcessSettings,FVector,FSceneView *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1299412"></a>

## UWorld::FPostProcessVolumeIterator::FIterator::FIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 1934 · function

```
UWorld::FPostProcessVolumeIterator::FIterator::FIterator(const TConstArrayView<FPostProcessVolumeEntry> InEntries,int32 InIndex)
```

AST · строки 1934–1938

```
1935 Инициализирует — : Entries(InEntries), Index(InIndex)
1937 Вызывает AdvanceToValid()
```

<a id="sym-1299413"></a>

## UWorld::FPostProcessVolumeIterator::FIterator::operator *

Source/Runtime/Engine/Classes/Engine/World.h, строка 1940 · function

```
IInterface_PostProcessVolume & UWorld::FPostProcessVolumeIterator::FIterator::operator *() const
```

Границы Ctags · строки 1940–1940

```
1940 Возвращает *Current
```

<a id="sym-1299414"></a>

## UWorld::FPostProcessVolumeIterator::FIterator::operator ++

Source/Runtime/Engine/Classes/Engine/World.h, строка 1942 · function

```
FIterator & UWorld::FPostProcessVolumeIterator::FIterator::operator ++()
```

Границы Ctags · строки 1942–1947

```
1944 Операция — ++Index
1945 Вызывает AdvanceToValid()
1946 Возвращает *this
```

<a id="sym-1299415"></a>

## UWorld::FPostProcessVolumeIterator::FIterator::operator !=

Source/Runtime/Engine/Classes/Engine/World.h, строка 1949 · function

```
bool UWorld::FPostProcessVolumeIterator::FIterator::operator !=(FSentinel) const
```

Результат определяет оператор != для левого операнда Current и правого операнда nullptr.

AST · строки 1949–1949

```
1949 Возвращает Current != nullptr
```

<a id="sym-1299416"></a>

## UWorld::FPostProcessVolumeIterator::FIterator::AdvanceToValid

Source/Runtime/Engine/Classes/Engine/World.h, строка 1952 · prototype

```
UE_API void UWorld::FPostProcessVolumeIterator::FIterator::AdvanceToValid()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361122)

<a id="sym-1299417"></a>

## UWorld::FPostProcessVolumeIterator::FPostProcessVolumeIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 1959 · function

```
UWorld::FPostProcessVolumeIterator::FPostProcessVolumeIterator(const TArray<FPostProcessVolumeEntry> & InEntries)
```

AST · строки 1959–1961

```
1960 Инициализирует — : Entries(InEntries)
1961 Пустое тело функции.
```

<a id="sym-1299418"></a>

## UWorld::FPostProcessVolumeIterator::begin

Source/Runtime/Engine/Classes/Engine/World.h, строка 1963 · function

```
FIterator UWorld::FPostProcessVolumeIterator::begin() const
```

Возвращает результат FIterator с аргументами Entries, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1963–1963

```
1963 Возвращает FIterator(Entries, 0)
```

<a id="sym-1299419"></a>

## UWorld::FPostProcessVolumeIterator::end

Source/Runtime/Engine/Classes/Engine/World.h, строка 1964 · function

```
FSentinel UWorld::FPostProcessVolumeIterator::end() const
```

AST · строки 1964–1964

```
1964 Возвращает {}
```

<a id="sym-1299420"></a>

## UWorld::AddPostProcessVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 1971 · prototype

```
UE_API void UWorld::AddPostProcessVolume(TWeakInterfacePtr<IInterface_PostProcessVolume> InVolume)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361125)

Комментарий исходника

```
Inserts a UObject-based post process volume into the world in priority order
```

<a id="sym-1299421"></a>

## UWorld::InsertPostProcessVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 1974 · prototype

```
UE_API void UWorld::InsertPostProcessVolume(IInterface_PostProcessVolume * InVolume)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361124)

<a id="sym-1299422"></a>

## UWorld::RemovePostProcessVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 1979 · prototype

```
UE_API bool UWorld::RemovePostProcessVolume(IInterface_PostProcessVolume * InVolume)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361126)

Комментарий исходника

```
Removes a post process volume from the world.  Returns true if it was successfully removed. 
 Accepts both UObject and non-UObject based PPVs.
```

<a id="sym-1299423"></a>

## UWorld::AddPostProcessingSettings

Source/Runtime/Engine/Classes/Engine/World.h, строка 1982 · prototype

```
UE_API void UWorld::AddPostProcessingSettings(FVector ViewLocation,FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361134)

Комментарий исходника

```
Called when a scene view for this world needs the worlds post process settings computed
```

<a id="sym-1299424"></a>

## UWorld::GetPostProcessVolumeIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 1985 · function

```
FPostProcessVolumeIterator UWorld::GetPostProcessVolumeIterator() const
```

Возвращает результат FPostProcessVolumeIterator с аргументами PostProcessVolumeEntries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1985–1988

```
1987 Возвращает FPostProcessVolumeIterator(PostProcessVolumeEntries)
```

<a id="sym-1299425"></a>

## UWorld::InsertPostProcessVolumeEntry

Source/Runtime/Engine/Classes/Engine/World.h, строка 1996 · prototype

```
void UWorld::InsertPostProcessVolumeEntry(FPostProcessVolumeEntry InVolume)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361123)

<a id="sym-1299426"></a>

## UWorld::RemovePostProcessVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 1997 · prototype

```
void UWorld::RemovePostProcessVolume(int32 Index)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361127)

<a id="sym-1299427"></a>

## UWorld::HasMarkedObjectsPendingKill

Source/Runtime/Engine/Classes/Engine/World.h, строка 2089 · function

```
bool UWorld::HasMarkedObjectsPendingKill() const
```

AST · строки 2089–2089

```
2089 Возвращает bMarkedObjectsPendingKill
```

<a id="sym-1299428"></a>

## UWorld::UWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 2115 · prototype

```
UE_API UWorld::UWorld(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1361.md#sym-1360755)

Комментарий исходника

```
UWorld default constructor
```

<a id="sym-1299429"></a>

## UWorld::LineTraceTestByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2128 · prototype

```
UE_API bool UWorld::LineTraceTestByChannel(const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319619)

Комментарий исходника

```
Trace a ray against the world using a specific channel and return if a blocking hit is found.
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  TraceChannel    The 'channel' that this ray is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
 @return TRUE if a blocking hit is found
```

<a id="sym-1299430"></a>

## UWorld::LineTraceTestByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2139 · prototype

```
UE_API bool UWorld::LineTraceTestByObjectType(const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319630)

Комментарий исходника

```
Trace a ray against the world using object types and return if a blocking hit is found.
 @param  Start           	Start location of the ray
 @param  End             	End location of the ray
@param	ObjectQueryParams	List of object types it's looking for
 @param  Params          	Additional parameters used for the trace
 @return TRUE if any hit is found
```

<a id="sym-1299431"></a>

## UWorld::LineTraceTestByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2149 · prototype

```
UE_API bool UWorld::LineTraceTestByProfile(const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319637)

Комментарий исходника

```
Trace a ray against the world using a specific profile and return if a blocking hit is found.
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param  Params          Additional parameters used for the trace
 @return TRUE if a blocking hit is found
```

<a id="sym-1299432"></a>

## UWorld::LineTraceSingleByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2161 · prototype

```
UE_API bool UWorld::LineTraceSingleByChannel(struct FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319620)

Комментарий исходника

```
Trace a ray against the world using a specific channel and return the first blocking hit
 @param  OutHit          First blocking hit found
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  TraceChannel    The 'channel' that this ray is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace	 
 @return TRUE if a blocking hit is found
```

<a id="sym-1299433"></a>

## UWorld::LineTraceFromScreenProjection

Source/Runtime/Engine/Classes/Engine/World.h, строка 2174 · prototype

```
UE_API bool UWorld::LineTraceFromScreenProjection(FHitResult & OutHit,const FSceneViewProjectionData & ProjectionData,const FVector2D & ScreenPosition,const ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const float TraceDistance) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319621)

Комментарий исходника

```
Deproject a 2D screen-space coordinate using the supplied projection data, then line-trace from the resulting world-space ray.

 @param  OutHit          First blocking hit found
 @param  ProjectionData  View origin / rotation / projection matrix and view rect used for deprojection
 @param  ScreenPosition  Screen-space coordinate (pixels, relative to the view rect)
 @param  TraceChannel    The 'channel' the ray is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
 @param  TraceDistance   Maximum distance to trace along the deprojected direction
 @return TRUE if a blocking hit is found
```

<a id="sym-1299434"></a>

## UWorld::LineTraceSingleByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2185 · prototype

```
UE_API bool UWorld::LineTraceSingleByObjectType(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319631)

Комментарий исходника

```
Trace a ray against the world using object types and return the first blocking hit
 @param  OutHit          First blocking hit found
 @param  Start           Start location of the ray
 @param  End             End location of the ray
@param	ObjectQueryParams	List of object types it's looking for
 @param  Params          Additional parameters used for the trace
 @return TRUE if any hit is found
```

<a id="sym-1299435"></a>

## UWorld::LineTraceSingleByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2196 · prototype

```
UE_API bool UWorld::LineTraceSingleByProfile(struct FHitResult & OutHit,const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319638)

Комментарий исходника

```
Trace a ray against the world using a specific profile and return the first blocking hit
 @param  OutHit          First blocking hit found
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param  Params          Additional parameters used for the trace
 @return TRUE if a blocking hit is found
```

<a id="sym-1299436"></a>

## UWorld::LineTraceMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2210 · prototype

```
UE_API bool UWorld::LineTraceMultiByChannel(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319622)

Комментарий исходника

```
Trace a ray against the world using a specific channel and return overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
 @param  OutHits         Array of hits found between ray and the world
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  TraceChannel    The 'channel' that this ray is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace	 
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299437"></a>

## UWorld::LineTraceMultiByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2224 · prototype

```
UE_API bool UWorld::LineTraceMultiByObjectType(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319632)

Комментарий исходника

```
Trace a ray against the world using object types and return overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
 @param  OutHits         Array of hits found between ray and the world
 @param  Start           Start location of the ray
 @param  End             End location of the ray
@param	ObjectQueryParams	List of object types it's looking for
 @param  Params          Additional parameters used for the trace
 @return TRUE if any hit is found
```

<a id="sym-1299438"></a>

## UWorld::LineTraceMultiByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2238 · prototype

```
UE_API bool UWorld::LineTraceMultiByProfile(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319639)

Комментарий исходника

```
Trace a ray against the world using a specific profile and return overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
 @param  OutHits         Array of hits found between ray and the world
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param  Params          Additional parameters used for the trace
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299439"></a>

## UWorld::SweepTestByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2250 · prototype

```
UE_API bool UWorld::SweepTestByChannel(const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319623)

Комментарий исходника

```
Sweep a shape against the world using a specific channel and return if a blocking hit is found.
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  TraceChannel    The 'channel' that this trace uses, used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace	 	 
 @return TRUE if a blocking hit is found
```

<a id="sym-1299440"></a>

## UWorld::SweepTestByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2261 · prototype

```
UE_API bool UWorld::SweepTestByObjectType(const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319633)

Комментарий исходника

```
Sweep a shape against the world using object types and return if a blocking hit is found.
 @param  Start           Start location of the shape
 @param  End             End location of the shape
@param	ObjectQueryParams	List of object types it's looking for
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if any hit is found
```

<a id="sym-1299441"></a>

## UWorld::SweepTestByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2273 · prototype

```
UE_API bool UWorld::SweepTestByProfile(const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319640)

Комментарий исходника

```
Sweep a shape against the world using a specific profile and return if a blocking hit is found.
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if a blocking hit is found
```

<a id="sym-1299442"></a>

## UWorld::SweepSingleByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2286 · prototype

```
UE_API bool UWorld::SweepSingleByChannel(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319624)

Комментарий исходника

```
Sweep a shape against the world and return the first blocking hit using a specific channel
 @param  OutHit          First blocking hit found
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  TraceChannel    The 'channel' that this trace is in, used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace	 
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299443"></a>

## UWorld::SweepSingleByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2298 · prototype

```
UE_API bool UWorld::SweepSingleByObjectType(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319634)

Комментарий исходника

```
Sweep a shape against the world and return the first blocking hit using object types
 @param  OutHit          First blocking hit found
 @param  Start           Start location of the shape
 @param  End             End location of the shape
@param	ObjectQueryParams	List of object types it's looking for
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if any hit is found
```

<a id="sym-1299444"></a>

## UWorld::SweepSingleByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2310 · prototype

```
UE_API bool UWorld::SweepSingleByProfile(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319641)

Комментарий исходника

```
Sweep a shape against the world and return the first blocking hit using a specific profile
 @param  OutHit          First blocking hit found
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299445"></a>

## UWorld::SweepMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2325 · prototype

```
UE_API bool UWorld::SweepMultiByChannel(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319625)

Комментарий исходника

```
Sweep a shape against the world and return all initial overlaps using a specific channel (including blocking) if requested, then overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
 @param  OutHits         Array of hits found between ray and the world
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  TraceChannel    The 'channel' that this ray is in, used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace	 
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299446"></a>

## UWorld::SweepMultiByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2339 · prototype

```
UE_API bool UWorld::SweepMultiByObjectType(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319635)

Комментарий исходника

```
Sweep a shape against the world and return all initial overlaps using object types (including blocking) if requested, then overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
 @param  OutHits         Array of hits found between ray and the world
 @param  Start           Start location of the shape
 @param  End             End location of the shape
@param	ObjectQueryParams	List of object types it's looking for
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if any hit is found
```

<a id="sym-1299447"></a>

## UWorld::SweepMultiByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2353 · prototype

```
UE_API bool UWorld::SweepMultiByProfile(TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319642)

Комментарий исходника

```
Sweep a shape against the world and return all initial overlaps using a specific profile, then overlapping hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
 @param  OutHits         Array of hits found between ray and the world
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299448"></a>

## UWorld::OverlapBlockingTestByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2364 · prototype

```
UE_API bool UWorld::OverlapBlockingTestByChannel(const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319626)

Комментарий исходника

```
Test the collision of a shape at the supplied location using a specific channel, and return if any blocking overlap is found
 @param  Pos             Location of center of box to test against the world
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param  CollisionShape	CollisionShape - supports Box, Sphere, Capsule, Convex
 @param  Params          Additional parameters used for the trace
 @param  ResponseParam	ResponseContainer to be used for this trace
 @return TRUE if any blocking results are found
```

<a id="sym-1299449"></a>

## UWorld::OverlapAnyTestByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2375 · prototype

```
UE_API bool UWorld::OverlapAnyTestByChannel(const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319627)

Комментарий исходника

```
Test the collision of a shape at the supplied location using a specific channel, and return if any blocking or overlapping shape is found
 @param  Pos             Location of center of box to test against the world
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param  CollisionShape	CollisionShape - supports Box, Sphere, Capsule, Convex
 @param  Params          Additional parameters used for the trace
 @param  ResponseParam	ResponseContainer to be used for this trace
 @return TRUE if any blocking or overlapping results are found
```

<a id="sym-1299450"></a>

## UWorld::OverlapAnyTestByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2385 · prototype

```
UE_API bool UWorld::OverlapAnyTestByObjectType(const FVector & Pos,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319636)

Комментарий исходника

```
Test the collision of a shape at the supplied location using object types, and return if any overlap is found
 @param  Pos             Location of center of box to test against the world
 @param  ObjectQueryParams	List of object types it's looking for
 @param  CollisionShape	CollisionShape - supports Box, Sphere, Capsule, Convex
 @param  Params          Additional parameters used for the trace
 @return TRUE if any blocking results are found
```

<a id="sym-1299451"></a>

## UWorld::OverlapBlockingTestByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2395 · prototype

```
UE_API bool UWorld::OverlapBlockingTestByProfile(const FVector & Pos,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319643)

Комментарий исходника

```
Test the collision of a shape at the supplied location using a specific profile, and return if any blocking overlap is found
 @param  Pos             Location of center of box to test against the world
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if any blocking results are found
```

<a id="sym-1299452"></a>

## UWorld::OverlapAnyTestByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2405 · prototype

```
UE_API bool UWorld::OverlapAnyTestByProfile(const FVector & Pos,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319644)

Комментарий исходника

```
Test the collision of a shape at the supplied location using a specific profile, and return if any blocking or overlap is found
 @param  Pos             Location of center of box to test against the world
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if any blocking or overlapping results are found
```

<a id="sym-1299453"></a>

## UWorld::OverlapMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2418 · prototype

```
UE_API bool UWorld::OverlapMultiByChannel(TArray<struct FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319628)

Комментарий исходника

```
Test the collision of a shape at the supplied location using a specific channel, and determine the set of components that it overlaps
 @param  OutOverlaps     Array of components found to overlap supplied box
 @param  Pos             Location of center of shape to test against the world
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
 @return TRUE if OutOverlaps contains any blocking results
```

<a id="sym-1299454"></a>

## UWorld::OverlapMultiByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2430 · prototype

```
UE_API bool UWorld::OverlapMultiByObjectType(TArray<struct FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319629)

Комментарий исходника

```
Test the collision of a shape at the supplied location using object types, and determine the set of components that it overlaps
 @param  OutOverlaps     Array of components found to overlap supplied box
 @param  Pos             Location of center of shape to test against the world
@param	ObjectQueryParams	List of object types it's looking for
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if any overlap is found
```

<a id="sym-1299455"></a>

## UWorld::OverlapMultiByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2441 · prototype

```
UE_API bool UWorld::OverlapMultiByProfile(TArray<struct FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319645)

Комментарий исходника

```
Test the collision of a shape at the supplied location using a specific profile, and determine the set of components that it overlaps
 @param  OutOverlaps     Array of components found to overlap supplied box
 @param  Pos             Location of center of shape to test against the world
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
 @return TRUE if OutOverlaps contains any blocking results
```

<a id="sym-1299456"></a>

## UWorld::ComponentSweepMulti

Source/Runtime/Engine/Classes/Engine/World.h, строка 2456 · prototype

```
UE_API bool UWorld::ComponentSweepMulti(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FQuat & Rot,const FComponentQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319649)

Комментарий исходника

```
Sweep the geometry of the supplied component, and determine the set of components that it hits.
 @note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
 @param  OutHits         Array of hits found between ray and the world
 @param  PrimComp        Component's geometry to test against the world. Transform of this component is ignored
 @param  Start           Start location of the trace
 @param  End             End location of the trace
 @param  Rot             Rotation of PrimComp geometry for test against the world (rotation remains constant over sweep)
 @param  Params          Additional parameters used for the trace
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299457"></a>

## UWorld::ComponentSweepMulti

Source/Runtime/Engine/Classes/Engine/World.h, строка 2457 · prototype

```
bool UWorld::ComponentSweepMulti(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FRotator & Rot,const FComponentQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299883)

<a id="sym-1299458"></a>

## UWorld::ComponentSweepMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2470 · prototype

```
UE_API bool UWorld::ComponentSweepMultiByChannel(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319650)

Комментарий исходника

```
Sweep the geometry of the supplied component using a specific channel, and determine the set of components that it hits.
 @note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
 @param  OutHits         Array of hits found between ray and the world
 @param  PrimComp        Component's geometry to test against the world. Transform of this component is ignored
 @param  Start           Start location of the trace
 @param  End             End location of the trace
 @param  Rot             Rotation of PrimComp geometry for test against the world (rotation remains constant over sweep)
 @param  Params          Additional parameters used for the trace
 @return TRUE if OutHits contains any blocking hit entries
```

<a id="sym-1299459"></a>

## UWorld::ComponentSweepMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2471 · prototype

```
bool UWorld::ComponentSweepMultiByChannel(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FRotator & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299884)

<a id="sym-1299460"></a>

## UWorld::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Engine/World.h, строка 2485 · prototype

```
UE_API bool UWorld::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FQuat & Rot,const FComponentQueryParams & Params=FComponentQueryParams::DefaultComponentQueryParams,const FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319646)

Комментарий исходника

```
Test the collision of the supplied component at the supplied location/rotation using object types, and determine the set of components that it overlaps
 @note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
 @param  OutOverlaps     Array of overlaps found between component in specified pose and the world
 @param  PrimComp        Component's geometry to test against the world. Transform of this component is ignored
 @param  Pos             Location of PrimComp geometry for test against the world
 @param  Rot             Rotation of PrimComp geometry for test against the world
@param	ObjectQueryParams	List of object types it's looking for. When this enters, we do object query with component shape
 @return TRUE if any hit is found
```

<a id="sym-1299461"></a>

## UWorld::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Engine/World.h, строка 2486 · prototype

```
bool UWorld::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FRotator & Rot,const FComponentQueryParams & Params=FComponentQueryParams::DefaultComponentQueryParams,const FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299881)

<a id="sym-1299462"></a>

## UWorld::ComponentOverlapMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2498 · prototype

```
UE_API bool UWorld::ComponentOverlapMultiByChannel(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params=FComponentQueryParams::DefaultComponentQueryParams,const FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319647)

Комментарий исходника

```
Test the collision of the supplied component at the supplied location/rotation using a specific channel, and determine the set of components that it overlaps
 @note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
 @param  OutOverlaps     Array of overlaps found between component in specified pose and the world
 @param  PrimComp        Component's geometry to test against the world. Transform of this component is ignored
 @param  Pos             Location of PrimComp geometry for test against the world
 @param  Rot             Rotation of PrimComp geometry for test against the world
 @param  TraceChannel	The 'channel' that this query is in, used to determine which components to hit
 @return TRUE if OutOverlaps contains any blocking results
```

<a id="sym-1299463"></a>

## UWorld::ComponentOverlapMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2499 · prototype

```
bool UWorld::ComponentOverlapMultiByChannel(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FRotator & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params=FComponentQueryParams::DefaultComponentQueryParams,const FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299882)

<a id="sym-1299464"></a>

## UWorld::AsyncLineTraceByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2522 · prototype

```
UE_API FTraceHandle UWorld::AsyncLineTraceByChannel(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam,const FTraceDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319686)

Комментарий исходника

```
Interface for Async. Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

@param	InTraceType		Indicates if you want multiple results, single result, or just yes/no (no hit information)
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  TraceChannel    The 'channel' that this ray is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function, 
					
						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param	UserData		UserData
```

<a id="sym-1299465"></a>

## UWorld::AsyncLineTraceByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2543 · prototype

```
UE_API FTraceHandle UWorld::AsyncLineTraceByObjectType(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FTraceDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319687)

Комментарий исходника

```
Interface for Async. Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

@param	InTraceType		Indicates if you want multiple results, single hit result, or just yes/no (no hit information)
 @param  Start           Start location of the ray
 @param  End             End location of the ray
@param	ObjectQueryParams	List of object types it's looking for
 @param  Params          Additional parameters used for the trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function, 
					
						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param	UserData		UserData
```

<a id="sym-1299466"></a>

## UWorld::AsyncLineTraceByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2564 · prototype

```
UE_API FTraceHandle UWorld::AsyncLineTraceByProfile(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FTraceDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319688)

Комментарий исходника

```
Interface for Async. Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

@param	InTraceType		Indicates if you want multiple results, single result, or just yes/no (no hit information)
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  ProfileName		The 'profile' used to determine which components to hit
 @param  Params          Additional parameters used for the trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function,

						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param	UserData		UserData
```

<a id="sym-1299467"></a>

## UWorld::AsyncSweepByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2588 · prototype

```
UE_API FTraceHandle UWorld::AsyncSweepByChannel(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam,const FTraceDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319689)

Комментарий исходника

```
Interface for Async trace
Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

@param	InTraceType		Indicates if you want multiple results, single hit result, or just yes/no (no hit information)
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  TraceChannel    The 'channel' that this trace is in, used to determine which components to hit
 @param	CollisionShape		CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace	 
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function, 
					
						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param	UserData		UserData
```

<a id="sym-1299468"></a>

## UWorld::AsyncSweepByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2611 · prototype

```
UE_API FTraceHandle UWorld::AsyncSweepByObjectType(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FTraceDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319690)

Комментарий исходника

```
Interface for Async trace
Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

@param	InTraceType		Indicates if you want multiple results, single hit result, or just yes/no (no hit information)
 @param  Start           Start location of the shape
 @param  End             End location of the shape
@param	ObjectQueryParams	List of object types it's looking for
 @param	CollisionShape		CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function, 
					
						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param	UserData		UserData
```

<a id="sym-1299469"></a>

## UWorld::AsyncSweepByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2634 · prototype

```
UE_API FTraceHandle UWorld::AsyncSweepByProfile(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FTraceDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319691)

Комментарий исходника

```
Interface for Async trace
Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

@param	InTraceType		Indicates if you want multiple results, single hit result, or just yes/no (no hit information)
 @param  Start           Start location of the shape
 @param  End             End location of the shape
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape	CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function,

						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param	UserData		UserData
```

<a id="sym-1299470"></a>

## UWorld::AsyncOverlapByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2658 · prototype

```
UE_API FTraceHandle UWorld::AsyncOverlapByChannel(const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FCollisionResponseParams & ResponseParam=FCollisionResponseParams::DefaultResponseParam,const FOverlapDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319692)

Комментарий исходника

```
Interface for Async trace
Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

 @param  Pos             Location of center of shape to test against the world
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param	CollisionShape		CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function, 
					
						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param UserData			UserData
```

<a id="sym-1299471"></a>

## UWorld::AsyncOverlapByObjectType

Source/Runtime/Engine/Classes/Engine/World.h, строка 2679 · prototype

```
UE_API FTraceHandle UWorld::AsyncOverlapByObjectType(const FVector & Pos,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FOverlapDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319693)

Комментарий исходника

```
Interface for Async trace
Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

 @param  Pos             Location of center of shape to test against the world
@param	ObjectQueryParams	List of object types it's looking for
 @param	CollisionShape		CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function, 
					
						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param UserData			UserData
```

<a id="sym-1299472"></a>

## UWorld::AsyncOverlapByProfile

Source/Runtime/Engine/Classes/Engine/World.h, строка 2700 · prototype

```
UE_API FTraceHandle UWorld::AsyncOverlapByProfile(const FVector & Pos,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params=FCollisionQueryParams::DefaultQueryParam,const FOverlapDelegate * InDelegate=nullptr,uint32 UserData=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319694)

Комментарий исходника

```
Interface for Async trace
Pretty much same parameter set except you can optional set delegate to be called when execution is completed and you can set UserData if you'd like
if no delegate, you can query trace data using QueryTraceData or QueryOverlapData
the data is available only in the next frame after request is made - in other words, if request is made in frame X, you can get the result in frame (X+1)

 @param  Pos             Location of center of shape to test against the world
 @param  ProfileName     The 'profile' used to determine which components to hit
 @param	CollisionShape		CollisionShape - supports Box, Sphere, Capsule
 @param  Params          Additional parameters used for the trace
@param	InDelegate		Delegate function to be called - to see example, search FTraceDelegate
						Example can be void MyActor::TraceDone(const FTraceHandle& TraceHandle, FTraceDatum & TraceData)
						Before sending to the function,

						FTraceDelegate TraceDelegate;
						TraceDelegate.BindRaw(this, &MyActor::TraceDone);

@param UserData			UserData
```

<a id="sym-1299473"></a>

## UWorld::QueryTraceData

Source/Runtime/Engine/Classes/Engine/World.h, строка 2708 · prototype

```
UE_API bool UWorld::QueryTraceData(const FTraceHandle & Handle,FTraceDatum & OutData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319696)

Комментарий исходника

```
Query function 
return true if already done and returning valid result - can be hit or no hit
return false if either expired or not yet evaluated or invalid
Use IsTraceHandleValid to find out if valid and to be evaluated
```

<a id="sym-1299474"></a>

## UWorld::QueryOverlapData

Source/Runtime/Engine/Classes/Engine/World.h, строка 2716 · prototype

```
UE_API bool UWorld::QueryOverlapData(const FTraceHandle & Handle,FOverlapDatum & OutData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319697)

Комментарий исходника

```
Query function 
return true if already done and returning valid result - can be hit or no hit
return false if either expired or not yet evaluated or invalid
Use IsTraceHandleValid to find out if valid and to be evaluated
```

<a id="sym-1299475"></a>

## UWorld::IsTraceHandleValid

Source/Runtime/Engine/Classes/Engine/World.h, строка 2726 · prototype

```
UE_API bool UWorld::IsTraceHandleValid(const FTraceHandle & Handle,bool bOverlapTrace)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319695)

Комментарий исходника

```
See if TraceHandle is still valid or not

@param	Handle			TraceHandle that was returned when request Trace
@param	bOverlapTrace	true if this is overlap test Handle, not trace test handle

return true if it will be evaluated OR it has valid result 
return false if it already has expired Or not valid
```

<a id="sym-1299476"></a>

## UWorld::AddTraceData

Source/Runtime/Engine/Classes/Engine/World.h, строка 2730 · prototype

```
UE_API void UWorld::AddTraceData(const FTraceHandle & Handle,const TArray<FHitResult> & Results)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319699)

<a id="sym-1299477"></a>

## UWorld::AddOverlapData

Source/Runtime/Engine/Classes/Engine/World.h, строка 2731 · prototype

```
UE_API void UWorld::AddOverlapData(const FTraceHandle & Handle,const TArray<FOverlapResult> & Results)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319700)

<a id="sym-1299478"></a>

## UWorld::GetCollisionProfileChannelAndResponseParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 2733 · prototype

```
UE_API void UWorld::GetCollisionProfileChannelAndResponseParams(FName ProfileName,ECollisionChannel & CollisionChannel,FCollisionResponseParams & ResponseParams)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360789)

<a id="sym-1299479"></a>

## UWorld::GetNavigationSystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 2738 · function

```
UNavigationSystemBase * UWorld::GetNavigationSystem()
```

AST · строки 2738–2738

```
2738 Возвращает NavigationSystem
```

<a id="sym-1299480"></a>

## UWorld::GetNavigationSystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 2740 · function

```
const UNavigationSystemBase * UWorld::GetNavigationSystem() const
```

AST · строки 2740–2740

```
2740 Возвращает NavigationSystem
```

<a id="sym-1299481"></a>

## UWorld::CreateAISystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 2745 · prototype

```
UE_API UAISystemBase * UWorld::CreateAISystem()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360790)

Комментарий исходника

```
AISystem getter. if AISystem is missing it tries to create one and returns the result.
@NOTE the result can be NULL, for example on client games or if no AI module or AISystem class have not been specified
@see UAISystemBase::AISystemClassName and UAISystemBase::AISystemModuleName
```

<a id="sym-1299482"></a>

## UWorld::GetAISystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 2748 · function

```
UAISystemBase * UWorld::GetAISystem()
```

AST · строки 2748–2748

```
2748 Возвращает AISystem
```

<a id="sym-1299483"></a>

## UWorld::GetAISystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 2750 · function

```
const UAISystemBase * UWorld::GetAISystem() const
```

AST · строки 2750–2750

```
2750 Возвращает AISystem
```

<a id="sym-1299484"></a>

## UWorld::GetAvoidanceManager

Source/Runtime/Engine/Classes/Engine/World.h, строка 2753 · function

```
class:UAvoidanceManager * UWorld::GetAvoidanceManager()
```

AST · строки 2753–2753

```
2753 Возвращает AvoidanceManager
```

<a id="sym-1299485"></a>

## UWorld::GetAvoidanceManager

Source/Runtime/Engine/Classes/Engine/World.h, строка 2755 · function

```
const class UAvoidanceManager * UWorld::GetAvoidanceManager() const
```

AST · строки 2755–2755

```
2755 Возвращает AvoidanceManager
```

<a id="sym-1299486"></a>

## UWorld::GetControllerIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 2758 · prototype

```
UE_API FConstControllerIterator UWorld::GetControllerIterator() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360941)

Комментарий исходника

```
Returns an iterator for the controller list.
```

<a id="sym-1299487"></a>

## UWorld::GetNumControllers

Source/Runtime/Engine/Classes/Engine/World.h, строка 2761 · prototype

```
UE_API int32 UWorld::GetNumControllers() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360942)

Комментарий исходника

```
@return Returns the number of Controllers.
```

<a id="sym-1299488"></a>

## UWorld::GetPlayerControllerIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 2764 · prototype

```
UE_API FConstPlayerControllerIterator UWorld::GetPlayerControllerIterator() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360943)

Комментарий исходника

```
@return Returns an iterator for the player controller list.
```

<a id="sym-1299489"></a>

## UWorld::GetNumPlayerControllers

Source/Runtime/Engine/Classes/Engine/World.h, строка 2767 · prototype

```
UE_API int32 UWorld::GetNumPlayerControllers() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360944)

Комментарий исходника

```
@return Returns the number of Player Controllers.
```

<a id="sym-1299490"></a>

## UWorld::GetFirstPlayerController

Source/Runtime/Engine/Classes/Engine/World.h, строка 2775 · function

```
T * UWorld::GetFirstPlayerController() const
```

AST · строки 2775–2778

```
2777 Возвращает Cast<T>(GetFirstPlayerController())
```

<a id="sym-1299491"></a>

## UWorld::GetFirstPlayerController

Source/Runtime/Engine/Classes/Engine/World.h, строка 2781 · prototype

```
UE_API APlayerController * UWorld::GetFirstPlayerController() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360945)

Комментарий исходника

```
@return Returns the first player controller, or NULL if there is not one.
```

<a id="sym-1299492"></a>

## UWorld::GetFirstLocalPlayerFromController

Source/Runtime/Engine/Classes/Engine/World.h, строка 2791 · function

```
T * UWorld::GetFirstLocalPlayerFromController() const
```

AST · строки 2791–2794

```
2793 Возвращает Cast<T>(GetFirstLocalPlayerFromController())
```

<a id="sym-1299493"></a>

## UWorld::GetFirstLocalPlayerFromController

Source/Runtime/Engine/Classes/Engine/World.h, строка 2801 · prototype

```
UE_API ULocalPlayer * UWorld::GetFirstLocalPlayerFromController() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360946)

Комментарий исходника

```
Get the first valid local player via the first player controller.

 @return Pointer to the first valid ULocalPlayer, or NULL if there is not one.
```

<a id="sym-1299494"></a>

## UWorld::RegisterAutoActivateCamera

Source/Runtime/Engine/Classes/Engine/World.h, строка 2804 · prototype

```
UE_API void UWorld::RegisterAutoActivateCamera(ACameraActor * CameraActor,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360958)

Комментарий исходника

```
Register a CameraActor that auto-activates for a PlayerController.
```

<a id="sym-1299495"></a>

## UWorld::GetAutoActivateCameraIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 2807 · prototype

```
UE_API FConstCameraActorIterator UWorld::GetAutoActivateCameraIterator() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360959)

Комментарий исходника

```
Get an iterator for the list of CameraActors that auto-activate for PlayerControllers.
```

<a id="sym-1299496"></a>

## UWorld::GetGameViewport

Source/Runtime/Engine/Classes/Engine/World.h, строка 2810 · prototype

```
UE_API UGameViewportClient * UWorld::GetGameViewport() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360940)

Комментарий исходника

```
Returns a reference to the game viewport displaying this world if one exists.
```

<a id="sym-1299497"></a>

## UWorld::GetDefaultBrush

Source/Runtime/Engine/Classes/Engine/World.h, строка 2818 · prototype

```
UE_API ABrush * UWorld::GetDefaultBrush() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360983)

Комментарий исходника

```
Returns the default brush for the persistent level.
This is usually the 'builder brush' for editor builds, undefined for non editor instances and may be NULL.
```

<a id="sym-1299498"></a>

## UWorld::AreActorsInitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 2821 · prototype

```
UE_API bool UWorld::AreActorsInitialized() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360985)

Комментарий исходника

```
Returns true if the actors have been initialized and are ready to start play
```

<a id="sym-1299499"></a>

## UWorld::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 2826 · prototype

```
UWorld::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldInitializedActors,const FActorsInitializedParams &)
```

Явное объявление · строки 2826–2826

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldInitializedActors,const FActorsInitializedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299500"></a>

## UWorld::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/World.h, строка 2829 · prototype

```
UWorld::DECLARE_MULTICAST_DELEGATE(FOnWorldBeginPlay)
```

Явное объявление · строки 2829–2829

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldBeginPlay). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1299501"></a>

## UWorld::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/World.h, строка 2832 · prototype

```
UWorld::DECLARE_MULTICAST_DELEGATE(FOnMatchStarting)
```

Явное объявление · строки 2832–2832

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMatchStarting). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1299502"></a>

## UWorld::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/World.h, строка 2836 · prototype

```
UWorld::DECLARE_MULTICAST_DELEGATE(FOnWorldPreBeginPlay)
```

Явное объявление · строки 2836–2836

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPreBeginPlay). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1299503"></a>

## UWorld::HasBegunPlay

Source/Runtime/Engine/Classes/Engine/World.h, строка 2840 · prototype

```
UE_API bool UWorld::HasBegunPlay() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360984)

Комментарий исходника

```
Returns true if gameplay has already started, false otherwise.
```

<a id="sym-1299504"></a>

## UWorld::GetTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 2847 · prototype

```
double UWorld::GetTimeSeconds() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299872)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, IS stopped when game pauses, IS dilated/clamped

@return time in seconds since world was brought up for play
```

<a id="sym-1299505"></a>

## UWorld::GetUnpausedTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 2854 · prototype

```
double UWorld::GetUnpausedTimeSeconds() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299873)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, IS NOT stopped when game pauses, IS dilated/clamped

@return time in seconds since world was brought up for play
```

<a id="sym-1299506"></a>

## UWorld::GetRealTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 2861 · prototype

```
double UWorld::GetRealTimeSeconds() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299874)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, does NOT stop when game pauses, NOT dilated/clamped

@return time in seconds since world was brought up for play
```

<a id="sym-1299507"></a>

## UWorld::GetAudioTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 2868 · prototype

```
double UWorld::GetAudioTimeSeconds() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299875)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, IS stopped when game pauses, NOT dilated/clamped

@return time in seconds since world was brought up for play
```

<a id="sym-1299508"></a>

## UWorld::GetDeltaSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 2875 · prototype

```
float UWorld::GetDeltaSeconds() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299876)

Комментарий исходника

```
Returns the frame delta time in seconds adjusted by e.g. time dilation.

@return frame delta time in seconds adjusted by e.g. time dilation
```

<a id="sym-1299509"></a>

## UWorld::GetTime

Source/Runtime/Engine/Classes/Engine/World.h, строка 2882 · prototype

```
FGameTime UWorld::GetTime() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299877)

Комментарий исходника

```
Returns the dilatable time

@return Returns the dilatable time
```

<a id="sym-1299510"></a>

## UWorld::TimeSince

Source/Runtime/Engine/Classes/Engine/World.h, строка 2885 · prototype

```
double UWorld::TimeSince(double Time) const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299878)

Комментарий исходника

```
Helper for getting the time since a certain time.
```

<a id="sym-1299511"></a>

## UWorld::CreatePhysicsScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 2888 · prototype

```
UE_API void UWorld::CreatePhysicsScene(const AWorldSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360986)

Комментарий исходника

```
Creates a new physics scene for this world.
```

<a id="sym-1299512"></a>

## UWorld::GetPhysicsScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 2891 · function

```
FPhysScene * UWorld::GetPhysicsScene() const
```

AST · строки 2891–2891

```
2891 Возвращает PhysicsScene
```

<a id="sym-1299513"></a>

## UWorld::SetPhysicsScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 2894 · prototype

```
UE_API void UWorld::SetPhysicsScene(FPhysScene * InScene)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360987)

Комментарий исходника

```
Set the physics scene to use by this world
```

<a id="sym-1299514"></a>

## UWorld::GetDefaultPhysicsVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 2901 · function

```
APhysicsVolume * UWorld::GetDefaultPhysicsVolume() const
```

AST · строки 2901–2901

```
2901 Возвращает DefaultPhysicsVolume ? ToRawPtr(DefaultPhysicsVolume) : InternalGetDefaultPhysicsVolume()
```

<a id="sym-1299515"></a>

## UWorld::HasDefaultPhysicsVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 2904 · function

```
bool UWorld::HasDefaultPhysicsVolume() const
```

Результат определяет оператор != для левого операнда DefaultPhysicsVolume и правого операнда nullptr.

AST · строки 2904–2904

```
2904 Возвращает DefaultPhysicsVolume != nullptr
```

<a id="sym-1299516"></a>

## UWorld::AddPhysicsVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 2907 · prototype

```
UE_API void UWorld::AddPhysicsVolume(APhysicsVolume * Volume)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360989)

Комментарий исходника

```
Add a physics volume to the list of those in the world. DefaultPhysicsVolume is not tracked. Used internally by APhysicsVolume.
```

<a id="sym-1299517"></a>

## UWorld::RemovePhysicsVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 2910 · prototype

```
UE_API void UWorld::RemovePhysicsVolume(APhysicsVolume * Volume)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360990)

Комментарий исходника

```
Removes a physics volume from the list of those in the world.
```

<a id="sym-1299518"></a>

## UWorld::GetNonDefaultPhysicsVolumeIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 2913 · prototype

```
FConstPhysicsVolumeIterator UWorld::GetNonDefaultPhysicsVolumeIterator() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299879)

Комментарий исходника

```
Get an iterator for all PhysicsVolumes in the world that are not a DefaultPhysicsVolume.
```

<a id="sym-1299519"></a>

## UWorld::GetNonDefaultPhysicsVolumeCount

Source/Runtime/Engine/Classes/Engine/World.h, строка 2916 · prototype

```
int32 UWorld::GetNonDefaultPhysicsVolumeCount() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299880)

Комментарий исходника

```
Get the count of all PhysicsVolumes in the world that are not a DefaultPhysicsVolume.
```

<a id="sym-1299520"></a>

## UWorld::SetAllowDeferredPhysicsStateCreation

Source/Runtime/Engine/Classes/Engine/World.h, строка 2918 · prototype

```
UE_API void UWorld::SetAllowDeferredPhysicsStateCreation(bool bAllow)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360991)

<a id="sym-1299521"></a>

## UWorld::GetAllowDeferredPhysicsStateCreation

Source/Runtime/Engine/Classes/Engine/World.h, строка 2919 · prototype

```
UE_API bool UWorld::GetAllowDeferredPhysicsStateCreation() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360992)

<a id="sym-1299522"></a>

## UWorld::GetLevelScriptActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 2929 · prototype

```
UE_API class ALevelScriptActor * UWorld::GetLevelScriptActor(class ULevel * OwnerLevel=NULL) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360993)

Комментарий исходника

```
Returns the current (or specified) level's level scripting actor

@param	OwnerLevel	the level to get the level scripting actor for.  Must correspond to one of the levels in GWorld's Levels array;
					Thus, only applicable when editing a multi-level map.  Defaults to the level currently being edited.

@return	A pointer to the level scripting actor, if any, for the specified level, or NULL if no level scripting actor is available
```

<a id="sym-1299523"></a>

## UWorld::K2_GetWorldSettings

Source/Runtime/Engine/Classes/Engine/World.h, строка 2937 · prototype

```
UE_API AWorldSettings * UWorld::K2_GetWorldSettings()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360994)

Комментарий исходника

```
Returns the AWorldSettings actor associated with this world.

@return AWorldSettings actor associated with this world
```

<a id="sym-1299524"></a>

## UWorld::GetWorldSettings

Source/Runtime/Engine/Classes/Engine/World.h, строка 2938 · prototype

```
UE_API AWorldSettings * UWorld::GetWorldSettings(bool bCheckStreamingPersistent=false,bool bChecked=true) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360995)

<a id="sym-1299525"></a>

## UWorld::GetWorldDataLayers

Source/Runtime/Engine/Classes/Engine/World.h, строка 2945 · prototype

```
UE_API AWorldDataLayers * UWorld::GetWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360996)

Комментарий исходника

```
Returns the AWorldDataLayers actor associated with this world.

@return AWorldDataLayers actor associated with this world
```

<a id="sym-1299526"></a>

## UWorld::SetWorldDataLayers

Source/Runtime/Engine/Classes/Engine/World.h, строка 2946 · prototype

```
UE_API void UWorld::SetWorldDataLayers(AWorldDataLayers * NewWorldDataLayers)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360997)

<a id="sym-1299527"></a>

## UWorld::GetDebugDisplayName

Source/Runtime/Engine/Classes/Engine/World.h, строка 2949 · prototype

```
UE_API FString UWorld::GetDebugDisplayName() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360998)

Комментарий исходника

```
Returns a human friendly display string for the current world (showing the kind of world when in multiplayer PIE)
```

<a id="sym-1299528"></a>

## UWorld::GetWorldPartition

Source/Runtime/Engine/Classes/Engine/World.h, строка 2955 · prototype

```
UE_API UWorldPartition * UWorld::GetWorldPartition() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360999)

Комментарий исходника

```
Returns the UWorldPartition associated with this world.

@return UWorldPartition object associated with this world
```

<a id="sym-1299529"></a>

## UWorld::GetDataLayerManager

Source/Runtime/Engine/Classes/Engine/World.h, строка 2963 · prototype

```
UE_API UDataLayerManager * UWorld::GetDataLayerManager() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1361000)

Комментарий исходника

```
Returns the UDataLayerManager associated with this world.

@return UDataLayerManager object associated with this world
```

<a id="sym-1299530"></a>

## UWorld::IsPartitionedWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 2968 · function

```
bool UWorld::IsPartitionedWorld() const
```

AST · строки 2968–2968

```
2968 Возвращает GetWorldPartition() != nullptr
```

<a id="sym-1299531"></a>

## UWorld::IsPartitionedWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 2973 · function

```
bool UWorld::IsPartitionedWorld(const UWorld * InWorld)
```

AST · строки 2973–2981

```
2975 Если (InWorld)
2977   Возвращает InWorld->IsPartitionedWorld()
2980 Возвращает false
```

<a id="sym-1299532"></a>

## UWorld::OnWorldPartitionInitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 2983 · function

```
FWorldPartitionInitializedEvent & UWorld::OnWorldPartitionInitialized()
```

Границы Ctags · строки 2983–2983

```
2983 Возвращает OnWorldPartitionInitializedEvent
```

<a id="sym-1299533"></a>

## UWorld::OnWorldPartitionUninitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 2984 · function

```
FWorldPartitionUninitializedEvent & UWorld::OnWorldPartitionUninitialized()
```

Границы Ctags · строки 2984–2984

```
2984 Возвращает OnWorldPartitionUninitializedEvent
```

<a id="sym-1299534"></a>

## UWorld::GetModel

Source/Runtime/Engine/Classes/Engine/World.h, строка 2991 · prototype

```
UE_API UModel * UWorld::GetModel() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361001)

Комментарий исходника

```
Returns the current levels BSP model.

@return BSP UModel
```

<a id="sym-1299535"></a>

## UWorld::GetGravityZ

Source/Runtime/Engine/Classes/Engine/World.h, строка 2998 · prototype

```
UE_API float UWorld::GetGravityZ() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361002)

Комментарий исходника

```
Returns the Z component of the current world gravity.

@return Z component of current world gravity.
```

<a id="sym-1299536"></a>

## UWorld::GetDefaultGravityZ

Source/Runtime/Engine/Classes/Engine/World.h, строка 3005 · prototype

```
UE_API float UWorld::GetDefaultGravityZ() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361003)

Комментарий исходника

```
Returns the Z component of the default world gravity.

@return Z component of the default world gravity.
```

<a id="sym-1299537"></a>

## UWorld::GetMapName

Source/Runtime/Engine/Classes/Engine/World.h, строка 3013 · prototype

```
UE_API const FString UWorld::GetMapName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361005)

Комментарий исходника

```
Returns the name of the current map, taking into account using a dummy persistent world
and loading levels into it via PrepareMapChange.

@return	name of the current map
```

<a id="sym-1299538"></a>

## UWorld::RequiresHitProxies

Source/Runtime/Engine/Classes/Engine/World.h, строка 3016 · function

```
bool UWorld::RequiresHitProxies() const
```

AST · строки 3016–3019

```
3018 Возвращает bRequiresHitProxies
```

<a id="sym-1299539"></a>

## UWorld::AllowLumenPrimitiveTrackingInPreviewWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3022 · function

```
bool UWorld::AllowLumenPrimitiveTrackingInPreviewWorld() const
```

AST · строки 3022–3025

```
3024 Возвращает bAllowLumenPrimitiveTrackingInPreviewWorld
```

<a id="sym-1299540"></a>

## UWorld::AddController

Source/Runtime/Engine/Classes/Engine/World.h, строка 3032 · prototype

```
UE_API void UWorld::AddController(AController * Controller)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360947)

Комментарий исходника

```
Inserts the passed in controller at the front of the linked list of controllers.

@param	Controller	Controller to insert, use NULL to clear list
```

<a id="sym-1299541"></a>

## UWorld::RemoveController

Source/Runtime/Engine/Classes/Engine/World.h, строка 3039 · prototype

```
UE_API void UWorld::RemoveController(AController * Controller)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360948)

Комментарий исходника

```
Removes the passed in controller from the linked list of controllers.

@param	Controller	Controller to remove
```

<a id="sym-1299542"></a>

## UWorld::AddNetworkActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3046 · prototype

```
UE_API void UWorld::AddNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360960)

Комментарий исходника

```
Adds the passed in actor to the special network actor list
This list is used to specifically single out actors that are relevant for networking without having to scan the much large list
@param	Actor	Actor to add
```

<a id="sym-1299543"></a>

## UWorld::RemoveNetworkActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3052 · prototype

```
UE_API void UWorld::RemoveNetworkActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360962)

Комментарий исходника

```
Removes the passed in actor to from special network actor list
@param	Actor	Actor to remove
```

<a id="sym-1299544"></a>

## UWorld::AddOnActorSpawnedHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3055 · prototype

```
UE_API FDelegateHandle UWorld::AddOnActorSpawnedHandler(const FOnActorSpawned::FDelegate & InHandler) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360964)

Комментарий исходника

```
Add a listener for OnActorSpawned events
```

<a id="sym-1299545"></a>

## UWorld::RemoveOnActorSpawnedHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3058 · prototype

```
UE_API void UWorld::RemoveOnActorSpawnedHandler(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360965)

Комментарий исходника

```
Remove a listener for OnActorSpawned events
```

<a id="sym-1299546"></a>

## UWorld::OnActorFinishedSpawning

Source/Runtime/Engine/Classes/Engine/World.h, строка 3061 · prototype

```
UE_API void UWorld::OnActorFinishedSpawning(AActor * Actor)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360966)

Комментарий исходника

```
Notify the World that an Actor has finished spawning (all OnActorSpawnedHandlers will run)
```

<a id="sym-1299547"></a>

## UWorld::AddOnActorPreSpawnInitialization

Source/Runtime/Engine/Classes/Engine/World.h, строка 3064 · prototype

```
UE_API FDelegateHandle UWorld::AddOnActorPreSpawnInitialization(const FOnActorSpawned::FDelegate & InHandler) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360967)

Комментарий исходника

```
Add a listener for OnActorPreSpawnInitialization events
```

<a id="sym-1299548"></a>

## UWorld::RemoveOnActorPreSpawnInitialization

Source/Runtime/Engine/Classes/Engine/World.h, строка 3067 · prototype

```
UE_API void UWorld::RemoveOnActorPreSpawnInitialization(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360968)

Комментарий исходника

```
Remove a listener for OnActorPreSpawnInitialization events
```

<a id="sym-1299549"></a>

## UWorld::AddOnActorDestroyedHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3070 · prototype

```
UE_API FDelegateHandle UWorld::AddOnActorDestroyedHandler(const FOnActorDestroyed::FDelegate & InHandler) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360969)

Комментарий исходника

```
Add a listener for OnActorDestroyed events
```

<a id="sym-1299550"></a>

## UWorld::RemoveOnActorDestroyededHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3074 · prototype

```
UE_API void UWorld::RemoveOnActorDestroyededHandler(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360970)

Комментарий исходника

```
Remove a listener for OnActorDestroyed events
```

<a id="sym-1299551"></a>

## UWorld::RemoveOnActorDestroyedHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3075 · prototype

```
UE_API void UWorld::RemoveOnActorDestroyedHandler(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360971)

<a id="sym-1299552"></a>

## UWorld::AddOnPostRegisterAllActorComponentsHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3078 · prototype

```
UE_API FDelegateHandle UWorld::AddOnPostRegisterAllActorComponentsHandler(const FOnPostRegisterAllActorComponents::FDelegate & InHandler) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360972)

Комментарий исходника

```
Add a listener for OnPostRegisterAllActorComponents events
```

<a id="sym-1299553"></a>

## UWorld::RemoveOnPostRegisterAllActorComponentsHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3081 · prototype

```
UE_API void UWorld::RemoveOnPostRegisterAllActorComponentsHandler(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360973)

Комментарий исходника

```
Remove a listener for OnPostRegisterAllActorComponents events
```

<a id="sym-1299554"></a>

## UWorld::NotifyPostRegisterAllActorComponents

Source/Runtime/Engine/Classes/Engine/World.h, строка 3087 · prototype

```
UE_API void UWorld::NotifyPostRegisterAllActorComponents(AActor * Actor)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360974)

Комментарий исходника

```
Broadcast an OnPostRegisterAllActorComponents event.
This method should only be called from internal actor and level code and never on inactive worlds.
```

<a id="sym-1299555"></a>

## UWorld::AddOnPreUnregisterAllActorComponentsHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3090 · prototype

```
UE_API FDelegateHandle UWorld::AddOnPreUnregisterAllActorComponentsHandler(const FOnPreUnregisterAllActorComponents::FDelegate & InHandler) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360975)

Комментарий исходника

```
Add a listener for OnPreUnregisterAllActorComponents events
```

<a id="sym-1299556"></a>

## UWorld::RemoveOnPreUnregisterAllActorComponentsHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3093 · prototype

```
UE_API void UWorld::RemoveOnPreUnregisterAllActorComponentsHandler(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360976)

Комментарий исходника

```
Remove a listener for OnPreUnregisterAllActorComponents events
```

<a id="sym-1299557"></a>

## UWorld::NotifyPreUnregisterAllActorComponents

Source/Runtime/Engine/Classes/Engine/World.h, строка 3100 · prototype

```
UE_API void UWorld::NotifyPreUnregisterAllActorComponents(AActor * Actor)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360977)

Комментарий исходника

```
Broadcast an OnPreUnregisterAllActorComponents event.
This method should only be called from internal actor and level code. Calls on inactive or GCing worlds are
ignored.
```

<a id="sym-1299558"></a>

## UWorld::AddOnActorRemovedFromWorldHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3103 · prototype

```
UE_API FDelegateHandle UWorld::AddOnActorRemovedFromWorldHandler(const FOnActorRemovedFromWorld::FDelegate & InHandler) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360978)

Комментарий исходника

```
Add a listener for OnActorRemovedFromWorld events
```

<a id="sym-1299559"></a>

## UWorld::RemoveOnActorRemovedFromWorldHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3106 · prototype

```
UE_API void UWorld::RemoveOnActorRemovedFromWorldHandler(FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360979)

Комментарий исходника

```
Remove a listener for OnActorRemovedFromWorld events
```

<a id="sym-1299560"></a>

## UWorld::ContainsActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3116 · prototype

```
UE_API bool UWorld::ContainsActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360808)

Комментарий исходника

```
Returns whether the passed in actor is part of any of the loaded levels actors array.
Warning: Will return true for pending kill actors!

@param	Actor	Actor to check whether it is contained by any level

@return	true if actor is contained by any of the loaded levels, false otherwise
```

<a id="sym-1299561"></a>

## UWorld::AllowAudioPlayback

Source/Runtime/Engine/Classes/Engine/World.h, строка 3123 · prototype

```
UE_API bool UWorld::AllowAudioPlayback() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360809)

Комментарий исходника

```
Returns whether audio playback is allowed for this scene.

@return true if current world is GWorld, false otherwise
```

<a id="sym-1299562"></a>

## UWorld::AddMovieSceneSequenceTickHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3126 · prototype

```
UE_API FDelegateHandle UWorld::AddMovieSceneSequenceTickHandler(const FOnMovieSceneSequenceTick::FDelegate & InHandler)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360980)

Комментарий исходника

```
Adds a tick handler for sequences. These handlers get ticked before pre-physics
```

<a id="sym-1299563"></a>

## UWorld::RemoveMovieSceneSequenceTickHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3128 · prototype

```
UE_API void UWorld::RemoveMovieSceneSequenceTickHandler(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360981)

Комментарий исходника

```
Removes a tick handler for sequences
```

<a id="sym-1299564"></a>

## UWorld::IsMovieSceneSequenceTickHandlerBound

Source/Runtime/Engine/Classes/Engine/World.h, строка 3130 · prototype

```
UE_API bool UWorld::IsMovieSceneSequenceTickHandlerBound() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360982)

Комментарий исходника

```
Check if movie sequences tick handler is bound at all
```

<a id="sym-1299565"></a>

## UWorld::Serialize

Source/Runtime/Engine/Classes/Engine/World.h, строка 3133 · prototype

```
UE_API void UWorld::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360757)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1299566"></a>

## UWorld::BeginDestroy

Source/Runtime/Engine/Classes/Engine/World.h, строка 3134 · prototype

```
UE_API void UWorld::BeginDestroy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360770)

<a id="sym-1299567"></a>

## UWorld::FinishDestroy

Source/Runtime/Engine/Classes/Engine/World.h, строка 3135 · prototype

```
UE_API void UWorld::FinishDestroy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360772)

<a id="sym-1299568"></a>

## UWorld::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/World.h, строка 3136 · prototype

```
UE_API bool UWorld::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360773)

<a id="sym-1299569"></a>

## UWorld::PostLoad

Source/Runtime/Engine/Classes/Engine/World.h, строка 3137 · prototype

```
UE_API void UWorld::PostLoad()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360774)

<a id="sym-1299570"></a>

## UWorld::AppendToClassSchema

Source/Runtime/Engine/Classes/Engine/World.h, строка 3139 · prototype

```
UE_API void UWorld::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360775)

<a id="sym-1299571"></a>

## UWorld::DeclareConstructClasses

Source/Runtime/Engine/Classes/Engine/World.h, строка 3140 · prototype

```
UE_API void UWorld::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360776)

<a id="sym-1299572"></a>

## UWorld::PreDuplicate

Source/Runtime/Engine/Classes/Engine/World.h, строка 3142 · prototype

```
UE_API void UWorld::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360777)

<a id="sym-1299573"></a>

## UWorld::PreSaveRoot

Source/Runtime/Engine/Classes/Engine/World.h, строка 3143 · prototype

```
UE_API void UWorld::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360778)

<a id="sym-1299574"></a>

## UWorld::PostSaveRoot

Source/Runtime/Engine/Classes/Engine/World.h, строка 3144 · prototype

```
UE_API void UWorld::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360779)

<a id="sym-1299575"></a>

## UWorld::GetWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3145 · prototype

```
UE_API UWorld * UWorld::GetWorld() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360780)

<a id="sym-1299576"></a>

## UWorld::GetPrimaryAssetId

Source/Runtime/Engine/Classes/Engine/World.h, строка 3146 · prototype

```
UE_API FPrimaryAssetId UWorld::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361119)

<a id="sym-1299577"></a>

## UWorld::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/World.h, строка 3147 · prototype

```
UE_API void UWorld::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360759)

<a id="sym-1299578"></a>

## UWorld::IsDataValid

Source/Runtime/Engine/Classes/Engine/World.h, строка 3149 · prototype

```
UE_API EDataValidationResult UWorld::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360760)

<a id="sym-1299579"></a>

## UWorld::Rename

Source/Runtime/Engine/Classes/Engine/World.h, строка 3150 · prototype

```
UE_API bool UWorld::Rename(const TCHAR * NewName=NULL,UObject * NewOuter=NULL,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360761)

<a id="sym-1299580"></a>

## UWorld::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/World.h, строка 3151 · prototype

```
UE_API void UWorld::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361113)

<a id="sym-1299581"></a>

## UWorld::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Engine/World.h, строка 3152 · prototype

```
UE_API void UWorld::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361114)

<a id="sym-1299582"></a>

## UWorld::GetExtendedAssetRegistryTagsForSave

Source/Runtime/Engine/Classes/Engine/World.h, строка 3153 · prototype

```
UE_API void UWorld::GetExtendedAssetRegistryTagsForSave(const ITargetPlatform * TargetPlatform,TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361115)

<a id="sym-1299583"></a>

## UWorld::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Classes/Engine/World.h, строка 3155 · prototype

```
UE_API void UWorld::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361116)

<a id="sym-1299584"></a>

## UWorld::IsNameStableForNetworking

Source/Runtime/Engine/Classes/Engine/World.h, строка 3157 · prototype

```
UE_API bool UWorld::IsNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361117)

<a id="sym-1299585"></a>

## UWorld::ResolveSubobject

Source/Runtime/Engine/Classes/Engine/World.h, строка 3159 · prototype

```
UE_API bool UWorld::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361118)

<a id="sym-1299586"></a>

## UWorld::PostDuplicate

Source/Runtime/Engine/Classes/Engine/World.h, строка 3160 · prototype

```
UE_API void UWorld::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360767)

<a id="sym-1299587"></a>

## UWorld::ClearWorldComponents

Source/Runtime/Engine/Classes/Engine/World.h, строка 3166 · prototype

```
UE_API void UWorld::ClearWorldComponents()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360811)

Комментарий исходника

```
Clears all level components and world components like e.g. line batcher.
```

<a id="sym-1299588"></a>

## UWorld::UpdateWorldComponents

Source/Runtime/Engine/Classes/Engine/World.h, строка 3174 · prototype

```
UE_API void UWorld::UpdateWorldComponents(bool bRerunConstructionScripts,bool bCurrentLevelOnly,FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360812)

Комментарий исходника

```
Updates world components like e.g. line batcher and all level components.

@param	bRerunConstructionScripts	If we should rerun construction scripts on actors
@param	bCurrentLevelOnly			If true, affect only the current level.
```

<a id="sym-1299589"></a>

## UWorld::UpdateCullDistanceVolumes

Source/Runtime/Engine/Classes/Engine/World.h, строка 3182 · prototype

```
UE_API bool UWorld::UpdateCullDistanceVolumes(AActor * ActorToUpdate=nullptr,UPrimitiveComponent * ComponentToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360814)

Комментарий исходника

```
Updates cull distance volumes for a specified component or a specified actor or all actors
@param ComponentToUpdate If specified just that Component will be updated
@param ActorToUpdate If specified (and ComponentToUpdate is not specified), all Components owned by this Actor will be updated
@return True if the passed in actors or components were within a volume
```

<a id="sym-1299590"></a>

## UWorld::CleanupWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3189 · prototype

```
UE_API void UWorld::CleanupWorld(bool bSessionEnded=true,bool bCleanupResources=true,UWorld * NewWorld=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360932)

Комментарий исходника

```
Cleans up components, streaming data and assorted other intermediate data.
@param bSessionEnded whether to notify the viewport that the game session has ended.
@param NewWorld Optional new world that will be loaded after this world is cleaned up. Specify a new world to prevent it and it's sublevels from being GCed during map transitions.
```

<a id="sym-1299591"></a>

## UWorld::InvalidateModelGeometry

Source/Runtime/Engine/Classes/Engine/World.h, строка 3196 · prototype

```
UE_API void UWorld::InvalidateModelGeometry(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360818)

Комментарий исходника

```
Invalidates the cached data used to render the levels' UModel.

@param	InLevel		Level to invalidate. If this is NULL it will affect ALL levels
```

<a id="sym-1299592"></a>

## UWorld::InvalidateModelSurface

Source/Runtime/Engine/Classes/Engine/World.h, строка 3204 · prototype

```
UE_API void UWorld::InvalidateModelSurface(bool bCurrentLevelOnly)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360819)

Комментарий исходника

```
Discards the cached data used to render the levels' UModel.  Assumes that the
faces and vertex positions haven't changed, only the applied materials.

@param	bCurrentLevelOnly		If true, affect only the current level.
```

<a id="sym-1299593"></a>

## UWorld::CommitModelSurfaces

Source/Runtime/Engine/Classes/Engine/World.h, строка 3209 · prototype

```
UE_API void UWorld::CommitModelSurfaces()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360820)

Комментарий исходника

```
Commits changes made to the surfaces of the UModels of all levels.
```

<a id="sym-1299594"></a>

## UWorld::InvalidateAllSkyCaptures

Source/Runtime/Engine/Classes/Engine/World.h, строка 3212 · prototype

```
UE_API void UWorld::InvalidateAllSkyCaptures()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322943)

Комментарий исходника

```
Purges all sky capture cached derived data.
```

<a id="sym-1299595"></a>

## UWorld::UpdateAllSkyCaptures

Source/Runtime/Engine/Classes/Engine/World.h, строка 3215 · prototype

```
UE_API void UWorld::UpdateAllSkyCaptures()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322944)

Комментарий исходника

```
Purges all sky capture cached derived data and forces a re-render of captured scene data.
```

<a id="sym-1299596"></a>

## UWorld::GetActiveLightingScenario

Source/Runtime/Engine/Classes/Engine/World.h, строка 3218 · prototype

```
UE_API ULevel * UWorld::GetActiveLightingScenario() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332593)

Комментарий исходника

```
Returns the active lighting scenario for this world or NULL if none.
```

<a id="sym-1299597"></a>

## UWorld::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Engine/World.h, строка 3221 · prototype

```
UE_API void UWorld::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332594)

Комментарий исходника

```
Propagates a change to the active lighting scenario.
```

<a id="sym-1299598"></a>

## UWorld::AddToWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3234 · prototype

```
UE_API void UWorld::AddToWorld(ULevel * Level,const FTransform & LevelTransform=FTransform::Identity,bool bConsiderTimeLimit=false,const TOptional<const UE::FTimeout> & ExternalTimeout=TOptional<const UE::FTimeout> (),FNetLevelVisibilityTransactionId TransactionId=FNetLevelVisibilityTransactionId (),ULevelStreaming * OwningLevelStreaming=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360847)

Комментарий исходника

```
Associates the passed in level with the world. If using a time limit the work to make the level visible can be spread across several frames
so this function has to be called multiple time for the level to be visible/ associated with the world and no longer be in a limbo state.

@param Level				Level object we should add
@param LevelTransform	Transformation to apply to each actor in the level
@param bConsiderTimeLimit optional bool indicating if time-slicing will be used to limit the amount of work done, defaults to false
@param ExternalTimeout optional timeout that will override the default behavior if bConsiderTimeLimit is true
@param TransactionId optional parameter that carries the current transaction id associated with calls updating LevelVisibility used when communicating level visibility with server
@param OwningLevelStreaming optional parameter, the ULevelStreaming object driving this level's presence in the world
```

<a id="sym-1299599"></a>

## UWorld::AddToWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3237 · function

```
void UWorld::AddToWorld(ULevel * Level,const FTransform & LevelTransform,bool bConsiderTimeLimit,FNetLevelVisibilityTransactionId TransactionId,ULevelStreaming * OwningLevelStreaming=nullptr)
```

AST · строки 3237–3240

```
3239 Вызывает AddToWorld(Level, LevelTransform, bConsiderTimeLimit, TOptional<const UE::FTimeout>(), TransactionId, OwningLevelStreaming)
```

<a id="sym-1299600"></a>

## UWorld::RemoveFromWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3251 · prototype

```
UE_API void UWorld::RemoveFromWorld(ULevel * Level,bool bAllowIncrementalRemoval=false,const TOptional<const UE::FTimeout> & ExternalTimeout=TOptional<const UE::FTimeout> (),FNetLevelVisibilityTransactionId TransactionId=FNetLevelVisibilityTransactionId (),ULevelStreaming * OwningLevelStreaming=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360848)

Комментарий исходника

```
Dissociates the passed in level from the world. The removal is blocking unless bAllowIncrementalRemoval is set

@param Level			Level object we should remove
@param bAllowIncrementalRemoval optional bool indicating if time-slicing will be used to remove objects from scene, defaults to false
@param ExternalTimeout optional timeout that will override the default behavior if bAllowIncrementalRemoval is true
@param TransactionId optional parameter that carries the current transaction id associated with calls updating LevelVisibility used when communicating level visibility with server
@param OwningLevelStreaming optional parameter, the ULevelStreaming object driving this level's presence in the world
```

<a id="sym-1299601"></a>

## UWorld::RemoveFromWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3254 · function

```
void UWorld::RemoveFromWorld(ULevel * Level,bool bAllowIncrementalRemoval,FNetLevelVisibilityTransactionId TransactionId,ULevelStreaming * OwningLevelStreaming=nullptr)
```

AST · строки 3254–3257

```
3256 Вызывает RemoveFromWorld(Level, bAllowIncrementalRemoval, TOptional<const UE::FTimeout>(), TransactionId, OwningLevelStreaming)
```

<a id="sym-1299602"></a>

## UWorld::GetAddToWorldTimeout

Source/Runtime/Engine/Classes/Engine/World.h, строка 3260 · prototype

```
UE_API UE::FTimeout UWorld::GetAddToWorldTimeout() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360723)

Комментарий исходника

```
Returns current timeout used by AddToWorld
```

<a id="sym-1299603"></a>

## UWorld::GetRemoveFromWorldTimeout

Source/Runtime/Engine/Classes/Engine/World.h, строка 3263 · prototype

```
UE_API UE::FTimeout UWorld::GetRemoveFromWorldTimeout() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360724)

Комментарий исходника

```
Returns current timeout used by RemoveFromWorld
```

<a id="sym-1299604"></a>

## UWorld::UpdateLevelStreaming

Source/Runtime/Engine/Classes/Engine/World.h, строка 3270 · prototype

```
UE_API void UWorld::UpdateLevelStreaming(const TOptional<const UE::FTimeout> & ExternalTimeout=TOptional<const UE::FTimeout> ())
```

[Разбор связанной реализации](symbols-1361.md#sym-1360881)

Комментарий исходника

```
Updates sub-levels (load/unload/show/hide) using streaming levels current state

@param ExternalTimeout Optional soft limit to the time this function is allowed to take [time-slicing].
```

<a id="sym-1299605"></a>

## UWorld::ReleasePhysicsScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 3273 · prototype

```
UE_API void UWorld::ReleasePhysicsScene()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360771)

Комментарий исходника

```
Releases PhysicsScene manually
```

<a id="sym-1299606"></a>

## UWorld::FlushLevelStreaming

Source/Runtime/Engine/Classes/Engine/World.h, строка 3282 · prototype

```
UE_API void UWorld::FlushLevelStreaming(EFlushLevelStreamingType FlushType=EFlushLevelStreamingType::Full)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360898)

Комментарий исходника

```
Flushes level streaming in blocking fashion and returns when all levels are loaded/ visible/ hidden
so further calls to UpdateLevelStreaming won't do any work unless state changes. Basically blocks
on all async operation like updating components.

@param FlushType					Whether to only flush level visibility operations (optional)
```

<a id="sym-1299607"></a>

## UWorld::TriggerStreamingDataRebuild

Source/Runtime/Engine/Classes/Engine/World.h, строка 3287 · prototype

```
UE_API void UWorld::TriggerStreamingDataRebuild()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360902)

Комментарий исходника

```
Triggers a call to ULevel::BuildStreamingData(this,NULL,NULL) within a few seconds.
```

<a id="sym-1299608"></a>

## UWorld::ConditionallyBuildStreamingData

Source/Runtime/Engine/Classes/Engine/World.h, строка 3292 · prototype

```
UE_API void UWorld::ConditionallyBuildStreamingData()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360903)

Комментарий исходника

```
Calls ULevel::BuildStreamingData(this,NULL,NULL) if it has been triggered within the last few seconds.
```

<a id="sym-1299609"></a>

## UWorld::IsVisibilityRequestPending

Source/Runtime/Engine/Classes/Engine/World.h, строка 3295 · prototype

```
UE_API bool UWorld::IsVisibilityRequestPending() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360904)

Комментарий исходника

```
@return whether there is at least one level with a pending visibility request
```

<a id="sym-1299610"></a>

## UWorld::AreAlwaysLoadedLevelsLoaded

Source/Runtime/Engine/Classes/Engine/World.h, строка 3298 · prototype

```
UE_API bool UWorld::AreAlwaysLoadedLevelsLoaded() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360905)

Комментарий исходника

```
Returns whether all the 'always loaded' levels are loaded.
```

<a id="sym-1299611"></a>

## UWorld::AsyncLoadAlwaysLoadedLevelsForSeamlessTravel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3301 · prototype

```
UE_API void UWorld::AsyncLoadAlwaysLoadedLevelsForSeamlessTravel()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360906)

Комментарий исходника

```
Requests async loading of any 'always loaded' level. Used in seamless travel to prevent blocking in the first UpdateLevelStreaming.
```

<a id="sym-1299612"></a>

## UWorld::AllowLevelLoadRequests

Source/Runtime/Engine/Classes/Engine/World.h, строка 3308 · prototype

```
UE_API bool UWorld::AllowLevelLoadRequests() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360907)

Комментарий исходника

```
Returns whether the level streaming code is allowed to issue load requests.

@return true if level load requests are allowed, false otherwise.
```

<a id="sym-1299613"></a>

## UWorld::SetupParameterCollectionInstances

Source/Runtime/Engine/Classes/Engine/World.h, строка 3311 · prototype

```
UE_API void UWorld::SetupParameterCollectionInstances()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360781)

Комментарий исходника

```
Creates instances for each parameter collection in memory.  Called when a world is created.
```

<a id="sym-1299614"></a>

## UWorld::AddParameterCollectionInstance

Source/Runtime/Engine/Classes/Engine/World.h, строка 3314 · prototype

```
UE_API void UWorld::AddParameterCollectionInstance(class UMaterialParameterCollection * Collection,bool bUpdateScene)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360782)

Комментарий исходника

```
Adds a new instance of the given collection, or overwrites an existing instance if there is one.
```

<a id="sym-1299615"></a>

## UWorld::GetParameterCollectionInstance

Source/Runtime/Engine/Classes/Engine/World.h, строка 3317 · prototype

```
UE_API UMaterialParameterCollectionInstance * UWorld::GetParameterCollectionInstance(const UMaterialParameterCollection * Collection) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360783)

Комментарий исходника

```
Gets this world's instance for a given collection.
```

<a id="sym-1299616"></a>

## UWorld::UpdateParameterCollectionInstances

Source/Runtime/Engine/Classes/Engine/World.h, строка 3320 · prototype

```
UE_API void UWorld::UpdateParameterCollectionInstances(bool bUpdateInstanceUniformBuffers,bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360784)

Комментарий исходника

```
Updates this world's scene with the list of instances, and optionally updates each instance's uniform buffer.
```

<a id="sym-1299617"></a>

## UWorld::OnPostGC

Source/Runtime/Engine/Classes/Engine/World.h, строка 3323 · prototype

```
UE_API void UWorld::OnPostGC()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360786)

Комментарий исходника

```
clean up any material parameter collection instances which have had their collections destroyed
```

<a id="sym-1299618"></a>

## UWorld::CreateParameterCollectionInstance

Source/Runtime/Engine/Classes/Engine/World.h, строка 3326 · prototype

```
UE_API UMaterialParameterCollectionInstance * UWorld::CreateParameterCollectionInstance(int32 ExistingIndex,UMaterialParameterCollection * Collection,bool bUpdateScene)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360785)

<a id="sym-1299619"></a>

## UWorld::HasAsyncLevelRequests

Source/Runtime/Engine/Classes/Engine/World.h, строка 3329 · prototype

```
UE_API bool UWorld::HasAsyncLevelRequests()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360879)

Комментарий исходника

```
Returns true if streaming levels have not loaded and are waiting on outstanding async load requests
```

<a id="sym-1299620"></a>

## UWorld::FlushAsyncLevelRequests

Source/Runtime/Engine/Classes/Engine/World.h, строка 3332 · prototype

```
UE_API void UWorld::FlushAsyncLevelRequests()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360880)

Комментарий исходника

```
Waits for all streaming levels with outstanding async load requests
```

<a id="sym-1299621"></a>

## UWorld::GetCanvasForRenderingToTarget

Source/Runtime/Engine/Classes/Engine/World.h, строка 3337 · prototype

```
UE_API UCanvas * UWorld::GetCanvasForRenderingToTarget()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360787)

Комментарий исходника

```
Gets the canvas object for rendering to a render target.  Will allocate one if needed.
```

<a id="sym-1299622"></a>

## UWorld::GetCanvasForDrawMaterialToRenderTarget

Source/Runtime/Engine/Classes/Engine/World.h, строка 3338 · prototype

```
UE_API UCanvas * UWorld::GetCanvasForDrawMaterialToRenderTarget()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360788)

<a id="sym-1299623"></a>

## UWorld::InitWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3346 · prototype

```
UE_API void UWorld::InitWorld(const FWorldInitializationValues IVS=FWorldInitializationValues ())
```

Комментарий исходника

```
Initializes the world, associates the persistent level and sets the proper zones.
```

<a id="sym-1299624"></a>

## UWorld::HasEverBeenInitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 3355 · function

```
bool UWorld::HasEverBeenInitialized() const
```

AST · строки 3355–3355

```
3355 Возвращает bHasEverBeenInitialized
```

<a id="sym-1299625"></a>

## UWorld::ReInitWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3361 · prototype

```
UE_API void UWorld::ReInitWorld()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360799)

Комментарий исходника

```
Calls CleanupWorld and InitWorld, while handling preservation of StreamingLevels and WorldInitialization values
Gives a warning and does nothing if IsInitialized is not currently true.
```

<a id="sym-1299626"></a>

## UWorld::IsInitialized

Source/Runtime/Engine/Classes/Engine/World.h, строка 3365 · function

```
bool UWorld::IsInitialized() const
```

AST · строки 3365–3365

```
3365 Возвращает bIsWorldInitialized
```

<a id="sym-1299627"></a>

## UWorld::InitializeNewWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3370 · prototype

```
UE_API void UWorld::InitializeNewWorld(const InitializationValues IVS=InitializationValues (),bool bInSkipInitWorld=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360801)

Комментарий исходника

```
Initializes a newly created world.
```

<a id="sym-1299628"></a>

## UWorld::CreateWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3375 · prototype

```
UE_API UWorld * UWorld::CreateWorld(const EWorldType::Type InWorldType,bool bInformEngineOfWorld,FName WorldName=NAME_None,UPackage * InWorldPackage=NULL,bool bAddToRoot=true,ERHIFeatureLevel::Type InFeatureLevel=ERHIFeatureLevel::Num,const InitializationValues * InIVS=nullptr,bool bInSkipInitWorld=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360806)

Комментарий исходника

```
Static function that creates a new UWorld and returns a pointer to it
```

<a id="sym-1299629"></a>

## UWorld::DestroyWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 3380 · prototype

```
UE_API void UWorld::DestroyWorld(bool bInformEngineOfWorld,UWorld * NewWorld=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360802)

Комментарий исходника

```
Destroy this World instance. If destroying the world to load a different world, supply it here to prevent GC of the new world or it's sublevels.
```

<a id="sym-1299630"></a>

## UWorld::IsBeingCleanedUp

Source/Runtime/Engine/Classes/Engine/World.h, строка 3383 · function

```
bool UWorld::IsBeingCleanedUp() const
```

AST · строки 3383–3383

```
3383 Возвращает bIsBeingCleanedUp
```

<a id="sym-1299631"></a>

## UWorld::IsCleanedUp

Source/Runtime/Engine/Classes/Engine/World.h, строка 3386 · function

```
bool UWorld::IsCleanedUp() const
```

Результат определяет оператор != для левого операнда CleanupWorldTag и правого операнда 0.

AST · строки 3386–3386

```
3386 Возвращает CleanupWorldTag != 0
```

<a id="sym-1299632"></a>

## UWorld::ResetCleanedUpState

Source/Runtime/Engine/Classes/Engine/World.h, строка 3390 · function

```
void UWorld::ResetCleanedUpState()
```

Выполняет присваивание CleanupWorldTag из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3390–3390

```
3390 Записывает в CleanupWorldTag значение 0
```

<a id="sym-1299633"></a>

## UWorld::MarkObjectsPendingKill

Source/Runtime/Engine/Classes/Engine/World.h, строка 3397 · prototype

```
UE_API void UWorld::MarkObjectsPendingKill()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360804)

Комментарий исходника

```
Marks this world and all objects within as pending kill
```

<a id="sym-1299634"></a>

## UWorld::CleanupActors

Source/Runtime/Engine/Classes/Engine/World.h, строка 3403 · prototype

```
UE_API void UWorld::CleanupActors()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332148)

Комментарий исходника

```
Remove NULL entries from actor list. Only does so for dynamic actors to avoid resorting. 
In theory static actors shouldn't be deleted during gameplay.
```

<a id="sym-1299635"></a>

## UWorld::OnTickDispatch

Source/Runtime/Engine/Classes/Engine/World.h, строка 3408 · prototype

```
UE_API TMulticastDelegateRegistration<void (float)> & UWorld::OnTickDispatch()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361139)

Комментарий исходника

```
Network Tick events
```

<a id="sym-1299636"></a>

## UWorld::OnPostTickDispatch

Source/Runtime/Engine/Classes/Engine/World.h, строка 3409 · prototype

```
UE_API TMulticastDelegateRegistration<void ()> & UWorld::OnPostTickDispatch()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361140)

<a id="sym-1299637"></a>

## UWorld::OnPreTickFlush

Source/Runtime/Engine/Classes/Engine/World.h, строка 3410 · prototype

```
UE_API TMulticastDelegateRegistration<void (float)> & UWorld::OnPreTickFlush()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361141)

<a id="sym-1299638"></a>

## UWorld::OnTickFlush

Source/Runtime/Engine/Classes/Engine/World.h, строка 3411 · prototype

```
UE_API TMulticastDelegateRegistration<void (float)> & UWorld::OnTickFlush()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361142)

<a id="sym-1299639"></a>

## UWorld::OnPostTickFlush

Source/Runtime/Engine/Classes/Engine/World.h, строка 3412 · prototype

```
UE_API TMulticastDelegateRegistration<void ()> & UWorld::OnPostTickFlush()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361143)

<a id="sym-1299640"></a>

## UWorld::Tick

Source/Runtime/Engine/Classes/Engine/World.h, строка 3418 · prototype

```
UE_API void UWorld::Tick(ELevelTick TickType,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332146)

Комментарий исходника

```
Update the level after a variable amount of time, DeltaSeconds, has passed.
All child actors are ticked after their owners have been ticked.
```

<a id="sym-1299641"></a>

## UWorld::SetupPhysicsTickFunctions

Source/Runtime/Engine/Classes/Engine/World.h, строка 3423 · prototype

```
UE_API void UWorld::SetupPhysicsTickFunctions(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345528)

Комментарий исходника

```
Set up the physics tick function if they aren't already
```

<a id="sym-1299642"></a>

## UWorld::RunTickGroup

Source/Runtime/Engine/Classes/Engine/World.h, строка 3430 · prototype

```
UE_API void UWorld::RunTickGroup(ETickingGroup Group,bool bBlockTillComplete)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332115)

Комментарий исходника

```
Run a tick group, ticking all actors and components
@param Group - Ticking group to run
@param bBlockTillComplete - if true, do not return until all ticks are complete
```

<a id="sym-1299643"></a>

## UWorld::AddPrimitiveComponentPSOPrecacheCompleted

Source/Runtime/Engine/Classes/Engine/World.h, строка 3436 · prototype

```
UE_API void UWorld::AddPrimitiveComponentPSOPrecacheCompleted(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332125)

Комментарий исходника

```
Informs the world that a primitive component has completed a PSO pre-cache operation.
```

<a id="sym-1299644"></a>

## UWorld::MarkActorComponentForNeededEndOfFrameUpdate

Source/Runtime/Engine/Classes/Engine/World.h, строка 3444 · prototype

```
UE_API void UWorld::MarkActorComponentForNeededEndOfFrameUpdate(UActorComponent * Component,bool bForceGameThread)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332127)

Комментарий исходника

```
Mark a component as needing an end of frame update
@param Component - Component to update at the end of the frame
@param bForceGameThread - if true, force this to happen on the game thread
```

<a id="sym-1299645"></a>

## UWorld::ClearActorComponentEndOfFrameUpdate

Source/Runtime/Engine/Classes/Engine/World.h, строка 3450 · prototype

```
UE_API void UWorld::ClearActorComponentEndOfFrameUpdate(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332126)

Комментарий исходника

```
Clears the need for a component to have an end of frame update
@param Component - Component to update at the end of the frame
```

<a id="sym-1299646"></a>

## UWorld::UpdateActorComponentEndOfFrameUpdateState

Source/Runtime/Engine/Classes/Engine/World.h, строка 3458 · prototype

```
UE_API void UWorld::UpdateActorComponentEndOfFrameUpdateState(UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332124)

Комментарий исходника

```
Updates an ActorComponent's cached state of whether it has been marked for end of frame update based on the current
state of the World's NeedsEndOfFrameUpdate arrays
@param Component - Component to update the cached state of
```

<a id="sym-1299647"></a>

## UWorld::SetMaterialParameterCollectionInstanceNeedsUpdate

Source/Runtime/Engine/Classes/Engine/World.h, строка 3464 · prototype

```
UE_API void UWorld::SetMaterialParameterCollectionInstanceNeedsUpdate()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332128)

Комментарий исходника

```
Used to indicate a UMaterialParameterCollectionInstance needs a deferred update
```

<a id="sym-1299648"></a>

## UWorld::HasEndOfFrameUpdates

Source/Runtime/Engine/Classes/Engine/World.h, строка 3469 · prototype

```
UE_API bool UWorld::HasEndOfFrameUpdates() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332129)

Комментарий исходника

```
Returns true if we have any updates that have been deferred to the end of the current frame.
```

<a id="sym-1299649"></a>

## UWorld::SendAllEndOfFrameUpdates

Source/Runtime/Engine/Classes/Engine/World.h, строка 3474 · prototype

```
UE_API void UWorld::SendAllEndOfFrameUpdates()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332143)

Комментарий исходника

```
Send all render updates to the rendering thread.
```

<a id="sym-1299650"></a>

## UWorld::StartAsyncSendAllEndOfFrameUpdates

Source/Runtime/Engine/Classes/Engine/World.h, строка 3479 · prototype

```
UE_API void UWorld::StartAsyncSendAllEndOfFrameUpdates()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332141)

Комментарий исходника

```
Starts an async region of sending frame updates to the render thread.
```

<a id="sym-1299651"></a>

## UWorld::FinishAsyncSendAllEndOfFrameUpdates

Source/Runtime/Engine/Classes/Engine/World.h, строка 3484 · prototype

```
UE_API void UWorld::FinishAsyncSendAllEndOfFrameUpdates()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332142)

Комментарий исходника

```
Waits for an async region of sending frame updates to the render thread.
```

<a id="sym-1299652"></a>

## UWorld::FlushDeferredParameterCollectionInstanceUpdates

Source/Runtime/Engine/Classes/Engine/World.h, строка 3489 · prototype

```
UE_API void UWorld::FlushDeferredParameterCollectionInstanceUpdates()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332144)

Комментарий исходника

```
Flush any pending parameter collection updates to the render thread.
```

<a id="sym-1299653"></a>

## UWorld::TickNetClient

Source/Runtime/Engine/Classes/Engine/World.h, строка 3492 · prototype

```
UE_API void UWorld::TickNetClient(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332105)

Комментарий исходника

```
Do per frame tick behaviors related to the network driver
```

<a id="sym-1299654"></a>

## UWorld::ProcessLevelStreamingVolumes

Source/Runtime/Engine/Classes/Engine/World.h, строка 3500 · prototype

```
UE_API void UWorld::ProcessLevelStreamingVolumes(FVector * OverrideViewLocation=NULL)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332114)

Комментарий исходника

```
Issues level streaming load/unload requests based on whether
local players are inside/outside level streaming volumes.

@param OverrideViewLocation Optional position used to override the location used to calculate current streaming volumes
```

<a id="sym-1299655"></a>

## UWorld::BlockTillLevelStreamingCompleted

Source/Runtime/Engine/Classes/Engine/World.h, строка 3506 · prototype

```
UE_API void UWorld::BlockTillLevelStreamingCompleted()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360870)

Комментарий исходника

```
Updates world's level streaming state using active game players view and blocks until all sub - levels are loaded / visible / hidden
so further calls to UpdateLevelStreaming won't do any work unless state changes.
```

<a id="sym-1299656"></a>

## UWorld::ModifyLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3512 · prototype

```
UE_API void UWorld::ModifyLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360816)

Комментарий исходника

```
Transacts the specified level -- the correct way to modify a level
as opposed to calling Level->Modify.
```

<a id="sym-1299657"></a>

## UWorld::EnsureCollisionTreeIsBuilt

Source/Runtime/Engine/Classes/Engine/World.h, строка 3518 · prototype

```
UE_API void UWorld::EnsureCollisionTreeIsBuilt()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360817)

Комментарий исходника

```
Ensures that the collision detection tree is fully built. This should be called after the full level reload to make sure
the first traces are not abysmally slow.
```

<a id="sym-1299658"></a>

## UWorld::OnAddLevelToWorldExtension

Source/Runtime/Engine/Classes/Engine/World.h, строка 3521 · function

```
FAddLevelToWorldExtensionEvent & UWorld::OnAddLevelToWorldExtension()
```

Границы Ctags · строки 3521–3524

```
3523 Возвращает AddLevelToWorldExtensionEvent
```

<a id="sym-1299659"></a>

## UWorld::OnRemoveLevelFromWorldExtension

Source/Runtime/Engine/Classes/Engine/World.h, строка 3527 · function

```
FRemoveLevelFromWorldExtensionEvent & UWorld::OnRemoveLevelFromWorldExtension()
```

Границы Ctags · строки 3527–3530

```
3529 Возвращает RemoveLevelFromWorldExtensionEvent
```

<a id="sym-1299660"></a>

## UWorld::OnSelectedLevelsChanged

Source/Runtime/Engine/Classes/Engine/World.h, строка 3534 · function

```
FOnSelectedLevelsChangedEvent & UWorld::OnSelectedLevelsChanged()
```

Границы Ctags · строки 3534–3534

```
3534 Возвращает SelectedLevelsChangedEvent
```

<a id="sym-1299661"></a>

## UWorld::SelectLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3539 · prototype

```
UE_API void UWorld::SelectLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361072)

Комментарий исходника

```
Flag a level as selected.
```

<a id="sym-1299662"></a>

## UWorld::DeSelectLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3544 · prototype

```
UE_API void UWorld::DeSelectLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361073)

Комментарий исходника

```
Flag a level as not selected.
```

<a id="sym-1299663"></a>

## UWorld::IsLevelSelected

Source/Runtime/Engine/Classes/Engine/World.h, строка 3549 · prototype

```
UE_API bool UWorld::IsLevelSelected(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361074)

Комментарий исходника

```
Query whether or not a level is selected.
```

<a id="sym-1299664"></a>

## UWorld::SetSelectedLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 3554 · prototype

```
UE_API void UWorld::SetSelectedLevels(const TArray<class ULevel * > & InLevels)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361078)

Комментарий исходника

```
Set the selected levels from the given array (Clears existing selections)
```

<a id="sym-1299665"></a>

## UWorld::GetNumSelectedLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 3559 · prototype

```
UE_API int32 UWorld::GetNumSelectedLevels() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361075)

Комментарий исходника

```
Return the number of levels in this world.
```

<a id="sym-1299666"></a>

## UWorld::GetSelectedLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3564 · prototype

```
UE_API ULevel * UWorld::GetSelectedLevel(int32 InLevelIndex) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361077)

Комментарий исходника

```
Return the selected level with the given index.
```

<a id="sym-1299667"></a>

## UWorld::GetSelectedLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 3569 · prototype

```
UE_API TArray<TObjectPtr<class ULevel>> & UWorld::GetSelectedLevels()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361076)

Комментарий исходника

```
Return the list of selected levels in this world.
```

<a id="sym-1299668"></a>

## UWorld::ShrinkLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3572 · prototype

```
UE_API void UWorld::ShrinkLevel()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360810)

Комментарий исходника

```
Shrink level elements to their minimum size.
```

<a id="sym-1299669"></a>

## UWorld::AddOnFeatureLevelChangedHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3575 · prototype

```
UE_API FDelegateHandle UWorld::AddOnFeatureLevelChangedHandler(const FOnFeatureLevelChanged::FDelegate & InHandler)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361079)

Комментарий исходника

```
Add a listener for OnFeatureLevelChanged events
```

<a id="sym-1299670"></a>

## UWorld::RemoveOnFeatureLevelChangedHandler

Source/Runtime/Engine/Classes/Engine/World.h, строка 3578 · prototype

```
UE_API void UWorld::RemoveOnFeatureLevelChangedHandler(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361080)

Комментарий исходника

```
Remove a listener for OnFeatureLevelChanged events
```

<a id="sym-1299671"></a>

## UWorld::GetLevelIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 3584 · prototype

```
UE_API FConstLevelIterator UWorld::GetLevelIterator() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361049)

Комментарий исходника

```
Returns an iterator for the level list.
```

<a id="sym-1299672"></a>

## UWorld::GetLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3589 · prototype

```
UE_API ULevel * UWorld::GetLevel(int32 InLevelIndex) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361050)

Комментарий исходника

```
Return the level with the given index.
```

<a id="sym-1299673"></a>

## UWorld::ContainsLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3594 · prototype

```
UE_API bool UWorld::ContainsLevel(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361051)

Комментарий исходника

```
Does the level list contain the given level.
```

<a id="sym-1299674"></a>

## UWorld::GetNumLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 3599 · prototype

```
UE_API int32 UWorld::GetNumLevels() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361052)

Комментарий исходника

```
Return the number of levels in this world.
```

<a id="sym-1299675"></a>

## UWorld::GetLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 3604 · prototype

```
UE_API const TArray<class ULevel * > & UWorld::GetLevels() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361053)

Комментарий исходника

```
Return the list of levels in this world.
```

<a id="sym-1299676"></a>

## UWorld::AddLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3609 · prototype

```
UE_API bool UWorld::AddLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361054)

Комментарий исходника

```
Add a level to the level list.
```

<a id="sym-1299677"></a>

## UWorld::RemoveLevel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3614 · prototype

```
UE_API bool UWorld::RemoveLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361055)

Комментарий исходника

```
Remove a level from the level list.
```

<a id="sym-1299678"></a>

## UWorld::FindOrAddCollectionForLevelStreaming

Source/Runtime/Engine/Classes/Engine/World.h, строка 3617 · prototype

```
UE_API FLevelCollection & UWorld::FindOrAddCollectionForLevelStreaming(const ULevelStreaming * Level)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361096)

Комментарий исходника

```
Returns the FLevelCollection for the passed in streaming level, which could depend on configuration
```

<a id="sym-1299679"></a>

## UWorld::FindOrAddCollectionByType

Source/Runtime/Engine/Classes/Engine/World.h, строка 3620 · prototype

```
UE_API FLevelCollection & UWorld::FindOrAddCollectionByType(const ELevelCollectionType InType)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361097)

Комментарий исходника

```
Returns the FLevelCollection for the given InType. If one does not exist, it is created.
```

<a id="sym-1299680"></a>

## UWorld::FindOrAddCollectionByType_Index

Source/Runtime/Engine/Classes/Engine/World.h, строка 3623 · prototype

```
UE_API int32 UWorld::FindOrAddCollectionByType_Index(const ELevelCollectionType InType)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361098)

Комментарий исходника

```
Returns the index of the first FLevelCollection of the given InType. If one does not exist, it is created and its index returned.
```

<a id="sym-1299681"></a>

## UWorld::FindCollectionByType

Source/Runtime/Engine/Classes/Engine/World.h, строка 3626 · prototype

```
UE_API FLevelCollection * UWorld::FindCollectionByType(const ELevelCollectionType InType)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361099)

Комментарий исходника

```
Returns the FLevelCollection for the given InType, or null if a collection of that type hasn't been created yet.
```

<a id="sym-1299682"></a>

## UWorld::FindCollectionByType

Source/Runtime/Engine/Classes/Engine/World.h, строка 3629 · prototype

```
UE_API const FLevelCollection * UWorld::FindCollectionByType(const ELevelCollectionType InType) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361100)

Комментарий исходника

```
Returns the FLevelCollection for the given InType, or null if a collection of that type hasn't been created yet.
```

<a id="sym-1299683"></a>

## UWorld::FindCollectionIndexByType

Source/Runtime/Engine/Classes/Engine/World.h, строка 3632 · prototype

```
UE_API int32 UWorld::FindCollectionIndexByType(const ELevelCollectionType InType) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361101)

Комментарий исходника

```
Returns the index of the FLevelCollection with the given InType, or INDEX_NONE if a collection of that type hasn't been created yet.
```

<a id="sym-1299684"></a>

## UWorld::GetActiveLevelCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 3638 · prototype

```
UE_API const FLevelCollection * UWorld::GetActiveLevelCollection() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361103)

Комментарий исходника

```
Returns the level collection which currently has its context set on this world. May be null.
If non-null, this implies that execution is currently within the scope of an FScopedLevelCollectionContextSwitch for this world.
```

<a id="sym-1299685"></a>

## UWorld::GetActiveLevelCollectionIndex

Source/Runtime/Engine/Classes/Engine/World.h, строка 3644 · function

```
int32 UWorld::GetActiveLevelCollectionIndex() const
```

AST · строки 3644–3644

```
3644 Возвращает ActiveLevelCollectionIndex
```

<a id="sym-1299686"></a>

## UWorld::SetActiveLevelCollection

Source/Runtime/Engine/Classes/Engine/World.h, строка 3647 · prototype

```
UE_API void UWorld::SetActiveLevelCollection(int32 LevelCollectionIndex)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361104)

Комментарий исходника

```
Sets the level collection and its context on this world. Should only be called by FScopedLevelCollectionContextSwitch.
```

<a id="sym-1299687"></a>

## UWorld::GetLevelCollections

Source/Runtime/Engine/Classes/Engine/World.h, строка 3650 · function

```
const TArray<FLevelCollection> & UWorld::GetLevelCollections() const
```

Границы Ctags · строки 3650–3650

```
3650 Возвращает LevelCollections
```

<a id="sym-1299688"></a>

## UWorld::DuplicateRequestedLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 3658 · prototype

```
UE_API void UWorld::DuplicateRequestedLevels(const FName MapName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361106)

Комментарий исходника

```
Creates a new level collection of type DynamicDuplicatedLevels by duplicating the levels in DynamicSourceLevels.
Should only be called by engine.

@param MapName The name of the soure map, used as a parameter to UEngine::Experimental_ShouldPreDuplicateMap
```

<a id="sym-1299689"></a>

## UWorld::Exec

Source/Runtime/Engine/Classes/Engine/World.h, строка 3661 · prototype

```
UE_API bool UWorld::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360913)

Комментарий исходника

```
Handle Exec/Console Commands related to the World
```

<a id="sym-1299690"></a>

## UWorld::ReleaseScene

Source/Runtime/Engine/Classes/Engine/World.h, строка 3665 · prototype

```
void UWorld::ReleaseScene()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360934)

Комментарий исходника

```
Internal helper to release the Scene and clear the pointer.
```

<a id="sym-1299691"></a>

## UWorld::CleanupWorldInternal

Source/Runtime/Engine/Classes/Engine/World.h, строка 3668 · prototype

```
UE_API void UWorld::CleanupWorldInternal(bool bSessionEnded,bool bCleanupResources,bool bWorldChanged)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360935)

Комментарий исходника

```
Internal version of CleanupWorld.
```

<a id="sym-1299692"></a>

## UWorld::HandleTraceTagCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3671 · prototype

```
UE_API bool UWorld::HandleTraceTagCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360914)

Комментарий исходника

```
Utility function to handle Exec/Console Commands related to the Trace Tags
```

<a id="sym-1299693"></a>

## UWorld::HandleFlushPersistentDebugLinesCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3674 · prototype

```
UE_API bool UWorld::HandleFlushPersistentDebugLinesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360915)

Комментарий исходника

```
Utility function to handle Exec/Console Commands related to persistent debug lines
```

<a id="sym-1299694"></a>

## UWorld::HandleLogActorCountsCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3677 · prototype

```
UE_API bool UWorld::HandleLogActorCountsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360916)

Комментарий исходника

```
Utility function to handle Exec/Console Commands related to logging actor counts
```

<a id="sym-1299695"></a>

## UWorld::HandleDemoRecordCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3680 · prototype

```
UE_API bool UWorld::HandleDemoRecordCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360917)

Комментарий исходника

```
Utility function to handle Exec/Console Commands related to demo recording
```

<a id="sym-1299696"></a>

## UWorld::HandleDemoPlayCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3683 · prototype

```
UE_API bool UWorld::HandleDemoPlayCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360918)

Комментарий исходника

```
Utility function to handle Exec/Console Commands related to playing a demo recording
```

<a id="sym-1299697"></a>

## UWorld::HandleDemoStopCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3686 · prototype

```
UE_API bool UWorld::HandleDemoStopCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360920)

Комментарий исходника

```
Utility function to handle Exec/Console Commands related to stopping demo playback
```

<a id="sym-1299698"></a>

## UWorld::HandleDemoScrubCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3689 · prototype

```
UE_API bool UWorld::HandleDemoScrubCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360909)

Комментарий исходника

```
Utility function to handle Exec/Console Command for scrubbing to a specific time
```

<a id="sym-1299699"></a>

## UWorld::HandleDemoPauseCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3692 · prototype

```
UE_API bool UWorld::HandleDemoPauseCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360910)

Комментарий исходника

```
Utility function to handle Exec/Console Command for pausing and unpausing a replay
```

<a id="sym-1299700"></a>

## UWorld::HandleDemoSpeedCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3695 · prototype

```
UE_API bool UWorld::HandleDemoSpeedCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360911)

Комментарий исходника

```
Utility function to handle Exec/Console Command for setting the speed of a replay
```

<a id="sym-1299701"></a>

## UWorld::HandleDemoCheckpointCommand

Source/Runtime/Engine/Classes/Engine/World.h, строка 3698 · prototype

```
UE_API bool UWorld::HandleDemoCheckpointCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360912)

Комментарий исходника

```
Utility function to handle Exec/Console Command for requesting a replay checkpoint
```

<a id="sym-1299702"></a>

## UWorld::DestroyDemoNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 3703 · prototype

```
UE_API void UWorld::DestroyDemoNetDriver()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360921)

Комментарий исходника

```
Destroys the current demo net driver
```

<a id="sym-1299703"></a>

## UWorld::ClearDemoNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 3706 · prototype

```
UE_API void UWorld::ClearDemoNetDriver()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360922)

Комментарий исходника

```
Remove internal references to pending demo net driver when starting a replay, but do not destroy it
```

<a id="sym-1299704"></a>

## UWorld::ClearNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 3709 · prototype

```
UE_API void UWorld::ClearNetDriver(UNetDriver * Driver)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360923)

Комментарий исходника

```
Remove all internal references to this net driver, but do not destroy it. Called by the engine when destroying the driver.
```

<a id="sym-1299705"></a>

## UWorld::IsPlayingReplay

Source/Runtime/Engine/Classes/Engine/World.h, строка 3712 · prototype

```
UE_API bool UWorld::IsPlayingReplay() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361016)

Комментарий исходника

```
Returns true if we are currently playing a replay
```

<a id="sym-1299706"></a>

## UWorld::IsRecordingReplay

Source/Runtime/Engine/Classes/Engine/World.h, строка 3715 · prototype

```
UE_API bool UWorld::IsRecordingReplay() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361017)

Комментарий исходника

```
Returns true if we are currently recording a replay
```

<a id="sym-1299707"></a>

## UWorld::Listen

Source/Runtime/Engine/Classes/Engine/World.h, строка 3718 · prototype

```
UE_API bool UWorld::Listen(FURL & InURL)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361015)

Комментарий исходника

```
Start listening for connections.
```

<a id="sym-1299708"></a>

## UWorld::IsPaused

Source/Runtime/Engine/Classes/Engine/World.h, строка 3721 · prototype

```
UE_API bool UWorld::IsPaused() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332106)

Комментарий исходника

```
@return true if the world is in the paused state
```

<a id="sym-1299709"></a>

## UWorld::IsCameraMoveable

Source/Runtime/Engine/Classes/Engine/World.h, строка 3724 · prototype

```
UE_API bool UWorld::IsCameraMoveable() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332107)

Комментарий исходника

```
@return true if the camera is in a moveable state (taking pausedness into account)
```

<a id="sym-1299710"></a>

## UWorld::EditorDestroyActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3731 · prototype

```
UE_API bool UWorld::EditorDestroyActor(AActor * Actor,bool bShouldModifyLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331396)

Комментарий исходника

```
Wrapper for DestroyActor() that should be called in the editor.

@param	bShouldModifyLevel		If true, Modify() the level before removing the actor.
```

<a id="sym-1299711"></a>

## UWorld::DestroyActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3744 · prototype

```
UE_API bool UWorld::DestroyActor(AActor * Actor,bool bNetForce=false,bool bShouldModifyLevel=true)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1332.md#sym-1331397)

Комментарий исходника

```
Removes the actor from its level's actor list and generally cleans up the engine's internal state.
What this function does not do, but is handled via garbage collection instead, is remove references
to this actor from all other actors, and kill the actor's resources.  This function is set up so that
no problems occur even if the actor is being destroyed inside its recursion stack.

@param	ThisActor				Actor to remove.
@param	bNetForce				[opt] Ignored unless called during play.  Default is false.
@param	bShouldModifyLevel		[opt] If true, Modify() the level before removing the actor.  Default is true.
@return							true if destroyed or already marked for destruction, false if actor couldn't be destroyed.
```

<a id="sym-1299712"></a>

## UWorld::RemoveActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3753 · prototype

```
UE_API void UWorld::RemoveActor(AActor * Actor,bool bShouldModifyLevel) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360807)

Комментарий исходника

```
Removes the passed in actor from the actor lists. Please note that the code actually doesn't physically remove the
index but rather clears it so other indices are still valid and the actors array size doesn't change.

@param	Actor					Actor to remove.
@param	bShouldModifyLevel		If true, Modify() the level before removing the actor if in the editor.
```

<a id="sym-1299713"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3765 · prototype

```
UE_API AActor * UWorld::SpawnActor(UClass * InClass,FVector const * Location=NULL,FRotator const * Rotation=NULL,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1332.md#sym-1331393)

Комментарий исходника

```
Spawn Actors with given transform and SpawnParameters

@param	Class					Class to Spawn
@param	Location				Location To Spawn
@param	Rotation				Rotation To Spawn
@param	SpawnParameters			Spawn Parameters

@return	Actor that just spawned
```

<a id="sym-1299714"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3775 · prototype

```
UE_API AActor * UWorld::SpawnActor(UClass * Class,FTransform const * Transform,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1332.md#sym-1331394)

Комментарий исходника

```
Spawn Actors with given transform and SpawnParameters

@param	Class					Class to Spawn
@param	Transform				World Transform to spawn on
@param	SpawnParameters			Spawn Parameters

@return	Actor that just spawned
```

<a id="sym-1299715"></a>

## UWorld::SpawnActorAbsolute

Source/Runtime/Engine/Classes/Engine/World.h, строка 3786 · prototype

```
UE_API AActor * UWorld::SpawnActorAbsolute(UClass * Class,FTransform const & AbsoluteTransform,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331392)

Комментарий исходника

```
Spawn Actors with given absolute transform (override root component transform) and SpawnParameters

@param	Class					Class to Spawn
@param	AbsoluteTransform		World Transform to spawn on - without considering CDO's relative transform, thus Absolute
@param	SpawnParameters			Spawn Parameters

@return	Actor that just spawned
```

<a id="sym-1299716"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3790 · function

```
T * UWorld::SpawnActor(const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 3790–3793

```
3792 Возвращает CastChecked<T>(SpawnActor(T::StaticClass(), NULL, NULL, SpawnParameters),ECastCheckedType::NullAllowed)
```

<a id="sym-1299717"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3797 · function

```
T * UWorld::SpawnActor(FVector const & Location,FRotator const & Rotation,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 3797–3800

```
3799 Возвращает CastChecked<T>(SpawnActor(T::StaticClass(), &Location, &Rotation, SpawnParameters),ECastCheckedType::NullAllowed)
```

<a id="sym-1299718"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3804 · function

```
T * UWorld::SpawnActor(UClass * Class,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 3804–3807

```
3806 Возвращает CastChecked<T>(SpawnActor(Class, NULL, NULL, SpawnParameters),ECastCheckedType::NullAllowed)
```

<a id="sym-1299719"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3814 · function

```
T * UWorld::SpawnActor(UClass * Class,FVector const & Location,FRotator const & Rotation,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 3814–3817

```
3816 Возвращает CastChecked<T>(SpawnActor(Class, &Location, &Rotation, SpawnParameters),ECastCheckedType::NullAllowed)
```

<a id="sym-1299720"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3823 · function

```
T * UWorld::SpawnActor(UClass * Class,FTransform const & Transform,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 3823–3826

```
3825 Возвращает CastChecked<T>(SpawnActor(Class, &Transform, SpawnParameters), ECastCheckedType::NullAllowed)
```

<a id="sym-1299721"></a>

## UWorld::SpawnActorAbsolute

Source/Runtime/Engine/Classes/Engine/World.h, строка 3830 · function

```
T * UWorld::SpawnActorAbsolute(FVector const & AbsoluteLocation,FRotator const & AbsoluteRotation,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

AST · строки 3830–3833

```
3832 Возвращает CastChecked<T>(SpawnActorAbsolute(T::StaticClass(), FTransform(AbsoluteRotation, AbsoluteLocation), SpawnParameters), ECastCheckedType::NullAllowed)
```

<a id="sym-1299722"></a>

## UWorld::SpawnActorAbsolute

Source/Runtime/Engine/Classes/Engine/World.h, строка 3840 · function

```
T * UWorld::SpawnActorAbsolute(UClass * Class,FTransform const & Transform,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters ())
```

AST · строки 3840–3843

```
3842 Возвращает CastChecked<T>(SpawnActorAbsolute(Class, Transform, SpawnParameters), ECastCheckedType::NullAllowed)
```

<a id="sym-1299723"></a>

## UWorld::SpawnActorDeferred

Source/Runtime/Engine/Classes/Engine/World.h, строка 3851 · function

```
T * UWorld::SpawnActorDeferred(UClass * Class,FTransform const & Transform,AActor * Owner=nullptr,APawn * Instigator=nullptr,ESpawnActorCollisionHandlingMethod CollisionHandlingOverride=ESpawnActorCollisionHandlingMethod::Undefined,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::MultiplyWithRoot)
```

AST · строки 3851–3871

```
3860 Если ( Owner )
3862   Вызывает check(this==Owner->GetWorld())
3864 Объявляет — FActorSpawnParameters SpawnInfo;
3865 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение CollisionHandlingOverride
3866 Записывает в SpawnInfo.TransformScaleMethod значение TransformScaleMethod
3867 Записывает в SpawnInfo.Owner значение Owner
3868 Записывает в SpawnInfo.Instigator значение Instigator
3869 Записывает в SpawnInfo.bDeferConstruction значение true
3870 Возвращает (Class != nullptr) ? Cast<T>(SpawnActor(Class, &Transform, SpawnInfo)) : nullptr
```

<a id="sym-1299724"></a>

## UWorld::GetAuthGameMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 3878 · function

```
T * UWorld::GetAuthGameMode() const
```

AST · строки 3878–3881

```
3880 Возвращает Cast<T>(AuthorityGameMode)
```

<a id="sym-1299725"></a>

## UWorld::GetAuthGameMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 3887 · function

```
AGameModeBase * UWorld::GetAuthGameMode() const
```

AST · строки 3887–3887

```
3887 Возвращает AuthorityGameMode
```

<a id="sym-1299726"></a>

## UWorld::GetGameState

Source/Runtime/Engine/Classes/Engine/World.h, строка 3891 · function

```
T * UWorld::GetGameState() const
```

AST · строки 3891–3894

```
3893 Возвращает Cast<T>(GameState)
```

<a id="sym-1299727"></a>

## UWorld::GetGameStateChecked

Source/Runtime/Engine/Classes/Engine/World.h, строка 3898 · function

```
T * UWorld::GetGameStateChecked() const
```

AST · строки 3898–3901

```
3900 Возвращает CastChecked<T>(GameState)
```

<a id="sym-1299728"></a>

## UWorld::GetGameState

Source/Runtime/Engine/Classes/Engine/World.h, строка 3904 · function

```
AGameStateBase * UWorld::GetGameState() const
```

AST · строки 3904–3904

```
3904 Возвращает GameState
```

<a id="sym-1299729"></a>

## UWorld::SetGameState

Source/Runtime/Engine/Classes/Engine/World.h, строка 3907 · prototype

```
UE_API void UWorld::SetGameState(AGameStateBase * NewGameState)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361089)

Комментарий исходника

```
Sets the current GameState instance on this world and the game state's level collection.
```

<a id="sym-1299730"></a>

## UWorld::CopyGameState

Source/Runtime/Engine/Classes/Engine/World.h, строка 3910 · prototype

```
UE_API void UWorld::CopyGameState(AGameModeBase * FromGameMode,AGameStateBase * FromGameState)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361090)

Комментарий исходника

```
Copies GameState properties from the GameMode.
```

<a id="sym-1299731"></a>

## UWorld::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 3912 · prototype

```
UWorld::DECLARE_EVENT_OneParam(UWorld,FOnGameStateSetEvent,AGameStateBase *)
```

Явное объявление · строки 3912–3912

```
Объявляет событие. Аргументы объявления — (UWorld,FOnGameStateSetEvent,AGameStateBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1299732"></a>

## UWorld::SpawnBrush

Source/Runtime/Engine/Classes/Engine/World.h, строка 3918 · prototype

```
UE_API ABrush * UWorld::SpawnBrush()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331395)

Комментарий исходника

```
Spawns a Brush Actor in the World
```

<a id="sym-1299733"></a>

## UWorld::SpawnPlayActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 3932 · prototype

```
UE_API APlayerController * UWorld::SpawnPlayActor(class UPlayer * Player,ENetRole RemoteRole,const FURL & InURL,const FUniqueNetIdRepl & UniqueId,FString & Error,uint8 InNetPlayerIndex=0,int32 InLocalPlayerIdentifier=0)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331398)

Комментарий исходника

```
Spawns a PlayerController and binds it to the passed in Player with the specified RemoteRole and options

@param Player - the Player to set on the PlayerController
@param RemoteRole - the RemoteRole to set on the PlayerController
@param URL - URL containing player options (name, etc)
@param UniqueId - unique net ID of the player (may be zeroed if no online subsystem or not logged in, e.g. a local game or LAN match)
@param Error (out) - if set, indicates that there was an error - usually is set to a property from which the calling code can look up the actual message
@param InNetPlayerIndex (optional) - the NetPlayerIndex to set on the PlayerController
@param InLocalPlayerIdentifier (optional) - the identifier of the local player on the client associated with this player controller.
@return the PlayerController that was spawned (may fail and return NULL)
```

<a id="sym-1299734"></a>

## UWorld::FindTeleportSpot

Source/Runtime/Engine/Classes/Engine/World.h, строка 3939 · prototype

```
UE_API bool UWorld::FindTeleportSpot(const AActor * TestActor,FVector & PlaceLocation,FRotator PlaceRotation)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331399)

Комментарий исходника

```
Try to find an acceptable non-colliding location to place TestActor as close to possible to PlaceLocation. Expects PlaceLocation to be a valid location inside the level.
Returns true if a location without blocking collision is found, in which case PlaceLocation is overwritten with the new clear location.
Returns false if no suitable location could be found, in which case PlaceLocation is unmodified.
```

<a id="sym-1299735"></a>

## UWorld::EncroachingBlockingGeometry

Source/Runtime/Engine/Classes/Engine/World.h, строка 3942 · prototype

```
UE_API bool UWorld::EncroachingBlockingGeometry(const AActor * TestActor,FVector TestLocation,FRotator TestRotation,FVector * ProposedAdjustment=NULL)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331404)

Комментарий исходника

```
@Return true if Actor would encroach at TestLocation on something that blocks it.  Returns a ProposedAdjustment that might result in an unblocked TestLocation.
```

<a id="sym-1299736"></a>

## UWorld::StartPhysicsSim

Source/Runtime/Engine/Classes/Engine/World.h, строка 3945 · prototype

```
UE_API void UWorld::StartPhysicsSim()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345529)

Комментарий исходника

```
Begin physics simulation
```

<a id="sym-1299737"></a>

## UWorld::FinishPhysicsSim

Source/Runtime/Engine/Classes/Engine/World.h, строка 3948 · prototype

```
UE_API void UWorld::FinishPhysicsSim()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345530)

Комментарий исходника

```
Waits for the physics scene to be done processing
```

<a id="sym-1299738"></a>

## UWorld::SetGameMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 3951 · prototype

```
UE_API bool UWorld::SetGameMode(const FURL & InURL)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360924)

Комментарий исходника

```
Spawns GameMode for the level.
```

<a id="sym-1299739"></a>

## UWorld::InitializeActorsForPlay

Source/Runtime/Engine/Classes/Engine/World.h, строка 3958 · prototype

```
UE_API void UWorld::InitializeActorsForPlay(const FURL & InURL,bool bResetTime=true,FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360925)

Комментарий исходника

```
Initializes all actors and prepares them to start gameplay
@param InURL commandline URL
@param bResetTime (optional) whether the WorldSettings's TimeSeconds should be reset to zero
```

<a id="sym-1299740"></a>

## UWorld::BeginTearingDown

Source/Runtime/Engine/Classes/Engine/World.h, строка 3964 · prototype

```
UE_API void UWorld::BeginTearingDown()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360926)

Комментарий исходника

```
Mark a world that was initialized for play as starting to tear down in preparation for cleanup.
This will block the creation of new gameplay objects.
```

<a id="sym-1299741"></a>

## UWorld::BeginPlay

Source/Runtime/Engine/Classes/Engine/World.h, строка 3971 · prototype

```
UE_API void UWorld::BeginPlay()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360927)

Комментарий исходника

```
Start gameplay. This will cause the game mode to transition to the correct state and call BeginPlay on all actors.
If this is called on a world with no game mode, it will execute world callbacks but will not set BegunPlay to true.
On networked clients, actor BeginPlay and SetBegunPlay are called from the game state replication.
```

<a id="sym-1299742"></a>

## UWorld::EndPlay

Source/Runtime/Engine/Classes/Engine/World.h, строка 3979 · prototype

```
UE_API bool UWorld::EndPlay(EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360929)

Комментарий исходника

```
Tries to stop gameplay by sending EndPlay to all actors in the world.
This will call BeginTearingDown if it has not been called yet.
@param EndPlayReason The reason that play is ending
@return true if this actually stopped play (BegunPlay will return false)
```

<a id="sym-1299743"></a>

## UWorld::DestroySwappedPC

Source/Runtime/Engine/Classes/Engine/World.h, строка 3987 · prototype

```
UE_API bool UWorld::DestroySwappedPC(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361010)

Комментарий исходника

```
Looks for a PlayerController that was being swapped by the given NetConnection and, if found, destroys it
(because the swap is complete or the connection was closed)
@param Connection - the connection that performed the swap
@return whether a PC waiting for a swap was found
```

<a id="sym-1299744"></a>

## UWorld::NotifyAcceptingConnection

Source/Runtime/Engine/Classes/Engine/World.h, строка 3990 · prototype

```
UE_API EAcceptConnection::Type UWorld::NotifyAcceptingConnection()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361006)

Комментарий исходника

```
~ Begin FNetworkNotify Interface
```

<a id="sym-1299745"></a>

## UWorld::NotifyAcceptedConnection

Source/Runtime/Engine/Classes/Engine/World.h, строка 3991 · prototype

```
UE_API void UWorld::NotifyAcceptedConnection(class UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361007)

<a id="sym-1299746"></a>

## UWorld::NotifyAcceptingChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 3992 · prototype

```
UE_API bool UWorld::NotifyAcceptingChannel(class UChannel * Channel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361008)

<a id="sym-1299747"></a>

## UWorld::NotifyControlMessage

Source/Runtime/Engine/Classes/Engine/World.h, строка 3993 · prototype

```
UE_API void UWorld::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361011)

<a id="sym-1299748"></a>

## UWorld::PreLoginCheckError

Source/Runtime/Engine/Classes/Engine/World.h, строка 3999 · prototype

```
UE_API bool UWorld::PreLoginCheckError(UNetConnection * Connection,const FString & ErrorMsg)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361012)

Комментарий исходника

```
Log error and close connection for prelogin failures.
```

<a id="sym-1299749"></a>

## UWorld::PreLoginComplete

Source/Runtime/Engine/Classes/Engine/World.h, строка 4004 · prototype

```
UE_API void UWorld::PreLoginComplete(const FString & ErrorMsg,TWeakObjectPtr<UNetConnection> WeakConnection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361013)

Комментарий исходника

```
Check GameMode PreLogin results and welcome player if needed.
```

<a id="sym-1299750"></a>

## UWorld::PreLoginCompleteSplit

Source/Runtime/Engine/Classes/Engine/World.h, строка 4009 · prototype

```
UE_API void UWorld::PreLoginCompleteSplit(const FString & ErrorMsg,TWeakObjectPtr<UNetConnection> WeakConnection,FUniqueNetIdRepl SplitRequestUniqueIdRepl,FString SplitRequestURL)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361014)

Комментарий исходника

```
Check GameMode PreLogin results for split screen player joins.
```

<a id="sym-1299751"></a>

## UWorld::WelcomePlayer

Source/Runtime/Engine/Classes/Engine/World.h, строка 4012 · prototype

```
UE_API void UWorld::WelcomePlayer(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361009)

Комментарий исходника

```
Welcome a new player joining this server.
```

<a id="sym-1299752"></a>

## UWorld::GetNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 4018 · function

```
UNetDriver * UWorld::GetNetDriver() const
```

AST · строки 4018–4021

```
4020 Возвращает NetDriver
```

<a id="sym-1299753"></a>

## UWorld::GetNetMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4027 · prototype

```
ENetMode UWorld::GetNetMode() const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299885)

Комментарий исходника

```
Returns the net mode this world is running under.
@see IsNetMode()
```

<a id="sym-1299754"></a>

## UWorld::IsNetMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4034 · prototype

```
bool UWorld::IsNetMode(ENetMode Mode) const
```

[Разбор связанной реализации](symbols-1300.md#sym-1299886)

Комментарий исходника

```
Test whether net mode is the given mode.
In optimized non-editor builds this can be more efficient than GetNetMode()
because it can check the static build flags without considering PIE.
```

<a id="sym-1299755"></a>

## UWorld::InternalGetNetMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4039 · prototype

```
UE_API ENetMode UWorld::InternalGetNetMode() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361085)

Комментарий исходника

```
Private version without inlining that does *not* check Dedicated server build flags (which should already have been done).
```

<a id="sym-1299756"></a>

## UWorld::AttemptDeriveFromURL

Source/Runtime/Engine/Classes/Engine/World.h, строка 4042 · prototype

```
UE_API ENetMode UWorld::AttemptDeriveFromURL() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361088)

Комментарий исходника

```
Attempts to derive the net mode from URL
```

<a id="sym-1299757"></a>

## UWorld::InternalGetDefaultPhysicsVolume

Source/Runtime/Engine/Classes/Engine/World.h, строка 4044 · prototype

```
UE_API APhysicsVolume * UWorld::InternalGetDefaultPhysicsVolume() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360988)

<a id="sym-1299758"></a>

## UWorld::InternalUpdateStreamingState

Source/Runtime/Engine/Classes/Engine/World.h, строка 4047 · prototype

```
UE_API void UWorld::InternalUpdateStreamingState()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360871)

Комментарий исходника

```
Updates world's required streaming levels
```

<a id="sym-1299759"></a>

## UWorld::InternalGetStateStream

Source/Runtime/Engine/Classes/Engine/World.h, строка 4051 · prototype

```
UE_API void * UWorld::InternalGetStateStream(uint32 Id)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360874)

Комментарий исходника

```
Returns state stream based on Id
```

<a id="sym-1299760"></a>

## UWorld::SetPlayInEditorInitialNetMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4056 · function

```
void UWorld::SetPlayInEditorInitialNetMode(ENetMode InNetMode)
```

AST · строки 4056–4062

```
4058 Записывает в PlayInEditorNetMode значение InNetMode
4061 Записывает в bAllowAudioPlayback значение bAllowAudioPlayback && PlayInEditorNetMode != NM_DedicatedServer
```

<a id="sym-1299761"></a>

## UWorld::SetNetDriver

Source/Runtime/Engine/Classes/Engine/World.h, строка 4075 · function

```
void UWorld::SetNetDriver(UNetDriver * NewDriver)
```

Выполняет присваивание NetDriver из NewDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4075–4078

```
4077 Записывает в NetDriver значение NewDriver
```

<a id="sym-1299762"></a>

## UWorld::IsRecordingClientReplay

Source/Runtime/Engine/Classes/Engine/World.h, строка 4083 · prototype

```
UE_API bool UWorld::IsRecordingClientReplay() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361086)

Комментарий исходника

```
Returns true if the game net driver exists and is a client and the demo net driver exists and is a server.
```

<a id="sym-1299763"></a>

## UWorld::IsPlayingClientReplay

Source/Runtime/Engine/Classes/Engine/World.h, строка 4088 · prototype

```
UE_API bool UWorld::IsPlayingClientReplay() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361087)

Комментарий исходника

```
Returns true if the demo net driver exists and is playing a client recorded replay.
```

<a id="sym-1299764"></a>

## UWorld::DelayStreamingVolumeUpdates

Source/Runtime/Engine/Classes/Engine/World.h, строка 4094 · function

```
void UWorld::DelayStreamingVolumeUpdates(int32 InFrameDelay)
```

Выполняет присваивание StreamingVolumeUpdateDelay из InFrameDelay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4094–4097

```
4096 Записывает в StreamingVolumeUpdateDelay значение InFrameDelay
```

<a id="sym-1299765"></a>

## UWorld::TransferBlueprintDebugReferences

Source/Runtime/Engine/Classes/Engine/World.h, строка 4103 · prototype

```
UE_API void UWorld::TransferBlueprintDebugReferences(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360821)

Комментарий исходника

```
Transfers the set of Kismet / Blueprint objects being debugged to the new world that are not already present, and updates blueprints accordingly
@param	NewWorld	The new world to find equivalent objects in
```

<a id="sym-1299766"></a>

## UWorld::NotifyOfBlueprintDebuggingAssociation

Source/Runtime/Engine/Classes/Engine/World.h, строка 4110 · prototype

```
UE_API void UWorld::NotifyOfBlueprintDebuggingAssociation(class UBlueprint * Blueprint,UObject * DebugObject)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360822)

Комментарий исходника

```
Notifies the world of a blueprint debugging reference
@param	Blueprint	The blueprint the reference is for
@param	DebugObject The associated debugging object (may be NULL)
```

<a id="sym-1299767"></a>

## UWorld::BroadcastLevelsChanged

Source/Runtime/Engine/Classes/Engine/World.h, строка 4113 · prototype

```
UE_API void UWorld::BroadcastLevelsChanged()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360823)

Комментарий исходника

```
Broadcasts that the number of levels has changed.
```

<a id="sym-1299768"></a>

## UWorld::OnLevelsChanged

Source/Runtime/Engine/Classes/Engine/World.h, строка 4116 · function

```
FOnLevelsChangedEvent & UWorld::OnLevelsChanged()
```

Границы Ctags · строки 4116–4116

```
4116 Возвращает LevelsChangedEvent
```

<a id="sym-1299769"></a>

## UWorld::OnAllLevelsChanged

Source/Runtime/Engine/Classes/Engine/World.h, строка 4119 · function

```
FOnAllLevelsChangedEvent & UWorld::OnAllLevelsChanged()
```

Границы Ctags · строки 4119–4119

```
4119 Возвращает AllLevelsChangedEvent
```

<a id="sym-1299770"></a>

## UWorld::GetProgressDenominator

Source/Runtime/Engine/Classes/Engine/World.h, строка 4122 · prototype

```
UE_API int32 UWorld::GetProgressDenominator() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361047)

Комментарий исходника

```
Returns the actor count.
```

<a id="sym-1299771"></a>

## UWorld::GetActorCount

Source/Runtime/Engine/Classes/Engine/World.h, строка 4125 · prototype

```
UE_API int32 UWorld::GetActorCount() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361048)

Комментарий исходника

```
Returns the actor count.
```

<a id="sym-1299772"></a>

## UWorld::GetAudioSettings

Source/Runtime/Engine/Classes/Engine/World.h, строка 4138 · prototype

```
UE_API class AAudioVolume * UWorld::GetAudioSettings(const FVector & ViewLocation,struct FReverbSettings * OutReverbSettings,struct FInteriorSettings * OutInteriorSettings) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331410)

Комментарий исходника

```
Finds the audio settings to use for a given view location, taking into account the world's default
settings and the audio volumes in the world.

@param	ViewLocation			Current view location.
@param	OutReverbSettings		[out] Upon return, the reverb settings for a camera at ViewLocation.
@param	OutInteriorSettings		[out] Upon return, the interior settings for a camera at ViewLocation.
@return							If the settings came from an audio volume, the audio volume object is returned.
```

<a id="sym-1299773"></a>

## UWorld::SetAudioDevice

Source/Runtime/Engine/Classes/Engine/World.h, строка 4140 · prototype

```
UE_API void UWorld::SetAudioDevice(const FAudioDeviceHandle & InHandle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361135)

<a id="sym-1299774"></a>

## UWorld::GetAudioDevice

Source/Runtime/Engine/Classes/Engine/World.h, строка 4145 · prototype

```
UE_API FAudioDeviceHandle UWorld::GetAudioDevice() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361137)

Комментарий исходника

```
Get the audio device used by this world.
```

<a id="sym-1299775"></a>

## UWorld::GetAudioDeviceRaw

Source/Runtime/Engine/Classes/Engine/World.h, строка 4153 · prototype

```
UE_API class FAudioDevice * UWorld::GetAudioDeviceRaw() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361138)

Комментарий исходника

```
Returns the audio device associated with this world.
Lifecycle of the audio device is not guaranteed unless you used GetAudioDevice().

@return Audio device to use with this world.
```

<a id="sym-1299776"></a>

## UWorld::GetLocalURL

Source/Runtime/Engine/Classes/Engine/World.h, строка 4156 · prototype

```
UE_API FString UWorld::GetLocalURL() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361056)

Комментарий исходника

```
Return the URL of this level on the local machine.
```

<a id="sym-1299777"></a>

## UWorld::IsPlayInEditor

Source/Runtime/Engine/Classes/Engine/World.h, строка 4159 · prototype

```
UE_API bool UWorld::IsPlayInEditor() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361057)

Комментарий исходника

```
Returns whether script is executing within the editor.
```

<a id="sym-1299778"></a>

## UWorld::IsPlayInPreview

Source/Runtime/Engine/Classes/Engine/World.h, строка 4162 · prototype

```
UE_API bool UWorld::IsPlayInPreview() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361058)

Комментарий исходника

```
Returns whether script is executing within a preview window
```

<a id="sym-1299779"></a>

## UWorld::IsPlayInMobilePreview

Source/Runtime/Engine/Classes/Engine/World.h, строка 4165 · prototype

```
UE_API bool UWorld::IsPlayInMobilePreview() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361059)

Комментарий исходника

```
Returns whether script is executing within a mobile preview window
```

<a id="sym-1299780"></a>

## UWorld::IsPlayInVulkanPreview

Source/Runtime/Engine/Classes/Engine/World.h, строка 4169 · function

```
bool UWorld::IsPlayInVulkanPreview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4169–4169

```
4169 Возвращает false
```

<a id="sym-1299781"></a>

## UWorld::IsGameWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 4172 · prototype

```
UE_API bool UWorld::IsGameWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361060)

Комментарий исходника

```
Returns true if this world is any kind of game world (including PIE worlds)
```

<a id="sym-1299782"></a>

## UWorld::IsEditorWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 4175 · prototype

```
UE_API bool UWorld::IsEditorWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361061)

Комментарий исходника

```
Returns true if this world is any kind of editor world (including editor preview worlds)
```

<a id="sym-1299783"></a>

## UWorld::IsPreviewWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 4178 · prototype

```
UE_API bool UWorld::IsPreviewWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361062)

Комментарий исходника

```
Returns true if this world is a preview game world (editor or game)
```

<a id="sym-1299784"></a>

## UWorld::UsesGameHiddenFlags

Source/Runtime/Engine/Classes/Engine/World.h, строка 4181 · prototype

```
UE_API bool UWorld::UsesGameHiddenFlags() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361063)

Комментарий исходника

```
Returns true if this world should look at game hidden flags instead of editor hidden flags for the purposes of rendering
```

<a id="sym-1299785"></a>

## UWorld::GetAddressURL

Source/Runtime/Engine/Classes/Engine/World.h, строка 4185 · prototype

```
UE_API FString UWorld::GetAddressURL() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361064)

Комментарий исходника

```
Return the URL of this level, which may possibly
exist on a remote machine.
```

<a id="sym-1299786"></a>

## UWorld::LoadSecondaryLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 4194 · prototype

```
UE_API void UWorld::LoadSecondaryLevels(bool bForce=false,TSet<FName> * PackageNamesToSkip=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331405)

Комментарий исходника

```
Called after GWorld has been set. Used to load, but not associate, all
levels in the world in the Editor and at least create linkers in the game.
Should only be called against GWorld::PersistentLevel's WorldSettings.

@param bForce	If true, load the levels even is a commandlet
```

<a id="sym-1299787"></a>

## UWorld::GetLevelStreamingForPackageName

Source/Runtime/Engine/Classes/Engine/World.h, строка 4197 · prototype

```
UE_API ULevelStreaming * UWorld::GetLevelStreamingForPackageName(FName PackageName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331406)

Комментарий исходника

```
Utility for returning the ULevelStreaming object for a particular sub-level, specified by package name
```

<a id="sym-1299788"></a>

## UWorld::RefreshStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 4204 · prototype

```
UE_API void UWorld::RefreshStreamingLevels()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331408)

Комментарий исходника

```
Called when level property has changed
It refreshes any streaming stuff
```

<a id="sym-1299789"></a>

## UWorld::RefreshStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 4210 · prototype

```
UE_API void UWorld::RefreshStreamingLevels(const TArray<class ULevelStreaming * > & InLevelsToRefresh)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331407)

Комментарий исходника

```
Called when a specific set of streaming levels need to be refreshed
@param LevelsToRefresh A TArray<ULevelStreaming*> containing pointers to the levels to refresh
```

<a id="sym-1299790"></a>

## UWorld::IsRefreshingStreamingLevels

Source/Runtime/Engine/Classes/Engine/World.h, строка 4217 · function

```
bool UWorld::IsRefreshingStreamingLevels() const
```

AST · строки 4217–4217

```
4217 Возвращает bIsRefreshingStreamingLevels
```

<a id="sym-1299791"></a>

## UWorld::IssueEditorLoadWarnings

Source/Runtime/Engine/Classes/Engine/World.h, строка 4219 · prototype

```
UE_API void UWorld::IssueEditorLoadWarnings()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331409)

<a id="sym-1299792"></a>

## UWorld::ServerTravel

Source/Runtime/Engine/Classes/Engine/World.h, строка 4231 · prototype

```
UE_API bool UWorld::ServerTravel(const FString & InURL,bool bAbsolute=false,bool bShouldSkipGameNotify=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361081)

Комментарий исходника

```
Jumps the server to new level.  If bAbsolute is true and we are using seamless traveling, we
will do an absolute travel (URL will be flushed).

@param URL the URL that we are traveling to
@param bAbsolute whether we are using relative or absolute travel
@param bShouldSkipGameNotify whether to notify the clients/game or not
```

<a id="sym-1299793"></a>

## UWorld::SeamlessTravel

Source/Runtime/Engine/Classes/Engine/World.h, строка 4243 · prototype

```
UE_API void UWorld::SeamlessTravel(const FString & InURL,bool bAbsolute=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361042)

Комментарий исходника

```
seamlessly travels to the given URL by first loading the entry level in the background,
switching to it, and then loading the specified level. Does not disrupt network communication or disconnect clients.
You may need to implement GameModeBase::GetSeamlessTravelActorList(), PlayerController::GetSeamlessTravelActorList(),
GameModeBase::PostSeamlessTravel(), and/or GameModeBase::HandleSeamlessTravelPlayer() to handle preserving any information
that should be maintained (player teams, etc)
This codepath is designed for worlds that use little or no level streaming and GameModes where the game state
is reset/reloaded when transitioning. (like UT)
@param URL - the URL to travel to; must be on the same server as the current URL
@param bAbsolute (opt) - if true, URL is absolute, otherwise relative
```

<a id="sym-1299794"></a>

## UWorld::IsInSeamlessTravel

Source/Runtime/Engine/Classes/Engine/World.h, строка 4246 · prototype

```
UE_API bool UWorld::IsInSeamlessTravel() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361043)

Комментарий исходника

```
@return whether we're currently in a seamless transition
```

<a id="sym-1299795"></a>

## UWorld::SetSeamlessTravelMidpointPause

Source/Runtime/Engine/Classes/Engine/World.h, строка 4254 · prototype

```
UE_API void UWorld::SetSeamlessTravelMidpointPause(bool bNowPaused)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361044)

Комментарий исходника

```
this function allows pausing the seamless travel in the middle,
right before it starts loading the destination (i.e. while in the transition level)
this gives the opportunity to perform any other loading tasks before the final transition
this function has no effect if we have already started loading the destination (you will get a log warning if this is the case)
@param bNowPaused - whether the transition should now be paused
```

<a id="sym-1299796"></a>

## UWorld::GetDetailMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4257 · prototype

```
UE_API int32 UWorld::GetDetailMode() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361045)

Комментарий исходника

```
@return the current detail mode, like EDetailMode but can be outside of the range
```

<a id="sym-1299797"></a>

## UWorld::PrepareMapChange

Source/Runtime/Engine/Classes/Engine/World.h, строка 4264 · prototype

```
UE_API void UWorld::PrepareMapChange(const TArray<FName> & LevelNames)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361018)

Комментарий исходника

```
asynchronously loads the given levels in preparation for a streaming map transition.
This codepath is designed for worlds that heavily use level streaming and GameModes where the game state should
be preserved through a transition.
@param LevelNames the names of the level packages to load. LevelNames[0] will be the new persistent (primary) level
```

<a id="sym-1299798"></a>

## UWorld::IsPreparingMapChange

Source/Runtime/Engine/Classes/Engine/World.h, строка 4267 · prototype

```
UE_API bool UWorld::IsPreparingMapChange() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361019)

Комментарий исходника

```
@return true if there's a map change currently in progress
```

<a id="sym-1299799"></a>

## UWorld::IsMapChangeReady

Source/Runtime/Engine/Classes/Engine/World.h, строка 4270 · prototype

```
UE_API bool UWorld::IsMapChangeReady() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361020)

Комментарий исходника

```
@return true if there is a map change being prepared, returns whether that change is ready to be committed, otherwise false
```

<a id="sym-1299800"></a>

## UWorld::CancelPendingMapChange

Source/Runtime/Engine/Classes/Engine/World.h, строка 4273 · prototype

```
UE_API void UWorld::CancelPendingMapChange()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361021)

Комментарий исходника

```
cancels pending map change (@note: we can't cancel pending async loads, so this won't immediately free the memory)
```

<a id="sym-1299801"></a>

## UWorld::CommitMapChange

Source/Runtime/Engine/Classes/Engine/World.h, строка 4280 · prototype

```
UE_API void UWorld::CommitMapChange()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361022)

Комментарий исходника

```
actually performs the map transition prepared by PrepareMapChange()
it happens in the next tick to avoid GC issues
if a map change is being prepared but isn't ready yet, the transition code will block until it is
wait until IsMapChangeReady() returns true if this is undesired behavior
```

<a id="sym-1299802"></a>

## UWorld::SetMapNeedsLightingFullyRebuilt

Source/Runtime/Engine/Classes/Engine/World.h, строка 4286 · prototype

```
UE_API void UWorld::SetMapNeedsLightingFullyRebuilt(int32 InNumLightingUnbuiltObjects,int32 InNumUnbuiltReflectionCaptures)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331411)

Комментарий исходника

```
Sets NumLightingUnbuiltObjects to the specified value.  Marks the worldsettings package dirty if the value changed.
@param	InNumLightingUnbuiltObjects			The new value.
```

<a id="sym-1299803"></a>

## UWorld::GetTimerManager

Source/Runtime/Engine/Classes/Engine/World.h, строка 4289 · prototype

```
UE_API FTimerManager & UWorld::GetTimerManager() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361023)

Комментарий исходника

```
Returns TimerManager instance for this world.
```

<a id="sym-1299804"></a>

## UWorld::GetLatentActionManager

Source/Runtime/Engine/Classes/Engine/World.h, строка 4298 · prototype

```
UE_API FLatentActionManager & UWorld::GetLatentActionManager()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361024)

Комментарий исходника

```
Returns LatentActionManager instance, preferring the one allocated by the game instance if a game instance is associated with this.

This pattern is a little bit of a kludge to allow UWorld clients (for instance, preview world in the Blueprint Editor
to not worry about replacing features from GameInstance. Alternatively we could mandate that they implement a game instance
for their scene.
```

<a id="sym-1299805"></a>

## UWorld::GetSubsystemBase

Source/Runtime/Engine/Classes/Engine/World.h, строка 4303 · function

```
UWorldSubsystem * UWorld::GetSubsystemBase(TSubclassOf<UWorldSubsystem> SubsystemClass) const
```

AST · строки 4303–4306

```
4305 Возвращает SubsystemCollection.GetSubsystem<UWorldSubsystem>(SubsystemClass)
```

<a id="sym-1299806"></a>

## UWorld::GetSubsystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 4312 · function

```
TSubsystemClass * UWorld::GetSubsystem() const
```

AST · строки 4312–4315

```
4314 Возвращает SubsystemCollection.GetSubsystem<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1299807"></a>

## UWorld::GetSubsystemChecked

Source/Runtime/Engine/Classes/Engine/World.h, строка 4321 · function

```
TNotNull<TSubsystemClass * > UWorld::GetSubsystemChecked() const
```

AST · строки 4321–4324

```
4323 Возвращает GetSubsystem<TSubsystemClass>()
```

<a id="sym-1299808"></a>

## UWorld::GetSubsystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 4331 · function

```
TSubsystemClass * UWorld::GetSubsystem(const UWorld * World)
```

AST · строки 4331–4338

```
4333 Если (World)
4335   Возвращает World->GetSubsystem<TSubsystemClass>()
4337 Возвращает nullptr
```

<a id="sym-1299809"></a>

## UWorld::HasSubsystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 4344 · function

```
bool UWorld::HasSubsystem() const
```

AST · строки 4344–4347

```
4346 Возвращает GetSubsystem<TSubsystemClass>() != nullptr
```

<a id="sym-1299810"></a>

## UWorld::HasSubsystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 4354 · function

```
bool UWorld::HasSubsystem(const UWorld * World)
```

AST · строки 4354–4357

```
4356 Возвращает GetSubsystem<TSubsystemClass>(World) != nullptr
```

<a id="sym-1299811"></a>

## UWorld::GetSubsystemArrayCopy

Source/Runtime/Engine/Classes/Engine/World.h, строка 4363 · function

```
TArray<TSubsystemClass * > UWorld::GetSubsystemArrayCopy() const
```

AST · строки 4363–4366

```
4365 Возвращает SubsystemCollection.GetSubsystemArrayCopy<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1299812"></a>

## UWorld::ForEachSubsystem

Source/Runtime/Engine/Classes/Engine/World.h, строка 4372 · function

```
void UWorld::ForEachSubsystem(TFunctionRef<void (TSubsystemClass *)> Operation) const
```

AST · строки 4372–4378

```
4374 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, UWorldSubsystem>::IsDerived, "TSubsystemClass must be derived from UWorldSubsystem");
4375 Возвращает SubsystemCollection.ForEachSubsystem([Operation=MoveTemp(Operation)](UWorldSubsystem* Subsystem){ Operation(CastChecked<TSubsystemClass>(Subsystem)); }, TSubsystemClass::StaticClass())
```

<a id="sym-1299813"></a>

## UWorld::ForEachSubsystem::__anon229634bd0402

Source/Runtime/Engine/Classes/Engine/World.h, строка 4375 · function

```
UWorld::ForEachSubsystem::__anon229634bd0402(UWorldSubsystem* Subsystem)
```

Лямбда AST · строки 4375–4377

```
4375 Захват лямбды — [Operation=MoveTemp(Operation)]
4376 Вызывает Operation(CastChecked<TSubsystemClass>(Subsystem))
```

<a id="sym-1299814"></a>

## UWorld::SetGameInstance

Source/Runtime/Engine/Classes/Engine/World.h, строка 4381 · function

```
void UWorld::SetGameInstance(UGameInstance * NewGI)
```

Выполняет присваивание OwningGameInstance из NewGI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4381–4384

```
4383 Записывает в OwningGameInstance значение NewGI
```

<a id="sym-1299815"></a>

## UWorld::GetGameInstance

Source/Runtime/Engine/Classes/Engine/World.h, строка 4386 · function

```
UGameInstance * UWorld::GetGameInstance() const
```

AST · строки 4386–4389

```
4388 Возвращает OwningGameInstance
```

<a id="sym-1299816"></a>

## UWorld::GetGameInstance

Source/Runtime/Engine/Classes/Engine/World.h, строка 4393 · function

```
T * UWorld::GetGameInstance() const
```

AST · строки 4393–4396

```
4395 Возвращает Cast<T>(OwningGameInstance)
```

<a id="sym-1299817"></a>

## UWorld::GetGameInstanceChecked

Source/Runtime/Engine/Classes/Engine/World.h, строка 4400 · function

```
T * UWorld::GetGameInstanceChecked() const
```

AST · строки 4400–4403

```
4402 Возвращает CastChecked<T>(OwningGameInstance)
```

<a id="sym-1299818"></a>

## UWorld::IsNavigationRebuilt

Source/Runtime/Engine/Classes/Engine/World.h, строка 4406 · prototype

```
UE_API bool UWorld::IsNavigationRebuilt() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360931)

Комментарий исходника

```
Retrieves information whether all navigation with this world has been rebuilt
```

<a id="sym-1299819"></a>

## UWorld::RequestNewWorldOrigin

Source/Runtime/Engine/Classes/Engine/World.h, строка 4409 · prototype

```
UE_API void UWorld::RequestNewWorldOrigin(FIntVector InNewOriginLocation)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361025)

Комментарий исходника

```
Request to translate world origin to specified position on next tick
```

<a id="sym-1299820"></a>

## UWorld::SetNewWorldOrigin

Source/Runtime/Engine/Classes/Engine/World.h, строка 4412 · prototype

```
UE_API bool UWorld::SetNewWorldOrigin(FIntVector InNewOriginLocation)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361026)

Комментарий исходника

```
Translate world origin to specified position
```

<a id="sym-1299821"></a>

## UWorld::NavigateTo

Source/Runtime/Engine/Classes/Engine/World.h, строка 4415 · prototype

```
UE_API void UWorld::NavigateTo(FIntVector InLocation)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361027)

Комментарий исходника

```
Sets world origin at specified position and stream-in all relevant levels
```

<a id="sym-1299822"></a>

## UWorld::UpdateConstraintActors

Source/Runtime/Engine/Classes/Engine/World.h, строка 4418 · prototype

```
UE_API void UWorld::UpdateConstraintActors()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361046)

Комментарий исходника

```
Updates all physics constraint actor joint locations.
```

<a id="sym-1299823"></a>

## UWorld::GetLightMapsAndShadowMaps

Source/Runtime/Engine/Classes/Engine/World.h, строка 4421 · prototype

```
UE_API void UWorld::GetLightMapsAndShadowMaps(ULevel * Level,TArray<UTexture2D * > & OutLightMapsAndShadowMaps,bool bForceLazyLoad=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361091)

Комментарий исходника

```
Gets all LightMaps and ShadowMaps associated with this world. Specify the level or leave null for persistent
```

<a id="sym-1299824"></a>

## UWorld::RenameToPIEWorld

Source/Runtime/Engine/Classes/Engine/World.h, строка 4425 · prototype

```
UE_API void UWorld::RenameToPIEWorld(int32 PIEInstanceID)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360851)

Комментарий исходника

```
Rename this world such that it has the prefix on names for the given PIE Instance ID
```

<a id="sym-1299825"></a>

## UWorld::RemapCompiledScriptActor

Source/Runtime/Engine/Classes/Engine/World.h, строка 4428 · prototype

```
UE_API bool UWorld::RemapCompiledScriptActor(FString & Str) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360857)

Комментарий исходника

```
Given a level script actor, modify the string such that it points to the correct instance of the object. For replays.
```

<a id="sym-1299826"></a>

## UWorld::IsInstanced

Source/Runtime/Engine/Classes/Engine/World.h, строка 4431 · prototype

```
UE_API bool UWorld::IsInstanced() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360852)

Комментарий исходника

```
Returns true if world package is instanced.
```

<a id="sym-1299827"></a>

## UWorld::GetSoftObjectPathMapping

Source/Runtime/Engine/Classes/Engine/World.h, строка 4438 · prototype

```
UE_API bool UWorld::GetSoftObjectPathMapping(FString & OutSourceWorldPath,FString & OutRemappedWorldPath) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360853)

Комментарий исходника

```
If World Package is instanced return a mapping that can be used to fixup SoftObjectPaths for this world 

returns true if world package is instanced and needs remapping.
```

<a id="sym-1299828"></a>

## UWorld::ConvertToPIEPackageName

Source/Runtime/Engine/Classes/Engine/World.h, строка 4441 · prototype

```
UE_API FString UWorld::ConvertToPIEPackageName(const FString & PackageName,int32 PIEInstanceID)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360854)

Комментарий исходника

```
Given a PackageName and a PIE Instance ID return the name of that Package when being run as a PIE world
```

<a id="sym-1299829"></a>

## UWorld::StripPIEPrefixFromPackageName

Source/Runtime/Engine/Classes/Engine/World.h, строка 4444 · prototype

```
UE_API FString UWorld::StripPIEPrefixFromPackageName(const FString & PackageName,const FString & Prefix)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360855)

Комментарий исходника

```
Given a PackageName and a prefix type, get back to the original package name (i.e. the saved map name)
```

<a id="sym-1299830"></a>

## UWorld::BuildPIEPackagePrefix

Source/Runtime/Engine/Classes/Engine/World.h, строка 4447 · prototype

```
UE_API FString UWorld::BuildPIEPackagePrefix(int32 PIEInstanceID)
```

Комментарий исходника

```
Return the prefix for PIE packages given a PIE Instance ID
```

<a id="sym-1299831"></a>

## UWorld::GetDuplicatedWorldForPIE

Source/Runtime/Engine/Classes/Engine/World.h, строка 4450 · prototype

```
UE_API UWorld * UWorld::GetDuplicatedWorldForPIE(UWorld * InWorld,UPackage * InPIEackage,int32 PIEInstanceID)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360858)

Комментарий исходника

```
Duplicate the editor world to create the PIE world.
```

<a id="sym-1299832"></a>

## UWorld::DuplicateWorldForPIE

Source/Runtime/Engine/Classes/Engine/World.h, строка 4453 · prototype

```
UE_API UWorld * UWorld::DuplicateWorldForPIE(const FString & PackageName,UWorld * OwningWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360859)

Комментарий исходника

```
Given a loaded editor UWorld, duplicate it for play in editor purposes with OwningWorld as the world with the persistent level.
```

<a id="sym-1299833"></a>

## UWorld::RemovePIEPrefix

Source/Runtime/Engine/Classes/Engine/World.h, строка 4456 · prototype

```
UE_API FString UWorld::RemovePIEPrefix(const FString & Source,int32 * OutPIEInstanceID=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361065)

Комментарий исходника

```
Given a string, return that string with any PIE prefix removed. Optionally returns the PIE Instance ID.
```

<a id="sym-1299834"></a>

## UWorld::FindWorldInPackage

Source/Runtime/Engine/Classes/Engine/World.h, строка 4459 · prototype

```
UE_API UWorld * UWorld::FindWorldInPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361066)

Комментарий исходника

```
Given a package, locate the UWorld contained within if one exists
```

<a id="sym-1299835"></a>

## UWorld::IsWorldOrWorldExternalPackage

Source/Runtime/Engine/Classes/Engine/World.h, строка 4462 · prototype

```
UE_API bool UWorld::IsWorldOrWorldExternalPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361068)

Комментарий исходника

```
Given a package, return if package contains a UWorld or an external world object
```

<a id="sym-1299836"></a>

## UWorld::FollowWorldRedirectorInPackage

Source/Runtime/Engine/Classes/Engine/World.h, строка 4465 · prototype

```
UE_API UWorld * UWorld::FollowWorldRedirectorInPackage(UPackage * Package,UObjectRedirector ** OptionalOutRedirector=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361070)

Комментарий исходника

```
If the specified package contains a redirector to a UWorld, that UWorld is returned. Otherwise, nullptr is returned.
```

<a id="sym-1299837"></a>

## UWorld::GetPSCPool

Source/Runtime/Engine/Classes/Engine/World.h, строка 4467 · function

```
FWorldPSCPool & UWorld::GetPSCPool()
```

Границы Ctags · строки 4467–4467

```
4467 Возвращает PSCPool
```

<a id="sym-1299838"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4488 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FWorldInitializationEvent,UWorld *,const UWorld::InitializationValues)
```

Явное объявление · строки 4488–4488

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldInitializationEvent,UWorld *,const UWorld::InitializationValues). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299839"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4489 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FWorldCleanupEvent,UWorld *,bool,bool)
```

Явное объявление · строки 4489–4489

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldCleanupEvent,UWorld *,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299840"></a>

## FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4490 · prototype

```
FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FWorldEvent,UWorld *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1299841"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4501 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FWorldPostDuplicateEvent,UWorld *,bool,FReplacementMap &,TArray<UObject * > &)
```

Явное объявление · строки 4501–4501

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPostDuplicateEvent,UWorld *,bool,FReplacementMap &,TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1299842"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4504 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_FiveParams(FWorldPreRenameEvent,UWorld *,const TCHAR *,UObject *,ERenameFlags,bool &)
```

Явное объявление · строки 4504–4504

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPreRenameEvent,UWorld *,const TCHAR *,UObject *,ERenameFlags,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1299843"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4505 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FWorldPostRenameEvent,UWorld *)
```

Явное объявление · строки 4505–4505

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldPostRenameEvent,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299844"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4506 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FWorldCurrentLevelChangedEvent,ULevel *,ULevel *,UWorld *)
```

Явное объявление · строки 4506–4506

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldCurrentLevelChangedEvent,ULevel *,ULevel *,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299845"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4510 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLevelChanged,ULevel *,UWorld *)
```

Явное объявление · строки 4510–4510

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelChanged,ULevel *,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299846"></a>

## FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4513 · prototype

```
FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FWorldGetAssetTagsWithContext,const UWorld *,FAssetRegistryTagsContext)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
delegate for generating world asset registry tags so project/game scope can add additional tags for filtering levels in their UI, etc
```

<a id="sym-1299847"></a>

## FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4514 · prototype

```
FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FWorldGetAssetTags,const UWorld *,TArray<UObject::FAssetRegistryTag> &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1299848"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4516 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWorldTickStart,UWorld *,ELevelTick,float)
```

Явное объявление · строки 4516–4516

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldTickStart,UWorld *,ELevelTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299849"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4519 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWorldTickEnd,UWorld *,ELevelTick,float)
```

Явное объявление · строки 4519–4519

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldTickEnd,UWorld *,ELevelTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299850"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4523 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWorldPreActorTick,UWorld *,ELevelTick,float)
```

Явное объявление · строки 4523–4523

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPreActorTick,UWorld *,ELevelTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299851"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4526 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWorldPostActorTick,UWorld *,ELevelTick,float)
```

Явное объявление · строки 4526–4526

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPostActorTick,UWorld *,ELevelTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299852"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4529 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldPreSendAllEndOfFrameUpdates,UWorld *)
```

Явное объявление · строки 4529–4529

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPreSendAllEndOfFrameUpdates,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299853"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4551 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldPIEStarted,UGameInstance *)
```

Явное объявление · строки 4551–4551

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPIEStarted,UGameInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299854"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4555 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldPIEReady,UGameInstance *)
```

Явное объявление · строки 4555–4555

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPIEReady,UGameInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299855"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4559 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldPIEMapCreated,UGameInstance *)
```

Явное объявление · строки 4559–4559

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPIEMapCreated,UGameInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299856"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4563 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldPIEMapReady,UGameInstance *)
```

Явное объявление · строки 4563–4563

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPIEMapReady,UGameInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299857"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4567 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldPIEEnded,UGameInstance *)
```

Явное объявление · строки 4567–4567

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPIEEnded,UGameInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299858"></a>

## FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4571 · prototype

```
FWorldDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FWorldCollectSaveReferencesEvent,UWorld *,FArchive &)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Callback to add references when Serialize is called during SavePackage
```

<a id="sym-1299859"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4603 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FLevelComponentsEvent,UWorld *,ULevel *)
```

Явное объявление · строки 4603–4603

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelComponentsEvent,UWorld *,ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299860"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4612 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FLevelOffsetEvent,ULevel *,UWorld *,const FVector &,bool)
```

Явное объявление · строки 4612–4612

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelOffsetEvent,ULevel *,UWorld *,const FVector &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1299861"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4616 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FLevelTransformEvent,ULevel *,const FTransform &)
```

Явное объявление · строки 4616–4616

```
Объявляет многоадресный делегат. Аргументы объявления — (FLevelTransformEvent,ULevel *,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299862"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4624 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FRefreshLevelScriptActionsEvent,UWorld *)
```

Явное объявление · строки 4624–4624

```
Объявляет многоадресный делегат. Аргументы объявления — (FRefreshLevelScriptActionsEvent,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299863"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4636 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSeamlessTravelStart,UWorld *,const FString &)
```

Явное объявление · строки 4636–4636

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSeamlessTravelStart,UWorld *,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299864"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4639 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSeamlessTravelTransition,UWorld *)
```

Явное объявление · строки 4639–4639

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSeamlessTravelTransition,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299865"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4642 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNetDriverCreated,UWorld *,UNetDriver *)
```

Явное объявление · строки 4642–4642

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetDriverCreated,UWorld *,UNetDriver *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299866"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4645 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCopyWorldData,UWorld *,UWorld *)
```

Явное объявление · строки 4645–4645

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCopyWorldData,UWorld *,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1299867"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/World.h, строка 4648 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FGameInstanceEvent,UGameInstance *)
```

Явное объявление · строки 4648–4648

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameInstanceEvent,UGameInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299868"></a>

## FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/World.h, строка 4651 · prototype

```
FWorldDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FGameInstanceWorldChangedEvent,UGameInstance *,UWorld *,UWorld *)
```

Явное объявление · строки 4651–4651

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameInstanceWorldChangedEvent,UGameInstance *,UWorld *,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1299869"></a>

## FWorldDelegates::FWorldDelegates

Source/Runtime/Engine/Classes/Engine/World.h, строка 4655 · function

```
FWorldDelegates::FWorldDelegates()
```

AST · строки 4655–4655

```
4655 Пустое тело функции.
```

<a id="sym-1299870"></a>

## FWorldNotifyStreamingLevelLoading::Started

Source/Runtime/Engine/Classes/Engine/World.h, строка 4662 · function

```
void FWorldNotifyStreamingLevelLoading::Started(UWorld * World)
```

AST · строки 4662–4665

```
4664 Операция — ++World->NumStreamingLevelsBeingLoaded
```

<a id="sym-1299871"></a>

## FWorldNotifyStreamingLevelLoading::Finished

Source/Runtime/Engine/Classes/Engine/World.h, строка 4667 · function

```
void FWorldNotifyStreamingLevelLoading::Finished(UWorld * World)
```

AST · строки 4667–4673

```
4669 Если (ensure(World->NumStreamingLevelsBeingLoaded > 0))
4671   Операция — --World->NumStreamingLevelsBeingLoaded
```

<a id="sym-1299872"></a>

## UWorld::GetTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 4681 · function

```
double UWorld::GetTimeSeconds() const
```

AST · строки 4681–4684

```
4683 Возвращает TimeSeconds
```

<a id="sym-1299873"></a>

## UWorld::GetUnpausedTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 4686 · function

```
double UWorld::GetUnpausedTimeSeconds() const
```

AST · строки 4686–4689

```
4688 Возвращает UnpausedTimeSeconds
```

<a id="sym-1299874"></a>

## UWorld::GetRealTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 4691 · function

```
double UWorld::GetRealTimeSeconds() const
```

AST · строки 4691–4695

```
4693 Вызывает checkSlow(!IsInActualRenderingThread())
4694 Возвращает RealTimeSeconds
```

<a id="sym-1299875"></a>

## UWorld::GetAudioTimeSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 4697 · function

```
double UWorld::GetAudioTimeSeconds() const
```

AST · строки 4697–4700

```
4699 Возвращает AudioTimeSeconds
```

<a id="sym-1299876"></a>

## UWorld::GetDeltaSeconds

Source/Runtime/Engine/Classes/Engine/World.h, строка 4702 · function

```
float UWorld::GetDeltaSeconds() const
```

AST · строки 4702–4705

```
4704 Возвращает DeltaTimeSeconds
```

<a id="sym-1299877"></a>

## UWorld::GetTime

Source/Runtime/Engine/Classes/Engine/World.h, строка 4707 · function

```
FGameTime UWorld::GetTime() const
```

Возвращает результат FGameTime::CreateDilated с аргументами  RealTimeSeconds, DeltaRealTimeSeconds, TimeSeconds, DeltaTimeSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4707–4712

```
4709 Возвращает FGameTime::CreateDilated( RealTimeSeconds, DeltaRealTimeSeconds, TimeSeconds, DeltaTimeSeconds)
```

<a id="sym-1299878"></a>

## UWorld::TimeSince

Source/Runtime/Engine/Classes/Engine/World.h, строка 4714 · function

```
double UWorld::TimeSince(double Time) const
```

AST · строки 4714–4717

```
4716 Возвращает GetTimeSeconds() - Time
```

<a id="sym-1299879"></a>

## UWorld::GetNonDefaultPhysicsVolumeIterator

Source/Runtime/Engine/Classes/Engine/World.h, строка 4719 · function

```
FConstPhysicsVolumeIterator UWorld::GetNonDefaultPhysicsVolumeIterator() const
```

AST · строки 4719–4723

```
4721 Объявляет — auto Result = NonDefaultPhysicsVolumeList.CreateConstIterator();
4722 Возвращает (const FConstPhysicsVolumeIterator&)Result
```

<a id="sym-1299880"></a>

## UWorld::GetNonDefaultPhysicsVolumeCount

Source/Runtime/Engine/Classes/Engine/World.h, строка 4725 · function

```
int32 UWorld::GetNonDefaultPhysicsVolumeCount() const
```

Возвращает результат NonDefaultPhysicsVolumeList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4725–4728

```
4727 Возвращает NonDefaultPhysicsVolumeList.Num()
```

<a id="sym-1299881"></a>

## UWorld::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Engine/World.h, строка 4730 · function

```
bool UWorld::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FRotator & Rot,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 4730–4734

```
4733 Возвращает ComponentOverlapMulti(OutOverlaps, PrimComp, Pos, Rot.Quaternion(), Params, ObjectQueryParams)
```

<a id="sym-1299882"></a>

## UWorld::ComponentOverlapMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 4736 · function

```
bool UWorld::ComponentOverlapMultiByChannel(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FRotator & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 4736–4740

```
4739 Возвращает ComponentOverlapMultiByChannel(OutOverlaps, PrimComp, Pos, Rot.Quaternion(), TraceChannel, Params, ObjectQueryParams)
```

<a id="sym-1299883"></a>

## UWorld::ComponentSweepMulti

Source/Runtime/Engine/Classes/Engine/World.h, строка 4742 · function

```
bool UWorld::ComponentSweepMulti(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FRotator & Rot,const FComponentQueryParams & Params) const
```

AST · строки 4742–4746

```
4745 Возвращает ComponentSweepMulti(OutHits, PrimComp, Start, End, Rot.Quaternion(), Params)
```

<a id="sym-1299884"></a>

## UWorld::ComponentSweepMultiByChannel

Source/Runtime/Engine/Classes/Engine/World.h, строка 4748 · function

```
bool UWorld::ComponentSweepMultiByChannel(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FRotator & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params) const
```

AST · строки 4748–4752

```
4751 Возвращает ComponentSweepMultiByChannel(OutHits, PrimComp, Start, End, Rot.Quaternion(), TraceChannel, Params)
```

<a id="sym-1299885"></a>

## UWorld::GetNetMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4754 · function

```
ENetMode UWorld::GetNetMode() const
```

AST · строки 4754–4763

```
4757 Если (IsRunningDedicatedServer())
4759   Возвращает NM_DedicatedServer
4762 Возвращает InternalGetNetMode()
```

<a id="sym-1299886"></a>

## UWorld::IsNetMode

Source/Runtime/Engine/Classes/Engine/World.h, строка 4765 · function

```
bool UWorld::IsNetMode(ENetMode Mode) const
```

AST · строки 4765–4781

```
4767 Ветка препроцессора — #if UE_EDITOR
4769   Возвращает GetNetMode() == Mode
4770   Ветка препроцессора — #else
4772     Если (Mode == NM_DedicatedServer)
4774       Возвращает IsRunningDedicatedServer()
4776     Иначе
4778       Возвращает !IsRunningDedicatedServer() && (InternalGetNetMode() == Mode)
```

<a id="sym-1299887"></a>

## ToString

Source/Runtime/Engine/Classes/Engine/World.h, строка 4783 · prototype

```
FString ToString(ENetMode NetMode)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361155)

<a id="sym-1299888"></a>

## FWorldCompositionTile::FWorldCompositionTile

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 18 · function

```
FWorldCompositionTile::FWorldCompositionTile()
```

AST · строки 18–21

```
19 Инициализирует — : StreamingLevelStateChangeTime(0.0)
20 Пустое тело функции.
```

<a id="sym-1299889"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FWorldCompositionTile & D)
```

Границы Ctags · строки 32–36

```
34 Операция — Ar << D.PackageName << D.Info << D.LODPackageNames
35 Возвращает Ar
```

<a id="sym-1299890"></a>

## FWorldCompositionTile::FPackageNameMatcher::FPackageNameMatcher

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 41 · function

```
FWorldCompositionTile::FPackageNameMatcher::FPackageNameMatcher(const FName & InPackageName)
```

AST · строки 41–44

```
42 Инициализирует — : PackageName( InPackageName )
43 Пустое тело функции.
```

<a id="sym-1299891"></a>

## FWorldCompositionTile::FPackageNameMatcher::Matches

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 46 · function

```
bool FWorldCompositionTile::FPackageNameMatcher::Matches(const FWorldCompositionTile & Candidate) const
```

Результат определяет оператор == для левого операнда Candidate.PackageName и правого операнда PackageName.

AST · строки 46–49

```
48 Возвращает Candidate.PackageName == PackageName
```

<a id="sym-1299892"></a>

## UWorldComposition::UpdateStreamingState

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 79 · prototype

```
void UWorldComposition::UpdateStreamingState()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361187)

Комментарий исходника

```
Adds or removes level streaming objects to world based on distance settings from players current view
```

<a id="sym-1299893"></a>

## UWorldComposition::UpdateStreamingState

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 82 · prototype

```
void UWorldComposition::UpdateStreamingState(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361184)

Комментарий исходника

```
Adds or removes level streaming objects to world based on distance settings from current view point
```

<a id="sym-1299894"></a>

## UWorldComposition::UpdateStreamingState

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 83 · prototype

```
void UWorldComposition::UpdateStreamingState(const FVector * InLocation,int32 Num)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361185)

<a id="sym-1299895"></a>

## UWorldComposition::UpdateStreamingStateCinematic

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 84 · prototype

```
void UWorldComposition::UpdateStreamingStateCinematic(const FVector * InLocation,int32 Num)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361186)

<a id="sym-1299896"></a>

## UWorldComposition::UpdateEditorStreamingState

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 90 · prototype

```
bool UWorldComposition::UpdateEditorStreamingState(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361189)

Комментарий исходника

```
Simulates streaming in editor world, only visibility, no loading/unloading, no LOD sub-levels 
 @returns Whether streaming levels state was updated by this call
```

<a id="sym-1299897"></a>

## UWorldComposition::GetDistanceDependentLayers

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 92 · prototype

```
TArray<FWorldTileLayer> UWorldComposition::GetDistanceDependentLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361188)

<a id="sym-1299898"></a>

## UWorldComposition::EvaluateWorldOriginLocation

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 99 · prototype

```
void UWorldComposition::EvaluateWorldOriginLocation(const FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361190)

Комментарий исходника

```
Evaluates current world origin location against provided view location
Issues request for world origin rebasing in case location is far enough from current origin
```

<a id="sym-1299899"></a>

## UWorldComposition::GetDistanceVisibleLevels

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 102 · prototype

```
void UWorldComposition::GetDistanceVisibleLevels(const FVector & InLocation,TArray<FDistanceVisibleLevel> & OutVisibleLevels,TArray<FDistanceVisibleLevel> & OutHiddenLevels) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361182)

Комментарий исходника

```
Returns currently visible and hidden levels based on distance based streaming
```

<a id="sym-1299900"></a>

## UWorldComposition::GetDistanceVisibleLevels

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 103 · prototype

```
void UWorldComposition::GetDistanceVisibleLevels(const FVector * InLocations,int32 Num,TArray<FDistanceVisibleLevel> & OutVisibleLevels,TArray<FDistanceVisibleLevel> & OutHiddenLevels) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361183)

<a id="sym-1299901"></a>

## UWorldComposition::IsDistanceDependentLevel

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 106 · prototype

```
bool UWorldComposition::IsDistanceDependentLevel(FName PackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361192)

Комментарий исходника

```
@returns Whether specified streaming level is distance dependent
```

<a id="sym-1299902"></a>

## UWorldComposition::GetWorldRoot

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 109 · prototype

```
FString UWorldComposition::GetWorldRoot() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361162)

Комментарий исходника

```
@returns Currently opened world composition root folder (long PackageName)
```

<a id="sym-1299903"></a>

## UWorldComposition::GetWorld

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 112 · prototype

```
UWorld * UWorldComposition::GetWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361163)

Комментарий исходника

```
@returns Currently managed world obejct
```

<a id="sym-1299904"></a>

## UWorldComposition::OnLevelPostLoad

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 115 · prototype

```
void UWorldComposition::OnLevelPostLoad(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361196)

Комментарий исходника

```
Handles level OnPostLoad event
```

<a id="sym-1299905"></a>

## UWorldComposition::OnLevelPreSave

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 118 · prototype

```
void UWorldComposition::OnLevelPreSave(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361197)

Комментарий исходника

```
Handles level just before it going to be saved to disk
```

<a id="sym-1299906"></a>

## UWorldComposition::OnLevelPostSave

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 121 · prototype

```
void UWorldComposition::OnLevelPostSave(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361198)

Комментарий исходника

```
Handles level just after it was saved to disk
```

<a id="sym-1299907"></a>

## UWorldComposition::OnLevelAddedToWorld

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 124 · prototype

```
void UWorldComposition::OnLevelAddedToWorld(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361194)

Комментарий исходника

```
Handles level is being added to world
```

<a id="sym-1299908"></a>

## UWorldComposition::OnLevelRemovedFromWorld

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 127 · prototype

```
void UWorldComposition::OnLevelRemovedFromWorld(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361195)

Комментарий исходника

```
Handles level is being removed from the world
```

<a id="sym-1299909"></a>

## UWorldComposition::GetLevelOffset

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 130 · prototype

```
FIntVector UWorldComposition::GetLevelOffset(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361199)

Комментарий исходника

```
@returns Level offset from current origin, with respect to parent levels
```

<a id="sym-1299910"></a>

## UWorldComposition::GetLevelBounds

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 133 · prototype

```
FBox UWorldComposition::GetLevelBounds(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361200)

Комментарий исходника

```
@returns Level bounding box in current shifted space
```

<a id="sym-1299911"></a>

## UWorldComposition::Rescan

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 136 · prototype

```
void UWorldComposition::Rescan(bool bForce=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361167)

Комментарий исходника

```
Scans world root folder for relevant packages and initializes world composition structures
```

<a id="sym-1299912"></a>

## UWorldComposition::ReinitializeForPIE

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 139 · prototype

```
void UWorldComposition::ReinitializeForPIE()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361168)

<a id="sym-1299913"></a>

## UWorldComposition::DoesTileExists

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 142 · prototype

```
bool UWorldComposition::DoesTileExists(const FName & TilePackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361169)

Комментарий исходника

```
@returns Whether specified tile package name is managed by world composition
```

<a id="sym-1299914"></a>

## UWorldComposition::GetTilesList

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 145 · prototype

```
FTilesList & UWorldComposition::GetTilesList()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361175)

Комментарий исходника

```
@returns Tiles list in a world composition
```

<a id="sym-1299915"></a>

## UWorldComposition::GetTileInfo

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 149 · prototype

```
FWorldTileInfo UWorldComposition::GetTileInfo(const FName & InPackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361176)

Комментарий исходника

```
@returns FWorldTileInfo associated with specified package
```

<a id="sym-1299916"></a>

## UWorldComposition::OnTileInfoUpdated

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 152 · prototype

```
void UWorldComposition::OnTileInfoUpdated(const FName & InPackageName,const FWorldTileInfo & InInfo)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361177)

Комментарий исходника

```
Notification from World browser about changes in tile info structure
```

<a id="sym-1299917"></a>

## UWorldComposition::RestoreDirtyTilesInfo

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 155 · prototype

```
void UWorldComposition::RestoreDirtyTilesInfo(const FTilesList & TilesPrevState)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361178)

Комментарий исходника

```
Restores dirty tiles information after world composition being rescanned
```

<a id="sym-1299918"></a>

## UWorldComposition::CollectTilesToCook

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 158 · prototype

```
void UWorldComposition::CollectTilesToCook(TArray<FString> & PackageNames)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361180)

Комментарий исходника

```
Collect tiles package names to cook
```

<a id="sym-1299919"></a>

## UWorldComposition::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 161 · prototype

```
UWorldComposition::DECLARE_DELEGATE_RetVal_TwoParams(bool,FEnableWorldCompositionEvent,UWorld *,bool)
```

Явное объявление · строки 161–161

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FEnableWorldCompositionEvent,UWorld *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1299920"></a>

## UWorldComposition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 165 · prototype

```
UWorldComposition::DECLARE_MULTICAST_DELEGATE_OneParam(FWorldCompositionChangedEvent,UWorld *)
```

Явное объявление · строки 165–165

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldCompositionChangedEvent,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1299921"></a>

## UWorldComposition::Serialize

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 172 · prototype

```
void UWorldComposition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361158)

Комментарий исходника

```
UObject interface
```

<a id="sym-1299922"></a>

## UWorldComposition::PostDuplicate

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 173 · prototype

```
void UWorldComposition::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361159)

<a id="sym-1299923"></a>

## UWorldComposition::PostLoad

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 174 · prototype

```
void UWorldComposition::PostLoad()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361160)

<a id="sym-1299924"></a>

## UWorldComposition::PopulateStreamingLevels

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 178 · prototype

```
void UWorldComposition::PopulateStreamingLevels()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361181)

Комментарий исходника

```
Populate streaming level objects using tiles information
```

<a id="sym-1299925"></a>

## UWorldComposition::CaclulateTilesAbsolutePositions

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 181 · prototype

```
void UWorldComposition::CaclulateTilesAbsolutePositions()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361171)

Комментарий исходника

```
Calculates tiles absolute positions based on relative positions
```

<a id="sym-1299926"></a>

## UWorldComposition::Reset

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 184 · prototype

```
void UWorldComposition::Reset()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361172)

Комментарий исходника

```
Resets world composition structures
```

<a id="sym-1299927"></a>

## UWorldComposition::CreateStreamingLevel

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 187 · prototype

```
ULevelStreaming * UWorldComposition::CreateStreamingLevel(const FWorldCompositionTile & Info) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361170)

Комментарий исходника

```
@returns  Streaming level object for corresponding FWorldCompositionTile
```

<a id="sym-1299928"></a>

## UWorldComposition::FixupForPIE

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 190 · prototype

```
void UWorldComposition::FixupForPIE(int32 PIEInstanceID)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361161)

Комментарий исходника

```
Fixups internal structures for PIE mode
```

<a id="sym-1299929"></a>

## UWorldComposition::FindTileIndexByName

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 196 · prototype

```
int32 UWorldComposition::FindTileIndexByName(const FName & InPackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361173)

Комментарий исходника

```
Finds tile by package name 
@return Pointer to a found tile
```

<a id="sym-1299930"></a>

## UWorldComposition::FindTileByName

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 197 · prototype

```
FWorldCompositionTile * UWorldComposition::FindTileByName(const FName & InPackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361174)

<a id="sym-1299931"></a>

## UWorldComposition::IsDistanceDependentLevel

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 200 · prototype

```
bool UWorldComposition::IsDistanceDependentLevel(int32 TileIdx) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361191)

Комментарий исходника

```
@returns Whether specified streaming level is distance dependent
```

<a id="sym-1299932"></a>

## UWorldComposition::CommitTileStreamingState

Source/Runtime/Engine/Classes/Engine/WorldComposition.h, строка 203 · prototype

```
bool UWorldComposition::CommitTileStreamingState(UWorld * PersistentWorld,int32 TileIdx,bool bShouldBeLoaded,bool bShouldBeVisible,bool bShouldBlock,int32 LODIdx)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361193)

Комментарий исходника

```
Attempts to set new streaming state for a particular tile, could be rejected if state change on 'cooldown'
```

<a id="sym-1299933"></a>

## FWorldInitializationValues::FWorldInitializationValues

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 10 · function

```
FWorldInitializationValues::FWorldInitializationValues()
```

AST · строки 10–26

```
11 Инициализирует — : bInitializeScenes(true) , bAllowAudioPlayback(true) , bRequiresHitProxies(true) , bCreatePhysicsScene(true) , bCreateNavigation(true) , bCreateAISystem(true) , bShouldSimulatePhysics(true) , bEnableTraceCollision(false) , bForceUseMovementComponentInNonGameWorld(false) , bTransactional(true) , bCreateFXSystem(true) , bCreateWorldPartition(false) , bEnableWorldPartitionStreaming(true) , bAllowLumenPrimitiveTrackingInPreviewWorld(false)
25 Пустое тело функции.
```

<a id="sym-1299934"></a>

## FWorldInitializationValues::InitializeScenes

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 73 · function

```
FWorldInitializationValues & FWorldInitializationValues::InitializeScenes(const bool bInitialize)
```

Границы Ctags · строки 73–73

```
73 Записывает в bInitializeScenes значение bInitialize
73 Возвращает *this
```

<a id="sym-1299935"></a>

## FWorldInitializationValues::AllowAudioPlayback

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 74 · function

```
FWorldInitializationValues & FWorldInitializationValues::AllowAudioPlayback(const bool bAllow)
```

Границы Ctags · строки 74–74

```
74 Записывает в bAllowAudioPlayback значение bAllow
74 Возвращает *this
```

<a id="sym-1299936"></a>

## FWorldInitializationValues::RequiresHitProxies

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 75 · function

```
FWorldInitializationValues & FWorldInitializationValues::RequiresHitProxies(const bool bRequires)
```

Границы Ctags · строки 75–75

```
75 Записывает в bRequiresHitProxies значение bRequires
75 Возвращает *this
```

<a id="sym-1299937"></a>

## FWorldInitializationValues::CreatePhysicsScene

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 76 · function

```
FWorldInitializationValues & FWorldInitializationValues::CreatePhysicsScene(const bool bCreate)
```

Границы Ctags · строки 76–76

```
76 Записывает в bCreatePhysicsScene значение bCreate
76 Возвращает *this
```

<a id="sym-1299938"></a>

## FWorldInitializationValues::CreateNavigation

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 77 · function

```
FWorldInitializationValues & FWorldInitializationValues::CreateNavigation(const bool bCreate)
```

Границы Ctags · строки 77–77

```
77 Записывает в bCreateNavigation значение bCreate
77 Возвращает *this
```

<a id="sym-1299939"></a>

## FWorldInitializationValues::CreateAISystem

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 78 · function

```
FWorldInitializationValues & FWorldInitializationValues::CreateAISystem(const bool bCreate)
```

Границы Ctags · строки 78–78

```
78 Записывает в bCreateAISystem значение bCreate
78 Возвращает *this
```

<a id="sym-1299940"></a>

## FWorldInitializationValues::ShouldSimulatePhysics

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 79 · function

```
FWorldInitializationValues & FWorldInitializationValues::ShouldSimulatePhysics(const bool bInShouldSimulatePhysics)
```

Границы Ctags · строки 79–79

```
79 Записывает в bShouldSimulatePhysics значение bInShouldSimulatePhysics
79 Возвращает *this
```

<a id="sym-1299941"></a>

## FWorldInitializationValues::EnableTraceCollision

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 80 · function

```
FWorldInitializationValues & FWorldInitializationValues::EnableTraceCollision(const bool bInEnableTraceCollision)
```

Границы Ctags · строки 80–80

```
80 Записывает в bEnableTraceCollision значение bInEnableTraceCollision
80 Возвращает *this
```

<a id="sym-1299942"></a>

## FWorldInitializationValues::ForceUseMovementComponentInNonGameWorld

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 81 · function

```
FWorldInitializationValues & FWorldInitializationValues::ForceUseMovementComponentInNonGameWorld(const bool bInForceUseMovementComponentInNonGameWorld)
```

Границы Ctags · строки 81–81

```
81 Записывает в bForceUseMovementComponentInNonGameWorld значение bInForceUseMovementComponentInNonGameWorld
81 Возвращает *this
```

<a id="sym-1299943"></a>

## FWorldInitializationValues::SetTransactional

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 82 · function

```
FWorldInitializationValues & FWorldInitializationValues::SetTransactional(const bool bInTransactional)
```

Границы Ctags · строки 82–82

```
82 Записывает в bTransactional значение bInTransactional
82 Возвращает *this
```

<a id="sym-1299944"></a>

## FWorldInitializationValues::CreateFXSystem

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 83 · function

```
FWorldInitializationValues & FWorldInitializationValues::CreateFXSystem(const bool bCreate)
```

Границы Ctags · строки 83–83

```
83 Записывает в bCreateFXSystem значение bCreate
83 Возвращает *this
```

<a id="sym-1299945"></a>

## FWorldInitializationValues::CreateWorldPartition

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 84 · function

```
FWorldInitializationValues & FWorldInitializationValues::CreateWorldPartition(const bool bCreate)
```

Границы Ctags · строки 84–84

```
84 Записывает в bCreateWorldPartition значение bCreate
84 Возвращает *this
```

<a id="sym-1299946"></a>

## FWorldInitializationValues::EnableWorldPartitionStreaming

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 85 · function

```
FWorldInitializationValues & FWorldInitializationValues::EnableWorldPartitionStreaming(const bool bEnableStreaming)
```

Границы Ctags · строки 85–85

```
85 Записывает в bEnableWorldPartitionStreaming значение bEnableStreaming
85 Возвращает *this
```

<a id="sym-1299947"></a>

## FWorldInitializationValues::AllowLumenPrimitiveTrackingInPreviewWorld

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 86 · function

```
FWorldInitializationValues & FWorldInitializationValues::AllowLumenPrimitiveTrackingInPreviewWorld(const bool bAllowLumenPrimitiveTracking)
```

Границы Ctags · строки 86–86

```
86 Записывает в bAllowLumenPrimitiveTrackingInPreviewWorld значение bAllowLumenPrimitiveTracking
86 Возвращает *this
```

<a id="sym-1299948"></a>

## FWorldInitializationValues::SetDefaultGameMode

Source/Runtime/Engine/Classes/Engine/WorldInitializationValues.h, строка 87 · function

```
FWorldInitializationValues & FWorldInitializationValues::SetDefaultGameMode(TSubclassOf<class AGameModeBase> GameMode)
```

Границы Ctags · строки 87–87

```
87 Записывает в DefaultGameMode значение GameMode
87 Возвращает *this
```

<a id="sym-1299949"></a>

## UExporter::Serialize

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 73 · prototype

```
void UExporter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359244)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1299950"></a>

## UExporter::SupportsObject

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 77 · prototype

```
bool UExporter::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359245)

Комментарий исходника

```
Returns whether this exporter supports the specific object
```

<a id="sym-1299951"></a>

## UExporter::ExportText

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 90 · function

```
bool UExporter::ExportText(const class FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

AST · строки 90–90

```
90 Возвращает ( false )
```

<a id="sym-1299952"></a>

## UExporter::ExportPackageObject

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 116 · function

```
void UExporter::ExportPackageObject(FExportPackageParams & ExpPackageParams)
```

Границы Ctags · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1299953"></a>

## UExporter::ExportPackageInners

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 119 · function

```
void UExporter::ExportPackageInners(FExportPackageParams & ExpPackageParams)
```

Границы Ctags · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1299954"></a>

## UExporter::ExportBinary

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 132 · function

```
bool UExporter::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

AST · строки 132–132

```
132 Возвращает ( false )
```

<a id="sym-1299955"></a>

## UExporter::GetFileCount

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 139 · function

```
int32 UExporter::GetFileCount(UObject * Object) const
```

AST · строки 139–139

```
139 Возвращает ( 1 )
```

<a id="sym-1299956"></a>

## UExporter::GetUniqueFilename

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 144 · function

```
FString UExporter::GetUniqueFilename(UObject * Object,const TCHAR * Filename,int32 FileIndex,int32 FileCount) const
```

AST · строки 144–148

```
146 Вызывает check( FileIndex == 0 && FileCount == 1 )
147 Возвращает FString( Filename )
```

<a id="sym-1299957"></a>

## UExporter::GetBatchMode

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 153 · prototype

```
bool UExporter::GetBatchMode() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359246)

Комментарий исходника

```
Return true if the exporter is in batch mode.
```

<a id="sym-1299958"></a>

## UExporter::SetBatchMode

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 158 · prototype

```
void UExporter::SetBatchMode(bool InBatchExportMode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359247)

Комментарий исходника

```
Set the exporter batch mode.
```

<a id="sym-1299959"></a>

## UExporter::GetCancelBatch

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 163 · prototype

```
bool UExporter::GetCancelBatch() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359248)

Комментарий исходника

```
Return true if the exporter batch was cancel.
```

<a id="sym-1299960"></a>

## UExporter::SetCancelBatch

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 168 · prototype

```
void UExporter::SetCancelBatch(bool InCancelBatch)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359249)

Комментарий исходника

```
Set the exporter batch cancel state.
```

<a id="sym-1299961"></a>

## UExporter::GetShowExportOption

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 173 · prototype

```
bool UExporter::GetShowExportOption() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359250)

Комментарий исходника

```
Return true if the exporter must show the export options.
```

<a id="sym-1299962"></a>

## UExporter::SetShowExportOption

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 178 · prototype

```
void UExporter::SetShowExportOption(bool InShowExportOption)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359251)

Комментарий исходника

```
Set if the exporter should show or hide the export options.
```

<a id="sym-1299963"></a>

## UExporter::FindExporter

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 186 · prototype

```
UExporter * UExporter::FindExporter(UObject * Object,const TCHAR * Filetype)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359252)

Комментарий исходника

```
Find an exporter for the object and filetype.

@param	Object - the object to export
@param	Filetype - type of file
```

<a id="sym-1299964"></a>

## UExporter::ExportToFile

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 201 · prototype

```
int32 UExporter::ExportToFile(UObject * Object,UExporter * Exporter,const TCHAR * Filename,bool InSelectedOnly,bool NoReplaceIdentical=false,bool Prompt=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359255)

Комментарий исходника

```
Export this object to a file.  Child classes do not override this, but they do provide an Export() function
to do the resource-specific export work.

@param	Object				the object to export
@param	InExporter			exporter to use for exporting this object.  If NULL, attempts to create a valid exporter.
@param	Filename			the name of the file to export this object to
@param	InSelectedOnly		@todo
@param	NoReplaceIdentical	false if we always want to overwrite any existing files, even if they're identical
@param	Prompt				true if the user should be prompted to checkout/overwrite the output file if it already exists and is read-only

@return	1 if the the object was successfully exported, 0 if a fatal error was encountered during export
```

<a id="sym-1299965"></a>

## UExporter::ExportToArchive

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 213 · prototype

```
bool UExporter::ExportToArchive(UObject * Object,UExporter * Exporter,FArchive & Ar,const TCHAR * FileType,int32 FileIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359253)

Комментарий исходника

```
Export object to an archive

@param Object - the object to export
@param Exporter - the exporter class
@param Ar - the archive to output the subobject definitions to
@param FileType - Type of file to export
@param FileIndex - Index of files being exported
@return - true if the the object was successfully exported
```

<a id="sym-1299966"></a>

## UExporter::ExportToOutputDevice

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 231 · prototype

```
bool UExporter::ExportToOutputDevice(const class FExportObjectInnerContext * Context,UObject * Object,UExporter * InExporter,FOutputDevice & Out,const TCHAR * FileType,int32 Indent,uint32 PortFlags=0,bool bInSelectedOnly=false,UObject * ExportRootScope=NULL)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359254)

Комментарий исходника

```
Export object to a device

@param Context - Context from which the set of 'inner' objects is extracted.  If NULL, an object iterator will be used.
@param Object - the object to export
@param InExporter - the exporter class
@param Out - output device
@param FileType - Type of file to export
@param FileIndex - Index of files being exported
@param Indent - Indent level
@param PortFlags - Flags controlling export behavior
@param bInSelectedOnly - true to export selected only
@param	ExportRootScope	The scope to create relative paths from, if the PPF_ExportsNotFullyQualified flag is passed in.  If NULL, the package containing the object will be used instead.
@return true if the export went successfully.
```

<a id="sym-1299967"></a>

## UExporter::RunAssetExportTask

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 255 · prototype

```
bool UExporter::RunAssetExportTask(class UAssetExportTask * Task)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359256)

Комментарий исходника

```
Export the given object to file.  Child classes do not override this, but they do provide an Export() function
to do the resource-specific export work.

@param	Task		The task to export.

@return	true if the the object was successfully exported
```

<a id="sym-1299968"></a>

## UExporter::ScriptRunAssetExportTask

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 265 · prototype

```
bool UExporter::ScriptRunAssetExportTask(class UAssetExportTask * Task)
```

Явное объявление · строки 265–265

```
265 Объявляет событие UExporter::ScriptRunAssetExportTask для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1299969"></a>

## UExporter::RunAssetExportTasks

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 276 · prototype

```
bool UExporter::RunAssetExportTasks(const TArray<UAssetExportTask * > & ExportTasks)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359258)

Комментарий исходника

```
Export the given objects to files.  Child classes do not override this, but they do provide an Export() function
to do the resource-specific export work.

@param	ExportTasks		The array of tasks to export.

@return	true if all tasks ran without error
```

<a id="sym-1299970"></a>

## UExporter::ExportObjectInner

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 286 · prototype

```
void UExporter::ExportObjectInner(const class FExportObjectInnerContext * Context,UObject * Object,FOutputDevice & Ar,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359266)

Комментарий исходника

```
Single entry point to export an object's subobjects, its components, and its properties

@param Context			Context from which the set of 'inner' objects is extracted.  If NULL, an object iterator will be used.
@param Object			The object to export 
@param Ar				OutputDevice to print to
@param PortFlags			Flags controlling export behavior
```

<a id="sym-1299971"></a>

## UExporter::IsObjectSelectedForExport

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 291 · prototype

```
bool UExporter::IsObjectSelectedForExport(const FExportObjectInnerContext * Context,const UObject * Object)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359265)

Комментарий исходника

```
Should the given object be considered selected by the current export?
```

<a id="sym-1299972"></a>

## UExporter::ExportComponentExtra

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 302 · function

```
void UExporter::ExportComponentExtra(const FExportObjectInnerContext * Context,const TArray<UActorComponent * > & Components,FOutputDevice & Ar,uint32 PortFlags)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1299973"></a>

## UExporter::EmitBeginObject

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 311 · prototype

```
void UExporter::EmitBeginObject(FOutputDevice & Ar,UObject * Obj,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359259)

Комментарий исходника

```
Emits the starting line for a subobject definition.

@param	Ar					the archive to output the text to
@param	Obj					the object to emit the subobject block for
@param	PortFlags			the flags that were passed into the call to ExportText
```

<a id="sym-1299974"></a>

## UExporter::EmitEndObject

Source/Runtime/Engine/Classes/Exporters/Exporter.h, строка 319 · prototype

```
void UExporter::EmitEndObject(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359260)

Комментарий исходника

```
Emits the ending line for a subobject definition.

@param	Ar					the archive to output the text to
@param	bIncludeBrackets	(debugging purposes only)
```

<a id="sym-1299975"></a>

## FActorLastRenderTime::SetLastRenderTime

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 141 · function

```
void FActorLastRenderTime::SetLastRenderTime(float InLastRenderTime)
```

AST с фрагментами · строки 141–146

```
143 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LastRenderTime.store(InLastRenderTime, std::memory_order_relaxed);
145 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1299976"></a>

## FActorLastRenderTime::GetLastRenderTime

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 148 · function

```
float FActorLastRenderTime::GetLastRenderTime() const
```

AST с фрагментами · строки 148–153

```
150 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LastRenderTime.load(std::memory_order_relaxed);
152 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1299977"></a>

## FActorLastRenderTime::HasAlwaysVisibleComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 158 · function

```
bool FActorLastRenderTime::HasAlwaysVisibleComponents() const
```

AST с фрагментами · строки 158–163

```
160 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NumAlwaysVisibleComponents.load(std::memory_order_relaxed) > 0;
162 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1299978"></a>

## FActorLastRenderTime::IncrementAlwaysVisibleComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 165 · function

```
void FActorLastRenderTime::IncrementAlwaysVisibleComponents()
```

AST с фрагментами · строки 165–170

```
167 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NumAlwaysVisibleComponents.fetch_add(1, std::memory_order_relaxed);
169 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1299979"></a>

## FActorLastRenderTime::DecrementAlwaysVisibleComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 173 · function

```
int32 FActorLastRenderTime::DecrementAlwaysVisibleComponents()
```

AST с фрагментами · строки 173–178

```
175 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NumAlwaysVisibleComponents.fetch_sub(1, std::memory_order_relaxed);
177 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1299980"></a>

## FActorLastRenderTime::Set

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 181 · prototype

```
void FActorLastRenderTime::Set(AActor * InActor,float LastRenderTime)
```

[Разбор связанной реализации](symbols-1301.md#sym-1300693)

<a id="sym-1299981"></a>

## FActorLastRenderTime::GetPtr

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 182 · prototype

```
FActorLastRenderTime * FActorLastRenderTime::GetPtr(AActor * InActor)
```

[Разбор связанной реализации](symbols-1301.md#sym-1300694)

<a id="sym-1299982"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 188 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogActor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1299983"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FiveParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 191 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FiveParams(FTakeAnyDamageSignature,AActor,OnTakeAnyDamage,AActor *,DamagedActor,float,Damage,const class UDamageType *,DamageType,class AController *,InstigatedBy,AActor *,DamageCauser)
```

[Одноимённые определения макроса](macros.md#macro-293)

Комментарий исходника

```
Delegate signatures
```

<a id="sym-1299984"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_NineParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 192 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_NineParams(FTakePointDamageSignature,AActor,OnTakePointDamage,AActor *,DamagedActor,float,Damage,class AController *,InstigatedBy,FVector,HitLocation,class UPrimitiveComponent *,FHitComponent,FName,BoneName,FVector,ShotFromDirection,const class UDamageType *,DamageType,AActor *,DamageCauser)
```

[Одноимённые определения макроса](macros.md#macro-295)

<a id="sym-1299985"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_SevenParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 193 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_SevenParams(FTakeRadialDamageSignature,AActor,OnTakeRadialDamage,AActor *,DamagedActor,float,Damage,const class UDamageType *,DamageType,FVector,Origin,const FHitResult &,HitInfo,class AController *,InstigatedBy,AActor *,DamageCauser)
```

[Одноимённые определения макроса](macros.md#macro-297)

<a id="sym-1299986"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 194 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorBeginOverlapSignature,AActor,OnActorBeginOverlap,AActor *,OverlappedActor,AActor *,OtherActor)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299987"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 195 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorEndOverlapSignature,AActor,OnActorEndOverlap,AActor *,OverlappedActor,AActor *,OtherActor)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299988"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 196 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams(FActorHitSignature,AActor,OnActorHit,AActor *,SelfActor,AActor *,OtherActor,FVector,NormalImpulse,const FHitResult &,Hit)
```

[Одноимённые определения макроса](macros.md#macro-294)

<a id="sym-1299989"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 198 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FActorBeginCursorOverSignature,AActor,OnBeginCursorOver,AActor *,TouchedActor)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1299990"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 199 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FActorEndCursorOverSignature,AActor,OnEndCursorOver,AActor *,TouchedActor)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1299991"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 200 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorOnClickedSignature,AActor,OnClicked,AActor *,TouchedActor,FKey,ButtonPressed)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299992"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 201 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorOnReleasedSignature,AActor,OnReleased,AActor *,TouchedActor,FKey,ButtonReleased)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299993"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 202 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorOnInputTouchBeginSignature,AActor,OnInputTouchBegin,ETouchIndex::Type,FingerIndex,AActor *,TouchedActor)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299994"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 203 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorOnInputTouchEndSignature,AActor,OnInputTouchEnd,ETouchIndex::Type,FingerIndex,AActor *,TouchedActor)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299995"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 204 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorBeginTouchOverSignature,AActor,OnInputTouchEnter,ETouchIndex::Type,FingerIndex,AActor *,TouchedActor)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299996"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 205 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorEndTouchOverSignature,AActor,OnInputTouchLeave,ETouchIndex::Type,FingerIndex,AActor *,TouchedActor)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299997"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 207 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FActorDestroyedSignature,AActor,OnDestroyed,AActor *,DestroyedActor)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1299998"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 208 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FActorEndPlaySignature,AActor,OnEndPlay,AActor *,Actor,EEndPlayReason::Type,EndPlayReason)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1299999"></a>

## DECLARE_DELEGATE_SixParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 210 · prototype

```
DECLARE_DELEGATE_SixParams(FMakeNoiseDelegate,AActor *,float,class APawn *,const FVector &,float,FName)
```

Явное объявление · строки 210–210

```
Объявляет одноадресный делегат. Аргументы объявления — (FMakeNoiseDelegate,AActor *,float,class APawn *,const FVector &,float,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:93  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-1300000"></a>

## DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 213 · prototype

```
DECLARE_EVENT_TwoParams(AActor,FActorOnPackagingModeChanged,AActor *,bool)
```

Явное объявление · строки 213–213

```
Объявляет событие. Аргументы объявления — (AActor,FActorOnPackagingModeChanged,AActor *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

