# Записи 1066001–1067000

[По модулям](README.md) · [Предыдущий том](symbols-1066.md) · [Следующий том](symbols-1068.md)

<a id="sym-1066001"></a>

## FMovieSceneToolsModule::RemoveForCookEventSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 122 · prototype

```
UE_API void FMovieSceneToolsModule::RemoveForCookEventSection(UMovieSceneEventSectionBase * Section)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063269)

<a id="sym-1066002"></a>

## FMovieSceneToolsModule::IsTrackClassAllowed

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 123 · prototype

```
UE_API bool FMovieSceneToolsModule::IsTrackClassAllowed(UClass * InClass)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063275)

<a id="sym-1066003"></a>

## FMovieSceneToolsModule::IsCustomBindingClassAllowed

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 124 · prototype

```
UE_API bool FMovieSceneToolsModule::IsCustomBindingClassAllowed(UClass * InClass)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063276)

<a id="sym-1066004"></a>

## FMovieSceneToolsModule::IsConditionClassAllowed

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 125 · prototype

```
UE_API bool FMovieSceneToolsModule::IsConditionClassAllowed(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063277)

<a id="sym-1066005"></a>

## FMovieSceneToolsModule::PostDuplicateEvent

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 126 · prototype

```
UE_API void FMovieSceneToolsModule::PostDuplicateEvent(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063270)

<a id="sym-1066006"></a>

## FMovieSceneToolsModule::FixupDynamicBindingsEvent

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 127 · prototype

```
UE_API void FMovieSceneToolsModule::FixupDynamicBindingsEvent(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063271)

<a id="sym-1066007"></a>

## FMovieSceneToolsModule::FixupPayloadParameterNameForDirectorBlueprintCondition

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 128 · prototype

```
UE_API void FMovieSceneToolsModule::FixupPayloadParameterNameForDirectorBlueprintCondition(UMovieScene * MovieScene,UK2Node * InNode,FName OldPinName,FName NewPinName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063281)

<a id="sym-1066008"></a>

## UMovieSceneToolsProjectSettings::UMovieSceneToolsProjectSettings

Source/Editor/MovieSceneTools/Public/MovieSceneToolsProjectSettings.h, строка 63 · prototype

```
UE_API UMovieSceneToolsProjectSettings::UMovieSceneToolsProjectSettings()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063314)

<a id="sym-1066009"></a>

## UMovieSceneUserThumbnailSettings::UMovieSceneUserThumbnailSettings

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 29 · prototype

```
UE_API UMovieSceneUserThumbnailSettings::UMovieSceneUserThumbnailSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063321)

<a id="sym-1066010"></a>

## UMovieSceneUserThumbnailSettings::DECLARE_EVENT

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 52 · function

```
UMovieSceneUserThumbnailSettings::DECLARE_EVENT(UMovieSceneUserThumbnailSettings,FOnForceRedraw)
```

Границы Ctags · строки 52–53

```
53 Возвращает OnForceRedrawEvent
```

<a id="sym-1066011"></a>

## UMovieSceneUserThumbnailSettings::BroadcastRedrawThumbnails

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 54 · function

```
void UMovieSceneUserThumbnailSettings::BroadcastRedrawThumbnails() const
```

Передаёт управление OnForceRedrawEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает OnForceRedrawEvent.Broadcast()
```

<a id="sym-1066012"></a>

## UMovieSceneUserThumbnailSettings::PostEditChangeProperty

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 56 · prototype

```
UE_API void UMovieSceneUserThumbnailSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063322)

<a id="sym-1066013"></a>

## UMovieSceneUserThumbnailSettings::AddReferencedObjects

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 58 · prototype

```
UE_API void UMovieSceneUserThumbnailSettings::AddReferencedObjects(UObject * InThis,FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063323)

<a id="sym-1066014"></a>

## UMovieSceneUserImportFBXSettings::UMovieSceneUserImportFBXSettings

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 68 · prototype

```
UE_API UMovieSceneUserImportFBXSettings::UMovieSceneUserImportFBXSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063324)

<a id="sym-1066015"></a>

## FControlToTransformMappings::FControlToTransformMappings

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 168 · function

```
FControlToTransformMappings::FControlToTransformMappings()
```

AST · строки 168–169

```
168 Инициализирует — : ControlChannel(FControlRigChannelEnum::Float), FBXChannel(FTransformChannelEnum::TranslateX), bNegate(false)
169 Пустое тело функции.
```

<a id="sym-1066016"></a>

## FControlFindReplaceString::FControlFindReplaceString

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 189 · function

```
FControlFindReplaceString::FControlFindReplaceString()
```

AST · строки 189–190

```
190 Пустое тело функции.
```

<a id="sym-1066017"></a>

## UMovieSceneUserImportFBXControlRigSettings::UMovieSceneUserImportFBXControlRigSettings

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 205 · prototype

```
UE_API UMovieSceneUserImportFBXControlRigSettings::UMovieSceneUserImportFBXControlRigSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063326)

<a id="sym-1066018"></a>

## UMovieSceneUserImportFBXControlRigSettings::LoadControlMappingsFromPreset

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 279 · prototype

```
UE_API void UMovieSceneUserImportFBXControlRigSettings::LoadControlMappingsFromPreset(bool bMetaHumanPreset)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063327)

Комментарий исходника

```
Load the default or metahuman preset into the current mappings
```

<a id="sym-1066019"></a>

## UMovieSceneUserExportFBXControlRigSettings::UMovieSceneUserExportFBXControlRigSettings

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 286 · prototype

```
UE_API UMovieSceneUserExportFBXControlRigSettings::UMovieSceneUserExportFBXControlRigSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063328)

<a id="sym-1066020"></a>

## UMovieSceneUserExportFBXControlRigSettings::LoadControlMappingsFromPreset

Source/Editor/MovieSceneTools/Public/MovieSceneToolsUserSettings.h, строка 320 · prototype

```
UE_API void UMovieSceneUserExportFBXControlRigSettings::LoadControlMappingsFromPreset(bool bMetaHumanPreset)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063329)

Комментарий исходника

```
Load the default or metahuman preset into the current mappings
```

<a id="sym-1066021"></a>

## FMovieSceneTranslatorContext::FMovieSceneTranslatorContext

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 27 · function

```
FMovieSceneTranslatorContext::FMovieSceneTranslatorContext()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1066022"></a>

## FMovieSceneTranslatorContext::~FMovieSceneTranslatorContext

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 29 · prototype

```
FMovieSceneTranslatorContext::~FMovieSceneTranslatorContext()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066023"></a>

## FMovieSceneTranslatorContext::Init

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 32 · prototype

```
UE_API void FMovieSceneTranslatorContext::Init()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063379)

Комментарий исходника

```
Initialize the context
```

<a id="sym-1066024"></a>

## FMovieSceneTranslatorContext::AddMessage

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 35 · prototype

```
UE_API void FMovieSceneTranslatorContext::AddMessage(EMessageSeverity::Type MessageSeverity,FText ErrorMessage)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063380)

Комментарий исходника

```
Add message.
```

<a id="sym-1066025"></a>

## FMovieSceneTranslatorContext::ClearMessages

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 38 · prototype

```
UE_API void FMovieSceneTranslatorContext::ClearMessages()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063381)

Комментарий исходника

```
Reset all messages.
```

<a id="sym-1066026"></a>

## FMovieSceneTranslatorContext::ContainsMessageType

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 41 · prototype

```
UE_API bool FMovieSceneTranslatorContext::ContainsMessageType(EMessageSeverity::Type InSeverity) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063382)

Комментарий исходника

```
Returns true if specified type of message
```

<a id="sym-1066027"></a>

## FMovieSceneTranslatorContext::GetMessages

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 44 · prototype

```
UE_API const TArray<TSharedRef<FTokenizedMessage>> & FMovieSceneTranslatorContext::GetMessages() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063383)

Комментарий исходника

```
Get error messages.
```

<a id="sym-1066028"></a>

## FMovieSceneExportData::FMovieSceneExportData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 146 · prototype

```
UE_API FMovieSceneExportData::FMovieSceneExportData(const UMovieScene * InMovieScene,FFrameRate InFrameRate,uint32 InResX,uint32 InResY,int32 InHandleFrames,FString InSaveFilename,TSharedPtr<FMovieSceneTranslatorContext> InContext,FString InMovieExtension)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063332)

Комментарий исходника

```
Constructor
```

<a id="sym-1066029"></a>

## FMovieSceneExportData::FMovieSceneExportData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 148 · prototype

```
UE_API FMovieSceneExportData::FMovieSceneExportData()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063333)

Комментарий исходника

```
Default constructor, necessary for shared ref - should not be used
```

<a id="sym-1066030"></a>

## FMovieSceneExportData::~FMovieSceneExportData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 150 · prototype

```
UE_API FMovieSceneExportData::~FMovieSceneExportData()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063334)

Комментарий исходника

```
Destructor
```

<a id="sym-1066031"></a>

## FMovieSceneExportData::GetFilename

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 153 · prototype

```
UE_API FString FMovieSceneExportData::GetFilename() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063347)

Комментарий исходника

```
Gets export filename
```

<a id="sym-1066032"></a>

## FMovieSceneExportData::GetFilenamePath

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 155 · prototype

```
UE_API FString FMovieSceneExportData::GetFilenamePath() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063348)

Комментарий исходника

```
Gets export filename with full path
```

<a id="sym-1066033"></a>

## FMovieSceneExportData::GetMovieExtension

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 157 · prototype

```
UE_API FString FMovieSceneExportData::GetMovieExtension() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063349)

Комментарий исходника

```
Gets the shot movie extension
```

<a id="sym-1066034"></a>

## FMovieSceneExportData::GetFrameRate

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 160 · prototype

```
UE_API FFrameRate FMovieSceneExportData::GetFrameRate() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063350)

Комментарий исходника

```
Gets export frame rate
```

<a id="sym-1066035"></a>

## FMovieSceneExportData::GetResX

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 162 · prototype

```
UE_API uint32 FMovieSceneExportData::GetResX() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063351)

Комментарий исходника

```
Gets x resolution
```

<a id="sym-1066036"></a>

## FMovieSceneExportData::GetResY

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 164 · prototype

```
UE_API uint32 FMovieSceneExportData::GetResY() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063352)

Комментарий исходника

```
Gets y resolution
```

<a id="sym-1066037"></a>

## FMovieSceneExportData::GetFrameRateIsNTSC

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 166 · prototype

```
UE_API bool FMovieSceneExportData::GetFrameRateIsNTSC() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063354)

Комментарий исходника

```
Returns true if frame rate is a non-integral frame rate
```

<a id="sym-1066038"></a>

## FMovieSceneExportData::GetNearestWholeFrameRate

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 168 · prototype

```
UE_API uint32 FMovieSceneExportData::GetNearestWholeFrameRate() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063353)

Комментарий исходника

```
Returns the nearest integral frame rate
```

<a id="sym-1066039"></a>

## FMovieSceneExportData::GetHandleFrames

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 171 · prototype

```
UE_API int32 FMovieSceneExportData::GetHandleFrames() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063355)

Комментарий исходника

```
Gets the frame handle
```

<a id="sym-1066040"></a>

## FMovieSceneExportData::GetDefaultAudioSampleRate

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 173 · prototype

```
UE_API int32 FMovieSceneExportData::GetDefaultAudioSampleRate() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063356)

Комментарий исходника

```
Gets default audio sample rate
```

<a id="sym-1066041"></a>

## FMovieSceneExportData::GetDefaultAudioDepth

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 175 · prototype

```
UE_API int32 FMovieSceneExportData::GetDefaultAudioDepth() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063357)

Комментарий исходника

```
Gets default audio depth
```

<a id="sym-1066042"></a>

## FMovieSceneExportData::IsExportDataValid

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 178 · prototype

```
UE_API bool FMovieSceneExportData::IsExportDataValid() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063335)

Комментарий исходника

```
True when the export data was successfully constructed.
```

<a id="sym-1066043"></a>

## FMovieSceneExportData::FindAudioSections

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 181 · prototype

```
UE_API bool FMovieSceneExportData::FindAudioSections(const FString & InSoundPathName,TArray<TSharedPtr<FMovieSceneExportAudioSectionData>> & OutFoundSections) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063346)

Комментарий исходника

```
Find audio sections
```

<a id="sym-1066044"></a>

## FMovieSceneExportData::ConstructData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 186 · prototype

```
UE_API bool FMovieSceneExportData::ConstructData(const UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063336)

Комментарий исходника

```
Entry point for creating the intermediate data to use when exporting.
```

<a id="sym-1066045"></a>

## FMovieSceneExportData::ConstructMovieSceneData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 188 · prototype

```
UE_API bool FMovieSceneExportData::ConstructMovieSceneData(const UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063337)

Комментарий исходника

```
Loads intermediate movie scene data from Sequencer.
```

<a id="sym-1066046"></a>

## FMovieSceneExportData::ConstructCinematicData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 190 · prototype

```
UE_API bool FMovieSceneExportData::ConstructCinematicData(const UMovieScene * InMovieScene,const UMovieSceneCinematicShotTrack * InCinematicTrack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063339)

Комментарий исходника

```
Loads intermediate cinematic data from Sequencer.
```

<a id="sym-1066047"></a>

## FMovieSceneExportData::ConstructCinematicTrackData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 192 · prototype

```
UE_API bool FMovieSceneExportData::ConstructCinematicTrackData(const UMovieScene * InMovieScene,TSharedPtr<FMovieSceneExportCinematicData> InCinematicData,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063340)

Комментарий исходника

```
Loads intermediate cinematic data from Sequencer.
```

<a id="sym-1066048"></a>

## FMovieSceneExportData::ConstructAudioData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 194 · prototype

```
UE_API bool FMovieSceneExportData::ConstructAudioData(const UMovieScene * InMovieScene,const UMovieSceneAudioTrack * InAudioTrack,TMap<int32,TSharedPtr<FMovieSceneExportAudioData>> & InAudioDataMap)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063341)

Комментарий исходника

```
Loads intermediate audio data from Sequencer.
```

<a id="sym-1066049"></a>

## FMovieSceneExportData::ConstructAudioData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 196 · prototype

```
UE_API bool FMovieSceneExportData::ConstructAudioData(const UMovieScene * InMovieScene,TSharedPtr<FMovieSceneExportAudioData> InAudioData,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063342)

Комментарий исходника

```
Loads intermediate audio data from Sequencer.
```

<a id="sym-1066050"></a>

## FMovieSceneExportData::ConstructCinematicSectionData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 198 · prototype

```
UE_API bool FMovieSceneExportData::ConstructCinematicSectionData(const UMovieScene * InMovieScene,TSharedPtr<FMovieSceneExportCinematicData> InCinematicData,const UMovieSceneCinematicShotSection * InCinematicSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063343)

Комментарий исходника

```
Loads intermediate cinematic section data from Sequencer.
```

<a id="sym-1066051"></a>

## FMovieSceneExportData::ConstructAudioSectionData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 200 · prototype

```
UE_API bool FMovieSceneExportData::ConstructAudioSectionData(const UMovieScene * InMovieScene,TSharedPtr<FMovieSceneExportAudioData> InAudioData,const UMovieSceneAudioSection * InAudioSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063344)

Комментарий исходника

```
Loads intermediate audio section data from Sequencer.
```

<a id="sym-1066052"></a>

## FMovieSceneExportData::ConstructSectionData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 202 · prototype

```
UE_API bool FMovieSceneExportData::ConstructSectionData(const UMovieScene * InMovieScene,TSharedPtr<FMovieSceneExportSectionData> InSectionData,const UMovieSceneSection * InSection,EMovieSceneTranslatorSectionType InSectionType,const FString & InSectionDisplayName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063345)

Комментарий исходника

```
Loads intermediate common section data from Sequencer.
```

<a id="sym-1066053"></a>

## FMovieSceneImportData::FMovieSceneImportData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 292 · prototype

```
FMovieSceneImportData::FMovieSceneImportData(UMovieScene * InMovieScene,TSharedPtr<FMovieSceneTranslatorContext> InContext)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063358)

Комментарий исходника

```
Constructor
```

<a id="sym-1066054"></a>

## FMovieSceneImportData::FMovieSceneImportData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 294 · prototype

```
FMovieSceneImportData::FMovieSceneImportData()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063359)

Комментарий исходника

```
Default constructor, necessary for shared ref - should not be used
```

<a id="sym-1066055"></a>

## FMovieSceneImportData::~FMovieSceneImportData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 296 · prototype

```
FMovieSceneImportData::~FMovieSceneImportData()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063360)

Комментарий исходника

```
Destructor
```

<a id="sym-1066056"></a>

## FMovieSceneImportData::IsImportDataValid

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 299 · prototype

```
bool FMovieSceneImportData::IsImportDataValid() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063361)

Комментарий исходника

```
True when the export data was successfully constructed.
```

<a id="sym-1066057"></a>

## FMovieSceneImportData::GetCinematicData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 302 · prototype

```
TSharedPtr<FMovieSceneImportCinematicData> FMovieSceneImportData::GetCinematicData(bool CreateTrackIfNull)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063369)

Комментарий исходника

```
Returns the cinematic data pointer or nullptr if one does not exist
```

<a id="sym-1066058"></a>

## FMovieSceneImportData::FindCinematicSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 304 · prototype

```
TSharedPtr<FMovieSceneImportCinematicSectionData> FMovieSceneImportData::FindCinematicSection(const FString & InSectionPathName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063362)

Комментарий исходника

```
Find cinematic section
```

<a id="sym-1066059"></a>

## FMovieSceneImportData::CreateCinematicSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 306 · prototype

```
TSharedPtr<FMovieSceneImportCinematicSectionData> FMovieSceneImportData::CreateCinematicSection(FString InName,int32 InRow,FFrameRate InFrameRate,FFrameNumber InStartFrame,FFrameNumber InEndFrame,FFrameNumber InStartOffsetFrame)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063363)

Комментарий исходника

```
Create cinematic section
```

<a id="sym-1066060"></a>

## FMovieSceneImportData::SetCinematicSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 308 · prototype

```
bool FMovieSceneImportData::SetCinematicSection(TSharedPtr<FMovieSceneImportCinematicSectionData> InSection,int32 InRow,FFrameRate InFrameRate,FFrameNumber InStartFrame,FFrameNumber InEndFrame,TOptional<FFrameNumber> InStartOffsetFrame)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063364)

Комментарий исходника

```
Set cinematic section
```

<a id="sym-1066061"></a>

## FMovieSceneImportData::GetAudioData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 311 · prototype

```
TSharedPtr<FMovieSceneImportAudioData> FMovieSceneImportData::GetAudioData()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063370)

Комментарий исходника

```
Returns the audio data pointer or nullptr if one does not exist
```

<a id="sym-1066062"></a>

## FMovieSceneImportData::FindAudioSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 313 · prototype

```
TSharedPtr<FMovieSceneImportAudioSectionData> FMovieSceneImportData::FindAudioSection(const FString & InSectionPathName,TSharedPtr<FMovieSceneImportAudioData> & OutAudioData)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063365)

Комментарий исходника

```
Find audio sections
```

<a id="sym-1066063"></a>

## FMovieSceneImportData::CreateAudioSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 315 · prototype

```
TSharedPtr<FMovieSceneImportAudioSectionData> FMovieSceneImportData::CreateAudioSection(FString InFilenameOrAssetPathName,bool bIsPathName,TSharedPtr<FMovieSceneImportAudioData> InAudioData,int32 InRow,FFrameRate InFrameRate,FFrameNumber InStartFrame,FFrameNumber InEndFrame,FFrameNumber InStartOffsetFrame)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063366)

Комментарий исходника

```
Create audio section
```

<a id="sym-1066064"></a>

## FMovieSceneImportData::SetAudioSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 317 · prototype

```
bool FMovieSceneImportData::SetAudioSection(TSharedPtr<FMovieSceneImportAudioSectionData> InSection,int32 InRow,FFrameRate InFrameRate,FFrameNumber InStartFrame,FFrameNumber InEndFrame,FFrameNumber InStartOffsetFrame)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063367)

Комментарий исходника

```
Set audio section
```

<a id="sym-1066065"></a>

## FMovieSceneImportData::MoveAudioSection

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 319 · prototype

```
bool FMovieSceneImportData::MoveAudioSection(TSharedPtr<FMovieSceneImportAudioSectionData> InAudioSectionData,TSharedPtr<FMovieSceneImportAudioData> InFromAudioData,TSharedPtr<FMovieSceneImportAudioData> InToAudioData,int32 InToRowIndex)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063368)

Комментарий исходника

```
Move audio section
```

<a id="sym-1066066"></a>

## FMovieSceneImportData::ConstructMovieSceneData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 324 · prototype

```
TSharedPtr<FMovieSceneImportMovieSceneData> FMovieSceneImportData::ConstructMovieSceneData(UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063371)

Комментарий исходника

```
Entry point for setting up intermediate data for use when importing.
```

<a id="sym-1066067"></a>

## FMovieSceneImportData::ConstructCinematicData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 326 · prototype

```
TSharedPtr<FMovieSceneImportCinematicData> FMovieSceneImportData::ConstructCinematicData(UMovieSceneCinematicShotTrack * InCinematicTrack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063373)

Комментарий исходника

```
Gets cinematic data from Sequencer.
```

<a id="sym-1066068"></a>

## FMovieSceneImportData::ConstructCinematicTrackData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 328 · prototype

```
TSharedPtr<FMovieSceneImportCinematicTrackData> FMovieSceneImportData::ConstructCinematicTrackData(UMovieSceneCinematicShotTrack * InCinematicTrack,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063374)

Комментарий исходника

```
Gets cinematic track data from Sequencer.
```

<a id="sym-1066069"></a>

## FMovieSceneImportData::ConstructAudioData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 330 · prototype

```
TSharedPtr<FMovieSceneImportAudioData> FMovieSceneImportData::ConstructAudioData(UMovieSceneAudioTrack * InAudioTrack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063375)

Комментарий исходника

```
Gets audio data from Sequencer.
```

<a id="sym-1066070"></a>

## FMovieSceneImportData::ConstructAudioTrackData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 332 · prototype

```
TSharedPtr<FMovieSceneImportAudioTrackData> FMovieSceneImportData::ConstructAudioTrackData(UMovieSceneAudioTrack * InAudioTrack,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063376)

Комментарий исходника

```
Gets audio track data from Sequencer.
```

<a id="sym-1066071"></a>

## FMovieSceneImportData::ConstructCinematicSectionData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 334 · prototype

```
TSharedPtr<FMovieSceneImportCinematicSectionData> FMovieSceneImportData::ConstructCinematicSectionData(UMovieSceneCinematicShotSection * InCinematicSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063377)

Комментарий исходника

```
Gets cinematic section data from Sequencer.
```

<a id="sym-1066072"></a>

## FMovieSceneImportData::ConstructAudioSectionData

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 336 · prototype

```
TSharedPtr<FMovieSceneImportAudioSectionData> FMovieSceneImportData::ConstructAudioSectionData(UMovieSceneAudioSection * InAudioSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063378)

Комментарий исходника

```
Gets audio section data from Sequencer.
```

<a id="sym-1066073"></a>

## FMovieSceneTranslator::FMovieSceneTranslator

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 351 · function

```
FMovieSceneTranslator::FMovieSceneTranslator()
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-1066074"></a>

## FMovieSceneTranslator::~FMovieSceneTranslator

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 352 · prototype

```
FMovieSceneTranslator::~FMovieSceneTranslator()
```

Явное объявление · строки 352–352

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066075"></a>

## FMovieSceneTranslator::GetMessageLogWindowTitle

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 355 · prototype

```
FName FMovieSceneTranslator::GetMessageLogWindowTitle() const
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066076"></a>

## FMovieSceneTranslator::GetMessageLogLabel

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 357 · prototype

```
FText FMovieSceneTranslator::GetMessageLogLabel() const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066077"></a>

## FMovieSceneImporter::FMovieSceneImporter

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 364 · function

```
FMovieSceneImporter::FMovieSceneImporter()
```

AST · строки 364–364

```
364 Инициализирует — : FMovieSceneTranslator()
364 Пустое тело функции.
```

<a id="sym-1066078"></a>

## FMovieSceneImporter::~FMovieSceneImporter

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 366 · prototype

```
FMovieSceneImporter::~FMovieSceneImporter()
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066079"></a>

## FMovieSceneImporter::GetFileTypeDescription

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 369 · prototype

```
FText FMovieSceneImporter::GetFileTypeDescription() const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066080"></a>

## FMovieSceneImporter::GetDialogTitle

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 371 · prototype

```
FText FMovieSceneImporter::GetDialogTitle() const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066081"></a>

## FMovieSceneImporter::GetTransactionDescription

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 373 · prototype

```
FText FMovieSceneImporter::GetTransactionDescription() const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066082"></a>

## FMovieSceneImporter::Import

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 385 · prototype

```
bool FMovieSceneImporter::Import(UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InFilename,TSharedRef<FMovieSceneTranslatorContext> InContext)
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066083"></a>

## FMovieSceneExporter::FMovieSceneExporter

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 392 · function

```
FMovieSceneExporter::FMovieSceneExporter()
```

AST · строки 392–392

```
392 Инициализирует — : FMovieSceneTranslator()
392 Пустое тело функции.
```

<a id="sym-1066084"></a>

## FMovieSceneExporter::~FMovieSceneExporter

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 394 · prototype

```
FMovieSceneExporter::~FMovieSceneExporter()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066085"></a>

## FMovieSceneExporter::GetFileTypeDescription

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 397 · prototype

```
FText FMovieSceneExporter::GetFileTypeDescription() const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066086"></a>

## FMovieSceneExporter::GetDialogTitle

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 399 · prototype

```
FText FMovieSceneExporter::GetDialogTitle() const
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066087"></a>

## FMovieSceneExporter::GetDefaultFileExtension

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 401 · prototype

```
FText FMovieSceneExporter::GetDefaultFileExtension() const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066088"></a>

## FMovieSceneExporter::GetNotificationExportFinished

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 403 · prototype

```
FText FMovieSceneExporter::GetNotificationExportFinished() const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066089"></a>

## FMovieSceneExporter::GetNotificationHyperlinkText

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 405 · prototype

```
FText FMovieSceneExporter::GetNotificationHyperlinkText() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066090"></a>

## FMovieSceneExporter::Export

Source/Editor/MovieSceneTools/Public/MovieSceneTranslator.h, строка 424 · prototype

```
bool FMovieSceneExporter::Export(const UMovieScene * InMovieScene,FString InFilenameFormat,FFrameRate InFrameRate,uint32 InResX,uint32 InResY,int32 InHandleFrames,FString InSaveFilename,TSharedRef<FMovieSceneTranslatorContext> InContext,FString InMovieExtension,const FMovieSceneExportMetadata * InMetadata=nullptr)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066091"></a>

## MovieSceneTranslatorEDL::ImportEDL

Source/Editor/MovieSceneTools/Public/MovieSceneTranslatorEDL.h, строка 25 · prototype

```
UE_API bool MovieSceneTranslatorEDL::ImportEDL(UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InFilename)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063392)

Комментарий исходника

```
Import EDL

@param InMovieScene The movie scene to import the edl into
@param InFrameRate The frame rate to import the EDL at
@param InFilename The filename to import
@return Whether the import was successful
```

<a id="sym-1066092"></a>

## MovieSceneTranslatorEDL::ExportEDL

Source/Editor/MovieSceneTools/Public/MovieSceneTranslatorEDL.h, строка 37 · prototype

```
UE_API bool MovieSceneTranslatorEDL::ExportEDL(const UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InSaveFilename,int32 InHandleFrames,FString InMovieExtension)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063393)

Комментарий исходника

```
Export EDL

@param InMovieScene The movie scene with the cinematic shot track and audio tracks to export
@param InFrameRate The frame rate to export the EDL at
@param InSaveFilename The file path to save to.
@param InHandleFrames The number of handle frames to include for each shot.
@param MovieExtension The movie extension for the shot filenames (ie. .avi, .mov, .mp4)
@return Whether the export was successful
```

<a id="sym-1066093"></a>

## FObjectBindingTagCache::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/ObjectBindingTagCache.h, строка 28 · prototype

```
FObjectBindingTagCache::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdated,const FObjectBindingTagCache *)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdated,const FObjectBindingTagCache *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1066094"></a>

## FObjectBindingTagCache::ConditionalUpdate

Source/Editor/MovieSceneTools/Public/ObjectBindingTagCache.h, строка 36 · prototype

```
void FObjectBindingTagCache::ConditionalUpdate(UMovieSceneSequence * RootSequence)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063394)

Комментарий исходника

```
Conditionally update this cache based on the state of the specified root sequence
```

<a id="sym-1066095"></a>

## FObjectBindingTagCache::GetTagColor

Source/Editor/MovieSceneTools/Public/ObjectBindingTagCache.h, строка 42 · function

```
FLinearColor FObjectBindingTagCache::GetTagColor(const FName & TagName) const
```

AST · строки 42–46

```
44 Объявляет — const FLinearColor* Color = ExposedNameColors.Find(TagName);
45 Возвращает Color ? *Color : FLinearColor::White
```

<a id="sym-1066096"></a>

## FObjectBindingTagCache::HasTag

Source/Editor/MovieSceneTools/Public/ObjectBindingTagCache.h, строка 52 · function

```
bool FObjectBindingTagCache::HasTag(const UE::MovieScene::FFixedObjectBindingID & BindingID,const FName & TagName) const
```

AST · строки 52–55

```
54 Возвращает ExposedNameReverseLUT.FindPair(BindingID, TagName) != nullptr
```

<a id="sym-1066097"></a>

## FObjectBindingTagCache::IterateTags

Source/Editor/MovieSceneTools/Public/ObjectBindingTagCache.h, строка 61 · function

```
TagIterator FObjectBindingTagCache::IterateTags(const UE::MovieScene::FFixedObjectBindingID & BindingID) const
```

Возвращает результат ExposedNameReverseLUT.CreateConstKeyIterator с аргументами BindingID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ExposedNameReverseLUT.CreateConstKeyIterator(BindingID)
```

<a id="sym-1066098"></a>

## FPropertyTrackEditor::FPropertyTrackEditor

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 34 · function

```
FPropertyTrackEditor::FPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 34–36

```
35 Инициализирует — : FKeyframeTrackEditor<TrackType>( InSequencer )
36 Пустое тело функции.
```

<a id="sym-1066099"></a>

## FPropertyTrackEditor::FPropertyTrackEditor

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 44 · function

```
FPropertyTrackEditor::FPropertyTrackEditor(TSharedRef<ISequencer> InSequencer,TArrayView<const FAnimatedPropertyKey> InWatchedPropertyTypes)
```

AST · строки 44–51

```
45 Инициализирует — : FKeyframeTrackEditor<TrackType>( InSequencer )
47 Перебор — for (const FAnimatedPropertyKey& Key : InWatchedPropertyTypes)
49   Вызывает AddWatchedProperty(Key)
```

<a id="sym-1066100"></a>

## FPropertyTrackEditor::~FPropertyTrackEditor

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 53 · function

```
FPropertyTrackEditor::~FPropertyTrackEditor()
```

AST · строки 53–64

```
55 Объявляет — TSharedPtr<ISequencer> SequencerPtr = FMovieSceneTrackEditor::GetSequencer();
56 Если ( SequencerPtr.IsValid() )
58   Объявляет — ISequencerObjectChangeListener& ObjectChangeListener = SequencerPtr->GetObjectChangeListener();
59   Перебор — for ( FAnimatedPropertyKey PropertyKey : WatchedProperties )
61     Вызывает ObjectChangeListener.GetOnAnimatablePropertyChanged( PropertyKey ).RemoveAll( this )
```

<a id="sym-1066101"></a>

## FPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 70 · function

```
FText FPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "PropertyTrackEditor_DisplayName", "Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает LOCTEXT("PropertyTrackEditor_DisplayName", "Property")
```

<a id="sym-1066102"></a>

## FPropertyTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 75 · function

```
bool FPropertyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-1066103"></a>

## FPropertyTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 80 · function

```
bool FPropertyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 80–83

```
82 Возвращает Type == TrackType::StaticClass()
```

<a id="sym-1066104"></a>

## FPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 93 · prototype

```
void FPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066105"></a>

## FPropertyTrackEditor::ForCustomizedUseOnly

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 97 · function

```
bool FPropertyTrackEditor::ForCustomizedUseOnly()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1066106"></a>

## FPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 104 · function

```
void FPropertyTrackEditor::InitializeNewTrack(TrackType * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

AST · строки 104–159

```
106 Объявляет — const FProperty* ChangedProperty = PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get();
107 Если (ChangedProperty)
109   Вызывает NewTrack->SetPropertyNameAndPath(ChangedProperty->GetFName(), PropertyChangedParams.GetPropertyPathString())
111   Ветка препроцессора — #if WITH_EDITORONLY_DATA
112     Объявляет — FText DisplayText;
113     Объявляет — const FPropertyPath NamingPropertyPath = BuildNamingPropertyPath(PropertyChangedParams.PropertyPath);
114     Объявляет — const FProperty* LeafNameProperty = NamingPropertyPath.GetLeafMostProperty().Property.Get();
115     Объявляет — const int32 NumProperties = NamingPropertyPath.GetNumProperties();
118     Цикл — for (int32 PropertyIndex = NumProperties - 1; PropertyIndex >= 0; --PropertyIndex)
120       Объявляет — const FPropertyInfo& Info = NamingPropertyPath.GetPropertyInfo(PropertyIndex);
121       Объявляет — const FArrayProperty* ParentArrayProperty = PropertyIndex > 0 ? CastField<FArrayProperty>(NamingPropertyPath.GetPropertyInfo(PropertyIndex - 1).Property.Get()) : nullptr;
123       Объявляет — const FProperty* ArrayInnerProperty = Info.Property.Get();
124       Если (ArrayInnerProperty && Info.ArrayIndex != INDEX_NONE)
126         Записывает в DisplayText значение FText::Format(LOCTEXT("DisplayTextArrayFormat", "{0} ({1}[{2}])"), LeafNameProperty->GetDisplayNameText(), (ParentArrayProperty ? ParentArrayProperty : ArrayInnerProperty)->GetDisplayNameText(), FText::AsNumber(Info.ArrayIndex) )
131         Выходит из ближайшего цикла или switch — break;
135     Если (DisplayText.IsEmpty())
137       Цикл — for (int32 PropertyIndex = NumProperties - 1; PropertyIndex >= 0; --PropertyIndex)
139         Объявляет — const FStructProperty* ParentStructProperty = PropertyIndex > 0 ? CastField<FStructProperty>(PropertyChangedParams.PropertyPath.GetPropertyInfo(PropertyIndex - 1).Property.Get()) : nullptr;
140         Если (ParentStructProperty)
142           Записывает в DisplayText значение FText::Format(LOCTEXT("DisplayTextStructFormat", "{0} ({1})"), LeafNameProperty->GetDisplayNameText(), ParentStructProperty->GetDisplayNameText() )
146           Выходит из ближайшего цикла или switch — break;
151     Если (DisplayText.IsEmpty())
153       Записывает в DisplayText значение LeafNameProperty->GetDisplayNameText()
156     Вызывает NewTrack->SetDisplayName(DisplayText)
```

<a id="sym-1066107"></a>

## FPropertyTrackEditor::AddTrack

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 161 · function

```
UMovieSceneTrack * FPropertyTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

AST · строки 161–165

```
163 Объявляет — UMovieSceneTrack* Track = FocusedMovieScene->AddTrack(TrackClass, ObjectHandle);
164 Возвращает Track
```

<a id="sym-1066108"></a>

## FPropertyTrackEditor::AddWatchedProperty

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 170 · function

```
void FPropertyTrackEditor::AddWatchedProperty(FAnimatedPropertyKey PropertyKey)
```

AST · строки 170–174

```
172 Вызывает FMovieSceneTrackEditor::GetSequencer()->GetObjectChangeListener().GetOnAnimatablePropertyChanged( PropertyKey ).AddRaw( this, &FPropertyTrackEditor::OnAnimatedPropertyChanged )
173 Вызывает WatchedProperties.Add( PropertyKey )
```

<a id="sym-1066109"></a>

## FPropertyTrackEditor::OnAnimatedPropertyChanged

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 182 · function

```
void FPropertyTrackEditor::OnAnimatedPropertyChanged(const FPropertyChangedParams & PropertyChangedParams)
```

AST · строки 182–185

```
184 Вызывает FMovieSceneTrackEditor::AnimatablePropertyChanged( FOnKeyProperty::CreateRaw( this, &FPropertyTrackEditor::OnKeyProperty, PropertyChangedParams ) )
```

<a id="sym-1066110"></a>

## FPropertyTrackEditor::AddWatchedPropertyType

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 190 · function

```
void FPropertyTrackEditor::AddWatchedPropertyType(FName WatchedPropertyTypeName)
```

AST · строки 190–193

```
192 Вызывает AddWatchedProperty(FAnimatedPropertyKey::FromPropertyTypeName(WatchedPropertyTypeName))
```

<a id="sym-1066111"></a>

## FPropertyTrackEditor::BuildNamingPropertyPath

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 199 · function

```
FPropertyPath FPropertyTrackEditor::BuildNamingPropertyPath(const FPropertyPath & InPropertyPath)
```

AST · строки 199–215

```
201 Объявляет — FPropertyPath Result;
202 Цикл — for (int32 Index = 0; Index < InPropertyPath.GetNumProperties(); ++Index)
204   Объявляет — const FPropertyInfo& Info = InPropertyPath.GetPropertyInfo(Index);
205   Если (const FProperty* Property = Info.Property.Get())
207     Если (Info.ArrayIndex == INDEX_NONE && Property->GetBoolMetaData(TEXT("SequencerUseParentPropertyName")))
209       Переходит к следующей итерации — continue;
212   Вызывает Result.AddProperty(Info)
214 Возвращает Result
```

<a id="sym-1066112"></a>

## FPropertyTrackEditor::GetCustomizedTrackClass

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 218 · function

```
TSubclassOf<UMovieSceneTrack> FPropertyTrackEditor::GetCustomizedTrackClass(const FProperty * Property)
```

AST · строки 218–232

```
221 Объявляет — const FString& MetaSequencerTrackClass = Property->GetMetaData( TEXT( "SequencerTrackClass" ) );
222 Если ( !MetaSequencerTrackClass.IsEmpty() )
224   Объявляет — UClass* MetaClass = UClass::TryFindTypeSlow<UClass>(MetaSequencerTrackClass);
225   Если ( !MetaClass )
227     Записывает в MetaClass значение LoadObject<UClass>( nullptr, *MetaSequencerTrackClass )
229   Возвращает MetaClass
231 Возвращает nullptr
```

<a id="sym-1066113"></a>

## FPropertyTrackEditor::OnKeyProperty

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 235 · function

```
FKeyPropertyResult FPropertyTrackEditor::OnKeyProperty(FFrameNumber KeyTime,FPropertyChangedParams PropertyChangedParams)
```

AST · строки 235–282

```
237 Объявляет — FKeyPropertyResult KeyPropertyResult;
239 Объявляет — const FProperty* Property = PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get();
240 Если (!Property)
242   Возвращает KeyPropertyResult
245 Объявляет — TSubclassOf<UMovieSceneTrack> CustomizedClass = GetCustomizedTrackClass( Property );
246 Объявляет — TSubclassOf<UMovieSceneTrack> TrackClass;
248 Если (CustomizedClass != nullptr)
250   Записывает в TrackClass значение CustomizedClass
252 Иначе
254   Записывает в TrackClass значение TrackType::StaticClass()
257 Объявляет — FName UniqueName(*PropertyChangedParams.PropertyPath.ToString(TEXT(".")));
261 Если ( SupportsType( TrackClass ) && ( ForCustomizedUseOnly() == false || *CustomizedClass != nullptr) )
263   Объявляет — auto GenerateKeys = [this, PropertyChangedParams](UMovieSceneSection* Section, FGeneratedTrackKeys& OutGeneratedKeys) { this->GenerateKeysFromPropertyChanged(PropertyChangedParams, Section, OutGeneratedKeys); };
268   Возвращает this->AddKeysToObjects( PropertyChangedParams.ObjectsThatChanged, KeyTime, PropertyChangedParams.KeyMode, TrackClass, UniqueName, [&](TrackType* NewTrack) { InitializeNewTrack(NewTrack, PropertyChangedParams); }, GenerateKeys )
278 Иначе
280   Возвращает KeyPropertyResult
```

<a id="sym-1066114"></a>

## FPropertyTrackEditor::OnKeyProperty::__anonc0e73f0e0102

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 264 · function

```
FPropertyTrackEditor::OnKeyProperty::__anonc0e73f0e0102(UMovieSceneSection* Section, FGeneratedTrackKeys& OutGeneratedKeys)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this, PropertyChangedParams]
265 Вызывает this->GenerateKeysFromPropertyChanged(PropertyChangedParams, Section, OutGeneratedKeys)
```

<a id="sym-1066115"></a>

## FPropertyTrackEditor::OnKeyProperty::__anonc0e73f0e0202

Source/Editor/MovieSceneTools/Public/PropertyTrackEditor.h, строка 274 · function

```
FPropertyTrackEditor::OnKeyProperty::__anonc0e73f0e0202(TrackType* NewTrack)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [&]
274 Вызывает InitializeNewTrack(NewTrack, PropertyChangedParams)
```

<a id="sym-1066116"></a>

## SKeyEditInterface::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 35 · function

```
SKeyEditInterface::SLATE_BEGIN_ARGS(SKeyEditInterface)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1066117"></a>

## SKeyEditInterface::SLATE_ATTRIBUTE

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 36 · prototype

```
SKeyEditInterface::SLATE_ATTRIBUTE(FKeyEditData,EditData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1066118"></a>

## SKeyEditInterface::Construct

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 41 · prototype

```
UE_API void SKeyEditInterface::Construct(const FArguments & InArgs,TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063402)

<a id="sym-1066119"></a>

## SKeyEditInterface::Initialize

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 46 · prototype

```
UE_API void SKeyEditInterface::Initialize()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063403)

Комментарий исходника

```
(Re)Initialize this widget's details panel
```

<a id="sym-1066120"></a>

## SKeyEditInterface::CreateBindingIDCustomization

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 53 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> SKeyEditInterface::CreateBindingIDCustomization()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063405)

Комментарий исходника

```
Create a binding ID customization for the details panel
```

<a id="sym-1066121"></a>

## SKeyEditInterface::CreateEventCustomization

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 54 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> SKeyEditInterface::CreateEventCustomization()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063406)

<a id="sym-1066122"></a>

## SKeyEditInterface::OnFinishedChangingProperties

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 59 · prototype

```
UE_API void SKeyEditInterface::OnFinishedChangingProperties(const FPropertyChangedEvent & ChangeEvent,TSharedPtr<FStructOnScope> KeyStruct)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063407)

Комментарий исходника

```
Called when a property has been changed on the UI
```

<a id="sym-1066123"></a>

## SKeyEditInterface::ComputeDesiredSize

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 63 · prototype

```
UE_API FVector2D SKeyEditInterface::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063404)

<a id="sym-1066124"></a>

## SKeyEditInterface::ModifySectionAndOwner

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 65 · prototype

```
void SKeyEditInterface::ModifySectionAndOwner()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063408)

<a id="sym-1066125"></a>

## SKeyEditInterface::NotifyPreChange

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 67 · prototype

```
UE_API void SKeyEditInterface::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063409)

<a id="sym-1066126"></a>

## SKeyEditInterface::NotifyPostChange

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 68 · prototype

```
UE_API void SKeyEditInterface::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063410)

<a id="sym-1066127"></a>

## SKeyEditInterface::PostUndo

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 69 · prototype

```
UE_API void SKeyEditInterface::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063411)

<a id="sym-1066128"></a>

## SKeyEditInterface::PostRedo

Source/Editor/MovieSceneTools/Public/SKeyEditInterface.h, строка 70 · prototype

```
UE_API void SKeyEditInterface::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063412)

<a id="sym-1066129"></a>

## SObjectBindingTags::DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 29 · function

```
SObjectBindingTags::DECLARE_DELEGATE_OneParam(FTagEvent,FName)
```

Границы Ctags · строки 29–31

```
31 Пустое тело функции.
```

<a id="sym-1066130"></a>

## SObjectBindingTags::SLATE_EVENT

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 34 · prototype

```
SObjectBindingTags::SLATE_EVENT(FTagEvent,OnTagDeleted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
(Optional) When bound, will show a delete button on the tags, and call this delegate when clicked
```

<a id="sym-1066131"></a>

## SObjectBindingTags::OnBindingCacheUpdated

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 44 · prototype

```
void SObjectBindingTags::OnBindingCacheUpdated(const FObjectBindingTagCache * BindingCache)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063414)

Комментарий исходника

```
Called when the binding tag cache that holds information about the binding's tags changes
```

<a id="sym-1066132"></a>

## SObjectBindingTags::OnTagDeleted

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 47 · prototype

```
void SObjectBindingTags::OnTagDeleted(FName TagName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063415)

Комментарий исходника

```
Called when a tag is to be deleted
```

<a id="sym-1066133"></a>

## SObjectBindingTag::DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 60 · function

```
SObjectBindingTag::DECLARE_DELEGATE_OneParam(FOnCreateNew,FName)
```

Границы Ctags · строки 60–62

```
62 Пустое тело функции.
```

<a id="sym-1066134"></a>

## SObjectBindingTag::SLATE_EVENT

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 65 · prototype

```
SObjectBindingTag::SLATE_EVENT(FSimpleDelegate,OnDeleted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
(Optional) When bound, shows a small delete button on the tag that invokes this delegate when clicked
```

<a id="sym-1066135"></a>

## SObjectBindingTag::OnNewTextCommitted

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 91 · prototype

```
void SObjectBindingTag::OnNewTextCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 225](symbols-1064.md#sym-1063418)

<a id="sym-1066136"></a>

## SObjectBindingTag::HandleCreateButtonClicked

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 93 · prototype

```
FReply SObjectBindingTag::HandleCreateButtonClicked()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063418)

<a id="sym-1066137"></a>

## SObjectBindingTag::HandleDeleteButtonClicked

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 95 · prototype

```
FReply SObjectBindingTag::HandleDeleteButtonClicked()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063419)

<a id="sym-1066138"></a>

## SObjectBindingTag::HandlePillClicked

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 97 · prototype

```
FReply SObjectBindingTag::HandlePillClicked()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063420)

<a id="sym-1066139"></a>

## SObjectBindingTag::ComputeDesiredSize

Source/Editor/MovieSceneTools/Public/SObjectBindingTag.h, строка 99 · function

```
FVector2D SObjectBindingTag::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 99–103

```
101 Объявляет — const float DesiredX = SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier).X;
102 Возвращает FVector2D(DesiredX, 24.f)
```

<a id="sym-1066140"></a>

## FBoolPropertySection::FBoolPropertySection

Source/Editor/MovieSceneTools/Public/Sections/BoolPropertySection.h, строка 25 · function

```
FBoolPropertySection::FBoolPropertySection(UMovieSceneSection & InSectionObject)
```

AST · строки 25–27

```
26 Инициализирует — : FSequencerSection(InSectionObject)
27 Пустое тело функции.
```

<a id="sym-1066141"></a>

## FBoolPropertySection::OnPaintSection

Source/Editor/MovieSceneTools/Public/Sections/BoolPropertySection.h, строка 31 · prototype

```
int32 FBoolPropertySection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063426)

<a id="sym-1066142"></a>

## FColorPropertySection::FColorPropertySection

Source/Editor/MovieSceneTools/Public/Sections/ColorPropertySection.h, строка 35 · prototype

```
FColorPropertySection::FColorPropertySection(UMovieSceneSection & InSectionObject,const FGuid & InObjectBindingID,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063504)

Комментарий исходника

```
Creates a new color property section.

@param InSectionObject The section object which is being displayed and edited.
@param InObjectBindingID The ID of the object this section is bound to
@param InSequencer The sequencer this section is for
```

<a id="sym-1066143"></a>

## FColorPropertySection::OnKeyDoubleClicked

Source/Editor/MovieSceneTools/Public/Sections/ColorPropertySection.h, строка 39 · prototype

```
FReply FColorPropertySection::OnKeyDoubleClicked(const TArray<FKeyHandle> & KeyHandles)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063505)

<a id="sym-1066144"></a>

## FColorPropertySection::OnPaintSection

Source/Editor/MovieSceneTools/Public/Sections/ColorPropertySection.h, строка 40 · prototype

```
int32 FColorPropertySection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063506)

<a id="sym-1066145"></a>

## FColorPropertySection::GetPropertyValueAsLinearColor

Source/Editor/MovieSceneTools/Public/Sections/ColorPropertySection.h, строка 43 · prototype

```
FLinearColor FColorPropertySection::GetPropertyValueAsLinearColor() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063507)

Комментарий исходника

```
Get the current value of the object's property as a linear color
```

<a id="sym-1066146"></a>

## FEventSectionHelper::PaintEventName

Source/Editor/MovieSceneTools/Public/Sections/EventSectionHelper.h, строка 21 · prototype

```
void FEventSectionHelper::PaintEventName(FSequencerSectionPainter & Painter,int32 LayerId,const FString & EventString,float PixelPosition,bool bIsEventValid=true)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063541)

Комментарий исходника

```
Paints an event name.
```

<a id="sym-1066147"></a>

## FEventSectionHelper::IsSectionSelected

Source/Editor/MovieSceneTools/Public/Sections/EventSectionHelper.h, строка 29 · prototype

```
bool FEventSectionHelper::IsSectionSelected(TSharedRef<ISequencer> Sequencer,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063542)

Комментарий исходника

```
Returns whether the given section is selected.
```

<a id="sym-1066148"></a>

## FThumbnailSection::FThumbnailSection

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 38 · prototype

```
UE_API FThumbnailSection::FThumbnailSection(TSharedPtr<ISequencer> InSequencer,TSharedPtr<FTrackEditorThumbnailPool> InThumbnailPool,IViewportThumbnailClient * InViewportThumbanilClient,UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063587)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1066149"></a>

## FThumbnailSection::FThumbnailSection

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 39 · prototype

```
UE_API FThumbnailSection::FThumbnailSection(TSharedPtr<ISequencer> InSequencer,TSharedPtr<FTrackEditorThumbnailPool> InThumbnailPool,ICustomThumbnailClient * InCustomThumbnailClient,UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063588)

<a id="sym-1066150"></a>

## FThumbnailSection::~FThumbnailSection

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 42 · prototype

```
UE_API FThumbnailSection::~FThumbnailSection()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063589)

Комментарий исходника

```
Destructor.
```

<a id="sym-1066151"></a>

## FThumbnailSection::GetSequencerWidget

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 47 · function

```
TSharedRef<SWidget> FThumbnailSection::GetSequencerWidget()
```

AST · строки 47–50

```
49 Возвращает SequencerPtr.Pin()->GetSequencerWidget()
```

<a id="sym-1066152"></a>

## FThumbnailSection::EnterRename

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 53 · prototype

```
UE_API void FThumbnailSection::EnterRename()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063596)

Комментарий исходника

```
Enter rename mode for the section
```

<a id="sym-1066153"></a>

## FThumbnailSection::CanRename

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 56 · function

```
bool FThumbnailSection::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1066154"></a>

## FThumbnailSection::HandleThumbnailTextBlockText

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 59 · function

```
FText FThumbnailSection::HandleThumbnailTextBlockText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает FText::GetEmpty()
```

<a id="sym-1066155"></a>

## FThumbnailSection::HandleThumbnailTextBlockTextCommitted

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 62 · function

```
void FThumbnailSection::HandleThumbnailTextBlockTextCommitted(const FText & NewThumbnailName,ETextCommit::Type CommitType)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1066156"></a>

## FThumbnailSection::SetSingleTime

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 67 · prototype

```
void FThumbnailSection::SetSingleTime(double GlobalTime)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066157"></a>

## FThumbnailSection::BuildSectionContextMenu

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 73 · prototype

```
UE_API void FThumbnailSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063597)

<a id="sym-1066158"></a>

## FThumbnailSection::BuildSectionSidebarMenu

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 74 · prototype

```
UE_API void FThumbnailSection::BuildSectionSidebarMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063602)

<a id="sym-1066159"></a>

## FThumbnailSection::GenerateSectionWidget

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 75 · prototype

```
UE_API TSharedRef<SWidget> FThumbnailSection::GenerateSectionWidget()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063591)

<a id="sym-1066160"></a>

## FThumbnailSection::GetSectionGripSize

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 76 · prototype

```
UE_API float FThumbnailSection::GetSectionGripSize() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063603)

<a id="sym-1066161"></a>

## FThumbnailSection::GetSectionHeight

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 77 · prototype

```
UE_API float FThumbnailSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063604)

<a id="sym-1066162"></a>

## FThumbnailSection::GetSectionObject

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 78 · prototype

```
UE_API UMovieSceneSection * FThumbnailSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063605)

<a id="sym-1066163"></a>

## FThumbnailSection::GetSectionTitle

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 79 · prototype

```
UE_API FText FThumbnailSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063606)

<a id="sym-1066164"></a>

## FThumbnailSection::OnPaintSection

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 80 · prototype

```
UE_API int32 FThumbnailSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063607)

<a id="sym-1066165"></a>

## FThumbnailSection::Tick

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 81 · prototype

```
UE_API void FThumbnailSection::Tick(const FGeometry & AllottedGeometry,const FGeometry & ParentGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063610)

<a id="sym-1066166"></a>

## FThumbnailSection::RedrawThumbnails

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 86 · prototype

```
UE_API void FThumbnailSection::RedrawThumbnails()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063590)

Комментарий исходника

```
Called to force a redraw of this section's thumbnails
```

<a id="sym-1066167"></a>

## FThumbnailSection::GetVisibleRange

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 89 · prototype

```
UE_API TRange<double> FThumbnailSection::GetVisibleRange() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063608)

Комментарий исходника

```
Get the range that is currently visible in the section's time space
```

<a id="sym-1066168"></a>

## FThumbnailSection::GetTotalRange

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 92 · prototype

```
UE_API TRange<double> FThumbnailSection::GetTotalRange() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063609)

Комментарий исходника

```
Get the total range that thumbnails are to be generated for in the section's time space
```

<a id="sym-1066169"></a>

## FThumbnailSection::GetRenameVisibility

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 95 · prototype

```
UE_API EVisibility FThumbnailSection::GetRenameVisibility() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063593)

Комментарий исходника

```
Get rename visibility
```

<a id="sym-1066170"></a>

## FThumbnailSection::OnEnterEditingMode

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 98 · prototype

```
UE_API void FThumbnailSection::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063594)

Комментарий исходника

```
When renaming is started, show the rename widget
```

<a id="sym-1066171"></a>

## FThumbnailSection::OnExitEditingMode

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 101 · prototype

```
UE_API void FThumbnailSection::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063595)

Комментарий исходника

```
When renaming is completed, hide the rename widget
```

<a id="sym-1066172"></a>

## FThumbnailSection::BuildThumbnailsMenu

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 103 · prototype

```
UE_API void FThumbnailSection::BuildThumbnailsMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063599)

<a id="sym-1066173"></a>

## FViewportThumbnailSection::FViewportThumbnailSection

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 150 · prototype

```
UE_API FViewportThumbnailSection::FViewportThumbnailSection(TSharedPtr<ISequencer> InSequencer,TSharedPtr<FTrackEditorThumbnailPool> InThumbnailPool,UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063611)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1066174"></a>

## FViewportThumbnailSection::PreDraw

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 153 · prototype

```
UE_API void FViewportThumbnailSection::PreDraw(FTrackEditorThumbnail & Thumbnail)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063612)

Комментарий исходника

```
~ IViewportThumbnailClient interface
```

<a id="sym-1066175"></a>

## FViewportThumbnailSection::PostDraw

Source/Editor/MovieSceneTools/Public/Sections/ThumbnailSection.h, строка 154 · prototype

```
UE_API void FViewportThumbnailSection::PostDraw(FTrackEditorThumbnail & Thumbnail)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063613)

<a id="sym-1066176"></a>

## FSequenceBindingNode::FSequenceBindingNode

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 25 · function

```
FSequenceBindingNode::FSequenceBindingNode(FText InDisplayString,const UE::MovieScene::FFixedObjectBindingID & InBindingID,FSlateIcon InIcon)
```

AST · строки 25–31

```
26 Инициализирует — : BindingID(InBindingID) , ParentID(FGuid(), MovieSceneSequenceID::Invalid) , DisplayString(InDisplayString) , Icon(InIcon) , bIsSpawnable(false)
31 Пустое тело функции.
```

<a id="sym-1066177"></a>

## FSequenceBindingNode::AddChild

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 34 · function

```
void FSequenceBindingNode::AddChild(TSharedRef<FSequenceBindingNode> Child)
```

AST · строки 34–38

```
36 Записывает в Child->ParentID значение BindingID
37 Вызывает Children.Add(Child)
```

<a id="sym-1066178"></a>

## FSequenceBindingTree::ConditionalRebuild

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 63 · prototype

```
UE_API bool FSequenceBindingTree::ConditionalRebuild(UMovieSceneSequence * InSequence,FObjectKey InActiveSequence,FMovieSceneSequenceID InActiveSequenceID)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063636)

Комментарий исходника

```
Conditionally reconstruct the tree structure from the specified sequence if any of the sequences have changed since the last population

@param InSequence			The sequence to generate the tree for
@param InActiveSequence		A sequence at which point we can start to generate localally resolving IDs
@param InActiveSequenceID	The sequence ID for the above sequence within the root context
@retrun True if this tree was rebuilt, false otherwise
```

<a id="sym-1066179"></a>

## FSequenceBindingTree::ForceRebuild

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 72 · prototype

```
UE_API void FSequenceBindingTree::ForceRebuild(UMovieSceneSequence * InSequence,FObjectKey InActiveSequence,FMovieSceneSequenceID InActiveSequenceID)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063638)

Комментарий исходника

```
Construct the tree structure from the specified sequence.

@param InSequence			The sequence to generate the tree for
@param InActiveSequence		A sequence at which point we can start to generate localally resolving IDs
@param InActiveSequenceID	The sequence ID for the above sequence within the root context
```

<a id="sym-1066180"></a>

## FSequenceBindingTree::GetRootNode

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 75 · function

```
TSharedRef<FSequenceBindingNode> FSequenceBindingTree::GetRootNode() const
```

Возвращает результат TopLevelNode.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TopLevelNode.ToSharedRef()
```

<a id="sym-1066181"></a>

## FSequenceBindingTree::FindNode

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 81 · function

```
TSharedPtr<FSequenceBindingNode> FSequenceBindingTree::FindNode(UE::MovieScene::FFixedObjectBindingID BindingID) const
```

Возвращает результат Hierarchy.FindRef с аргументами BindingID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Hierarchy.FindRef(BindingID)
```

<a id="sym-1066182"></a>

## FSequenceBindingTree::IsEmpty

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 86 · function

```
bool FSequenceBindingTree::IsEmpty() const
```

AST · строки 86–89

```
88 Возвращает bIsEmpty
```

<a id="sym-1066183"></a>

## FSequenceBindingTree::Sort

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 96 · prototype

```
UE_API void FSequenceBindingTree::Sort(TSharedRef<FSequenceBindingNode> Node)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063639)

Комментарий исходника

```
Recursive sort helper for a sequence binding node
```

<a id="sym-1066184"></a>

## FSequenceBindingTree::Build

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 99 · prototype

```
UE_API void FSequenceBindingTree::Build(UMovieSceneSequence * InSequence,FSequenceIDStack & SequenceIDStack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063641)

Комментарий исходника

```
Recursive builder function that iterates into sub sequences
```

<a id="sym-1066185"></a>

## FSequenceBindingTree::EnsureParent

Source/Editor/MovieSceneTools/Public/SequenceBindingTree.h, строка 102 · prototype

```
UE_API TSharedRef<FSequenceBindingNode> FSequenceBindingTree::EnsureParent(const FGuid & InParentGuid,UMovieScene * InMovieScene,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063642)

Комментарий исходника

```
Ensure that a parent node exists for the specified object
```

<a id="sym-1066186"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 29 · prototype

```
DECLARE_DELEGATE_OneParam(FOnThumbnailDraw,FTrackEditorThumbnail &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnThumbnailDraw,FTrackEditorThumbnail &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1066187"></a>

## FTrackEditorThumbnail::FTrackEditorThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 42 · prototype

```
UE_API FTrackEditorThumbnail::FTrackEditorThumbnail(const FOnThumbnailDraw & InOnDraw,const FIntPoint & InDesiredSize,TRange<double> InTimeRange,double InPosition)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063645)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1066188"></a>

## FTrackEditorThumbnail::~FTrackEditorThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 45 · prototype

```
UE_API FTrackEditorThumbnail::~FTrackEditorThumbnail()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063646)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1066189"></a>

## FTrackEditorThumbnail::AssignFrom

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 52 · prototype

```
UE_API void FTrackEditorThumbnail::AssignFrom(TSharedRef<FSlateTextureData,ESPMode::ThreadSafe> InTextureData)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063647)

Комментарий исходника

```
Assign this thumbnail from a slate texture.
```

<a id="sym-1066190"></a>

## FTrackEditorThumbnail::ResizeRenderTarget

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 57 · prototype

```
UE_API void FTrackEditorThumbnail::ResizeRenderTarget(const FIntPoint & InSize)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063652)

Комментарий исходника

```
Ensure that this thumbnail has a render target of the specified size
```

<a id="sym-1066191"></a>

## FTrackEditorThumbnail::GetRenderTarget

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 62 · function

```
FSlateTextureRenderTarget2DResource * FTrackEditorThumbnail::GetRenderTarget() const
```

AST · строки 62–65

```
64 Возвращает ThumbnailRenderTarget
```

<a id="sym-1066192"></a>

## FTrackEditorThumbnail::GetDesiredSize

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 70 · function

```
FIntPoint FTrackEditorThumbnail::GetDesiredSize() const
```

AST · строки 70–73

```
72 Возвращает DesiredSize
```

<a id="sym-1066193"></a>

## FTrackEditorThumbnail::DrawThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 76 · prototype

```
UE_API void FTrackEditorThumbnail::DrawThumbnail()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063655)

Комментарий исходника

```
Renders the thumbnail to the texture.
```

<a id="sym-1066194"></a>

## FTrackEditorThumbnail::SetupFade

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 79 · prototype

```
UE_API void FTrackEditorThumbnail::SetupFade(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063656)

Комментарий исходника

```
Prompt this thumbnail to fade in
```

<a id="sym-1066195"></a>

## FTrackEditorThumbnail::PlayFade

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 80 · prototype

```
UE_API void FTrackEditorThumbnail::PlayFade()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063657)

<a id="sym-1066196"></a>

## FTrackEditorThumbnail::GetFadeInCurve

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 83 · prototype

```
UE_API float FTrackEditorThumbnail::GetFadeInCurve() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063658)

Комментарий исходника

```
Gets the curve for fading in the thumbnail.
```

<a id="sym-1066197"></a>

## FTrackEditorThumbnail::GetTimeRange

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 86 · function

```
const TRange<double> FTrackEditorThumbnail::GetTimeRange() const
```

AST · строки 86–86

```
86 Возвращает TimeRange
```

<a id="sym-1066198"></a>

## FTrackEditorThumbnail::GetEvalPosition

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 89 · function

```
double FTrackEditorThumbnail::GetEvalPosition() const
```

AST · строки 89–89

```
89 Возвращает Position
```

<a id="sym-1066199"></a>

## FTrackEditorThumbnail::GetSize

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 95 · prototype

```
UE_API FIntPoint FTrackEditorThumbnail::GetSize() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063659)

<a id="sym-1066200"></a>

## FTrackEditorThumbnail::GetViewportRenderTargetTexture

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 96 · prototype

```
UE_API FSlateShaderResource * FTrackEditorThumbnail::GetViewportRenderTargetTexture() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063660)

<a id="sym-1066201"></a>

## FTrackEditorThumbnail::RequiresVsync

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 97 · prototype

```
UE_API bool FTrackEditorThumbnail::RequiresVsync() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063661)

<a id="sym-1066202"></a>

## FTrackEditorThumbnail::DestroyTexture

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 100 · prototype

```
UE_API void FTrackEditorThumbnail::DestroyTexture()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063649)

Комментарий исходника

```
Destroy the texture on the next tick
```

<a id="sym-1066203"></a>

## IViewportThumbnailClient::GetViewCamera

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 139 · function

```
UCameraComponent * IViewportThumbnailClient::GetViewCamera()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 139–139

```
139 Возвращает nullptr
```

<a id="sym-1066204"></a>

## IViewportThumbnailClient::PreDraw

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 140 · function

```
void IViewportThumbnailClient::PreDraw(FTrackEditorThumbnail & TrackEditorThumbnail)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1066205"></a>

## IViewportThumbnailClient::PostDraw

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 141 · function

```
void IViewportThumbnailClient::PostDraw(FTrackEditorThumbnail & TrackEditorThumbnail)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1066206"></a>

## ICustomThumbnailClient::Setup

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 147 · function

```
void ICustomThumbnailClient::Setup()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1066207"></a>

## ICustomThumbnailClient::Draw

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 148 · function

```
void ICustomThumbnailClient::Draw(FTrackEditorThumbnail & TrackEditorThumbnail)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1066208"></a>

## FThumbnailCacheData::FThumbnailCacheData

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 154 · function

```
FThumbnailCacheData::FThumbnailCacheData()
```

AST · строки 154–154

```
154 Инициализирует — : VisibleRange(0), TimeRange(0), AllottedSize(0,0), DesiredSize(0, 0), Quality(EThumbnailQuality::Normal)
154 Пустое тело функции.
```

<a id="sym-1066209"></a>

## FThumbnailCacheData::operator ==

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 156 · function

```
bool FThumbnailCacheData::operator ==(const FThumbnailCacheData & RHS) const
```

AST · строки 156–165

```
158 Возвращает AllottedSize == RHS.AllottedSize && VisibleRange == RHS.VisibleRange && TimeRange == RHS.TimeRange && DesiredSize == RHS.DesiredSize && Quality == RHS.Quality && SingleReferenceFrame == RHS.SingleReferenceFrame
```

<a id="sym-1066210"></a>

## FThumbnailCacheData::operator !=

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 167 · function

```
bool FThumbnailCacheData::operator !=(const FThumbnailCacheData & RHS) const
```

AST · строки 167–176

```
169 Возвращает AllottedSize != RHS.AllottedSize || VisibleRange != RHS.VisibleRange || TimeRange != RHS.TimeRange || DesiredSize != RHS.DesiredSize || Quality != RHS.Quality || SingleReferenceFrame != RHS.SingleReferenceFrame
```

<a id="sym-1066211"></a>

## FTrackEditorThumbnailCache::FTrackEditorThumbnailCache

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 195 · prototype

```
UE_API FTrackEditorThumbnailCache::FTrackEditorThumbnailCache(const TSharedPtr<FTrackEditorThumbnailPool> & ThumbnailPool,IViewportThumbnailClient * InViewportThumbnailClient)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063662)

<a id="sym-1066212"></a>

## FTrackEditorThumbnailCache::FTrackEditorThumbnailCache

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 196 · prototype

```
UE_API FTrackEditorThumbnailCache::FTrackEditorThumbnailCache(const TSharedPtr<FTrackEditorThumbnailPool> & ThumbnailPool,ICustomThumbnailClient * InCustomThumbnailClient)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063663)

<a id="sym-1066213"></a>

## FTrackEditorThumbnailCache::~FTrackEditorThumbnailCache

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 198 · prototype

```
UE_API FTrackEditorThumbnailCache::~FTrackEditorThumbnailCache()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063664)

<a id="sym-1066214"></a>

## FTrackEditorThumbnailCache::ForceRedraw

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 200 · function

```
void FTrackEditorThumbnailCache::ForceRedraw()
```

Выполняет присваивание bForceRedraw из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–200

```
200 Записывает в bForceRedraw значение true
```

<a id="sym-1066215"></a>

## FTrackEditorThumbnailCache::SetSingleReferenceFrame

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 202 · prototype

```
UE_API void FTrackEditorThumbnailCache::SetSingleReferenceFrame(TOptional<double> InReferenceFrame)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063665)

<a id="sym-1066216"></a>

## FTrackEditorThumbnailCache::GetSingleReferenceFrame

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 203 · function

```
TOptional<double> FTrackEditorThumbnailCache::GetSingleReferenceFrame() const
```

AST · строки 203–203

```
203 Возвращает CurrentCache.SingleReferenceFrame
```

<a id="sym-1066217"></a>

## FTrackEditorThumbnailCache::Update

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 205 · prototype

```
UE_API void FTrackEditorThumbnailCache::Update(const TRange<double> & NewRange,const TRange<double> & VisibleRange,const FIntPoint & AllottedSize,const FIntPoint & InDesiredSize,EThumbnailQuality InQuality,double InCurrentTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063666)

<a id="sym-1066218"></a>

## FTrackEditorThumbnailCache::Revalidate

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 207 · prototype

```
UE_API void FTrackEditorThumbnailCache::Revalidate(double InCurrentTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063672)

<a id="sym-1066219"></a>

## FTrackEditorThumbnailCache::GetThumbnails

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 209 · function

```
const TArray<TSharedPtr<FTrackEditorThumbnail>> & FTrackEditorThumbnailCache::GetThumbnails() const
```

Границы Ctags · строки 209–212

```
211 Возвращает Thumbnails
```

<a id="sym-1066220"></a>

## FTrackEditorThumbnailCache::DrawThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 216 · prototype

```
UE_API void FTrackEditorThumbnailCache::DrawThumbnail(FTrackEditorThumbnail & TrackEditorThumbnail)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063669)

<a id="sym-1066221"></a>

## FTrackEditorThumbnailCache::DrawViewportThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 218 · prototype

```
UE_API void FTrackEditorThumbnailCache::DrawViewportThumbnail(FTrackEditorThumbnail & TrackEditorThumbnail) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063671)

<a id="sym-1066222"></a>

## FTrackEditorThumbnailCache::ComputeNewThumbnails

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 220 · prototype

```
UE_API void FTrackEditorThumbnailCache::ComputeNewThumbnails()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063673)

<a id="sym-1066223"></a>

## FTrackEditorThumbnailCache::Setup

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 222 · prototype

```
UE_API void FTrackEditorThumbnailCache::Setup()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063678)

<a id="sym-1066224"></a>

## FTrackEditorThumbnailCache::ShouldRegenerateEverything

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 224 · prototype

```
UE_API bool FTrackEditorThumbnailCache::ShouldRegenerateEverything() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063668)

<a id="sym-1066225"></a>

## FTrackEditorThumbnailCache::CalculateTextureSize

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 226 · prototype

```
UE_API FIntPoint FTrackEditorThumbnailCache::CalculateTextureSize(const FMinimalViewInfo & ViewInfo) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063667)

<a id="sym-1066226"></a>

## FTrackEditorThumbnailCache::UpdateSingleThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 228 · prototype

```
UE_API void FTrackEditorThumbnailCache::UpdateSingleThumbnail()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063674)

<a id="sym-1066227"></a>

## FTrackEditorThumbnailCache::UpdateFilledThumbnails

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 230 · prototype

```
UE_API void FTrackEditorThumbnailCache::UpdateFilledThumbnails()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063675)

<a id="sym-1066228"></a>

## FTrackEditorThumbnailCache::GenerateFront

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 232 · prototype

```
UE_API void FTrackEditorThumbnailCache::GenerateFront(const TRange<double> & Boundary)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063676)

<a id="sym-1066229"></a>

## FTrackEditorThumbnailCache::GenerateBack

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 234 · prototype

```
UE_API void FTrackEditorThumbnailCache::GenerateBack(const TRange<double> & Boundary)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063677)

<a id="sym-1066230"></a>

## FTrackEditorThumbnailCache::SetupViewportEngineFlags

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnail.h, строка 236 · prototype

```
UE_API void FTrackEditorThumbnailCache::SetupViewportEngineFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1066231"></a>

## FTrackEditorThumbnailPool::FTrackEditorThumbnailPool

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnailPool.h, строка 20 · prototype

```
UE_API FTrackEditorThumbnailPool::FTrackEditorThumbnailPool(TSharedPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063679)

<a id="sym-1066232"></a>

## FTrackEditorThumbnailPool::AddThumbnailsNeedingRedraw

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnailPool.h, строка 25 · prototype

```
UE_API void FTrackEditorThumbnailPool::AddThumbnailsNeedingRedraw(const TArray<TSharedPtr<FTrackEditorThumbnail>> & InThumbnails)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063680)

Комментарий исходника

```
Requests that the passed in thumbnails need to be drawn
```

<a id="sym-1066233"></a>

## FTrackEditorThumbnailPool::DrawThumbnails

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnailPool.h, строка 29 · prototype

```
UE_API bool FTrackEditorThumbnailPool::DrawThumbnails()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063681)

Комментарий исходника

```
@return Whether thumbnails were drawn
```

<a id="sym-1066234"></a>

## FTrackEditorThumbnailPool::RemoveThumbnailsNeedingRedraw

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackEditorThumbnailPool.h, строка 32 · prototype

```
UE_API void FTrackEditorThumbnailPool::RemoveThumbnailsNeedingRedraw(const TArray<TSharedPtr<FTrackEditorThumbnail>> & InThumbnails)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063683)

Комментарий исходника

```
Informs the pool that the thumbnails passed in no longer need to be drawn
```

<a id="sym-1066235"></a>

## UE::MoveSceneTools::PreDrawThumbnailSetupSequencer

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackThumbnailUtils.h, строка 18 · prototype

```
void UE::MoveSceneTools::PreDrawThumbnailSetupSequencer(ISequencer & Sequencer,FFrameTime CaptureFrame)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063684)

Комментарий исходника

```
Prepares the sequencer so a thumbnail can be captured from it.
```

<a id="sym-1066236"></a>

## UE::MoveSceneTools::PreDrawThumbnailSetupSequencer

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackThumbnailUtils.h, строка 19 · function

```
void UE::MoveSceneTools::PreDrawThumbnailSetupSequencer(ISequencer & Sequencer,double ThumbnailEvalPosition)
```

AST · строки 19–22

```
21 Вызывает PreDrawThumbnailSetupSequencer(Sequencer, ThumbnailEvalPosition * Sequencer.GetLocalTime().Rate)
```

<a id="sym-1066237"></a>

## UE::MoveSceneTools::PostDrawThumbnailCleanupSequencer

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackThumbnailUtils.h, строка 25 · prototype

```
void UE::MoveSceneTools::PostDrawThumbnailCleanupSequencer(ISequencer & Sequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063685)

Комментарий исходника

```
Cleans up the sequencer from the consequences of PreDrawThumbnailSetupSequencer.
```

<a id="sym-1066238"></a>

## UE::MoveSceneTools::DrawViewportThumbnail

Source/Editor/MovieSceneTools/Public/TrackEditorThumbnail/TrackThumbnailUtils.h, строка 28 · prototype

```
void UE::MoveSceneTools::DrawViewportThumbnail(FRenderTarget & ThumbnailRenderTarget,const FIntPoint & RenderTargetSize,FSceneInterface & Scene,const FMinimalViewInfo & ViewInfo,EThumbnailQuality Quality,const FPostProcessSettings * OverridePostProcessSettings=nullptr)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063686)

Комментарий исходника

```
Renders the thumbnail's render target in the current Scene.
```

<a id="sym-1066239"></a>

## FAudioTrackEditor::FAudioTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 42 · prototype

```
UE_API FAudioTrackEditor::FAudioTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063842)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-1066240"></a>

## FAudioTrackEditor::~FAudioTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 45 · prototype

```
UE_API FAudioTrackEditor::~FAudioTrackEditor()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063843)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1066241"></a>

## FAudioTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 53 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FAudioTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063847)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1066242"></a>

## FAudioTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 59 · prototype

```
UE_API FText FAudioTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063844)

<a id="sym-1066243"></a>

## FAudioTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 60 · prototype

```
UE_API void FAudioTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063845)

<a id="sym-1066244"></a>

## FAudioTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 61 · prototype

```
UE_API void FAudioTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063846)

<a id="sym-1066245"></a>

## FAudioTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 62 · prototype

```
UE_API void FAudioTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063848)

<a id="sym-1066246"></a>

## FAudioTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 63 · prototype

```
UE_API void FAudioTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063849)

<a id="sym-1066247"></a>

## FAudioTrackEditor::BuildOutlinerColumnWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 64 · prototype

```
UE_API TSharedPtr<SWidget> FAudioTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063858)

<a id="sym-1066248"></a>

## FAudioTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 65 · prototype

```
UE_API bool FAudioTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063859)

<a id="sym-1066249"></a>

## FAudioTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 66 · prototype

```
UE_API TSharedRef<ISequencerSection> FAudioTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063857)

<a id="sym-1066250"></a>

## FAudioTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 67 · prototype

```
UE_API bool FAudioTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063850)

<a id="sym-1066251"></a>

## FAudioTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 68 · prototype

```
UE_API bool FAudioTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063851)

<a id="sym-1066252"></a>

## FAudioTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 69 · prototype

```
UE_API const FSlateBrush * FAudioTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063852)

<a id="sym-1066253"></a>

## FAudioTrackEditor::IsResizable

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 70 · prototype

```
UE_API bool FAudioTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063853)

<a id="sym-1066254"></a>

## FAudioTrackEditor::Resize

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 71 · prototype

```
UE_API void FAudioTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063854)

<a id="sym-1066255"></a>

## FAudioTrackEditor::OnAllowDrop

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 72 · prototype

```
UE_API bool FAudioTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063855)

<a id="sym-1066256"></a>

## FAudioTrackEditor::OnDrop

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 73 · prototype

```
UE_API FReply FAudioTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063856)

<a id="sym-1066257"></a>

## FAudioTrackEditor::AddNewSound

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 78 · prototype

```
UE_API FKeyPropertyResult FAudioTrackEditor::AddNewSound(FFrameNumber KeyTime,class USoundBase * Sound,UMovieSceneAudioTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063860)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in HandleAssetAdded for sounds
```

<a id="sym-1066258"></a>

## FAudioTrackEditor::AddNewAttachedSound

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 81 · prototype

```
UE_API FKeyPropertyResult FAudioTrackEditor::AddNewAttachedSound(FFrameNumber KeyTime,class USoundBase * Sound,UMovieSceneAudioTrack * Track,TArray<TWeakObjectPtr<UObject>> ObjectsToAttachTo)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063861)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in HandleAssetAdded for attached sounds
```

<a id="sym-1066259"></a>

## FAudioTrackEditor::HandleAddAudioTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 86 · prototype

```
UE_API void FAudioTrackEditor::HandleAddAudioTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063862)

Комментарий исходника

```
Callback for executing the "Add Audio Track" menu entry.
```

<a id="sym-1066260"></a>

## FAudioTrackEditor::HandleAddAttachedAudioTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 89 · prototype

```
UE_API void FAudioTrackEditor::HandleAddAttachedAudioTrackMenuEntryExecute(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063863)

Комментарий исходника

```
Callback for executing the "Add Audio Track" menu entry on an actor
```

<a id="sym-1066261"></a>

## FAudioTrackEditor::BuildAudioSubMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 92 · prototype

```
UE_API TSharedRef<SWidget> FAudioTrackEditor::BuildAudioSubMenu(FOnAssetSelected OnAssetSelected,FOnAssetEnterPressed OnAssetEnterPressed)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063864)

Комментарий исходника

```
Audio sub menu
```

<a id="sym-1066262"></a>

## FAudioTrackEditor::OnAudioAssetSelected

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 95 · prototype

```
UE_API void FAudioTrackEditor::OnAudioAssetSelected(const FAssetData & AssetData,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063865)

Комментарий исходника

```
Audio asset selected
```

<a id="sym-1066263"></a>

## FAudioTrackEditor::OnAudioAssetEnterPressed

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 98 · prototype

```
UE_API void FAudioTrackEditor::OnAudioAssetEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063866)

Комментарий исходника

```
Audio asset enter pressed
```

<a id="sym-1066264"></a>

## FAudioTrackEditor::OnAttachedAudioAssetSelected

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 101 · prototype

```
UE_API void FAudioTrackEditor::OnAttachedAudioAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063867)

Комментарий исходника

```
Attached audio asset selected
```

<a id="sym-1066265"></a>

## FAudioTrackEditor::OnAttachedAudioEnterPressed

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 104 · prototype

```
UE_API void FAudioTrackEditor::OnAttachedAudioEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063868)

Комментарий исходника

```
Attached audio asset enter pressed
```

<a id="sym-1066266"></a>

## FAudioTrackEditor::RegisterMovieSceneChangedDelegate

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 107 · prototype

```
UE_API void FAudioTrackEditor::RegisterMovieSceneChangedDelegate()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063869)

Комментарий исходника

```
Registers a delegate with the sequencer for monitoring edits
```

<a id="sym-1066267"></a>

## FAudioTrackEditor::OnMovieSceneDataChanged

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 110 · prototype

```
UE_API void FAudioTrackEditor::OnMovieSceneDataChanged(EMovieSceneDataChangeType InChangeType)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063870)

Комментарий исходника

```
Movie Scene Data Changed Delegate
```

<a id="sym-1066268"></a>

## FAudioTrackEditor::SequenceContainsAudioTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 113 · prototype

```
UE_API bool FAudioTrackEditor::SequenceContainsAudioTrack(const UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063871)

Комментарий исходника

```
Returns true if the given Sequence or any subsequence contains an audio track
```

<a id="sym-1066269"></a>

## FAudioTrackEditor::CheckSequenceClockSource

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 116 · prototype

```
UE_API bool FAudioTrackEditor::CheckSequenceClockSource()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063872)

Комментарий исходника

```
Will return true if a sequence contains an audio track and the user was notified about the potential clock source issue
```

<a id="sym-1066270"></a>

## FAudioTrackEditor::PromptUserForClockSource

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 119 · prototype

```
UE_API void FAudioTrackEditor::PromptUserForClockSource()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063873)

Комментарий исходника

```
Prompts user and potentially modifies settings pref USequencerSettings::bAutoSelectAudioClockSource
```

<a id="sym-1066271"></a>

## FAudioTrackEditor::SetClockSoureToAudioClock

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 122 · prototype

```
UE_API void FAudioTrackEditor::SetClockSoureToAudioClock()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063874)

Комментарий исходника

```
Sets the clock source for the given sequence to use the audio clock
```

<a id="sym-1066272"></a>

## FAudioSection::FAudioSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 140 · prototype

```
UE_API FAudioSection::FAudioSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063827)

Комментарий исходника

```
Constructor.
```

<a id="sym-1066273"></a>

## FAudioSection::~FAudioSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 143 · prototype

```
UE_API FAudioSection::~FAudioSection()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063828)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1066274"></a>

## FAudioSection::GetSectionObject

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 149 · prototype

```
UE_API UMovieSceneSection * FAudioSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063829)

<a id="sym-1066275"></a>

## FAudioSection::GetSectionTitle

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 150 · prototype

```
UE_API FText FAudioSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063830)

<a id="sym-1066276"></a>

## FAudioSection::GetSectionToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 151 · prototype

```
UE_API FText FAudioSection::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063831)

<a id="sym-1066277"></a>

## FAudioSection::GetSectionHeight

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 152 · prototype

```
UE_API float FAudioSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063832)

<a id="sym-1066278"></a>

## FAudioSection::OnPaintSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 153 · prototype

```
UE_API int32 FAudioSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063833)

<a id="sym-1066279"></a>

## FAudioSection::Tick

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 154 · prototype

```
UE_API void FAudioSection::Tick(const FGeometry & AllottedGeometry,const FGeometry & ParentGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063834)

<a id="sym-1066280"></a>

## FAudioSection::BeginResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 155 · prototype

```
UE_API void FAudioSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063835)

<a id="sym-1066281"></a>

## FAudioSection::ResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 156 · prototype

```
UE_API void FAudioSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063836)

<a id="sym-1066282"></a>

## FAudioSection::BeginSlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 157 · prototype

```
UE_API void FAudioSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063837)

<a id="sym-1066283"></a>

## FAudioSection::SlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 158 · prototype

```
UE_API void FAudioSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063838)

<a id="sym-1066284"></a>

## FAudioSection::GetSectionTime

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 159 · prototype

```
UE_API TOptional<FFrameTime> FAudioSection::GetSectionTime(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063839)

<a id="sym-1066285"></a>

## FAudioSection::CustomizePropertiesDetailsView

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 160 · prototype

```
UE_API void FAudioSection::CustomizePropertiesDetailsView(TSharedRef<IDetailsView> DetailsView,const FSequencerSectionPropertyDetailsViewCustomizationParams & InParams) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063840)

<a id="sym-1066286"></a>

## FAudioSection::RegenerateWaveforms

Source/Editor/MovieSceneTools/Public/TrackEditors/AudioTrackEditor.h, строка 165 · prototype

```
UE_API void FAudioSection::RegenerateWaveforms(TRange<float> DrawRange,int32 XOffset,int32 XSize,const FColor & ColorTint,float DisplayScale)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063841)

Комментарий исходника

```
Re-creates the texture used to preview the waveform.
```

<a id="sym-1066287"></a>

## FBindingLifetimeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 43 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FBindingLifetimeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063875)

Комментарий исходника

```
Factory function to create an instance of this class (called by a sequencer).

@param InSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1066288"></a>

## FBindingLifetimeTrackEditor::FBindingLifetimeTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 52 · prototype

```
UE_API FBindingLifetimeTrackEditor::FBindingLifetimeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063876)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1066289"></a>

## FBindingLifetimeTrackEditor::CreateNewSection

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 54 · prototype

```
UE_API void FBindingLifetimeTrackEditor::CreateNewSection(UMovieSceneTrack * Track,bool bSelect)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063878)

<a id="sym-1066290"></a>

## FBindingLifetimeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 60 · prototype

```
UE_API FText FBindingLifetimeTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063879)

<a id="sym-1066291"></a>

## FBindingLifetimeTrackEditor::AddTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 62 · prototype

```
UE_API UMovieSceneTrack * FBindingLifetimeTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063880)

<a id="sym-1066292"></a>

## FBindingLifetimeTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 63 · prototype

```
UE_API void FBindingLifetimeTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063881)

<a id="sym-1066293"></a>

## FBindingLifetimeTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 65 · prototype

```
UE_API TSharedPtr<SWidget> FBindingLifetimeTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063886)

<a id="sym-1066294"></a>

## FBindingLifetimeTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 67 · function

```
bool FBindingLifetimeTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1066295"></a>

## FBindingLifetimeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 68 · prototype

```
UE_API bool FBindingLifetimeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063882)

<a id="sym-1066296"></a>

## FBindingLifetimeTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 69 · prototype

```
UE_API bool FBindingLifetimeTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063883)

<a id="sym-1066297"></a>

## FBindingLifetimeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 71 · prototype

```
UE_API TSharedRef<ISequencerSection> FBindingLifetimeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063877)

<a id="sym-1066298"></a>

## FBindingLifetimeTrackEditor::HandleAddBindingLifetimeTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 76 · prototype

```
UE_API void FBindingLifetimeTrackEditor::HandleAddBindingLifetimeTrackMenuEntryExecute(TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063884)

Комментарий исходника

```
Callback for executing the "Add Binding Lifetime Track" menu entry.
```

<a id="sym-1066299"></a>

## FBindingLifetimeTrackEditor::CanAddBindingLifetimeTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/BindingLifetimeTrackEditor.h, строка 77 · prototype

```
UE_API bool FBindingLifetimeTrackEditor::CanAddBindingLifetimeTrack(FGuid ObjectBinding) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063885)

<a id="sym-1066300"></a>

## FCinematicShotTrackEditor::FCinematicShotTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 36 · prototype

```
UE_API FCinematicShotTrackEditor::FCinematicShotTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064114)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1066301"></a>

## FCinematicShotTrackEditor::~FCinematicShotTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 39 · prototype

```
FCinematicShotTrackEditor::~FCinematicShotTrackEditor()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066302"></a>

## FCinematicShotTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 47 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FCinematicShotTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064115)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer .

@param OwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1066303"></a>

## FCinematicShotTrackEditor::GetCinematicShotCamera

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 50 · prototype

```
UE_API TWeakObjectPtr<AActor> FCinematicShotTrackEditor::GetCinematicShotCamera() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064116)

<a id="sym-1066304"></a>

## FCinematicShotTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 55 · prototype

```
UE_API FText FCinematicShotTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064117)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1066305"></a>

## FCinematicShotTrackEditor::BuildOutlinerColumnWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 56 · prototype

```
UE_API TSharedPtr<SWidget> FCinematicShotTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064118)

<a id="sym-1066306"></a>

## FCinematicShotTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 57 · prototype

```
UE_API TSharedRef<ISequencerSection> FCinematicShotTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064119)

<a id="sym-1066307"></a>

## FCinematicShotTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 58 · prototype

```
UE_API bool FCinematicShotTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064120)

<a id="sym-1066308"></a>

## FCinematicShotTrackEditor::Tick

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 59 · prototype

```
UE_API void FCinematicShotTrackEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064121)

<a id="sym-1066309"></a>

## FCinematicShotTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 60 · prototype

```
UE_API void FCinematicShotTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064122)

<a id="sym-1066310"></a>

## FCinematicShotTrackEditor::RenderShots

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 67 · prototype

```
UE_API void FCinematicShotTrackEditor::RenderShots(const TArray<UMovieSceneCinematicShotSection * > & Sections)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064123)

Комментарий исходника

```
Render shots. 

@param Sections The sections to render
```

<a id="sym-1066311"></a>

## FCinematicShotTrackEditor::GetSubTrackName

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 72 · prototype

```
UE_API FText FCinematicShotTrackEditor::GetSubTrackName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064124)

Комментарий исходника

```
FSubTrackEditor interface
```

<a id="sym-1066312"></a>

## FCinematicShotTrackEditor::GetSubTrackToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 73 · prototype

```
UE_API FText FCinematicShotTrackEditor::GetSubTrackToolTip() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064125)

<a id="sym-1066313"></a>

## FCinematicShotTrackEditor::GetSubTrackBrushName

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 74 · prototype

```
UE_API FName FCinematicShotTrackEditor::GetSubTrackBrushName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064126)

<a id="sym-1066314"></a>

## FCinematicShotTrackEditor::GetSubSectionDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 75 · prototype

```
UE_API FString FCinematicShotTrackEditor::GetSubSectionDisplayName(const UMovieSceneSubSection * Section) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064127)

<a id="sym-1066315"></a>

## FCinematicShotTrackEditor::GetDefaultSubsequenceName

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 76 · prototype

```
UE_API FString FCinematicShotTrackEditor::GetDefaultSubsequenceName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064128)

<a id="sym-1066316"></a>

## FCinematicShotTrackEditor::GetDefaultSubsequenceDirectory

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 77 · prototype

```
UE_API FString FCinematicShotTrackEditor::GetDefaultSubsequenceDirectory() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064129)

<a id="sym-1066317"></a>

## FCinematicShotTrackEditor::GetSubTrackClass

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 78 · prototype

```
UE_API TSubclassOf<UMovieSceneSubTrack> FCinematicShotTrackEditor::GetSubTrackClass() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064130)

<a id="sym-1066318"></a>

## FCinematicShotTrackEditor::HandleAddSubTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 82 · prototype

```
UE_API bool FCinematicShotTrackEditor::HandleAddSubTrackMenuEntryCanExecute() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064131)

<a id="sym-1066319"></a>

## FCinematicShotTrackEditor::CanHandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 83 · prototype

```
UE_API bool FCinematicShotTrackEditor::CanHandleAssetAdded(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064132)

<a id="sym-1066320"></a>

## FCinematicShotTrackEditor::AreShotsLocked

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 88 · prototype

```
UE_API ECheckBoxState FCinematicShotTrackEditor::AreShotsLocked() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064133)

Комментарий исходника

```
Delegate for shots button lock state
```

<a id="sym-1066321"></a>

## FCinematicShotTrackEditor::OnLockShotsClicked

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 91 · prototype

```
UE_API void FCinematicShotTrackEditor::OnLockShotsClicked(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064134)

Комментарий исходника

```
Delegate for locked shots button
```

<a id="sym-1066322"></a>

## FCinematicShotTrackEditor::GetLockShotsToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 94 · prototype

```
UE_API FText FCinematicShotTrackEditor::GetLockShotsToolTip() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064135)

Комментарий исходника

```
Delegate for shots button lock tooltip
```

<a id="sym-1066323"></a>

## FCinematicShotTrackEditor::ImportEDL

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 97 · prototype

```
UE_API void FCinematicShotTrackEditor::ImportEDL()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064137)

Комментарий исходника

```
Callback for ImportEDL.
```

<a id="sym-1066324"></a>

## FCinematicShotTrackEditor::ExportEDL

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 100 · prototype

```
UE_API void FCinematicShotTrackEditor::ExportEDL()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064138)

Комментарий исходника

```
Callback for ExportEDL.
```

<a id="sym-1066325"></a>

## FCinematicShotTrackEditor::ImportFCPXML

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 103 · prototype

```
UE_API void FCinematicShotTrackEditor::ImportFCPXML()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064139)

Комментарий исходника

```
Callback for ImportFCPXML.
```

<a id="sym-1066326"></a>

## FCinematicShotTrackEditor::ExportFCPXML

Source/Editor/MovieSceneTools/Public/TrackEditors/CinematicShotTrackEditor.h, строка 106 · prototype

```
UE_API void FCinematicShotTrackEditor::ExportFCPXML()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064140)

Комментарий исходника

```
Callback for ExportFCPXML.
```

<a id="sym-1066327"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FCommonAnimationTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 55 · prototype

```
UE_API UE::Sequencer::FCommonAnimationTrackEditor::FCommonAnimationTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064215)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-1066328"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::~FCommonAnimationTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 58 · prototype

```
UE::Sequencer::FCommonAnimationTrackEditor::~FCommonAnimationTrackEditor()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066329"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AddReferencedObjects

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 61 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064218)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-1066330"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetReferencerName

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 62 · function

```
FString UE::Sequencer::FCommonAnimationTrackEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCommonAnimationTrackEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("FCommonAnimationTrackEditor")
```

<a id="sym-1066331"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 72 · prototype

```
UE_API USkeletalMeshComponent * UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064209)

<a id="sym-1066332"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 73 · prototype

```
UE_API USkeleton * UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064210)

<a id="sym-1066333"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AcquireAllBoundSkeletalMeshObjectsFromObjectGuid

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 74 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::AcquireAllBoundSkeletalMeshObjectsFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr,TArray<USkeletalMeshComponent * > & OutSkelMeshComponents,TArray<FGuid> & OutBindingIds)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064208)

<a id="sym-1066334"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 80 · prototype

```
UE_API FText UE::Sequencer::FCommonAnimationTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064221)

<a id="sym-1066335"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingContextMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 81 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingContextMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064222)

<a id="sym-1066336"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 82 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064258)

<a id="sym-1066337"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 83 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064247)

<a id="sym-1066338"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 88 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064220)

<a id="sym-1066339"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 89 · prototype

```
UE_API TSharedRef<ISequencerSection> UE::Sequencer::FCommonAnimationTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064219)

<a id="sym-1066340"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 90 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FCommonAnimationTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064269)

<a id="sym-1066341"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnAllowDrop

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 91 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064270)

<a id="sym-1066342"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnDrop

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 92 · prototype

```
UE_API FReply UE::Sequencer::FCommonAnimationTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064271)

<a id="sym-1066343"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 93 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064216)

<a id="sym-1066344"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 94 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064217)

<a id="sym-1066345"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ShouldActivateSkeletalAnimEditMode

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 100 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::ShouldActivateSkeletalAnimEditMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1066346"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetTrackClass

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 102 · prototype

```
TSubclassOf<UMovieSceneCommonAnimationTrack> UE::Sequencer::FCommonAnimationTrackEditor::GetTrackClass() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066347"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildAddAnimationSubMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 105 · prototype

```
UE_API TSharedRef<SWidget> UE::Sequencer::FCommonAnimationTrackEditor::BuildAddAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064261)

Комментарий исходника

```
Animation sub menu
```

<a id="sym-1066348"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildAnimationSubMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 106 · prototype

```
UE_API TSharedRef<SWidget> UE::Sequencer::FCommonAnimationTrackEditor::BuildAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064262)

<a id="sym-1066349"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AddAnimationSubMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 107 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::AddAnimationSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,USkeleton * Skeleton,UMovieSceneTrack * Track,int32 RowIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064264)

<a id="sym-1066350"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FilterAnimSequences

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 110 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064265)

Комментарий исходника

```
Filter only compatible skeletons
```

<a id="sym-1066351"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ShouldFilterAsset

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 113 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::ShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064263)

Комментарий исходника

```
Animation sub menu filter function
```

<a id="sym-1066352"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetSelected

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 116 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,int32 RowIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064266)

Комментарий исходника

```
Animation asset selected
```

<a id="sym-1066353"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetEnterPressed

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 119 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,int32 RowIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064267)

Комментарий исходника

```
Animation asset enter pressed
```

<a id="sym-1066354"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 122 · prototype

```
UE_API FKeyPropertyResult UE::Sequencer::FCommonAnimationTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UAnimSequenceBase * AnimSequence,UMovieSceneTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064268)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-1066355"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 125 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064255)

Комментарий исходника

```
Construct the binding menu
```

<a id="sym-1066356"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleCreateAnimationSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 128 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::HandleCreateAnimationSequence(USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,FGuid Binding,bool bCeateSoftLink)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064229)

Комментарий исходника

```
Callback to Create the Animation Asset, pop open the dialog
```

<a id="sym-1066357"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreateAnimationSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 131 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::CreateAnimationSequence(const TArray<UObject * > NewAssets,USkeletalMeshComponent * SkelMeshComp,FGuid Binding,bool bCreateSoftLink)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064227)

Комментарий исходника

```
Callback to Creae the Animation Asset after getting the name
```

<a id="sym-1066358"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OpenLinkedAnimSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 134 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OpenLinkedAnimSequence(FGuid Binding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064230)

Комментарий исходника

```
Open the linked Anim Sequence
```

<a id="sym-1066359"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 137 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequence(FGuid Binding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064249)

Комментарий исходника

```
Can Open the linked Anim Sequence
```

<a id="sym-1066360"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleDeleteLinkedAnimSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 140 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::HandleDeleteLinkedAnimSequence(FGuid Binding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064251)

Комментарий исходника

```
Resolve the linked AnimSequence for the given binding and unlink it from the LevelSequence
```

<a id="sym-1066361"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanDeleteLinkedAnimSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 143 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::CanDeleteLinkedAnimSequence(FGuid Binding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064250)

Комментарий исходника

```
Whether a linked AnimSequence exists for the given binding
```

<a id="sym-1066362"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequences

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 146 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequences(TArray<FGuid> Bindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064248)

Комментарий исходника

```
If we can open a linked anim sequence on any binding
```

<a id="sym-1066363"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HasNoLinkedTracks

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 149 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::HasNoLinkedTracks(TArray<FGuid> Bindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064243)

Комментарий исходника

```
If we can isolate baked anim tracks since they exists
```

<a id="sym-1066364"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HasAutoBakedLinkedTracks

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 152 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::HasAutoBakedLinkedTracks(TArray<FGuid> Bindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064244)

Комментарий исходника

```
Whether any binding has a linked track with bAutoBake == true
```

<a id="sym-1066365"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleRemoveAutoBake

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 155 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::HandleRemoveAutoBake(TArray<FGuid> Bindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064253)

Комментарий исходника

```
Remove all auto-baked linked sequences and the linked anim track for each binding
```

<a id="sym-1066366"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreateLinkedAnimationSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 162 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::CreateLinkedAnimationSequence(USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,FGuid Binding,bool bCreateSoftLink)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064234)

Комментарий исходника

```
Create a linked animation sequence for the binding. Used by linked anim track providers.
```

<a id="sym-1066367"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::UnlinkLinkedAnimSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 165 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::UnlinkLinkedAnimSequence(UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064252)

Комментарий исходника

```
Remove the bidirectional link between an AnimSequence and its owning LevelSequence.
```

<a id="sym-1066368"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::DeleteLinkedAnimTrackForBinding

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 169 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::DeleteLinkedAnimTrackForBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bOnlyAutoBaked)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064254)

Комментарий исходника

```
Remove linked AnimSequence link(s) and the LinkedAnimTrack for the given binding.
 If bOnlyAutoBaked is true, only removes items where bAutoBake == true.
```

<a id="sym-1066369"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimSequences

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 171 · prototype

```
UE_API TArray<FLevelSequenceAnimSequenceLinkItem * > UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimSequences(const TWeakPtr<ISequencer> & InSequencer,FGuid Binding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064235)

<a id="sym-1066370"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 174 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bIsolate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064239)

Комментарий исходника

```
isolate the linked anim track by muting other tracks here, return true if items were changed
```

<a id="sym-1066371"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::UpdateLinkedAnimSectionRange

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 177 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064224)

Комментарий исходника

```
update linked anim sections ranges after bake in case playback range changed
```

<a id="sym-1066372"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetOrCreateLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 181 · prototype

```
UE_API UMovieSceneTrack * UE::Sequencer::FCommonAnimationTrackEditor::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064238)

Комментарий исходника

```
Find or create the linked animation track for the given binding. If none exists, creates the
 necessary track structure, linked anim sequence, section, and disables evaluation on the track.
```

<a id="sym-1066373"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FindProviderForBinding

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 185 · prototype

```
UE_API IMovieSceneLinkedAnimTrackProvider * UE::Sequencer::FCommonAnimationTrackEditor::FindProviderForBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064231)

Комментарий исходника

```
Find the first linked anim track provider that can handle this binding.
```

<a id="sym-1066374"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTracks

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 188 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTracks(const TWeakPtr<ISequencer> & InSequencer,TArray<FGuid> Bindings,bool bIsolate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064242)

Комментарий исходника

```
If bIsolate is true it will activate any linked and autobaked anim tracks, and deactivate control rig or non linked anim tracks, if false does opposite
```

<a id="sym-1066375"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ConfigureAutoBake

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 191 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::ConfigureAutoBake(const TWeakPtr<ISequencer> & InSequencer,TArray<FGuid> Bindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064241)

Комментарий исходника

```
Set up auto-bake recorders for any linked anim sequences on the given bindings.
```

<a id="sym-1066376"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FindEmptyAnimationTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 194 · prototype

```
UE_API UMovieSceneSkeletalAnimationTrack * UE::Sequencer::FCommonAnimationTrackEditor::FindEmptyAnimationTrack(FGuid BindingID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064233)

Комментарий исходника

```
Find an empty skeletal animation track on the binding. Used by linked anim track providers.
```

<a id="sym-1066377"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::SaveAnimSequenceLink

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 199 · prototype

```
void UE::Sequencer::FCommonAnimationTrackEditor::SaveAnimSequenceLink(FLevelSequenceAnimSequenceLinkItem & Item)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064223)

Комментарий исходника

```
save link
```

<a id="sym-1066378"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 200 · prototype

```
UMovieSceneTrack * UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimTrack(FGuid Binding,bool bCreateIfMissing)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064240)

<a id="sym-1066379"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::IsLinkedAnimTrackIsolated

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 202 · prototype

```
ECheckBoxState UE::Sequencer::FCommonAnimationTrackEditor::IsLinkedAnimTrackIsolated(FGuid ObjectGuid) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064245)

<a id="sym-1066380"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnIsolateAnimTrackClicked

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 203 · prototype

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnIsolateAnimTrackClicked(ECheckBoxState NewState,FGuid ObjectGuid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064246)

<a id="sym-1066381"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreatePoseAsset

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 208 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::CreatePoseAsset(const TArray<UObject * > NewAssets,FGuid InObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064211)

Комментарий исходника

```
Was part of the thesection but should be at the track level since it takes the final blended result at the current time, not the section instance value
```

<a id="sym-1066382"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleCreatePoseAsset

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 209 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::HandleCreatePoseAsset(FGuid InObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064213)

<a id="sym-1066383"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanCreatePoseAsset

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 210 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationTrackEditor::CanCreatePoseAsset(FGuid InObjectBinding) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064214)

<a id="sym-1066384"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerSaved

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 220 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerSaved(ISequencer & InSequence)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064225)

<a id="sym-1066385"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerDataChanged

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 222 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064226)

<a id="sym-1066386"></a>

## UE::Sequencer::FCommonAnimationSection::FCommonAnimationSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 234 · prototype

```
UE_API UE::Sequencer::FCommonAnimationSection::FCommonAnimationSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064163)

Комментарий исходника

```
Constructor.
```

<a id="sym-1066387"></a>

## UE::Sequencer::FCommonAnimationSection::~FCommonAnimationSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 237 · prototype

```
UE_API UE::Sequencer::FCommonAnimationSection::~FCommonAnimationSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064164)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1066388"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionObject

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 243 · prototype

```
UE_API UMovieSceneSection * UE::Sequencer::FCommonAnimationSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064167)

<a id="sym-1066389"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionTitle

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 244 · prototype

```
UE_API FText UE::Sequencer::FCommonAnimationSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064168)

<a id="sym-1066390"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 245 · prototype

```
UE_API FText UE::Sequencer::FCommonAnimationSection::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064169)

<a id="sym-1066391"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionTime

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 246 · prototype

```
UE_API TOptional<FFrameTime> UE::Sequencer::FCommonAnimationSection::GetSectionTime(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064170)

<a id="sym-1066392"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionHeight

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 247 · prototype

```
UE_API float UE::Sequencer::FCommonAnimationSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064171)

<a id="sym-1066393"></a>

## UE::Sequencer::FCommonAnimationSection::GetContentPadding

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 248 · prototype

```
UE_API FMargin UE::Sequencer::FCommonAnimationSection::GetContentPadding() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064172)

<a id="sym-1066394"></a>

## UE::Sequencer::FCommonAnimationSection::OnPaintSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 249 · prototype

```
UE_API int32 UE::Sequencer::FCommonAnimationSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064173)

<a id="sym-1066395"></a>

## UE::Sequencer::FCommonAnimationSection::BeginResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 250 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064176)

<a id="sym-1066396"></a>

## UE::Sequencer::FCommonAnimationSection::ResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 251 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064177)

<a id="sym-1066397"></a>

## UE::Sequencer::FCommonAnimationSection::BeginSlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 252 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064178)

<a id="sym-1066398"></a>

## UE::Sequencer::FCommonAnimationSection::SlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 253 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064179)

<a id="sym-1066399"></a>

## UE::Sequencer::FCommonAnimationSection::CustomizePropertiesDetailsView

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 254 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::CustomizePropertiesDetailsView(TSharedRef<IDetailsView> DetailsView,const FSequencerSectionPropertyDetailsViewCustomizationParams & InParams) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064181)

<a id="sym-1066400"></a>

## UE::Sequencer::FCommonAnimationSection::BeginDilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 255 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::BeginDilateSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064165)

<a id="sym-1066401"></a>

## UE::Sequencer::FCommonAnimationSection::DilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 256 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064166)

<a id="sym-1066402"></a>

## UE::Sequencer::FCommonAnimationSection::RequestDeleteKeyArea

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 257 · prototype

```
UE_API bool UE::Sequencer::FCommonAnimationSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064180)

<a id="sym-1066403"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 258 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064183)

<a id="sym-1066404"></a>

## UE::Sequencer::FCommonAnimationSection::ShouldShowLegacyBoneMatching

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 262 · function

```
bool UE::Sequencer::FCommonAnimationSection::ShouldShowLegacyBoneMatching() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 262–262

```
262 Возвращает true
```

<a id="sym-1066405"></a>

## UE::Sequencer::FCommonAnimationSection::FindBestBlendSection

Source/Editor/MovieSceneTools/Public/TrackEditors/CommonAnimationTrackEditor.h, строка 265 · prototype

```
UE_API void UE::Sequencer::FCommonAnimationSection::FindBestBlendSection(FGuid InObjectBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1066406"></a>

## FCustomPrimitiveDataTrackEditor::FCustomPrimitiveDataTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 31 · prototype

```
UE_API FCustomPrimitiveDataTrackEditor::FCustomPrimitiveDataTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064272)

Комментарий исходника

```
Constructor.
```

<a id="sym-1066407"></a>

## FCustomPrimitiveDataTrackEditor::~FCustomPrimitiveDataTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 34 · prototype

```
FCustomPrimitiveDataTrackEditor::~FCustomPrimitiveDataTrackEditor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066408"></a>

## FCustomPrimitiveDataTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 36 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FCustomPrimitiveDataTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064298)

<a id="sym-1066409"></a>

## FCustomPrimitiveDataTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 42 · prototype

```
UE_API FText FCustomPrimitiveDataTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064274)

<a id="sym-1066410"></a>

## FCustomPrimitiveDataTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 43 · prototype

```
UE_API TSharedPtr<SWidget> FCustomPrimitiveDataTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064275)

<a id="sym-1066411"></a>

## FCustomPrimitiveDataTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 44 · prototype

```
UE_API TSharedRef<ISequencerSection> FCustomPrimitiveDataTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064273)

<a id="sym-1066412"></a>

## FCustomPrimitiveDataTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 45 · prototype

```
UE_API bool FCustomPrimitiveDataTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064299)

<a id="sym-1066413"></a>

## FCustomPrimitiveDataTrackEditor::GetDefaultExpansionState

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 46 · prototype

```
UE_API bool FCustomPrimitiveDataTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064300)

<a id="sym-1066414"></a>

## FCustomPrimitiveDataTrackEditor::ExtendObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 47 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064301)

<a id="sym-1066415"></a>

## FCustomPrimitiveDataTrackEditor::OnGetAddMenuContent

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 55 · prototype

```
UE_API TSharedRef<SWidget> FCustomPrimitiveDataTrackEditor::OnGetAddMenuContent(FGuid ObjectBinding,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,int32 TrackInsertRowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064276)

Комментарий исходника

```
Provides the contents of the outliner edit widget
```

<a id="sym-1066416"></a>

## FCustomPrimitiveDataTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 58 · prototype

```
UE_API TSharedRef<SWidget> FCustomPrimitiveDataTrackEditor::OnGetAddParameterMenuContent(FGuid ObjectBinding,UMovieSceneCustomPrimitiveDataTrack * CPDTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064277)

Комментарий исходника

```
Provides the contents of the add parameter menu.
```

<a id="sym-1066417"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 61 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,UMovieSceneCustomPrimitiveDataTrack * CPDTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064278)

Комментарий исходника

```
Provides the contents of the add parameter menu.
```

<a id="sym-1066418"></a>

## FCustomPrimitiveDataTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 68 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::AddScalarParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064293)

Комментарий исходника

```
Adds a scalar parameter and initial key to a custom primitive data track.
@param ObjectBinding The object binding which owns the custom primitive data track.
@param CPDTrack The track in which to look for sections to add the parameter to.
@param PrimitiveDataIndex The index for the primitive data to animate
```

<a id="sym-1066419"></a>

## FCustomPrimitiveDataTrackEditor::AddVector2DParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 75 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::AddVector2DParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064294)

Комментарий исходника

```
Adds a Vector2D parameter and initial key to a custom primitive data track.
@param ObjectBinding The object binding which owns the custom primitive data track.
@param CPDTrack The track in which to look for sections to add the parameter to.
@param PrimitiveDataStartIndex The start index in primitive data where we are animating a Vector2D
```

<a id="sym-1066420"></a>

## FCustomPrimitiveDataTrackEditor::AddVectorParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 82 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::AddVectorParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064295)

Комментарий исходника

```
Adds a Vector parameter and initial key to a custom primitive data track.
@param ObjectBinding The object binding which owns the custom primitive data track.
@param CPDTrack The track in which to look for sections to add the parameter to.
@param PrimitiveDataStartIndex The start index in primitive data where we are animating a Vector
```

<a id="sym-1066421"></a>

## FCustomPrimitiveDataTrackEditor::AddColorParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 89 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::AddColorParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064296)

Комментарий исходника

```
Adds a color parameter and initial key to a custom primitive data track.
@param ObjectBinding The object binding which owns the custom primitive data track.
@param CPDTrack The track in which to look for sections to add the parameter to.
@param PrimitiveDataStartIndex The start index in primitive data where we are animating a Color
```

<a id="sym-1066422"></a>

## FCustomPrimitiveDataTrackEditor::CanAddParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 94 · prototype

```
UE_API bool FCustomPrimitiveDataTrackEditor::CanAddParameter(UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate,int ParameterSize)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064297)

Комментарий исходника

```
Returns whether we can add a parameter starting at this index of size ParameterSize. 
Will return false if another parameter added overlaps that index.
```

<a id="sym-1066423"></a>

## FCustomPrimitiveDataTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 96 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064302)

<a id="sym-1066424"></a>

## FCustomPrimitiveDataTrackEditor::HandleAddCustomPrimitiveDataTrackExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/CustomPrimitiveDataTrackEditor.h, строка 98 · prototype

```
UE_API void FCustomPrimitiveDataTrackEditor::HandleAddCustomPrimitiveDataTrackExecute(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064303)

<a id="sym-1066425"></a>

## FMaterialTrackEditor::FMaterialTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 33 · prototype

```
UE_API FMaterialTrackEditor::FMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064480)

Комментарий исходника

```
Constructor.
```

<a id="sym-1066426"></a>

## FMaterialTrackEditor::~FMaterialTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 36 · prototype

```
FMaterialTrackEditor::~FMaterialTrackEditor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066427"></a>

## FMaterialTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 42 · prototype

```
UE_API FText FMaterialTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064482)

<a id="sym-1066428"></a>

## FMaterialTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 43 · prototype

```
UE_API TSharedPtr<SWidget> FMaterialTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064483)

<a id="sym-1066429"></a>

## FMaterialTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 44 · prototype

```
UE_API TSharedRef<ISequencerSection> FMaterialTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064481)

<a id="sym-1066430"></a>

## FMaterialTrackEditor::GetMaterialInterfaceForTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 49 · prototype

```
UMaterialInterface * FMaterialTrackEditor::GetMaterialInterfaceForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066431"></a>

## FMaterialTrackEditor::OnGetAddMenuContent

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 54 · prototype

```
UE_API TSharedRef<SWidget> FMaterialTrackEditor::OnGetAddMenuContent(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack,int32 TrackInsertRowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064484)

Комментарий исходника

```
Provides the contents of the outliner edit widget
```

<a id="sym-1066432"></a>

## FMaterialTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 57 · prototype

```
UE_API TSharedRef<SWidget> FMaterialTrackEditor::OnGetAddParameterMenuContent(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064487)

Комментарий исходника

```
Provides the contents of the add parameter menu.
```

<a id="sym-1066433"></a>

## FMaterialTrackEditor::OnBuildAddParameterMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 60 · prototype

```
UE_API void FMaterialTrackEditor::OnBuildAddParameterMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064488)

Комментарий исходника

```
Provides the contents of the add parameter menu.
```

<a id="sym-1066434"></a>

## FMaterialTrackEditor::GetMaterialForTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 63 · prototype

```
UE_API UMaterial * FMaterialTrackEditor::GetMaterialForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064492)

Комментарий исходника

```
Gets a material for a specific object binding and track
```

<a id="sym-1066435"></a>

## FMaterialTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 70 · prototype

```
UE_API void FMaterialTrackEditor::AddScalarParameter(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack,FMaterialParameterInfo ParameterInfo,FString InLayerName,FString InAssetName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064493)

Комментарий исходника

```
Adds a scalar parameter and initial key to a material track.
@param ObjectBinding The object binding which owns the material track.
@param MaterialTrack The track in which to look for sections to add the parameter to.
@param ParameterName The name of the parameter to add an initial key for.
```

<a id="sym-1066436"></a>

## FMaterialTrackEditor::AddColorParameter

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 77 · prototype

```
UE_API void FMaterialTrackEditor::AddColorParameter(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack,FMaterialParameterInfo ParameterInfo,FString InLayerName,FString InAssetName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064494)

Комментарий исходника

```
Adds a color parameter and initial key to a material track.
@param ObjectBinding The object binding which owns the material track.
@param MaterialTrack The track in which to look for sections to add the parameter to.
@param ParameterName The name of the parameter to add an initial key for.
```

<a id="sym-1066437"></a>

## FComponentMaterialTrackEditor::FComponentMaterialTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 89 · prototype

```
FComponentMaterialTrackEditor::FComponentMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064495)

<a id="sym-1066438"></a>

## FComponentMaterialTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 91 · prototype

```
TSharedRef<ISequencerTrackEditor> FComponentMaterialTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064496)

<a id="sym-1066439"></a>

## FComponentMaterialTrackEditor::ExtendObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 96 · prototype

```
void FComponentMaterialTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064505)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1066440"></a>

## FComponentMaterialTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 97 · prototype

```
bool FComponentMaterialTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064502)

<a id="sym-1066441"></a>

## FComponentMaterialTrackEditor::GetDefaultExpansionState

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 98 · prototype

```
bool FComponentMaterialTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064503)

<a id="sym-1066442"></a>

## FComponentMaterialTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 99 · prototype

```
void FComponentMaterialTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064497)

<a id="sym-1066443"></a>

## FComponentMaterialTrackEditor::GetMaterialInterfaceForTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 105 · prototype

```
UMaterialInterface * FComponentMaterialTrackEditor::GetMaterialInterfaceForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064504)

<a id="sym-1066444"></a>

## FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 109 · prototype

```
void FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064506)

<a id="sym-1066445"></a>

## FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 111 · prototype

```
void FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute(USceneComponent * Component,FComponentMaterialInfo MaterialInfo)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064508)

Комментарий исходника

```
Callback for executing the add component material track.
```

<a id="sym-1066446"></a>

## FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/MaterialTrackEditor.h, строка 113 · prototype

```
void FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu(FMenuBuilder & MenuBuilder,class UMovieSceneComponentMaterialTrack * MaterialTrack,class UPrimitiveComponent * Component,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064499)

Комментарий исходника

```
Callback for rebinding a component material track to a different material slot
```

<a id="sym-1066447"></a>

## FBoolPropertyTrackEditor::FBoolPropertyTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/BoolPropertyTrackEditor.h, строка 25 · function

```
FBoolPropertyTrackEditor::FBoolPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 25–27

```
26 Инициализирует — : FPropertyTrackEditor( InSequencer, GetAnimatedPropertyTypes() )
27 Пустое тело функции.
```

<a id="sym-1066448"></a>

## FBoolPropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/BoolPropertyTrackEditor.h, строка 32 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FBoolPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 32–35

```
34 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromPropertyTypeName(NAME_BoolProperty) })
```

<a id="sym-1066449"></a>

## UE::Sequencer::IRegisteredProperty::AppliesToTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 13 · prototype

```
bool UE::Sequencer::IRegisteredProperty::AppliesToTrack(UMovieSceneTrack * Track) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066450"></a>

## UE::Sequencer::IRegisteredProperty::AppliesToSection

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 14 · prototype

```
bool UE::Sequencer::IRegisteredProperty::AppliesToSection(UMovieSceneSection * Section) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1066451"></a>

## UE::Sequencer::IRegisteredProperty::TryMakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 16 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::IRegisteredProperty::TryMakeSectionInterface(UMovieSceneSection * SectionObject,UMovieSceneTrack * Track,const FGuid & ObjectBinding,TWeakPtr<ISequencer> WeakSequencer)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 16–16

```
16 Возвращает nullptr
```

<a id="sym-1066452"></a>

## UE::Sequencer::TRegisteredProperty::TRegisteredProperty

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 23 · function

```
UE::Sequencer::TRegisteredProperty::TRegisteredProperty(MakeSectionInterfacePtr InMakeSectionInterface=nullptr)
```

AST · строки 23–26

```
24 Инициализирует — : MakeSectionInterface(InMakeSectionInterface)
25 Пустое тело функции.
```

<a id="sym-1066453"></a>

## UE::Sequencer::TRegisteredProperty::AppliesToTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 28 · function

```
bool UE::Sequencer::TRegisteredProperty::AppliesToTrack(UMovieSceneTrack * Track) const
```

AST · строки 28–31

```
30 Возвращает Track->IsA<TrackType>()
```

<a id="sym-1066454"></a>

## UE::Sequencer::TRegisteredProperty::AppliesToSection

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 32 · function

```
bool UE::Sequencer::TRegisteredProperty::AppliesToSection(UMovieSceneSection * Section) const
```

AST · строки 32–35

```
34 Возвращает Section->IsA<SectionType>()
```

<a id="sym-1066455"></a>

## UE::Sequencer::TRegisteredProperty::TryMakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 36 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::TRegisteredProperty::TryMakeSectionInterface(UMovieSceneSection * SectionObject,UMovieSceneTrack * Track,const FGuid & ObjectBinding,TWeakPtr<ISequencer> WeakSequencer)
```

AST · строки 36–43

```
38 Если (MakeSectionInterface)
40   Возвращает MakeSectionInterface(SectionObject, Track, ObjectBinding, WeakSequencer)
42 Возвращает nullptr
```

<a id="sym-1066456"></a>

## UE::Sequencer::RegisterPropertyType

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 48 · prototype

```
void UE::Sequencer::RegisterPropertyType(TSharedPtr<IRegisteredProperty> RegisteredProperty)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064649)

<a id="sym-1066457"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 55 · prototype

```
TSharedRef<ISequencerTrackEditor> UE::Sequencer::FRegisteredPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064650)

<a id="sym-1066458"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::FRegisteredPropertyTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 57 · prototype

```
UE::Sequencer::FRegisteredPropertyTrackEditor::FRegisteredPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064651)

<a id="sym-1066459"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 59 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,ISequencer & Sequencer,const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064659)

<a id="sym-1066460"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::RecomposeValue

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 61 · prototype

```
UE::MovieScene::FIntermediatePropertyValue UE::Sequencer::FRegisteredPropertyTrackEditor::RecomposeValue(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,ISequencer & Sequencer,const UE::MovieScene::FIntermediatePropertyValue & InCurrentValue,UObject * AnimatedObject,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064669)

<a id="sym-1066461"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::FindMatchingPropertyDefinition

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 63 · prototype

```
const UE::MovieScene::FPropertyDefinition * UE::Sequencer::FRegisteredPropertyTrackEditor::FindMatchingPropertyDefinition(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064654)

<a id="sym-1066462"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 67 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack(UMovieScenePropertyTrack * NewTrack,FPropertyChangedParams PropertyChangedParams,const UE::MovieScene::FPropertyDefinition * PropertyDefinition)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064663)

<a id="sym-1066463"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 68 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack(UMovieScenePropertyTrack * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064664)

<a id="sym-1066464"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 69 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064658)

<a id="sym-1066465"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 70 · prototype

```
TSharedRef<ISequencerSection> UE::Sequencer::FRegisteredPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064653)

<a id="sym-1066466"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 71 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064665)

<a id="sym-1066467"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 72 · prototype

```
bool UE::Sequencer::FRegisteredPropertyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064652)

<a id="sym-1066468"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::HandlePropertyChanged

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 76 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::HandlePropertyChanged(const FPropertyChangedParams & PropertyChangedParams,const UE::MovieScene::FPropertyDefinition * Property)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064656)

<a id="sym-1066469"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::GetCustomizedTrackClass

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 77 · prototype

```
TSubclassOf<UMovieSceneTrack> UE::Sequencer::FRegisteredPropertyTrackEditor::GetCustomizedTrackClass(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064657)

<a id="sym-1066470"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 78 · prototype

```
FKeyPropertyResult UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty(FFrameNumber KeyTime,FPropertyChangedParams PropertyChangedParams,const UE::MovieScene::FPropertyDefinition * Property)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064660)

<a id="sym-1066471"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::FindPropertyChangedHandler

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 79 · prototype

```
FOnAnimatablePropertyChanged UE::Sequencer::FRegisteredPropertyTrackEditor::FindPropertyChangedHandler(const FProperty *) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064655)

<a id="sym-1066472"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Public/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.h, строка 80 · prototype

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation(UObject * ObjectToKey,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064667)

<a id="sym-1066473"></a>

## FSpawnTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 46 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FSpawnTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064774)

Комментарий исходника

```
Factory function to create an instance of this class (called by a sequencer).

@param InSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1066474"></a>

## FSpawnTrackEditor::FSpawnTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 55 · prototype

```
UE_API FSpawnTrackEditor::FSpawnTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064775)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1066475"></a>

## FSpawnTrackEditor::AddTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 61 · prototype

```
UE_API UMovieSceneTrack * FSpawnTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064777)

<a id="sym-1066476"></a>

## FSpawnTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 62 · prototype

```
UE_API void FSpawnTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064778)

<a id="sym-1066477"></a>

## FSpawnTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 63 · function

```
TSharedPtr<SWidget> FSpawnTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 63–63

```
63 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1066478"></a>

## FSpawnTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 64 · function

```
bool FSpawnTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1066479"></a>

## FSpawnTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 65 · prototype

```
UE_API bool FSpawnTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064780)

<a id="sym-1066480"></a>

## FSpawnTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 66 · prototype

```
UE_API bool FSpawnTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064781)

<a id="sym-1066481"></a>

## FSpawnTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 67 · prototype

```
UE_API TSharedRef<ISequencerSection> FSpawnTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064776)

<a id="sym-1066482"></a>

## FSpawnTrackEditor::HandleAddSpawnTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 72 · prototype

```
UE_API void FSpawnTrackEditor::HandleAddSpawnTrackMenuEntryExecute(TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064782)

Комментарий исходника

```
Callback for executing the "Add Spawn Track" menu entry.
```

<a id="sym-1066483"></a>

## FSpawnTrackEditor::CanAddSpawnTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/SpawnTrackEditor.h, строка 73 · prototype

```
UE_API bool FSpawnTrackEditor::CanAddSpawnTrack(FGuid ObjectBinding) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064783)

<a id="sym-1066484"></a>

## FSubTrackEditor::FSubTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 39 · prototype

```
UE_API FSubTrackEditor::FSubTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064799)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-1066485"></a>

## FSubTrackEditor::~FSubTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 42 · prototype

```
FSubTrackEditor::~FSubTrackEditor()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066486"></a>

## FSubTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 50 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FSubTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064803)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1066487"></a>

## FSubTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 55 · prototype

```
UE_API FText FSubTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064806)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1066488"></a>

## FSubTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 56 · prototype

```
UE_API void FSubTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064807)

<a id="sym-1066489"></a>

## FSubTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 57 · prototype

```
UE_API void FSubTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064800)

<a id="sym-1066490"></a>

## FSubTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 58 · prototype

```
UE_API TSharedPtr<SWidget> FSubTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064801)

<a id="sym-1066491"></a>

## FSubTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 59 · prototype

```
UE_API TSharedRef<ISequencerSection> FSubTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064810)

<a id="sym-1066492"></a>

## FSubTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 60 · prototype

```
UE_API bool FSubTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064812)

<a id="sym-1066493"></a>

## FSubTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 61 · prototype

```
UE_API bool FSubTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064813)

<a id="sym-1066494"></a>

## FSubTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 62 · prototype

```
UE_API bool FSubTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064814)

<a id="sym-1066495"></a>

## FSubTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 63 · prototype

```
UE_API const FSlateBrush * FSubTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064815)

<a id="sym-1066496"></a>

## FSubTrackEditor::OnAllowDrop

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 64 · prototype

```
UE_API bool FSubTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064816)

<a id="sym-1066497"></a>

## FSubTrackEditor::OnDrop

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 65 · prototype

```
UE_API FReply FSubTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064817)

<a id="sym-1066498"></a>

## FSubTrackEditor::IsResizable

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 66 · prototype

```
UE_API bool FSubTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064818)

<a id="sym-1066499"></a>

## FSubTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 67 · prototype

```
UE_API void FSubTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064819)

<a id="sym-1066500"></a>

## FSubTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 68 · prototype

```
UE_API void FSubTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064820)

<a id="sym-1066501"></a>

## FSubTrackEditor::Resize

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 69 · prototype

```
UE_API void FSubTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064821)

<a id="sym-1066502"></a>

## FSubTrackEditor::GetDefaultExpansionState

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 70 · prototype

```
UE_API bool FSubTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064822)

<a id="sym-1066503"></a>

## FSubTrackEditor::HasTransformKeyBindings

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 71 · function

```
bool FSubTrackEditor::HasTransformKeyBindings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1066504"></a>

## FSubTrackEditor::CanAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 72 · prototype

```
UE_API bool FSubTrackEditor::CanAddTransformKeysForSelectedObjects() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064823)

<a id="sym-1066505"></a>

## FSubTrackEditor::OnAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 73 · prototype

```
UE_API void FSubTrackEditor::OnAddTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064825)

<a id="sym-1066506"></a>

## FSubTrackEditor::OnDeleteTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 74 · prototype

```
UE_API void FSubTrackEditor::OnDeleteTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064826)

<a id="sym-1066507"></a>

## FSubTrackEditor::InsertSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 79 · prototype

```
UE_API void FSubTrackEditor::InsertSection(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064827)

Комментарий исходника

```
Insert sequence into this track
```

<a id="sym-1066508"></a>

## FSubTrackEditor::DuplicateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 82 · prototype

```
UE_API void FSubTrackEditor::DuplicateSection(UMovieSceneSubSection * Section)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064828)

Комментарий исходника

```
Duplicate the section into this track
```

<a id="sym-1066509"></a>

## FSubTrackEditor::CreateNewTake

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 85 · prototype

```
UE_API void FSubTrackEditor::CreateNewTake(UMovieSceneSubSection * Section)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064829)

Комментарий исходника

```
Create a new take of the given section
```

<a id="sym-1066510"></a>

## FSubTrackEditor::ChangeTake

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 88 · prototype

```
UE_API void FSubTrackEditor::ChangeTake(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064830)

Комментарий исходника

```
Switch the selected section's take sequence
```

<a id="sym-1066511"></a>

## FSubTrackEditor::AddTakesMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 91 · prototype

```
UE_API void FSubTrackEditor::AddTakesMenu(UMovieSceneSubSection * Section,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064831)

Комментарий исходника

```
Generate a menu for takes for this section
```

<a id="sym-1066512"></a>

## FSubTrackEditor::EditMetaData

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 94 · prototype

```
UE_API void FSubTrackEditor::EditMetaData(UMovieSceneSubSection * Section)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064833)

Комментарий исходника

```
Edit the section's metadata
```

<a id="sym-1066513"></a>

## FSubTrackEditor::UpdateActiveMode

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 97 · prototype

```
UE_API void FSubTrackEditor::UpdateActiveMode()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064834)

Комментарий исходника

```
Update the current active edit mode when a subtrack or section is selected.
```

<a id="sym-1066514"></a>

## FSubTrackEditor::CanAddSubSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 108 · prototype

```
UE_API bool FSubTrackEditor::CanAddSubSequence(const UMovieSceneSequence & Sequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064835)

Комментарий исходника

```
Check whether the given sequence can be added as a sub-sequence.

The purpose of this method is to disallow circular references
between sub-sequences in the focused movie scene.

@param Sequence The sequence to check.
@return true if the sequence can be added as a sub-sequence, false otherwise.
```

<a id="sym-1066515"></a>

## FSubTrackEditor::GetSubTrackName

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 113 · prototype

```
UE_API FText FSubTrackEditor::GetSubTrackName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064836)

Комментарий исходника

```
Get the name of the sub track
```

<a id="sym-1066516"></a>

## FSubTrackEditor::GetSubTrackToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 116 · prototype

```
UE_API FText FSubTrackEditor::GetSubTrackToolTip() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064837)

Комментарий исходника

```
Get the tooltip for this sub track editor
```

<a id="sym-1066517"></a>

## FSubTrackEditor::GetSubTrackBrushName

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 119 · prototype

```
UE_API FName FSubTrackEditor::GetSubTrackBrushName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064838)

Комментарий исходника

```
Get the brush used for the sub track editor
```

<a id="sym-1066518"></a>

## FSubTrackEditor::GetSubSectionDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 122 · prototype

```
UE_API FString FSubTrackEditor::GetSubSectionDisplayName(const UMovieSceneSubSection * Section) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064839)

Комментарий исходника

```
Get the display name for the sub section
```

<a id="sym-1066519"></a>

## FSubTrackEditor::GetDefaultSubsequenceName

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 125 · prototype

```
UE_API FString FSubTrackEditor::GetDefaultSubsequenceName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064840)

Комментарий исходника

```
Get the default sub sequence name
```

<a id="sym-1066520"></a>

## FSubTrackEditor::GetDefaultSubsequenceDirectory

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 128 · prototype

```
UE_API FString FSubTrackEditor::GetDefaultSubsequenceDirectory() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064841)

Комментарий исходника

```
Get the sub sequence directory
```

<a id="sym-1066521"></a>

## FSubTrackEditor::GetSubTrackClass

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 131 · prototype

```
UE_API TSubclassOf<UMovieSceneSubTrack> FSubTrackEditor::GetSubTrackClass() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064842)

Комментарий исходника

```
Get the UMovieSceneSubTrack class
```

<a id="sym-1066522"></a>

## FSubTrackEditor::UpdateOrigin

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 134 · prototype

```
UE_API void FSubTrackEditor::UpdateOrigin(FVector InPosition,FRotator InRotation)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064843)

Комментарий исходника

```
Called when the editor mode has made external changes to the origin data.
```

<a id="sym-1066523"></a>

## FSubTrackEditor::ResetSectionPreviews

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 137 · prototype

```
UE_API void FSubTrackEditor::ResetSectionPreviews()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064844)

Комментарий исходника

```
Called when sequence playback updates to revert preview data on modified secitons
```

<a id="sym-1066524"></a>

## FSubTrackEditor::ResetSectionPreviews

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 138 · function

```
void FSubTrackEditor::ResetSectionPreviews(FMovieSceneSequenceIDRef IDRef)
```

Передаёт управление ResetSectionPreviews без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает ResetSectionPreviews()
```

<a id="sym-1066525"></a>

## FSubTrackEditor::ResetSectionPreviews

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 139 · function

```
void FSubTrackEditor::ResetSectionPreviews(const TArray<FFrameNumber> & Frames,const FMovieSceneChannelMetaData * MetaData,UMovieSceneSection * InSection)
```

Передаёт управление ResetSectionPreviews без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает ResetSectionPreviews()
```

<a id="sym-1066526"></a>

## FSubTrackEditor::GetTransformOriginDataForSubSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 142 · prototype

```
UE_API FTransform FSubTrackEditor::GetTransformOriginDataForSubSection(const UMovieSceneSubSection * SubSection) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064845)

Комментарий исходника

```
Query's the channel data directly (does not take parent transforms into account). Used for setting keyframes.
```

<a id="sym-1066527"></a>

## FSubTrackEditor::GetPreviousKey

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 145 · prototype

```
UE_API int32 FSubTrackEditor::GetPreviousKey(FMovieSceneDoubleChannel & Channel,FFrameNumber Time)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064804)

Комментарий исходника

```
Helper function that finds the previous key. Used to "unwind" rotators
```

<a id="sym-1066528"></a>

## FSubTrackEditor::UnwindChannel

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 148 · prototype

```
UE_API double FSubTrackEditor::UnwindChannel(const double & OldValue,double NewValue)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064805)

Комментарий исходника

```
Helper function to fix-up Euler rotations if they would go over 180 degrees due to interpolation.
```

<a id="sym-1066529"></a>

## FSubTrackEditor::GetSupportedSequenceClassPaths

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 153 · prototype

```
UE_API void FSubTrackEditor::GetSupportedSequenceClassPaths(TArray<FTopLevelAssetPath> & OutClassPaths) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064847)

Комментарий исходника

```
Get the list of supported sequence class paths
```

<a id="sym-1066530"></a>

## FSubTrackEditor::HandleAddSubTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 156 · prototype

```
UE_API void FSubTrackEditor::HandleAddSubTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064849)

Комментарий исходника

```
Callback for executing the "Add Subsequence" menu entry.
```

<a id="sym-1066531"></a>

## FSubTrackEditor::HandleAddSubTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 159 · function

```
bool FSubTrackEditor::HandleAddSubTrackMenuEntryCanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-1066532"></a>

## FSubTrackEditor::CanHandleAssetAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 162 · prototype

```
UE_API bool FSubTrackEditor::CanHandleAssetAdded(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064811)

Комментарий исходника

```
Whether to handle this asset being dropped onto the sequence as opposed to a specific track.
```

<a id="sym-1066533"></a>

## FSubTrackEditor::CreateNewTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 165 · prototype

```
UE_API UMovieSceneSubTrack * FSubTrackEditor::CreateNewTrack(UMovieScene * MovieScene) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064848)

<a id="sym-1066534"></a>

## FSubTrackEditor::FindOrCreateSubTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 168 · prototype

```
UE_API UMovieSceneSubTrack * FSubTrackEditor::FindOrCreateSubTrack(UMovieScene * MovieScene,UMovieSceneTrack * Track) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064850)

Комментарий исходника

```
Find or create a sub track. If the given track is a subtrack, it will be returned.
```

<a id="sym-1066535"></a>

## FSubTrackEditor::HandleAddSubSequenceComboButtonGetMenuContent

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 171 · prototype

```
UE_API TSharedRef<SWidget> FSubTrackEditor::HandleAddSubSequenceComboButtonGetMenuContent(UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064851)

Комментарий исходника

```
Callback for generating the menu of the "Add Sequence" combo button.
```

<a id="sym-1066536"></a>

## FSubTrackEditor::AddSequenceToTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 174 · prototype

```
UE_API void FSubTrackEditor::AddSequenceToTrack(UMovieSceneSequence * InMovieSceneSequence,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064854)

Комментарий исходника

```
Add the input UMovieSceneSequence to the input UMovieSceneTrack
```

<a id="sym-1066537"></a>

## FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryExecute

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 179 · prototype

```
UE_API void FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryExecute(const FAssetData & AssetData,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064852)

Комментарий исходника

```
Callback for executing a menu entry in the "Add Sequence" combo button.
```

<a id="sym-1066538"></a>

## FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryEnterPressed

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 182 · prototype

```
UE_API void FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064853)

Комментарий исходника

```
Callback for executing a menu entry in the "Add Sequence" combo button when enter pressed.
```

<a id="sym-1066539"></a>

## FSubTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 185 · prototype

```
UE_API FKeyPropertyResult FSubTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UMovieSceneSequence * InMovieSceneSequence,UMovieSceneTrack * InTrack,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064855)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-1066540"></a>

## FSubTrackEditor::HandleSequenceAdded

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 188 · prototype

```
UE_API FKeyPropertyResult FSubTrackEditor::HandleSequenceAdded(FFrameNumber KeyTime,UMovieSceneSequence * Sequence,UMovieSceneTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064856)

Комментарий исходника

```
Callback for AnimatablePropertyChanged in HandleAssetAdded.
```

<a id="sym-1066541"></a>

## FSubTrackEditor::ProcessKeyOperationInternal

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 191 · prototype

```
UE_API void FSubTrackEditor::ProcessKeyOperationInternal(TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & Sequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064809)

Комментарий исходника

```
Handles adding keys to section.*
```

<a id="sym-1066542"></a>

## FSubTrackEditor::GetOriginKeys

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 194 · prototype

```
UE_API void FSubTrackEditor::GetOriginKeys(const FVector & CurrentPosition,const FRotator & CurrentRotation,EMovieSceneTransformChannel ChannelsToKey,UMovieSceneSection * Section,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064802)

Комментарий исходника

```
Helper for creating new keys.
```

<a id="sym-1066543"></a>

## FSubTrackEditor::GetSectionsToKey

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditor.h, строка 197 · prototype

```
UE_API void FSubTrackEditor::GetSectionsToKey(TArray<UMovieSceneSubSection * > & OutSectionsToKey) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064824)

Комментарий исходника

```
Helper for getting the sections that should be keyed. *
```

<a id="sym-1066544"></a>

## FSubSectionPainterParams::FSubSectionPainterParams

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 36 · function

```
FSubSectionPainterParams::FSubSectionPainterParams()
```

AST · строки 36–37

```
36 Инициализирует — : bShowTrackNum(true)
37 Пустое тело функции.
```

<a id="sym-1066545"></a>

## FSubSectionPainterParams::FSubSectionPainterParams

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 38 · function

```
FSubSectionPainterParams::FSubSectionPainterParams(FMargin InContentPadding)
```

AST · строки 38–40

```
39 Инициализирует — : ContentPadding(InContentPadding), bShowTrackNum(true)
40 Пустое тело функции.
```

<a id="sym-1066546"></a>

## FSubSectionPainterUtil::PaintSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 63 · prototype

```
UE_API FSubSectionPainterResult FSubSectionPainterUtil::PaintSection(TSharedPtr<const ISequencer> Sequencer,const UMovieSceneSubSection & SectionObject,FSequencerSectionPainter & InPainter,FSubSectionPainterParams Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064857)

Комментарий исходника

```
Paints the sub-section, mostly by painting loop boundaries, if appropriate
```

<a id="sym-1066547"></a>

## FSubSectionPainterUtil::PaintSectionBounds

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 66 · prototype

```
UE_API void FSubSectionPainterUtil::PaintSectionBounds(TSharedPtr<const ISequencer> Sequencer,const UMovieSceneSubSection & SectionObject,const UMovieSceneSequence & InnerSequence,FSequencerSectionPainter & InPainter,ESlateDrawEffect DrawEffects)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064859)

<a id="sym-1066548"></a>

## FSubSectionEditorUtil::FSubSectionEditorUtil

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 75 · prototype

```
UE_API FSubSectionEditorUtil::FSubSectionEditorUtil(UMovieSceneSubSection & InSection)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064865)

<a id="sym-1066549"></a>

## FSubSectionEditorUtil::~FSubSectionEditorUtil

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 76 · prototype

```
UE_API FSubSectionEditorUtil::~FSubSectionEditorUtil()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064866)

<a id="sym-1066550"></a>

## FSubSectionEditorUtil::BeginResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 79 · prototype

```
UE_API void FSubSectionEditorUtil::BeginResizeSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064867)

Комментарий исходника

```
Starts a resize operation
```

<a id="sym-1066551"></a>

## FSubSectionEditorUtil::ResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 81 · prototype

```
UE_API FFrameNumber FSubSectionEditorUtil::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064868)

Комментарий исходника

```
Resizes the section, returns the new resize time
```

<a id="sym-1066552"></a>

## FSubSectionEditorUtil::BeginSlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 84 · prototype

```
UE_API void FSubSectionEditorUtil::BeginSlipSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064869)

Комментарий исходника

```
Starts a new slip operation
```

<a id="sym-1066553"></a>

## FSubSectionEditorUtil::SlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 86 · prototype

```
UE_API FFrameNumber FSubSectionEditorUtil::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064870)

Комментарий исходника

```
Slips the section, returns the new slip time
```

<a id="sym-1066554"></a>

## FSubSectionEditorUtil::BeginDilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 89 · prototype

```
UE_API void FSubSectionEditorUtil::BeginDilateSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064871)

Комментарий исходника

```
Starts a new dilate operation
```

<a id="sym-1066555"></a>

## FSubSectionEditorUtil::DilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 91 · prototype

```
UE_API void FSubSectionEditorUtil::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064872)

Комментарий исходника

```
Dilates the section
```

<a id="sym-1066556"></a>

## FSubTrackEditorUtil::CanAddSubSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 117 · prototype

```
UE_API bool FSubTrackEditorUtil::CanAddSubSequence(const UMovieSceneSequence * CurrentSequence,const UMovieSceneSequence & SubSequence)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064873)

Комментарий исходника

```
Check whether the given sequence can be added as a sub-sequence.

The purpose of this method is to disallow circular references
between sub-sequences in the focused movie scene.

@param Sequence The sequence to check.
@return true if the sequence can be added as a sub-sequence, false otherwise.
```

<a id="sym-1066557"></a>

## FSubTrackEditorUtil::FindOrAddMetaData

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 119 · prototype

```
UE_API UMovieSceneMetaData * FSubTrackEditorUtil::FindOrAddMetaData(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064874)

<a id="sym-1066558"></a>

## FSubTrackEditorUtil::GetMetaDataText

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 121 · prototype

```
UE_API FText FSubTrackEditorUtil::GetMetaDataText(const UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064875)

<a id="sym-1066559"></a>

## TSubSectionMixin::TSubSectionMixin

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 137 · prototype

```
TSubSectionMixin::TSubSectionMixin(TSharedPtr<ISequencer> InSequencer,UMovieSceneSubSection & InSection,ParentCtorParams &&...Params)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066581)

<a id="sym-1066560"></a>

## TSubSectionMixin::GetSectionObject

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 140 · prototype

```
UMovieSceneSection * TSubSectionMixin::GetSectionObject()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066582)

Комментарий исходника

```
ISequencerSection interface
```

<a id="sym-1066561"></a>

## TSubSectionMixin::GetSectionTitle

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 141 · prototype

```
FText TSubSectionMixin::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066583)

<a id="sym-1066562"></a>

## TSubSectionMixin::GetSectionToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 142 · prototype

```
FText TSubSectionMixin::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066584)

<a id="sym-1066563"></a>

## TSubSectionMixin::GetSectionTime

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 143 · prototype

```
TOptional<FFrameTime> TSubSectionMixin::GetSectionTime(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066585)

<a id="sym-1066564"></a>

## TSubSectionMixin::GetSectionHeight

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 144 · prototype

```
float TSubSectionMixin::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066586)

<a id="sym-1066565"></a>

## TSubSectionMixin::IsReadOnly

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 145 · prototype

```
bool TSubSectionMixin::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066587)

<a id="sym-1066566"></a>

## TSubSectionMixin::OnPaintSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 146 · prototype

```
int32 TSubSectionMixin::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066588)

<a id="sym-1066567"></a>

## TSubSectionMixin::OnSectionDoubleClicked

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 147 · prototype

```
FReply TSubSectionMixin::OnSectionDoubleClicked(const FGeometry & SectionGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066589)

<a id="sym-1066568"></a>

## TSubSectionMixin::BeginResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 148 · prototype

```
void TSubSectionMixin::BeginResizeSection()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066591)

<a id="sym-1066569"></a>

## TSubSectionMixin::ResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 149 · prototype

```
void TSubSectionMixin::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066592)

<a id="sym-1066570"></a>

## TSubSectionMixin::BeginSlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 150 · prototype

```
void TSubSectionMixin::BeginSlipSection()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066593)

<a id="sym-1066571"></a>

## TSubSectionMixin::SlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 151 · prototype

```
void TSubSectionMixin::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066594)

<a id="sym-1066572"></a>

## TSubSectionMixin::BeginDilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 152 · prototype

```
void TSubSectionMixin::BeginDilateSection()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066595)

<a id="sym-1066573"></a>

## TSubSectionMixin::DilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 153 · prototype

```
void TSubSectionMixin::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066596)

<a id="sym-1066574"></a>

## TSubSectionMixin::RequestDeleteKeyArea

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 154 · prototype

```
bool TSubSectionMixin::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066597)

<a id="sym-1066575"></a>

## TSubSectionMixin::GetSequencer

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 158 · function

```
TSharedPtr<ISequencer> TSubSectionMixin::GetSequencer() const
```

Возвращает результат SequencerPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает SequencerPtr.Pin()
```

<a id="sym-1066576"></a>

## TSubSectionMixin::GetSubSectionObject

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 159 · function

```
UMovieSceneSubSection & TSubSectionMixin::GetSubSectionObject()
```

Границы Ctags · строки 159–159

```
159 Возвращает SubSectionObject
```

<a id="sym-1066577"></a>

## TSubSectionMixin::GetSubSectionObject

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 160 · function

```
const UMovieSceneSubSection & TSubSectionMixin::GetSubSectionObject() const
```

Границы Ctags · строки 160–160

```
160 Возвращает SubSectionObject
```

<a id="sym-1066578"></a>

## TSubSectionMixin::GetEditorUtil

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 161 · function

```
FSubSectionEditorUtil & TSubSectionMixin::GetEditorUtil()
```

Границы Ctags · строки 161–161

```
161 Возвращает EditorUtil
```

<a id="sym-1066579"></a>

## TSubSectionMixin::GetSectionObjectAs

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 164 · function

```
SectionType & TSubSectionMixin::GetSectionObjectAs()
```

Границы Ctags · строки 164–164

```
164 Возвращает *CastChecked<SectionType>(&SubSectionObject)
```

<a id="sym-1066580"></a>

## TSubSectionMixin::GetSectionObjectAs

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 166 · function

```
const SectionType & TSubSectionMixin::GetSectionObjectAs() const
```

Границы Ctags · строки 166–166

```
166 Возвращает *CastChecked<SectionType>(&SubSectionObject)
```

<a id="sym-1066581"></a>

## TSubSectionMixin::TSubSectionMixin

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 184 · function

```
TSubSectionMixin::TSubSectionMixin(TSharedPtr<ISequencer> InSequencer,UMovieSceneSubSection & InSection,ParentCtorParams &&...Params)
```

AST · строки 184–189

```
185 Инициализирует — : ParentSectionClass(std::forward<ParentCtorParams>(Params)...) , SequencerPtr(InSequencer) , SubSectionObject(InSection) , EditorUtil(InSection)
189 Пустое тело функции.
```

<a id="sym-1066582"></a>

## TSubSectionMixin::GetSectionObject

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 192 · function

```
UMovieSceneSection * TSubSectionMixin::GetSectionObject()
```

Применяет унарный оператор & к SubSectionObject и возвращает результат.

AST · строки 192–195

```
194 Возвращает &SubSectionObject
```

<a id="sym-1066583"></a>

## TSubSectionMixin::GetSectionTitle

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 199 · function

```
FText TSubSectionMixin::GetSectionTitle() const
```

AST · строки 199–209

```
201 Если (SubSectionObject.GetSequence())
203   Возвращает FText::FromString(SubSectionObject.GetSequence()->GetName())
205 Иначе
207   Возвращает LOCTEXT("NoSequenceSelected", "No Sequence Selected")
```

<a id="sym-1066584"></a>

## TSubSectionMixin::GetSectionToolTip

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 212 · function

```
FText TSubSectionMixin::GetSectionToolTip() const
```

AST · строки 212–260

```
214 Объявляет — const UMovieScene* MovieScene = SubSectionObject.GetTypedOuter<UMovieScene>();
215 Объявляет — const UMovieSceneSequence* InnerSequence = SubSectionObject.GetSequence();
216 Объявляет — const UMovieScene* InnerMovieScene = InnerSequence ? InnerSequence->GetMovieScene() : nullptr;
218 Если (!MovieScene || !InnerMovieScene || !SubSectionObject.HasStartFrame() || !SubSectionObject.HasEndFrame())
220   Возвращает FText::GetEmpty()
223 Объявляет — FFrameRate InnerTickResolution = InnerMovieScene->GetTickResolution();
226 Объявляет — FFrameTime SectionLength = ConvertFrameTime(SubSectionObject.GetExclusiveEndFrame() - SubSectionObject.GetInclusiveStartFrame(), MovieScene->GetTickResolution(), InnerTickResolution);
229 Объявляет — FFrameTime StartOffset = SubSectionObject.GetOffsetTime().Get(0);
230 Объявляет — FFrameTime InnerStartTime = InnerMovieScene->GetPlaybackRange().GetLowerBoundValue() + StartOffset;
231 Объявляет — int32 InnerStartFrame = ConvertFrameTime(InnerStartTime, InnerTickResolution, InnerMovieScene->GetDisplayRate()).RoundToFrame().Value;
234 Объявляет — int32 InnerFrameLength = ConvertFrameTime(FMath::Min(SectionLength, InnerMovieScene->GetPlaybackRange().GetUpperBoundValue() - InnerStartTime), InnerTickResolution, InnerMovieScene->GetDisplayRate()).RoundToFrame().Value;
237 Объявляет — int32 InnerEndFrame = InnerStartFrame + InnerFrameLength;
239 Объявляет — FText MetaDataText = FSubTrackEditorUtil::GetMetaDataText(InnerSequence);
241 Если (MetaDataText.IsEmpty())
243   Возвращает FText::Format(LOCTEXT("ToolTipContentFormat", "{0} - {1} ({2} frames @ {3})"), InnerStartFrame, InnerEndFrame, InnerFrameLength, InnerMovieScene->GetDisplayRate().ToPrettyText() )
250 Иначе
252   Возвращает FText::Format(LOCTEXT("ToolTipContentFormatWithMetaData", "{0} - {1} ({2} frames @ {3})\n\n{4}"), InnerStartFrame, InnerEndFrame, InnerFrameLength, InnerMovieScene->GetDisplayRate().ToPrettyText(), MetaDataText )
```

<a id="sym-1066585"></a>

## TSubSectionMixin::GetSectionTime

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 263 · function

```
TOptional<FFrameTime> TSubSectionMixin::GetSectionTime(FSequencerSectionPainter & InPainter) const
```

AST · строки 263–291

```
265 Если (!InPainter.bIsSelected)
267   Возвращает TOptional<FFrameTime>()
270 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
271 Если (!Sequencer)
273   Возвращает TOptional<FFrameTime>()
276 Объявляет — FFrameTime CurrentTime = Sequencer->GetLocalTime().Time;
277 Если (!SubSectionObject.GetRange().Contains(CurrentTime.FrameNumber))
279   Возвращает TOptional<FFrameTime>()
282 Если (!SubSectionObject.GetSequence() || !SubSectionObject.GetSequence()->GetMovieScene())
284   Возвращает TOptional<FFrameTime>()
287 Объявляет — const UMovieScene* SubSequenceMovieScene = SubSectionObject.GetSequence()->GetMovieScene();
288 Объявляет — const FFrameTime HintFrameTime = CurrentTime * SubSectionObject.OuterToInnerTransform();
290 Возвращает HintFrameTime
```

<a id="sym-1066586"></a>

## TSubSectionMixin::GetSectionHeight

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 296 · function

```
float TSubSectionMixin::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

AST · строки 296–303

```
298 Если (UMovieSceneSubTrack* Track = SubSectionObject.GetTypedOuter<UMovieSceneSubTrack>())
300   Возвращает Track->GetRowHeight()
302 Возвращает TSubSectionMixin<ParentSectionClass>::TrackHeight
```

<a id="sym-1066587"></a>

## TSubSectionMixin::IsReadOnly

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 306 · function

```
bool TSubSectionMixin::IsReadOnly() const
```

Возвращает результат SubSectionObject.IsReadOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает SubSectionObject.IsReadOnly()
```

<a id="sym-1066588"></a>

## TSubSectionMixin::OnPaintSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 312 · function

```
int32 TSubSectionMixin::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 312–319

```
314 Записывает в InPainter.LayerId значение InPainter.PaintSectionBackground()
316 Вызывает FSubSectionPainterUtil::PaintSection(this->GetSequencer(), SubSectionObject, InPainter, FSubSectionPainterParams(this->GetContentPadding()))
318 Возвращает InPainter.LayerId
```

<a id="sym-1066589"></a>

## TSubSectionMixin::OnSectionDoubleClicked

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 322 · function

```
FReply TSubSectionMixin::OnSectionDoubleClicked(const FGeometry & SectionGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 322–344

```
324 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
326   Объявляет — UMovieSceneSequence* Sequence = SubSectionObject.GetSequence();
327   Если (Sequence)
329     Если (MouseEvent.IsControlDown())
331       Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([Sequence]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Sequence); })
336     Иначе
338       Вызывает this->GetSequencer()->FocusSequenceInstance(SubSectionObject)
343 Возвращает FReply::Handled()
```

<a id="sym-1066590"></a>

## TSubSectionMixin::OnSectionDoubleClicked::__anon6403b18c0102

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 332 · function

```
TSubSectionMixin::OnSectionDoubleClicked::__anon6403b18c0102()
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [Sequence]
333 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Sequence)
```

<a id="sym-1066591"></a>

## TSubSectionMixin::BeginResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 347 · function

```
void TSubSectionMixin::BeginResizeSection()
```

AST · строки 347–351

```
349 Вызывает EditorUtil.BeginResizeSection()
350 Вызывает ParentSectionClass::BeginResizeSection()
```

<a id="sym-1066592"></a>

## TSubSectionMixin::ResizeSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 354 · function

```
void TSubSectionMixin::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 354–358

```
356 Записывает в ResizeTime значение EditorUtil.ResizeSection(ResizeMode, ResizeTime)
357 Вызывает ParentSectionClass::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-1066593"></a>

## TSubSectionMixin::BeginSlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 361 · function

```
void TSubSectionMixin::BeginSlipSection()
```

AST · строки 361–365

```
363 Вызывает EditorUtil.BeginSlipSection()
364 Вызывает ParentSectionClass::BeginSlipSection()
```

<a id="sym-1066594"></a>

## TSubSectionMixin::SlipSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 368 · function

```
void TSubSectionMixin::SlipSection(FFrameNumber SlipTime)
```

AST · строки 368–372

```
370 Записывает в SlipTime значение EditorUtil.SlipSection(SlipTime)
371 Вызывает ParentSectionClass::SlipSection(SlipTime)
```

<a id="sym-1066595"></a>

## TSubSectionMixin::BeginDilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 375 · function

```
void TSubSectionMixin::BeginDilateSection()
```

AST · строки 375–379

```
377 Вызывает EditorUtil.BeginDilateSection()
378 Вызывает ParentSectionClass::BeginDilateSection()
```

<a id="sym-1066596"></a>

## TSubSectionMixin::DilateSection

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 382 · function

```
void TSubSectionMixin::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 382–386

```
384 Вызывает EditorUtil.DilateSection(NewRange, DilationFactor)
385 Вызывает ParentSectionClass::DilateSection(NewRange, DilationFactor)
```

<a id="sym-1066597"></a>

## TSubSectionMixin::RequestDeleteKeyArea

Source/Editor/MovieSceneTools/Public/TrackEditors/SubTrackEditorBase.h, строка 389 · function

```
bool TSubSectionMixin::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

AST · строки 389–394

```
391 Вызывает SubSectionObject.Modify()
392 Вызывает SubSectionObject.DeleteChannels(KeyAreaNamePath)
393 Возвращает true
```

<a id="sym-1066598"></a>

## UE::Sequencer::FTimeWarpTrackModel::FTimeWarpTrackModel

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 21 · function

```
,FTimeWarpTrackModel,FTrackModel,ITimeDomainExtension UE::Sequencer::FTimeWarpTrackModel::FTimeWarpTrackModel(UMovieSceneTimeWarpTrack * TimeWarpTrack)
```

AST · строки 21–23

```
22 Инициализирует — : FTrackModel(TimeWarpTrack)
23 Пустое тело функции.
```

<a id="sym-1066599"></a>

## UE::Sequencer::FTimeWarpTrackModel::ShouldAnchorToTop

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 25 · function

```
bool UE::Sequencer::FTimeWarpTrackModel::ShouldAnchorToTop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-1066600"></a>

## UE::Sequencer::FTimeWarpTrackModel::IsActiveTimeWarp

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 30 · prototype

```
bool UE::Sequencer::FTimeWarpTrackModel::IsActiveTimeWarp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1066601"></a>

## UE::Sequencer::FTimeWarpTrackModel::GetDomain

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 32 · function

```
ETimeDomain UE::Sequencer::FTimeWarpTrackModel::GetDomain() const
```

AST · строки 32–35

```
34 Возвращает ETimeDomain::Unwarped
```

<a id="sym-1066602"></a>

## UE::Sequencer::FTimeWarpTrackModel::OnConstruct

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 37 · prototype

```
void UE::Sequencer::FTimeWarpTrackModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064901)

<a id="sym-1066603"></a>

## UE::Sequencer::FTimeWarpTrackExtension::GetActiveTimeWarpTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 47 · prototype

```
UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API (,FTimeWarpTrackExtension)const FTimeWarpTrackModel * UE::Sequencer::FTimeWarpTrackExtension::GetActiveTimeWarpTrack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1066604"></a>

## FTimeWarpTrackEditor::FTimeWarpTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 64 · function

```
FTimeWarpTrackEditor::FTimeWarpTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 64–66

```
65 Инициализирует — : FKeyframeTrackEditor<UMovieSceneTimeWarpTrack>(InSequencer)
66 Пустое тело функции.
```

<a id="sym-1066605"></a>

## FTimeWarpTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 68 · function

```
TSharedRef<ISequencerTrackEditor> FTimeWarpTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 68–71

```
70 Возвращает MakeShared<FTimeWarpTrackEditor>(InSequencer)
```

<a id="sym-1066606"></a>

## FTimeWarpTrackEditor::CreateTrackModel

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 73 · prototype

```
TSharedPtr<UE::Sequencer::FTrackModel> FTimeWarpTrackEditor::CreateTrackModel(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064903)

<a id="sym-1066607"></a>

## FTimeWarpTrackEditor::HandleAddTimeWarpTrack

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 75 · prototype

```
void FTimeWarpTrackEditor::HandleAddTimeWarpTrack(TSubclassOf<UMovieSceneTimeWarpGetter> ClassType)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064910)

<a id="sym-1066608"></a>

## FTimeWarpTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 78 · prototype

```
FText FTimeWarpTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064905)

<a id="sym-1066609"></a>

## FTimeWarpTrackEditor::BuildPinnedAddTrackMenu

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 79 · prototype

```
void FTimeWarpTrackEditor::BuildPinnedAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064906)

<a id="sym-1066610"></a>

## FTimeWarpTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 80 · prototype

```
void FTimeWarpTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064904)

<a id="sym-1066611"></a>

## FTimeWarpTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 81 · prototype

```
TSharedRef<ISequencerSection> FTimeWarpTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064908)

<a id="sym-1066612"></a>

## FTimeWarpTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Public/TrackEditors/TimeWarpTrackEditor.h, строка 82 · prototype

```
bool FTimeWarpTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064909)

<a id="sym-1066613"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetSupportedClass

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.cpp, строка 14 · function

```
UClass * UE::NNEEditor::Private::FModelDataAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UNNEModelData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UNNEModelData::StaticClass()
```

<a id="sym-1066614"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetName

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.cpp, строка 19 · function

```
FText UE::NNEEditor::Private::FModelDataAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FModelDataAssetTypeActionsName", "NNE Model Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("FModelDataAssetTypeActionsName", "NNE Model Data")
```

<a id="sym-1066615"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetTypeColor

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.cpp, строка 24 · function

```
FColor UE::NNEEditor::Private::FModelDataAssetTypeActions::GetTypeColor() const
```

AST · строки 24–27

```
26 Возвращает FColor::Cyan
```

<a id="sym-1066616"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetCategories

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.cpp, строка 29 · function

```
uint32 UE::NNEEditor::Private::FModelDataAssetTypeActions::GetCategories()
```

AST · строки 29–32

```
31 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-1066617"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::OpenAssetEditor

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.cpp, строка 34 · function

```
void UE::NNEEditor::Private::FModelDataAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 34–53

```
36 Объявляет — TArray<UNNEModelData*> Models;
37 Перебор — for (UObject* Object : InObjects)
39   Объявляет — UNNEModelData* Model = Cast<UNNEModelData>(Object);
40   Если (Model)
42     Вызывает Models.Add(Model)
44   Иначе
46     Вызывает UE_LOGF(LogNNE, Warning, "Casting asset to UNNEModelData failed")
49 Если (!Models.IsEmpty())
51   Вызывает MakeShared<FModelDataEditorToolkit>()->InitEditor(Models)
```

<a id="sym-1066618"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetName

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.h, строка 16 · prototype

```
FText UE::NNEEditor::Private::FModelDataAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066614)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-1066619"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetTypeColor

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.h, строка 17 · prototype

```
FColor UE::NNEEditor::Private::FModelDataAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066615)

<a id="sym-1066620"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetSupportedClass

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.h, строка 18 · prototype

```
UClass * UE::NNEEditor::Private::FModelDataAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066613)

<a id="sym-1066621"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::GetCategories

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.h, строка 19 · prototype

```
uint32 UE::NNEEditor::Private::FModelDataAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066616)

<a id="sym-1066622"></a>

## UE::NNEEditor::Private::FModelDataAssetTypeActions::OpenAssetEditor

Source/Editor/NNEEditor/Private/NNEEditorModelDataActions.h, строка 20 · prototype

```
void UE::NNEEditor::Private::FModelDataAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066617)

<a id="sym-1066623"></a>

## UE::NNEEditor::Private::SRuntimeExpandableArea::Construct

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 28 · function

```
void UE::NNEEditor::Private::SRuntimeExpandableArea::Construct(const SExpandableArea::FArguments & InArgs)
```

AST · строки 28–34

```
30 Вызывает SExpandableArea::Construct(InArgs)
31 Объявляет — const FSlateColor TintColor(FLinearColor(FVector4f(0, 0, 0, 0)));
32 Записывает в EmptyImage значение *ExpandedImage
33 Записывает в EmptyImage.TintColor значение TintColor
```

<a id="sym-1066624"></a>

## UE::NNEEditor::Private::SRuntimeExpandableArea::OnGetCollapseImage

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 38 · function

```
const FSlateBrush * UE::NNEEditor::Private::SRuntimeExpandableArea::OnGetCollapseImage() const
```

AST · строки 38–45

```
40 Если (IsExpandable.Get())
42   Возвращает bAreaCollapsed ? CollapsedImage : ExpandedImage
44 Возвращает &EmptyImage
```

<a id="sym-1066625"></a>

## UE::NNEEditor::Private::SRuntimeExpandableArea::OnToggleContentVisibility

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 47 · function

```
void UE::NNEEditor::Private::SRuntimeExpandableArea::OnToggleContentVisibility()
```

AST · строки 47–53

```
49 Если (IsExpandable.Get())
51   Вызывает SExpandableArea::OnToggleContentVisibility()
```

<a id="sym-1066626"></a>

## UE::NNEEditor::Private::AppendUniqueRuntimes

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 61 · function

```
void UE::NNEEditor::Private::AppendUniqueRuntimes(TArray<FString> & InOutDest,const TArrayView<const FString> & InSource)
```

AST · строки 61–67

```
63 Перебор — for (const FString& RuntimeName : InSource)
65   Вызывает InOutDest.AddUnique(RuntimeName)
```

<a id="sym-1066627"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::InitEditor

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 69 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::InitEditor(const TArray<UNNEModelData * > & InModels)
```

AST с фрагментами · строки 69–115

```
71 Обновляет checkf(InModels.Num() > 0, TEXT("FModelDataEditorToolkit require at least one item in InModels")) операцией Models = с InModels
73 Записывает в AllRuntimeNames значение UE::NNE::GetAllRuntimeNames()
75 Перебор — for (UNNEModelData* Model : Models)
77   Вызывает AppendUniqueRuntimes(AllRuntimeNames, Model->GetTargetRuntimes())
79 Записывает в EmptySelectionModels значение NewObject<UNNEEditorEmptySelectionModels>()
80 Вызывает EmptySelectionModels->AddToRoot()
81 Вызывает EmptySelectionModels->SetFlags(RF_Transient | RF_Transactional)
82 Объявляет — FDetailsViewArgs DetailsViewArgs{};
83 Записывает в DetailsViewArgs.bAllowSearch значение false
84 Записывает в DetailsViewArgs.bHideSelectionTip значение true
85 Записывает в DetailsViewArgs.bShowObjectLabel значение true
86 Записывает в DetailsViewArgs.bShowSectionSelector значение false
87 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
88 Вызывает Runtimes.Reset(AllRuntimeNames.Num())
89 Перебор — for(const FString& RuntimeName : AllRuntimeNames)
91   Объявляет — TSharedRef<IDetailsView> View = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
92   Вызывает View->OnFinishedChangingProperties().AddRaw(this, &FModelDataEditorToolkit::OnRuntimePropertyChanged)
93   Вызывает Runtimes.Emplace(RuntimeName, View)
95 Вызывает ReloadSettings()
96 Записывает в PostUndoRedoHandle значение FEditorDelegates::PostUndoRedo.AddRaw(this, &FModelDataEditorToolkit::ReloadSettings)
98 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("NNEModelDataEditorLayout") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(TEXT("NNEModelDataTab"), ETabState::OpenedTab) ) );
109 Объявляет — TArray<UObject*> UObjectModels;
110 Перебор — for (UNNEModelData* Model : Models)
112   Вызывает UObjectModels.Add(Model)
114 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, {}, TEXT("NNEModelDataEditor"), Layout, true, true, UObjectModels)
```

<a id="sym-1066628"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::RegisterTabSpawners

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 117 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 117–126

```
119 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
121 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(INVTEXT("NNE Model Data Editor"))
123 Вызывает InTabManager->RegisterTabSpawner("NNEModelDataTab", FOnSpawnTab::CreateRaw(this, &FModelDataEditorToolkit::SpawnTab)) .SetDisplayName(INVTEXT("NNE Model Data")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1066629"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::UnregisterTabSpawners

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 128 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 128–132

```
130 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
131 Вызывает InTabManager->UnregisterTabSpawner("NNEModelDataTab")
```

<a id="sym-1066630"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitName

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 134 · function

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitName() const
```

AST · строки 134–142

```
136 Вызывает check(Models.Num() > 0)
137 Если (Models.Num() == 1)
139   Возвращает GetLabelForObject(Models[0])
141 Возвращает INVTEXT("Multiple NNE Models")
```

<a id="sym-1066631"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitToolTipText

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 145 · function

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitToolTipText() const
```

AST · строки 145–164

```
147 Вызывает check(Models.Num() > 0)
148 Если (Models.Num() == 1)
150   Возвращает GetToolTipTextForObject(Models[0])
152 Объявляет — FString ToolTipString;
153 Обновляет ToolTipString операцией += с LOCTEXT("ToolTipAssetLabel", "Asset").ToString()
154 Обновляет ToolTipString операцией += с TEXT(":\n")
156 Перебор — for (const UNNEModelData* Model : Models)
158   Обновляет ToolTipString операцией += с TEXT("- ")
159   Обновляет ToolTipString операцией += с Model->GetName()
160   Обновляет ToolTipString операцией += с TEXT("\n")
162 Вызывает ToolTipString.TrimEndInline()
163 Возвращает FText::FromString(ToolTipString)
```

<a id="sym-1066632"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::OnClose

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 167 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::OnClose()
```

AST · строки 167–172

```
169 Вызывает EmptySelectionModels->RemoveFromRoot()
170 Вызывает ClearSettings()
171 Вызывает FEditorDelegates::PostUndoRedo.Remove(PostUndoRedoHandle)
```

<a id="sym-1066633"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::SpawnTab

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 174 · function

```
TSharedRef<SDockTab> UE::NNEEditor::Private::FModelDataEditorToolkit::SpawnTab(const FSpawnTabArgs &)
```

AST · строки 174–290

```
176 Объявляет — TSharedPtr<SVerticalBox> ScrollContent;
177 Объявляет — TSharedRef<SDockTab> Result = SNew(SDockTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0, 20.0, 4.0, 4.0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 15, 0) [ SNew(STextBlock).Text(FText::FromString("Runtimes")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .TransformPolicy(ETextTransformPolicy::ToUpper) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString("No runtime selected. Please select at least one runtime for each model.")) .ColorAndOpacity(FSlateColor(EStyleColor::AccentRed)) .Visibility(this, &FModelDataEditorToolkit::GetErrorMessageVisibility) .Font(FAppStyle::GetFontStyle("PropertyWindow.BoldFont")) ] ] + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ScrollContent, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(25, 0, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &FModelDataEditorToolkit::GetCheckBoxState, AllCheckBoxIndex) .OnCheckStateChanged(this, &FModelDataEditorToolkit::SetCheckBoxState, AllCheckBoxIndex) .ToolTipText(FText::FromString(TEXT("Enables all current and future runtimes"))) [ SNew(STextBlock) .Text(FText::FromString(TEXT("All"))) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Margin(FMargin(4, 0)) ] ] ] ] ];
235 Цикл — for (int RuntimeIndex = 0; RuntimeIndex < Runtimes.Num(); RuntimeIndex++)
237   Объявляет — const FRuntimeArea& Runtime = Runtimes[RuntimeIndex];
238   Объявляет — TSharedPtr<SRuntimeExpandableArea> ExpandableArea;
239   Операция — ScrollContent->AddSlot() .AutoHeight() .Padding(4.0) [ SAssignNew(ExpandableArea, SRuntimeExpandableArea) .InitiallyCollapsed(true) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(2.f, 5.f)) .Padding(FMargin(15.f, 1.f, 0.f, 0.f)) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SCheckBox) .IsChecked(this, &FModelDataEditorToolkit::GetCheckBoxState, RuntimeIndex) .OnCheckStateChanged(this, &FModelDataEditorToolkit::SetCheckBoxState, RuntimeIndex) .ToolTipText(FText::FromString(TEXT("Enables cooking and usage of this runtime."))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Runtime.Name)) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FModelDataEditorToolkit::GetAreaErrorMessageText, RuntimeIndex) .ColorAndOpacity(FSlateColor(EStyleColor::AccentRed)) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) ] ] .BodyContent() [ Runtime.DetailsView ] ]
287   Вызывает ExpandableArea->IsExpandable.BindRaw(this, &FModelDataEditorToolkit::GetAreaIsExpandable, RuntimeIndex)
289 Возвращает Result
```

<a id="sym-1066634"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::ReloadSettings

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 292 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::ReloadSettings()
```

AST · строки 292–336

```
294 Операция — using EStatus = UNNEModelData::EGetRuntimeSettingsStatus;
296 Вызывает ClearSettings()
297 Перебор — for (FRuntimeArea& Runtime : Runtimes)
299   Объявляет — TArray<UObject*> AllSettings;
300   Записывает в Runtime.IsVisible значение true
301   Цикл — for (int32 ModelIndex = 0; ModelIndex < Models.Num(); ModelIndex++)
303     Объявляет — const UNNEModelData* Model = Models[ModelIndex];
304     Объявляет — UObject* Settings;
305     Объявляет — EStatus Status = Model->GetRuntimeSettings(Runtime.Name, Settings);
306     Если (Status != EStatus::Success)
308       Записывает в Runtime.IsVisible значение false
309       Выбор ветви — switch (Status)
311         Ветка EStatus::RuntimeNotFound
312         Ветка EStatus::RuntimeUnsupported
313           Выходит из ближайшего цикла или switch — break;
314         Ветка EStatus::InvalidCustomVersion
315           Записывает в Runtime.ErrorMessage значение INVTEXT("Error: Invalid custom version. Please try to delete and reimport the model.")
316           Выходит из ближайшего цикла или switch — break;
317         Ветка EStatus::NewerCustomVersion
318           Записывает в Runtime.ErrorMessage значение INVTEXT("Error: Asset was saved with a newer custom version than the current. Please open it with a newer engine version.")
319           Выходит из ближайшего цикла или switch — break;
320         Ветка EStatus::SerializationError
321           Записывает в Runtime.ErrorMessage значение INVTEXT("Error: Serialization failed. Please try to delete and reimport the model.")
322           Выходит из ближайшего цикла или switch — break;
323         Ветка default
324           Вызывает checkNoEntry()
325           Выходит из ближайшего цикла или switch — break;
327       Выходит из ближайшего цикла или switch — break;
329     Вызывает Settings->AddToRoot()
330     Вызывает AllSettings.Add(Settings)
331     Объявляет — const FSettingsIndex SettingsIndex(Runtime.Name, ModelIndex, Settings);
332     Вызывает SettingsIDToIndex.Add(Settings->GetUniqueID(), SettingsIndex)
334   Вызывает Runtime.DetailsView->SetObjects(AllSettings)
```

<a id="sym-1066635"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::ClearSettings

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 338 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::ClearSettings()
```

AST · строки 338–345

```
340 Перебор — for (const auto& Element : SettingsIDToIndex)
342   Вызывает Element.Value.Settings->RemoveFromRoot()
344 Вызывает SettingsIDToIndex.Reset()
```

<a id="sym-1066636"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::OnRuntimePropertyChanged

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 347 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::OnRuntimePropertyChanged(const FPropertyChangedEvent & Property) const
```

AST · строки 347–362

```
349 Объявляет — const FString TransactionDescription = TEXT("Edit ") + Property.GetPropertyName().ToString();
350 Вызывает UKismetSystemLibrary::BeginTransaction(TEXT("NNE Model Data"), FText::FromString(*TransactionDescription), nullptr)
351 Цикл — for (int Index = 0; Index < Property.GetNumObjectsBeingEdited(); Index++)
353   Объявляет — const uint32 SettingsID = Property.GetObjectBeingEdited(Index)->GetUniqueID();
354   Вызывает check(SettingsIDToIndex.Contains(SettingsID))
355   Объявляет — const FSettingsIndex& SettingsIndex = SettingsIDToIndex[SettingsID];
356   Объявляет — UNNEModelData* Model = Models[SettingsIndex.ModelIndex];
358   Вызывает UKismetSystemLibrary::TransactObject(Model)
359   Вызывает Model->SetRuntimeSettings(SettingsIndex.RuntimeName, *SettingsIndex.Settings)
361 Вызывает UKismetSystemLibrary::EndTransaction()
```

<a id="sym-1066637"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetErrorMessageVisibility

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 364 · function

```
EVisibility UE::NNEEditor::Private::FModelDataEditorToolkit::GetErrorMessageVisibility() const
```

AST · строки 364–367

```
366 Возвращает EmptySelectionModels->ModelIndices.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1066638"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaErrorMessageText

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 369 · function

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaErrorMessageText(const int RuntimeIndex) const
```

AST · строки 369–377

```
371 Объявляет — const FRuntimeArea& Runtime = Runtimes[RuntimeIndex];
372 Если (!Runtime.IsVisible)
374   Возвращает Runtime.ErrorMessage
376 Возвращает INVTEXT("")
```

<a id="sym-1066639"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaIsExpandable

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 379 · function

```
bool UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaIsExpandable(const int RuntimeIndex) const
```

AST · строки 379–382

```
381 Возвращает Runtimes[RuntimeIndex].IsVisible
```

<a id="sym-1066640"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::ButtonIndexToRuntimeName

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 384 · function

```
FString UE::NNEEditor::Private::FModelDataEditorToolkit::ButtonIndexToRuntimeName(const int ButtonIndex) const
```

AST · строки 384–392

```
386 Если (ButtonIndex == AllCheckBoxIndex)
388   Возвращает TEXT("All")
390 Вызывает check(ButtonIndex >= 0)
391 Возвращает Runtimes[ButtonIndex].Name
```

<a id="sym-1066641"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetCheckBoxState

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 394 · function

```
ECheckBoxState UE::NNEEditor::Private::FModelDataEditorToolkit::GetCheckBoxState(const int ButtonIndex) const
```

AST · строки 394–411

```
396 Объявляет — bool bAllChecked = true;
397 Объявляет — bool bAllUnchecked = true;
398 Объявляет — const FString RuntimeName = ButtonIndexToRuntimeName(ButtonIndex);
399 Цикл — for(int ModelIndex = 0; ModelIndex < Models.Num(); ModelIndex++)
401   Объявляет — const UNNEModelData* Model = Models[ModelIndex];
402   Объявляет — const TArrayView<const FString> TargetRuntimes = Model->GetTargetRuntimes();
403   Объявляет — const bool bIsChecked = TargetRuntimes.IsEmpty() || (TargetRuntimes.Contains(RuntimeName) && !EmptySelectionModels->ModelIndices.Contains(ModelIndex));
404   Обновляет bAllChecked операцией &= с bIsChecked
405   Обновляет bAllUnchecked операцией &= с !bIsChecked
407 Объявляет — const ECheckBoxState State = bAllChecked ? ECheckBoxState::Checked : bAllUnchecked ? ECheckBoxState::Unchecked : /*else*/ ECheckBoxState::Undetermined;
410 Возвращает State
```

<a id="sym-1066642"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::SetCheckBoxState

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.cpp, строка 413 · function

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::SetCheckBoxState(const ECheckBoxState,const int ButtonIndex)
```

AST · строки 413–495

```
420 Объявляет — const ECheckBoxState OldState = GetCheckBoxState(ButtonIndex);
421 Объявляет — const ECheckBoxState OldAllState = GetCheckBoxState(AllCheckBoxIndex);
422 Объявляет — const bool bFavorSelection = ButtonIndex != AllCheckBoxIndex && OldAllState != ECheckBoxState::Unchecked;
423 Объявляет — const bool bAddRuntime = bFavorSelection ? OldState != ECheckBoxState::Checked : OldState == ECheckBoxState::Unchecked;
425 Объявляет — const FString RuntimeName = ButtonIndexToRuntimeName(ButtonIndex);
426 Объявляет — FString TransactionDescription = bAddRuntime ? TEXT("Add ") : TEXT("Remove ");
427 Обновляет TransactionDescription операцией += с RuntimeName
428 Вызывает UKismetSystemLibrary::BeginTransaction(TEXT("NNE Model Data"), FText::FromString(*TransactionDescription), nullptr)
429 Цикл — for (int ModelIndex = 0; ModelIndex < Models.Num(); ModelIndex++)
431   Объявляет — UNNEModelData* Model = Models[ModelIndex];
432   Объявляет — const TArrayView<const FString> CurrentRuntimes = Model->GetTargetRuntimes();
433   Объявляет — const bool bIsEmptySelection = EmptySelectionModels->ModelIndices.Contains(ModelIndex);
434   Объявляет — const bool bIsRuntimeSelected = CurrentRuntimes.IsEmpty() || CurrentRuntimes.Contains(RuntimeName);
435   Объявляет — const bool bIsButtonChecked = bIsRuntimeSelected && !bIsEmptySelection;
436   Если (bAddRuntime == bIsButtonChecked)
438     Переходит к следующей итерации — continue;
440   Если (bAddRuntime && bIsEmptySelection)
442     Вызывает UKismetSystemLibrary::TransactObject(EmptySelectionModels)
443     Вызывает EmptySelectionModels->ModelIndices.Remove(ModelIndex)
445   Объявляет — TArray<FString> NewRuntimes;
446   Объявляет — bool bUpdateRuntimes = bIsRuntimeSelected != bAddRuntime;
448   Если (ButtonIndex == AllCheckBoxIndex)
450     Если (!bAddRuntime)
452       Записывает в NewRuntimes значение AllRuntimeNames
455   Иначе
457     Если (bAddRuntime)
459       Если (!bIsEmptySelection)
461         Записывает в NewRuntimes значение CurrentRuntimes
463       Вызывает NewRuntimes.Add(RuntimeName)
465     Иначе
467       Если (CurrentRuntimes.IsEmpty())
469         Записывает в NewRuntimes значение UE::NNE::GetAllRuntimeNames()
470         Вызывает NewRuntimes.Remove(RuntimeName)
472       Иначе
474         Если (CurrentRuntimes.Num() > 1)
476           Записывает в NewRuntimes значение CurrentRuntimes
477           Вызывает NewRuntimes.Remove(RuntimeName)
479         Иначе
481           Записывает в bUpdateRuntimes значение false
482           Вызывает UKismetSystemLibrary::TransactObject(EmptySelectionModels)
483           Вызывает EmptySelectionModels->ModelIndices.Add(ModelIndex)
488   Если (bUpdateRuntimes)
490     Вызывает UKismetSystemLibrary::TransactObject(Model)
491     Вызывает Model->SetTargetRuntimes(NewRuntimes)
494 Вызывает UKismetSystemLibrary::EndTransaction()
```

<a id="sym-1066643"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::InitEditor

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 28 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::InitEditor(const TArray<UNNEModelData * > & InModels)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066627)

<a id="sym-1066644"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::RegisterTabSpawners

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 31 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066628)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1066645"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::UnregisterTabSpawners

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 32 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066629)

<a id="sym-1066646"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitFName

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 33 · function

```
FName UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "NNEModelDataEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FName("NNEModelDataEditor")
```

<a id="sym-1066647"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetBaseToolkitName

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 34 · function

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "NNE Model Data Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает INVTEXT("NNE Model Data Editor")
```

<a id="sym-1066648"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitName

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 35 · prototype

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066630)

<a id="sym-1066649"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitToolTipText

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 36 · prototype

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066631)

<a id="sym-1066650"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetWorldCentricTabPrefix

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 37 · function

```
FString UE::NNEEditor::Private::FModelDataEditorToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "NNE Model Data Editor ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("NNE Model Data Editor ")
```

<a id="sym-1066651"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetWorldCentricTabColorScale

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 38 · function

```
FLinearColor UE::NNEEditor::Private::FModelDataEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 38–38

```
38 Возвращает {}
```

<a id="sym-1066652"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::OnClose

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 39 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066632)

<a id="sym-1066653"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::SpawnTab

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 61 · prototype

```
TSharedRef<SDockTab> UE::NNEEditor::Private::FModelDataEditorToolkit::SpawnTab(const FSpawnTabArgs &)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066633)

<a id="sym-1066654"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::ReloadSettings

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 62 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::ReloadSettings()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066634)

<a id="sym-1066655"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::ClearSettings

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 63 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::ClearSettings()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066635)

<a id="sym-1066656"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::OnRuntimePropertyChanged

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 64 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::OnRuntimePropertyChanged(const FPropertyChangedEvent & Property) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066636)

<a id="sym-1066657"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetErrorMessageVisibility

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 65 · prototype

```
EVisibility UE::NNEEditor::Private::FModelDataEditorToolkit::GetErrorMessageVisibility() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066637)

<a id="sym-1066658"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaErrorMessageText

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 66 · prototype

```
FText UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaErrorMessageText(const int RuntimeIndex) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066638)

<a id="sym-1066659"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaIsExpandable

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 67 · prototype

```
bool UE::NNEEditor::Private::FModelDataEditorToolkit::GetAreaIsExpandable(const int RuntimeIndex) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066639)

<a id="sym-1066660"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::ButtonIndexToRuntimeName

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 68 · prototype

```
FString UE::NNEEditor::Private::FModelDataEditorToolkit::ButtonIndexToRuntimeName(const int ButtonIndex) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066640)

<a id="sym-1066661"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::GetCheckBoxState

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 69 · prototype

```
ECheckBoxState UE::NNEEditor::Private::FModelDataEditorToolkit::GetCheckBoxState(const int ButtonIndex) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066641)

<a id="sym-1066662"></a>

## UE::NNEEditor::Private::FModelDataEditorToolkit::SetCheckBoxState

Source/Editor/NNEEditor/Private/NNEEditorModelDataEditorToolkit.h, строка 70 · prototype

```
void UE::NNEEditor::Private::FModelDataEditorToolkit::SetCheckBoxState(const ECheckBoxState NewState,const int Index)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066642)

<a id="sym-1066663"></a>

## UNNEModelDataFactory::UNNEModelDataFactory

Source/Editor/NNEEditor/Private/NNEEditorModelDataFactory.cpp, строка 13 · function

```
UNNEModelDataFactory::UNNEModelDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–20

```
13 Инициализирует — : UFactory(ObjectInitializer)
15 Записывает в bCreateNew значение false
16 Записывает в bEditorImport значение true
17 Записывает в SupportedClass значение UNNEModelData::StaticClass()
18 Записывает в ImportPriority значение DefaultImportPriority
19 Вызывает Formats.Add("onnx;Open Neural Network Exchange Format")
```

<a id="sym-1066664"></a>

## UNNEModelDataFactory::FactoryCreateFile

Source/Editor/NNEEditor/Private/NNEEditorModelDataFactory.cpp, строка 23 · function

```
UObject * UNNEModelDataFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST с фрагментами · строки 23–44

```
25 Вызывает AdditionalImportedObjects.Empty()
27 Объявляет — FString FileExtension = FPaths::GetExtension(Filename);
29 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, *FileExtension)
31 Объявляет — int64 ModelFileSize = 0;
32 Объявляет — UNNEModelData* ModelData = NewObject<UNNEModelData>(InParent, InClass, InName, Flags);
33 Вызывает check(ModelData)
35 Если (!UE::NNEEditor::Internal::OnnxFileLoaderHelper::InitUNNEModelDataFromFile(*ModelData, ModelFileSize, Filename))
37   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
38   Возвращает nullptr
41 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ModelData)
43 Возвращает ModelData
```

<a id="sym-1066665"></a>

## UNNEModelDataFactory::FactoryCanImport

Source/Editor/NNEEditor/Private/NNEEditorModelDataFactory.cpp, строка 46 · function

```
bool UNNEModelDataFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 46–49

```
48 Возвращает Filename.EndsWith(FString("onnx"))
```

<a id="sym-1066666"></a>

## UNNEModelDataFactory::UNNEModelDataFactory

Source/Editor/NNEEditor/Private/NNEEditorModelDataFactory.h, строка 23 · prototype

```
UE_API UNNEModelDataFactory::UNNEModelDataFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066663)

<a id="sym-1066667"></a>

## UNNEModelDataFactory::FactoryCreateFile

Source/Editor/NNEEditor/Private/NNEEditorModelDataFactory.h, строка 27 · prototype

```
UE_API UObject * UNNEModelDataFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066664)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1066668"></a>

## UNNEModelDataFactory::FactoryCanImport

Source/Editor/NNEEditor/Private/NNEEditorModelDataFactory.h, строка 28 · prototype

```
UE_API bool UNNEModelDataFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066665)

<a id="sym-1066669"></a>

## UE::NNEEditor::Private::OnnxHelper::GetSharedLibHandle

Source/Editor/NNEEditor/Private/NNEEditorModule.cpp, строка 13 · function

```
void * UE::NNEEditor::Private::OnnxHelper::GetSharedLibHandle(const FString & SharedLibPath)
```

AST · строки 13–29

```
15 Если (!FPaths::FileExists(SharedLibPath))
17   Вызывает UE_LOGF(LogNNE, Error, "Failed to find the NNEEditorOnnxTools shared library %ls.", *SharedLibPath)
18   Возвращает nullptr
21 Объявляет — void* SharedLibHandle = FPlatformProcess::GetDllHandle(*SharedLibPath);
23 Если (!SharedLibHandle)
25   Вызывает UE_LOGF(LogNNE, Error, "Failed to load the NNEEditorOnnxTools shared library %ls.", *SharedLibPath)
28 Возвращает SharedLibHandle
```

<a id="sym-1066670"></a>

## FNNEEditorModule::StartupModule

Source/Editor/NNEEditor/Private/NNEEditorModule.cpp, строка 38 · function

```
void FNNEEditorModule::StartupModule()
```

AST · строки 38–53

```
40 Ветка препроцессора — #ifdef NNEEDITORONNXTOOLS_SUPPORTED
41   Ветка препроцессора — #if PLATFORM_WINDOWS && PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
42     Объявляет — const FString ModuleDir = FPlatformProcess::GetModulesDirectory() / TEXT("arm64");
43     Ветка препроцессора — #else
44       Объявляет — const FString ModuleDir = FPlatformProcess::GetModulesDirectory();
46   Объявляет — const FString NNEEditorOnnxToolsSharedLibPath = FPaths::Combine(ModuleDir, TEXT(UE_STRINGIZE(NNEEDITORONNXTOOLS_SHAREDLIB_FILENAME)));
47   Записывает в NNEEditorOnnxToolsSharedLibHandle значение UE::NNEEditor::Private::OnnxHelper::GetSharedLibHandle(NNEEditorOnnxToolsSharedLibPath)
48   Вызывает UE::NNEEditor::Private::OnnxModelInspectorHelper::SetupSharedLibFunctionPointer(NNEEditorOnnxToolsSharedLibHandle)
51 Записывает в ModelDataAssetTypeActions значение MakeShared<UE::NNEEditor::Private::FModelDataAssetTypeActions>()
52 Вызывает FAssetToolsModule::GetModule().Get().RegisterAssetTypeActions(ModelDataAssetTypeActions.ToSharedRef())
```

<a id="sym-1066671"></a>

## FNNEEditorModule::ShutdownModule

Source/Editor/NNEEditor/Private/NNEEditorModule.cpp, строка 55 · function

```
void FNNEEditorModule::ShutdownModule()
```

AST · строки 55–69

```
57 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
59   Вызывает FAssetToolsModule::GetModule().Get().UnregisterAssetTypeActions(ModelDataAssetTypeActions.ToSharedRef())
62 Вызывает UE::NNEEditor::Private::OnnxModelInspectorHelper::ClearSharedLibFunctionPointer()
64 Если (NNEEditorOnnxToolsSharedLibHandle != nullptr)
66   Вызывает FPlatformProcess::FreeDllHandle(NNEEditorOnnxToolsSharedLibHandle)
67   Записывает в NNEEditorOnnxToolsSharedLibHandle значение nullptr
```

<a id="sym-1066672"></a>

## UE::NNEEditor::Internal::OnnxFileLoaderHelper::Details::AppendFileToArray

Source/Editor/NNEEditor/Private/NNEEditorOnnxFileLoaderHelper.cpp, строка 19 · function

```
bool UE::NNEEditor::Internal::OnnxFileLoaderHelper::Details::AppendFileToArray(const FString & Filename,TArray64<uint8> & Buffer)
```

AST · строки 19–41

```
21 Объявляет — FScopedLoadingState ScopedLoadingState(*Filename);
23 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*Filename, 0);
24 Если (!Reader)
26   Возвращает false
29 Объявляет — int64 FileSize = Reader->TotalSize();
30 Если (FileSize > 0)
32   Объявляет — int64 BufferSizeBefore = Buffer.Num();
34   Вызывает Buffer.AddUninitialized(FileSize)
35   Вызывает Reader->Serialize(Buffer.GetData()+BufferSizeBefore, FileSize)
38 Объявляет — bool Success = Reader->Close();
39 Операция — delete Reader
40 Возвращает Success
```

<a id="sym-1066673"></a>

## UE::NNEEditor::Internal::OnnxFileLoaderHelper::InitUNNEModelDataFromFile

Source/Editor/NNEEditor/Private/NNEEditorOnnxFileLoaderHelper.cpp, строка 44 · function

```
bool UE::NNEEditor::Internal::OnnxFileLoaderHelper::InitUNNEModelDataFromFile(UNNEModelData & ModelData,int64 & ModelFileSize,const FString & Filename)
```

AST · строки 44–131

```
46 Объявляет — FString FileExtension = FPaths::GetExtension(Filename);
47 Записывает в ModelFileSize значение 0
49 Объявляет — TArray64<uint8> OnnxData;
50 Если (!FFileHelper::LoadFileToArray(OnnxData, *Filename))
52   Вызывает UE_LOGF(LogNNE, Error, "Failed to load file '%ls'", *Filename)
53   Возвращает false
56 Если (!*FileExtension || OnnxData.IsEmpty())
58   Возвращает false
61 Объявляет — TSet<FString> ExternalDataRelativeFilePaths;
64 Если (UE::NNEEditor::Private::OnnxModelInspectorHelper::IsSharedLibFunctionPointerSetup())
66   Если (!UE::NNEEditor::Private::OnnxModelInspectorHelper::GetExternalDataFilePaths(OnnxData, ExternalDataRelativeFilePaths))
68     Вызывает UE_LOGF(LogNNE, Warning, "Could not parse the input model as ONNX ModelProto, model external data won't be imported if any.")
72 Записывает в ModelFileSize значение OnnxData.Num()
74 Объявляет — TMap<FString, TConstArrayView64<uint8>> AdditionalBuffers;
75 Объявляет — TArray64<uint8> OnnxExternalDataBytesBuffer;
76 Объявляет — TArray64<uint8> OnnxExternalDataDescriptorBuffer;
78 Если (!ExternalDataRelativeFilePaths.IsEmpty())
80   Объявляет — FString BasePath = FPaths::GetPath(*Filename);
81   Объявляет — TMap<FString, int64> OnnxExternalDataDescriptor;
82   Объявляет — int64 TotalFileSize = 0;
84   Перебор — for (const FString& DataRelativeFilePath : ExternalDataRelativeFilePaths)
86     Объявляет — FString DataFilePath = FPaths::Combine(BasePath, DataRelativeFilePath);
87     Объявляет — int64 FileSize = IFileManager::Get().FileSize(*DataFilePath);
88     Если (FileSize < 0)
90       Вызывает UE_LOGF(LogNNE, Error, "Failed to find file size for external data file '%ls' for Onnx Model '%ls'", *DataFilePath, *Filename)
91       Возвращает false
94     Вызывает OnnxExternalDataDescriptor.Emplace(DataRelativeFilePath, FileSize)
95     Обновляет TotalFileSize операцией += с FileSize
98   Вызывает OnnxExternalDataBytesBuffer.Reset(TotalFileSize)
99   Перебор — for (const FString& DataRelativeFilePath : ExternalDataRelativeFilePaths)
101     Объявляет — FString DataFilePath = FPaths::Combine(BasePath, DataRelativeFilePath);
103     Если (!Details::AppendFileToArray(DataFilePath, OnnxExternalDataBytesBuffer))
105       Вызывает UE_LOGF(LogNNE, Error, "Failed to load external data file '%ls' for Onnx Model '%ls'", *DataFilePath, *Filename)
106       Возвращает false
112   Вызывает check(OnnxExternalDataBytesBuffer.Num() == TotalFileSize)
115   Объявляет — static FString OnnxExternalDataDescriptorKey(TEXT("OnnxExternalDataDescriptor"));
116   Объявляет — static FString OnnxExternalDataBytesKey(TEXT("OnnxExternalDataBytes"));
118   Объявляет — FMemoryWriter64 OnnxExternalDataAggregatedDescriptorWriter(OnnxExternalDataDescriptorBuffer, /*bIsPersistent = */true);
120   Операция — OnnxExternalDataAggregatedDescriptorWriter << OnnxExternalDataDescriptor
122   Вызывает AdditionalBuffers.Emplace(OnnxExternalDataDescriptorKey, OnnxExternalDataDescriptorBuffer)
123   Вызывает AdditionalBuffers.Emplace(OnnxExternalDataBytesKey, OnnxExternalDataBytesBuffer)
125   Обновляет ModelFileSize операцией += с OnnxExternalDataBytesBuffer.Num()
128 Вызывает ModelData.Init(*FileExtension, OnnxData, AdditionalBuffers)
130 Возвращает true
```

<a id="sym-1066674"></a>

## UE::NNEEditor::Internal::OnnxFileLoaderHelper::InitUNNEModelDataFromFile

Source/Editor/NNEEditor/Private/NNEEditorOnnxFileLoaderHelper.h, строка 10 · prototype

```
bool UE::NNEEditor::Internal::OnnxFileLoaderHelper::InitUNNEModelDataFromFile(UNNEModelData & ModelData,int64 & ModelFileSize,const FString & Filename)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066673)

<a id="sym-1066675"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::GetInstance

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 23 · function

```
FNNEOnnxToolsWrapper & UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::GetInstance()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FNNEOnnxToolsWrapper Instance;
26 Возвращает Instance
```

<a id="sym-1066676"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::SetupSharedLibFunctionPointer

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 29 · function

```
void UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::SetupSharedLibFunctionPointer(void * SharedLibHandle)
```

AST · строки 29–43

```
31 Если (SharedLibHandle)
33   Записывает в CreateExternalDataDescriptor значение reinterpret_cast<CreateExternalDataDescriptorFn>(FPlatformProcess::GetDllExport(SharedLibHandle, TEXT("NNEEditorOnnxTools_CreateExternalDataDescriptor")))
34   Записывает в ReleaseExternalDataDescriptor значение reinterpret_cast<ReleaseExternalDataDescriptorFn>(FPlatformProcess::GetDllExport(SharedLibHandle, TEXT("NNEEditorOnnxTools_ReleaseExternalDataDescriptor")))
35   Записывает в GetNextExternalDataPath значение reinterpret_cast<GetNextExternalDataPathFn>(FPlatformProcess::GetDllExport(SharedLibHandle, TEXT("NNEEditorOnnxTools_GetNextExternalDataPath")))
37 Если (CreateExternalDataDescriptor == nullptr || ReleaseExternalDataDescriptor == nullptr || GetNextExternalDataPath == nullptr)
41   Вызывает UE_LOGF(LogNNE, Warning, "Could not find required function pointers in NNEEditorOnnxTools shared library.")
```

<a id="sym-1066677"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::ClearSharedLibFunctionPointer

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 45 · function

```
void UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::ClearSharedLibFunctionPointer()
```

AST · строки 45–50

```
47 Записывает в CreateExternalDataDescriptor значение nullptr
48 Записывает в ReleaseExternalDataDescriptor значение nullptr
49 Записывает в GetNextExternalDataPath значение nullptr
```

<a id="sym-1066678"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::IsSharedLibFunctionPointerSetup

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 52 · function

```
bool UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::IsSharedLibFunctionPointerSetup()
```

AST · строки 52–57

```
54 Возвращает (CreateExternalDataDescriptor != nullptr && ReleaseExternalDataDescriptor != nullptr && GetNextExternalDataPath != nullptr)
```

<a id="sym-1066679"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::GetExternalDataFilePaths

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 59 · function

```
bool UE::NNEEditor::Private::OnnxModelInspectorHelper::FNNEOnnxToolsWrapper::GetExternalDataFilePaths(TConstArrayView<uint8> ONNXData,TSet<FString> & ExternalDataFilePaths)
```

AST · строки 59–88

```
61 Вызывает ExternalDataFilePaths.Reset()
63 Если (!IsSharedLibFunctionPointerSetup())
64   Возвращает false
66 Объявляет — NNEEditorOnnxTools_ExternalDataDescriptor* ExternalDataDescriptor = nullptr;
67 Объявляет — const NNEEditorOnnxTools_Status Result = CreateExternalDataDescriptor(ONNXData.GetData(), ONNXData.Num(), &ExternalDataDescriptor);
69 Если (Result == NNEEditorOnnxTools_Status::Ok)
71   Объявляет — const char* ExternalPathFromLib = GetNextExternalDataPath(ExternalDataDescriptor);
72   Цикл с условием — while (ExternalPathFromLib != nullptr)
74     Объявляет — const FString ExternalPath = StringCast<TCHAR>(ExternalPathFromLib).Get();
75     Вызывает ExternalDataFilePaths.Emplace(ExternalPath)
76     Записывает в ExternalPathFromLib значение GetNextExternalDataPath(ExternalDataDescriptor)
79   Вызывает ReleaseExternalDataDescriptor(&ExternalDataDescriptor)
81 Иначе
83   Возвращает false
86 Возвращает true
```

<a id="sym-1066680"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::SetupSharedLibFunctionPointer

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 91 · function

```
void UE::NNEEditor::Private::OnnxModelInspectorHelper::SetupSharedLibFunctionPointer(void * SharedLibHandle)
```

AST · строки 91–94

```
93 Вызывает FNNEOnnxToolsWrapper::GetInstance().SetupSharedLibFunctionPointer(SharedLibHandle)
```

<a id="sym-1066681"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::ClearSharedLibFunctionPointer

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 96 · function

```
void UE::NNEEditor::Private::OnnxModelInspectorHelper::ClearSharedLibFunctionPointer()
```

AST · строки 96–99

```
98 Вызывает FNNEOnnxToolsWrapper::GetInstance().ClearSharedLibFunctionPointer()
```

<a id="sym-1066682"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::IsSharedLibFunctionPointerSetup

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 101 · function

```
bool UE::NNEEditor::Private::OnnxModelInspectorHelper::IsSharedLibFunctionPointerSetup()
```

AST · строки 101–104

```
103 Возвращает FNNEOnnxToolsWrapper::GetInstance().IsSharedLibFunctionPointerSetup()
```

<a id="sym-1066683"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::GetExternalDataFilePaths

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.cpp, строка 106 · function

```
bool UE::NNEEditor::Private::OnnxModelInspectorHelper::GetExternalDataFilePaths(TConstArrayView<uint8> ONNXData,TSet<FString> & ExternalDataFilePaths)
```

AST · строки 106–109

```
108 Возвращает FNNEOnnxToolsWrapper::GetInstance().GetExternalDataFilePaths(ONNXData, ExternalDataFilePaths)
```

<a id="sym-1066684"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::SetupSharedLibFunctionPointer

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.h, строка 8 · prototype

```
void UE::NNEEditor::Private::OnnxModelInspectorHelper::SetupSharedLibFunctionPointer(void * SharedLibHandle)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066680)

<a id="sym-1066685"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::ClearSharedLibFunctionPointer

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.h, строка 9 · prototype

```
void UE::NNEEditor::Private::OnnxModelInspectorHelper::ClearSharedLibFunctionPointer()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066681)

<a id="sym-1066686"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::IsSharedLibFunctionPointerSetup

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.h, строка 10 · prototype

```
bool UE::NNEEditor::Private::OnnxModelInspectorHelper::IsSharedLibFunctionPointerSetup()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066682)

<a id="sym-1066687"></a>

## UE::NNEEditor::Private::OnnxModelInspectorHelper::GetExternalDataFilePaths

Source/Editor/NNEEditor/Private/NNEEditorOnnxModelInspector.h, строка 11 · prototype

```
bool UE::NNEEditor::Private::OnnxModelInspectorHelper::GetExternalDataFilePaths(TConstArrayView<uint8> ONNXData,TSet<FString> & ExternalDataFilePaths)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066683)

<a id="sym-1066688"></a>

## NNEEditorOnnxTools_CreateExternalDataDescriptor

Source/Editor/NNEEditor/Private/NNEEditorOnnxTools.h, строка 37 · prototype

```
NNEEDITORONNXTOOLS_API NNEEditorOnnxTools_Status NNEEditorOnnxTools_CreateExternalDataDescriptor(const void * InData,const int Size,NNEEditorOnnxTools_ExternalDataDescriptor ** Descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1066689"></a>

## NNEEditorOnnxTools_ReleaseExternalDataDescriptor

Source/Editor/NNEEditor/Private/NNEEditorOnnxTools.h, строка 39 · prototype

```
NNEEDITORONNXTOOLS_API void NNEEditorOnnxTools_ReleaseExternalDataDescriptor(NNEEditorOnnxTools_ExternalDataDescriptor ** Descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1066690"></a>

## NNEEditorOnnxTools_GetNextExternalDataPath

Source/Editor/NNEEditor/Private/NNEEditorOnnxTools.h, строка 41 · prototype

```
NNEEDITORONNXTOOLS_API const char * NNEEditorOnnxTools_GetNextExternalDataPath(NNEEditorOnnxTools_ExternalDataDescriptor * Descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1066691"></a>

## SNewLevelTemplateTile::SLATE_BEGIN_ARGS

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 69 · function

```
SNewLevelTemplateTile::SLATE_BEGIN_ARGS(SNewLevelTemplateTile)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1066692"></a>

## SNewLevelTemplateTile::SLATE_ARGUMENT

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 70 · function

```
SNewLevelTemplateTile::SLATE_ARGUMENT(TSharedPtr<FNewLevelTemplateItem>,Item)
```

Границы Ctags · строки 70–81

```
75 Если (!ensure(Item.IsValid()))
77   Возвращает SNew(STableRow<TSharedPtr<FNewLevelTemplateItem>>, OwnerTable)
80 Возвращает SNew(SNewLevelTemplateTile, OwnerTable).Item(Item)
```

<a id="sym-1066693"></a>

## SNewLevelTemplateTile::Construct

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 83 · function

```
void SNewLevelTemplateTile::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 83–150

```
85 Вызывает check(InArgs._Item.IsValid())
87 Вызывает STableRow::Construct( STableRow::FArguments() .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) .Content() [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(NewLevelDialogDefs::TemplateTileWidth) .HeightOverride(NewLevelDialogDefs::TemplateTileWidth) // use width on purpose, this is a square [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(InArgs._Item->ThumbnailBrush.Get()) ] ] ] // Name + SVerticalBox::Slot() [ SNew(SBorder) .Padding(FMargin(5.0f, 0)) .VAlign(VAlign_Top) .Padding(FMargin(3.0f, 3.0f)) .BorderImage(this, &SNewLevelTemplateTile::GetNameAreaBackgroundBrush) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .WrapTextAt(NewLevelDialogDefs::TemplateTileWidth - 4.0f) .LineBreakPolicy(FBreakIterator::CreateCamelCaseBreakIterator()) .Text(InArgs._Item->Name) .ColorAndOpacity(this, &SNewLevelTemplateTile::GetNameAreaTextColor) ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(this, &SNewLevelTemplateTile::GetSelectionOutlineBrush) ] ] ], OwnerTable )
```

<a id="sym-1066694"></a>

## SNewLevelTemplateTile::GetSelectionOutlineBrush

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 153 · function

```
const FSlateBrush * SNewLevelTemplateTile::GetSelectionOutlineBrush() const
```

AST · строки 153–175

```
155 Объявляет — const bool bIsSelected = IsSelected();
156 Объявляет — const bool bIsTileHovered = IsHovered();
158 Если (bIsSelected && bIsTileHovered)
160   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
161   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
163 Иначе
163   Если (bIsSelected)
165     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
166     Возвращает FAppStyle::Get().GetBrush(Selected)
168   Иначе
168     Если (bIsTileHovered)
170       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
171       Возвращает FAppStyle::Get().GetBrush(Hovered)
174 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1066695"></a>

## SNewLevelTemplateTile::GetNameAreaBackgroundBrush

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 177 · function

```
const FSlateBrush * SNewLevelTemplateTile::GetNameAreaBackgroundBrush() const
```

AST · строки 177–199

```
179 Объявляет — const bool bIsSelected = IsSelected();
180 Объявляет — const bool bIsRowHovered = IsHovered();
182 Если (bIsSelected && bIsRowHovered)
184   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground");
185   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
187 Иначе
187   Если (bIsSelected)
189     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground");
190     Возвращает FAppStyle::Get().GetBrush(Selected)
192   Иначе
192     Если (bIsRowHovered)
194       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground");
195       Возвращает FAppStyle::Get().GetBrush(Hovered)
198 Возвращает FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")
```

<a id="sym-1066696"></a>

## SNewLevelTemplateTile::GetNameAreaTextColor

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 201 · function

```
FSlateColor SNewLevelTemplateTile::GetNameAreaTextColor() const
```

AST · строки 201–212

```
203 Объявляет — const bool bIsSelected = IsSelected();
204 Объявляет — const bool bIsRowHovered = IsHovered();
206 Если (bIsSelected || bIsRowHovered)
208   Возвращает FStyleColors::White
211 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1066697"></a>

## SNewLevelDialog::SLATE_BEGIN_ARGS

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 222 · function

```
SNewLevelDialog::SLATE_BEGIN_ARGS(SNewLevelDialog)
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-1066698"></a>

## SNewLevelDialog::SLATE_ATTRIBUTE

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 224 · function

```
SNewLevelDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 224–314

```
233 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
235 Записывает в TemplateItemsList значение MakeTemplateItems(InArgs._bShowPartitionedTemplates.Get(), InArgs._ShowEmptyTemplate.Get(), InArgs._Templates.Get())
237 Записывает в TemplateListView значение SNew(STileView<TSharedPtr<FNewLevelTemplateItem>>) .ListItemsSource(&TemplateItemsList) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile_Static(&SNewLevelTemplateTile::BuildTile) .OnMouseButtonDoubleClick(this, &SNewLevelDialog::HandleTemplateItemDoubleClick) .ItemHeight(NewLevelDialogDefs::TemplateTileHeight + 9) .ItemWidth(NewLevelDialogDefs::TemplateTileWidth + 9)
247 Объявляет — TSharedPtr<SButton> CreateButton;
249 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(8.0f, 8.0f)) [ SNew(SVerticalBox) // Top section with template thumbnails +SVerticalBox::Slot() [ SNew(SScrollBorder, TemplateListView.ToSharedRef()) [ TemplateListView.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(-8.0f, 0.0f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) .Thickness(2.0f) ] // Bottom section with dialog buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(8.0f, 16.0f, 8.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 8.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(CreateButton, SPrimaryButton) .Text(LOCTEXT("Create", "Create")) .IsEnabled(this, &SNewLevelDialog::CanCreateLevel) .OnClicked(this, &SNewLevelDialog::OnCreateClicked) ] + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SNewLevelDialog::OnCancelClicked) ] ] ] ]
306 Вызывает check(CreateButton != nullptr)
307 Вызывает ParentWindowPtr.Pin().Get()->SetWidgetToFocusOnActivate( CreateButton )
310 Если (!TemplateItemsList.IsEmpty())
312   Вызывает TemplateListView->SetSelection(TemplateItemsList[0])
```

<a id="sym-1066699"></a>

## SNewLevelDialog::GetChosenTemplate

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 316 · function

```
FString SNewLevelDialog::GetChosenTemplate() const
```

AST · строки 316–330

```
318 Объявляет — FString Result;
319 Если (OutTemplateItem.IsValid())
321   Записывает в Result значение OutTemplateItem->TemplateMapInfo.Map.GetLongPackageName()
323   Если (Result.IsEmpty())
325     Записывает в Result значение OutTemplateItem->TemplateMapInfo.Map.GetAssetPathString()
329 Возвращает Result
```

<a id="sym-1066700"></a>

## SNewLevelDialog::GetChosenTemplateMapInfo

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 332 · function

```
FTemplateMapInfo SNewLevelDialog::GetChosenTemplateMapInfo() const
```

AST · строки 332–332

```
332 Возвращает OutTemplateItem.IsValid() ? OutTemplateItem->TemplateMapInfo : FTemplateMapInfo()
```

<a id="sym-1066701"></a>

## SNewLevelDialog::IsPartitionedWorld

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 333 · function

```
bool SNewLevelDialog::IsPartitionedWorld() const
```

AST · строки 333–333

```
333 Возвращает OutTemplateItem.IsValid() && OutTemplateItem->Type == FNewLevelTemplateItem::NewLevelType::EmptyWorldPartition
```

<a id="sym-1066702"></a>

## SNewLevelDialog::IsTemplateChosen

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 334 · function

```
bool SNewLevelDialog::IsTemplateChosen() const
```

Возвращает результат OutTemplateItem.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает OutTemplateItem.IsValid()
```

<a id="sym-1066703"></a>

## SNewLevelDialog::AddReferencedObjects

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 337 · function

```
void SNewLevelDialog::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 337–346

```
339 Перебор — for (const TSharedPtr<FNewLevelTemplateItem>& It : TemplateItemsList)
341   Если (It.IsValid() && It->ThumbnailAsset)
343     Вызывает Collector.AddReferencedObject(It->ThumbnailAsset)
```

<a id="sym-1066704"></a>

## SNewLevelDialog::GetReferencerName

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 348 · function

```
FString SNewLevelDialog::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SNewLevelDialog". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает TEXT("SNewLevelDialog")
```

<a id="sym-1066705"></a>

## SNewLevelDialog::MakeTemplateItems

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 355 · function

```
TArray<TSharedPtr<FNewLevelTemplateItem>> SNewLevelDialog::MakeTemplateItems(bool bShowPartitionedTemplates,FNewLevelDialogModule::EShowEmptyTemplate ShowEmptyTemplate,const TArray<FTemplateMapInfo> & TemplateMapInfos)
```

AST · строки 355–494

```
357 Объявляет — TArray<TSharedPtr<FNewLevelTemplateItem>> TemplateItems;
360 Объявляет — int32 CurrentIndex = 0;
361 Перебор — for (const FTemplateMapInfo& TemplateMapInfo : TemplateMapInfos)
363   Если (!bShowPartitionedTemplates && ULevel::GetIsLevelPartitionedFromPackage(FName(*TemplateMapInfo.Map.ToString())))
365     Операция — CurrentIndex++
366     Переходит к следующей итерации — continue;
369   Объявляет — TSharedPtr<FNewLevelTemplateItem> Item = MakeShareable(new FNewLevelTemplateItem());
370   Записывает в Item->TemplateMapInfo значение TemplateMapInfo
371   Записывает в Item->Type значение FNewLevelTemplateItem::NewLevelType::Template
372   Записывает в Item->Name значение TemplateMapInfo.DisplayName
373   Записывает в Item->Category значение TemplateMapInfo.Category
374   Записывает в Item->OriginalIndex значение CurrentIndex++
376   Объявляет — TSoftObjectPtr<UTexture2D> ThumbnailSoftObjectPtr;
377   Если (TemplateMapInfo.Thumbnail.IsValid())
379     Записывает в ThumbnailSoftObjectPtr значение TemplateMapInfo.Thumbnail
381   Иначе
381     Если (!TemplateMapInfo.ThumbnailTexture.IsNull())
383       Записывает в ThumbnailSoftObjectPtr значение TemplateMapInfo.ThumbnailTexture
386   Объявляет — UTexture2D* ThumbnailTexture = nullptr;
387   Если (!ThumbnailSoftObjectPtr.IsNull())
389     Записывает в ThumbnailTexture значение ThumbnailSoftObjectPtr.Get()
390     Если (!ThumbnailTexture)
392       Записывает в ThumbnailTexture значение ThumbnailSoftObjectPtr.LoadSynchronous()
393       Если (ThumbnailTexture)
396         Если (!ThumbnailTexture->GetPackage()->HasAllPackagesFlags(PKG_FilterEditorOnly))
399           Вызывает ThumbnailTexture->FinishCachePlatformData()
400           Вызывает ThumbnailTexture->UpdateResource()
406   Если (ThumbnailTexture)
409     Записывает в Item->ThumbnailAsset значение ThumbnailTexture
412     Записывает в Item->ThumbnailBrush значение MakeUnique<FSlateImageBrush>( ThumbnailTexture, FVector2D(ThumbnailTexture->GetSizeX(), ThumbnailTexture->GetSizeY()))
416     Если (Item->Name.IsEmpty())
418       Записывает в Item->Name значение FText::FromString(ThumbnailTexture->GetName().Replace(TEXT("_"), TEXT(" ")))
421   Иначе
424     Записывает в Item->ThumbnailBrush значение MakeUnique<FSlateBrush>(*FAppStyle::Get().GetBrush("UnrealDefaultThumbnail"))
426     Если (Item->Name.IsEmpty())
428       Записывает в Item->Name значение FText::FromString(FPaths::GetBaseFilename(TemplateMapInfo.Map.ToString()))
432   Вызывает check(Item->ThumbnailBrush)
433   Записывает в Item->ThumbnailBrush->OutlineSettings.CornerRadii значение FVector4(4, 4, 0, 0)
434   Записывает в Item->ThumbnailBrush->OutlineSettings.RoundingType значение ESlateBrushRoundingType::FixedRadius
435   Записывает в Item->ThumbnailBrush->DrawAs значение ESlateBrushDrawType::RoundedBox
437   Вызывает TemplateItems.Add(Item)
441 Если (ShowEmptyTemplate == FNewLevelDialogModule::EShowEmptyTemplate::Show)
443   Объявляет — TSharedPtr<FNewLevelTemplateItem> NewItem = MakeShareable(new FNewLevelTemplateItem());
444   Записывает в NewItem->Type значение FNewLevelTemplateItem::NewLevelType::Empty
445   Записывает в NewItem->Name значение LOCTEXT("NewLevelItemLabel", "Empty Level")
446   Записывает в NewItem->ThumbnailBrush значение MakeUnique<FSlateBrush>(*FAppStyle::GetBrush("NewLevelDialog.Blank"))
447   Записывает в NewItem->ThumbnailBrush->OutlineSettings.CornerRadii значение FVector4(4, 4, 0, 0)
448   Записывает в NewItem->ThumbnailBrush->OutlineSettings.RoundingType значение ESlateBrushRoundingType::FixedRadius
449   Записывает в NewItem->ThumbnailBrush->DrawAs значение ESlateBrushDrawType::RoundedBox
450   Вызывает TemplateItems.Add(NewItem)
453 Объявляет — const FString& OpenWorldCategory = TEXT("OpenWorld");
455 Если (bShowPartitionedTemplates)
458   Объявляет — TSharedPtr<FNewLevelTemplateItem> NewItemWP = MakeShareable(new FNewLevelTemplateItem());
459   Записывает в NewItemWP->Type значение FNewLevelTemplateItem::NewLevelType::EmptyWorldPartition
460   Записывает в NewItemWP->Name значение LOCTEXT("NewWPLevelItemLabel", "Empty Open World")
461   Записывает в NewItemWP->Category значение OpenWorldCategory
462   Записывает в NewItemWP->ThumbnailBrush значение MakeUnique<FSlateBrush>(*FAppStyle::GetBrush("NewLevelDialog.BlankWP"))
463   Записывает в NewItemWP->ThumbnailBrush->OutlineSettings.CornerRadii значение FVector4(4, 4, 0, 0)
464   Записывает в NewItemWP->ThumbnailBrush->OutlineSettings.RoundingType значение ESlateBrushRoundingType::FixedRadius
465   Записывает в NewItemWP->ThumbnailBrush->DrawAs значение ESlateBrushDrawType::RoundedBox
466   Вызывает TemplateItems.Add(NewItemWP)
470 Вызывает TemplateItems.Sort([&OpenWorldCategory](const TSharedPtr<FNewLevelTemplateItem>& LHS, const TSharedPtr<FNewLevelTemplateItem>& RHS) { if (LHS->Category == RHS->Category) { if (LHS->Type == RHS->Type) { return LHS->OriginalIndex < RHS->OriginalIndex; } return LHS->Type > RHS->Type; } else if (LHS->Category == OpenWorldCategory) { return true; } else if (RHS->Category == OpenWorldCategory) { return false; } return LHS->Category > RHS->Category; })
493 Возвращает TemplateItems
```

<a id="sym-1066706"></a>

## SNewLevelDialog::MakeTemplateItems::__anon9f193a0f0102

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 471 · function

```
SNewLevelDialog::MakeTemplateItems::__anon9f193a0f0102(const TSharedPtr<FNewLevelTemplateItem>& LHS, const TSharedPtr<FNewLevelTemplateItem>& RHS)
```

Лямбда AST · строки 471–491

```
470 Захват лямбды — [&OpenWorldCategory]
472 Если (LHS->Category == RHS->Category)
474   Если (LHS->Type == RHS->Type)
476     Возвращает LHS->OriginalIndex < RHS->OriginalIndex
479   Возвращает LHS->Type > RHS->Type
481 Иначе
481   Если (LHS->Category == OpenWorldCategory)
483     Возвращает true
485   Иначе
485     Если (RHS->Category == OpenWorldCategory)
487       Возвращает false
490 Возвращает LHS->Category > RHS->Category
```

<a id="sym-1066707"></a>

## SNewLevelDialog::CanCreateLevel

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 496 · function

```
bool SNewLevelDialog::CanCreateLevel() const
```

AST · строки 496–504

```
498 Если (!ensure(TemplateListView.IsValid()))
500   Возвращает false
503 Возвращает TemplateListView->GetNumItemsSelected() == 1
```

<a id="sym-1066708"></a>

## SNewLevelDialog::OnCreateClicked

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 506 · function

```
FReply SNewLevelDialog::OnCreateClicked()
```

AST · строки 506–523

```
508 Если (!ensure(TemplateListView.IsValid()))
510   Возвращает FReply::Handled()
513 Объявляет — const TArray<TSharedPtr<FNewLevelTemplateItem>> Items = TemplateListView->GetSelectedItems();
514 Если (!ensure(Items.Num() == 1))
516   Возвращает FReply::Handled()
519 Записывает в OutTemplateItem значение Items[0]
521 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
522 Возвращает FReply::Handled()
```

<a id="sym-1066709"></a>

## SNewLevelDialog::OnCancelClicked

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 525 · function

```
FReply SNewLevelDialog::OnCancelClicked()
```

AST · строки 525–529

```
527 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
528 Возвращает FReply::Handled()
```

<a id="sym-1066710"></a>

## SNewLevelDialog::OnKeyDown

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 531 · function

```
FReply SNewLevelDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 531–539

```
533 Если ( InKeyEvent.GetKey() == EKeys::Escape )
535   Возвращает OnCancelClicked()
538 Возвращает SCompoundWidget::OnKeyDown( MyGeometry, InKeyEvent )
```

<a id="sym-1066711"></a>

## SNewLevelDialog::HandleTemplateItemDoubleClick

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 541 · function

```
void SNewLevelDialog::HandleTemplateItemDoubleClick(TSharedPtr<FNewLevelTemplateItem>)
```

Передаёт управление OnCreateClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает OnCreateClicked()
```

<a id="sym-1066712"></a>

## IMPLEMENT_MODULE

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 557 · prototype

```
IMPLEMENT_MODULE(FNewLevelDialogModule,NewLevelDialog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1066713"></a>

## FNewLevelDialogModule::StartupModule

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 561 · function

```
void FNewLevelDialogModule::StartupModule()
```

AST · строки 561–563

```
562 Пустое тело функции.
```

<a id="sym-1066714"></a>

## FNewLevelDialogModule::ShutdownModule

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 565 · function

```
void FNewLevelDialogModule::ShutdownModule()
```

AST · строки 565–567

```
566 Пустое тело функции.
```

<a id="sym-1066715"></a>

## FNewLevelDialogModule::CreateAndShowNewLevelDialog

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 569 · function

```
bool FNewLevelDialogModule::CreateAndShowNewLevelDialog(const TSharedPtr<const SWidget> ParentWidget,FString & OutTemplateMapPackageName,bool bShowPartitionedTemplates,bool & bOutIsPartitionedWorld,FTemplateMapInfo * OutTemplateMapInfo,EShowEmptyTemplate ShowEmptyTemplate)
```

AST · строки 569–573

```
571 Объявляет — TArray<FTemplateMapInfo> EmptyTemplates;
572 Возвращает CreateAndShowTemplateDialog(ParentWidget, LOCTEXT("WindowHeader", "New Level"), GUnrealEd ? GUnrealEd->GetTemplateMapInfos() : EmptyTemplates, OutTemplateMapPackageName, bShowPartitionedTemplates, bOutIsPartitionedWorld, OutTemplateMapInfo, ShowEmptyTemplate)
```

<a id="sym-1066716"></a>

## FNewLevelDialogModule::CreateAndShowTemplateDialog

Source/Editor/NewLevelDialog/Private/NewLevelDialogModule.cpp, строка 575 · function

```
bool FNewLevelDialogModule::CreateAndShowTemplateDialog(const TSharedPtr<const SWidget> ParentWidget,const FText & Title,const TArray<FTemplateMapInfo> & Templates,FString & OutTemplateMapPackageName,bool bShowPartitionedTemplates,bool & bOutIsPartitionedWorld,FTemplateMapInfo * OutTemplateMapInfo,EShowEmptyTemplate ShowEmptyTemplate)
```

AST · строки 575–614

```
578 Объявляет — FVector2D WindowClientSize(NewLevelDialogDefs::DefaultWindowWidth, NewLevelDialogDefs::DefaultWindowHeight);
579 Если (Templates.Num() > 9)
581   Записывает в WindowClientSize значение FVector2D(NewLevelDialogDefs::LargeWindowWidth, NewLevelDialogDefs::LargeWindowHeight)
584 Объявляет — TSharedPtr<SWindow> NewLevelWindow = SNew(SWindow) .Title(Title) .ClientSize(WindowClientSize) .MinHeight(NewLevelDialogDefs::MinWindowHeight) .MinWidth(NewLevelDialogDefs::MinWindowWidth) .SizingRule( ESizingRule::UserSized ) .SupportsMinimize(false) .SupportsMaximize(false);
594 Объявляет — TSharedRef<SNewLevelDialog> NewLevelDialog = SNew(SNewLevelDialog) .ParentWindow(NewLevelWindow) .Templates(Templates) .bShowPartitionedTemplates(bShowPartitionedTemplates) .ShowEmptyTemplate(ShowEmptyTemplate);
601 Вызывает NewLevelWindow->SetContent(NewLevelDialog)
603 Вызывает FSlateApplication::Get().AddModalWindow(NewLevelWindow.ToSharedRef(), ParentWidget)
605 Если (OutTemplateMapInfo)
607   Записывает в *OutTemplateMapInfo значение NewLevelDialog->GetChosenTemplateMapInfo()
610 Записывает в OutTemplateMapPackageName значение NewLevelDialog->GetChosenTemplate()
611 Записывает в bOutIsPartitionedWorld значение NewLevelDialog->IsPartitionedWorld()
613 Возвращает NewLevelDialog->IsTemplateChosen()
```

<a id="sym-1066717"></a>

## FNewLevelDialogModule::StartupModule

Source/Editor/NewLevelDialog/Public/NewLevelDialogModule.h, строка 31 · prototype

```
void FNewLevelDialogModule::StartupModule()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066713)

Комментарий исходника

```
Called right after the plugin DLL has been loaded and the plugin object has been created
```

<a id="sym-1066718"></a>

## FNewLevelDialogModule::ShutdownModule

Source/Editor/NewLevelDialog/Public/NewLevelDialogModule.h, строка 36 · prototype

```
void FNewLevelDialogModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066714)

Комментарий исходника

```
Called before the plugin is unloaded, right before the plugin object is destroyed.
```

<a id="sym-1066719"></a>

## FNewLevelDialogModule::CreateAndShowNewLevelDialog

Source/Editor/NewLevelDialog/Public/NewLevelDialogModule.h, строка 49 · prototype

```
bool FNewLevelDialogModule::CreateAndShowNewLevelDialog(const TSharedPtr<const SWidget> ParentWidget,FString & OutTemplateMapPackageName,bool bShowPartitionedTemplates,bool & bOutPartitionedWorld,FTemplateMapInfo * OutTemplateMapInfo=nullptr,EShowEmptyTemplate ShowEmptyTemplate=EShowEmptyTemplate::Show)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066715)

Комментарий исходника

```
Creates and show a window with an SNewLevelDialog

@param	ParentWidget - The parent widget for the modal window showing the dialog
@param	OutTemplateName	- (out) The package name of the template map selected by the user. Empty if blank map selected.
@param	bShowPartitionedTemplates - If true, we allow partitioned world templates to be shown in the dialog.
@param	bOutPartitionedWorld - (out) If true and OutTemplateName is empty, the empty map should be partitioned.
@param	OutTemplateMapInfo - (out) If not null, will be set to the template map selected by the user.
@param	ShowEmptyTemplate - Control if 'Empty Level' template should appear or not
@return	true if the user selected a valid item, false if the user canceled
```

<a id="sym-1066720"></a>

## FNewLevelDialogModule::CreateAndShowTemplateDialog

Source/Editor/NewLevelDialog/Public/NewLevelDialogModule.h, строка 64 · prototype

```
bool FNewLevelDialogModule::CreateAndShowTemplateDialog(const TSharedPtr<const SWidget> ParentWidget,const FText & Title,const TArray<FTemplateMapInfo> & Templates,FString & OutTemplateMapPackageName,bool bShowPartitionedTemplates,bool & bOutPartitionedWorld,FTemplateMapInfo * OutTemplateMapInfo=nullptr,EShowEmptyTemplate ShowEmptyTemplate=EShowEmptyTemplate::Show)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066716)

Комментарий исходника

```
Creates and show a window with an SNewLevelDialog

@param	ParentWidget - The parent widget for the modal window showing the dialog
@param   Title - The dialog's title
@param   Templates - The list of template to be shown in the dialog
@param	OutTemplateName	- (out) The package name of the template map selected by the user. Empty if blank map selected.
@param	bShowPartitionedTemplates - If true, we allow partitioned world templates to be shown in the dialog.
@param	bOutPartitionedWorld - (out) If true and OutTemplateName is empty, the empty map should be partitioned.
@param	OutTemplateMapInfo - (out) If not null, will be set to the template map selected by the user.
@param	ShowEmptyTemplate - Control if 'Empty Level' template should appear or not
@return	true if the user selected a valid item, false if the user canceled
```

<a id="sym-1066721"></a>

## UBasicOverlaysFactory::UBasicOverlaysFactory

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactory.cpp, строка 19 · function

```
UBasicOverlaysFactory::UBasicOverlaysFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–26

```
20 Инициализирует — : Super(ObjectInitializer)
22 Вызывает Formats.Add(TEXT("srt;SubRip Subtitles"))
24 Записывает в SupportedClass значение UBasicOverlays::StaticClass()
25 Записывает в bEditorImport значение true
```

<a id="sym-1066722"></a>

## UBasicOverlaysFactory::FactoryCanImport

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactory.cpp, строка 32 · function

```
bool UBasicOverlaysFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 32–37

```
34 Объявляет — FOverlaysImporter Importer;
36 Возвращает Importer.OpenFile(Filename)
```

<a id="sym-1066723"></a>

## UBasicOverlaysFactory::FactoryCreateFile

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactory.cpp, строка 39 · function

```
UObject * UBasicOverlaysFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 39–58

```
41 Объявляет — UBasicOverlays* OverlayObject = NewObject<UBasicOverlays>(InParent, InClass, InName, Flags);
43 Объявляет — FOverlaysImporter Importer;
45 Если (Importer.OpenFile(Filename))
47   Вызывает Importer.ImportBasic(OverlayObject->Overlays)
50 Ветка препроцессора — #if WITH_EDITORONLY_DATA
51   Если (OverlayObject->AssetImportData != nullptr)
53     Вызывает OverlayObject->AssetImportData->Update(UFactory::GetCurrentFilename())
57 Возвращает OverlayObject
```

<a id="sym-1066724"></a>

## UBasicOverlaysFactory::FactoryCanImport

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactory.h, строка 30 · prototype

```
bool UBasicOverlaysFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066722)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-1066725"></a>

## UBasicOverlaysFactory::FactoryCreateFile

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactory.h, строка 31 · prototype

```
UObject * UBasicOverlaysFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066723)

<a id="sym-1066726"></a>

## UBasicOverlaysFactoryNew::UBasicOverlaysFactoryNew

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.cpp, строка 19 · function

```
UBasicOverlaysFactoryNew::UBasicOverlaysFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в SupportedClass значение UBasicOverlays::StaticClass()
23 Записывает в bCreateNew значение true
24 Записывает в bEditAfterNew значение true
```

<a id="sym-1066727"></a>

## UBasicOverlaysFactoryNew::FactoryCreateNew

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.cpp, строка 31 · function

```
UObject * UBasicOverlaysFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 31–34

```
33 Возвращает NewObject<UBasicOverlays>(InParent, InClass, InName, Flags)
```

<a id="sym-1066728"></a>

## UBasicOverlaysFactoryNew::GetMenuCategories

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.cpp, строка 37 · function

```
uint32 UBasicOverlaysFactoryNew::GetMenuCategories() const
```

AST · строки 37–40

```
39 Возвращает EAssetTypeCategories::Media
```

<a id="sym-1066729"></a>

## UBasicOverlaysFactoryNew::ShouldShowInNewMenu

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.cpp, строка 43 · function

```
bool UBasicOverlaysFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-1066730"></a>

## UBasicOverlaysFactoryNew::FactoryCreateNew

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.h, строка 30 · prototype

```
UObject * UBasicOverlaysFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066727)

<a id="sym-1066731"></a>

## UBasicOverlaysFactoryNew::GetMenuCategories

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.h, строка 31 · prototype

```
uint32 UBasicOverlaysFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066728)

<a id="sym-1066732"></a>

## UBasicOverlaysFactoryNew::ShouldShowInNewMenu

Source/Editor/OverlayEditor/Private/Factories/BasicOverlaysFactoryNew.h, строка 32 · prototype

```
bool UBasicOverlaysFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066729)

<a id="sym-1066733"></a>

## ULocalizedOverlaysFactoryNew::ULocalizedOverlaysFactoryNew

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.cpp, строка 18 · function

```
ULocalizedOverlaysFactoryNew::ULocalizedOverlaysFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в SupportedClass значение ULocalizedOverlays::StaticClass()
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
```

<a id="sym-1066734"></a>

## ULocalizedOverlaysFactoryNew::FactoryCreateNew

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.cpp, строка 30 · function

```
UObject * ULocalizedOverlaysFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–33

```
32 Возвращает NewObject<ULocalizedOverlays>(InParent, InClass, InName, Flags)
```

<a id="sym-1066735"></a>

## ULocalizedOverlaysFactoryNew::GetMenuCategories

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.cpp, строка 36 · function

```
uint32 ULocalizedOverlaysFactoryNew::GetMenuCategories() const
```

AST · строки 36–39

```
38 Возвращает EAssetTypeCategories::Media
```

<a id="sym-1066736"></a>

## ULocalizedOverlaysFactoryNew::ShouldShowInNewMenu

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.cpp, строка 42 · function

```
bool ULocalizedOverlaysFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1066737"></a>

## ULocalizedOverlaysFactoryNew::FactoryCreateNew

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.h, строка 29 · prototype

```
UObject * ULocalizedOverlaysFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066734)

<a id="sym-1066738"></a>

## ULocalizedOverlaysFactoryNew::GetMenuCategories

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.h, строка 30 · prototype

```
uint32 ULocalizedOverlaysFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066735)

<a id="sym-1066739"></a>

## ULocalizedOverlaysFactoryNew::ShouldShowInNewMenu

Source/Editor/OverlayEditor/Private/Factories/LocalizedOverlaysFactoryNew.h, строка 31 · prototype

```
bool ULocalizedOverlaysFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066736)

<a id="sym-1066740"></a>

## UReimportBasicOverlaysFactory::UReimportBasicOverlaysFactory

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.cpp, строка 13 · function

```
UReimportBasicOverlaysFactory::UReimportBasicOverlaysFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UBasicOverlays::StaticClass()
18 Записывает в bCreateNew значение false
```

<a id="sym-1066741"></a>

## UReimportBasicOverlaysFactory::CanReimport

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.cpp, строка 21 · function

```
bool UReimportBasicOverlaysFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 21–34

```
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Объявляет — UBasicOverlays* Overlays = Cast<UBasicOverlays>(Obj);
26   Если (Overlays != nullptr && Overlays->AssetImportData != nullptr)
28     Вызывает Overlays->AssetImportData->ExtractFilenames(OutFilenames)
29     Возвращает true
33 Возвращает false
```

<a id="sym-1066742"></a>

## UReimportBasicOverlaysFactory::SetReimportPaths

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.cpp, строка 36 · function

```
void UReimportBasicOverlaysFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 36–46

```
38 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Объявляет — UBasicOverlays* Overlays = Cast<UBasicOverlays>(Obj);
41   Если (Overlays && Overlays->AssetImportData && ensure(NewReimportPaths.Num() == 1))
43     Вызывает Overlays->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1066743"></a>

## UReimportBasicOverlaysFactory::Reimport

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.cpp, строка 48 · function

```
EReimportResult::Type UReimportBasicOverlaysFactory::Reimport(UObject * Obj)
```

AST · строки 48–81

```
50 Объявляет — EReimportResult::Type ReimportResult = EReimportResult::Failed;
52 Ветка препроцессора — #if WITH_EDITORONLY_DATA
54   Объявляет — UBasicOverlays* OverlayObject = Cast<UBasicOverlays>(Obj);
55   Объявляет — FString Filename;
57   Если (OverlayObject != nullptr && OverlayObject->AssetImportData != nullptr)
59     Записывает в Filename значение OverlayObject->AssetImportData->GetFirstFilename()
62   Объявляет — FOverlaysImporter Importer;
64   Если (Importer.OpenFile(Filename))
66     Объявляет — TArray<FOverlayItem> NewOverlays;
68     Если (OverlayObject && Importer.ImportBasic(NewOverlays))
70       Записывает в OverlayObject->Overlays значение NewOverlays
71       Вызывает OverlayObject->AssetImportData->Update(Filename)
72       Вызывает OverlayObject->MarkPackageDirty()
74       Записывает в ReimportResult значение EReimportResult::Succeeded
80 Возвращает ReimportResult
```

<a id="sym-1066744"></a>

## UReimportBasicOverlaysFactory::GetPriority

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.cpp, строка 83 · function

```
int32 UReimportBasicOverlaysFactory::GetPriority() const
```

AST · строки 83–86

```
85 Возвращает ImportPriority
```

<a id="sym-1066745"></a>

## UReimportBasicOverlaysFactory::CanReimport

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.h, строка 25 · prototype

```
bool UReimportBasicOverlaysFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066741)

Комментарий исходника

```
Begin FReimportHandler Interface
```

<a id="sym-1066746"></a>

## UReimportBasicOverlaysFactory::SetReimportPaths

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.h, строка 26 · prototype

```
void UReimportBasicOverlaysFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066742)

<a id="sym-1066747"></a>

## UReimportBasicOverlaysFactory::Reimport

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.h, строка 27 · prototype

```
EReimportResult::Type UReimportBasicOverlaysFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066743)

<a id="sym-1066748"></a>

## UReimportBasicOverlaysFactory::GetPriority

Source/Editor/OverlayEditor/Private/Factories/ReimportBasicOverlaysFactory.h, строка 28 · prototype

```
int32 UReimportBasicOverlaysFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066744)

<a id="sym-1066749"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/OverlayEditor/Private/OverlayEditorModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogOverlayEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1066750"></a>

## FOverlayEditorModule::StartupModule

Source/Editor/OverlayEditor/Private/OverlayEditorModule.cpp, строка 20 · function

```
void FOverlayEditorModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1066751"></a>

## FOverlayEditorModule::ShutdownModule

Source/Editor/OverlayEditor/Private/OverlayEditorModule.cpp, строка 22 · function

```
void FOverlayEditorModule::ShutdownModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1066752"></a>

## IMPLEMENT_MODULE

Source/Editor/OverlayEditor/Private/OverlayEditorModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FOverlayEditorModule,OverlayEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1066753"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/OverlayEditor/Private/OverlayEditorPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOverlayEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-1066754"></a>

## IOverlayEditorModule::~IOverlayEditorModule

Source/Editor/OverlayEditor/Public/IOverlayEditorModule.h, строка 15 · prototype

```
IOverlayEditorModule::~IOverlayEditorModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066755"></a>

## FPIEPreviewDevice::FPIEPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 25 · function

```
FPIEPreviewDevice::FPIEPreviewDevice()
```

AST · строки 25–28

```
27 Записывает в DeviceSpecs значение MakeShareable(new FPIEPreviewDeviceSpecifications())
```

<a id="sym-1066756"></a>

## FPIEPreviewDevice::ShutdownDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 30 · function

```
void FPIEPreviewDevice::ShutdownDevice()
```

AST · строки 30–36

```
32 Если (BezelTexture != nullptr && BezelTexture->IsValidLowLevel())
34   Вызывает BezelTexture->RemoveFromRoot()
```

<a id="sym-1066757"></a>

## FPIEPreviewDevice::ComputeViewportSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 38 · function

```
void FPIEPreviewDevice::ComputeViewportSize(const bool bClampWindowSize)
```

AST · строки 38–129

```
40 Объявляет — int32 ScreenWidth, ScreenHeight;
41 Вызывает ComputeDeviceResolution(ScreenWidth, ScreenHeight)
43 Объявляет — FPIEPreviewDeviceBezelViewportRect ViewportRect = DeviceSpecs->BezelProperties.BezelViewportRect;
45 Если (IsDeviceFlipped())
47   Вызывает Swap(ScreenWidth, ScreenHeight)
48   Вызывает Swap(ViewportRect.Width, ViewportRect.Height)
49   Вызывает Swap(ViewportRect.X, ViewportRect.Y)
50   Если (BezelTexture != nullptr)
53     Записывает в ViewportRect.Y значение BezelTexture->GetSizeX() - ViewportRect.Y - ViewportRect.Height
57 Объявляет — float ScaleX = (float)ScreenWidth / (float)ViewportRect.Width;
58 Объявляет — float ScaleY = (float)ScreenHeight / (float)ViewportRect.Height;
60 Объявляет — float BezelScaleFactor = 1.0f / DPIScaleFactor;
63 Записывает в WindowWidth значение ScreenWidth
64 Записывает в WindowHeight значение ScreenHeight + FMath::TruncToInt32((float)WindowTitleBarSize * DPIScaleFactor)
67 Если (bShowBezel && BezelTexture != nullptr)
70   Обновляет WindowWidth операцией += с FMath::TruncToInt32(2.0f * ViewportRect.X * ScaleX)
71   Обновляет WindowHeight операцией += с FMath::TruncToInt32(2.0f * ViewportRect.Y * ScaleY)
73   Записывает в ViewportRect.X значение FMath::RoundToInt(ViewportRect.X * BezelScaleFactor)
74   Записывает в ViewportRect.Y значение FMath::RoundToInt(ViewportRect.Y * BezelScaleFactor)
75   Записывает в ViewportRect.Width значение FMath::RoundToInt(ViewportRect.Width * BezelScaleFactor)
76   Записывает в ViewportRect.Height значение FMath::RoundToInt(ViewportRect.Height * BezelScaleFactor)
78   Записывает в ViewportMargin.Left значение (float)ViewportRect.X
79   Записывает в ViewportMargin.Top значение (float)ViewportRect.Y
81   Объявляет — int32 BezelWidth = IsDeviceFlipped() ? BezelTexture->GetSizeY() : BezelTexture->GetSizeX();
82   Объявляет — int32 BezelHeight = IsDeviceFlipped() ? BezelTexture->GetSizeX() : BezelTexture->GetSizeY();
84   Записывает в BezelWidth значение FMath::RoundToInt(BezelWidth * BezelScaleFactor)
85   Записывает в BezelHeight значение FMath::RoundToInt(BezelHeight * BezelScaleFactor)
87   Записывает в ViewportMargin.Right значение (float)(BezelWidth - ViewportRect.Width - ViewportRect.X)
88   Записывает в ViewportMargin.Bottom значение (float)(BezelHeight - ViewportRect.Height - ViewportRect.Y)
90   Записывает в ViewportMargin значение ViewportMargin * FMargin(ScaleX, ScaleY)
92 Иначе
94   Записывает в ViewportMargin значение FMargin(0.0f)
98 Если (bClampWindowSize)
100   Объявляет — FDisplayMetrics DisplayMetrics;
101   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
103   Объявляет — auto DesktopWidth = DisplayMetrics.VirtualDisplayRect.Right - DisplayMetrics.VirtualDisplayRect.Left;
104   Объявляет — auto DesktopHeight = DisplayMetrics.VirtualDisplayRect.Bottom - DisplayMetrics.VirtualDisplayRect.Top;
106   Если (WindowWidth > DesktopWidth)
108     Объявляет — float ScaleFactor = (float)DesktopWidth / (float)WindowWidth;
109     Обновляет ScaleX операцией *= с ScaleFactor
110     Обновляет ScaleY операцией *= с ScaleFactor
112     Записывает в WindowWidth значение DesktopWidth
113     Записывает в WindowHeight значение FMath::TruncToInt32((float)WindowHeight * ScaleFactor)
115     Записывает в ViewportMargin значение ViewportMargin * ScaleFactor
117   Если (WindowHeight > DesktopHeight)
119     Объявляет — float ScaleFactor = (float)DesktopHeight / (float)WindowHeight;
120     Обновляет ScaleX операцией *= с ScaleFactor
121     Обновляет ScaleY операцией *= с ScaleFactor
123     Записывает в WindowWidth значение FMath::TruncToInt32((float)WindowWidth * ScaleFactor)
124     Записывает в WindowHeight значение DesktopHeight
126     Записывает в ViewportMargin значение ViewportMargin * ScaleFactor
```

<a id="sym-1066758"></a>

## FPIEPreviewDevice::GetDeviceDefaultResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 131 · function

```
void FPIEPreviewDevice::GetDeviceDefaultResolution(int32 & Width,int32 & Height)
```

AST · строки 131–141

```
133 Записывает в Width значение DeviceSpecs->ResolutionX
135 Если (DeviceSpecs->ResolutionYImmersiveMode != g_JSON_VALUE_NOT_SET)
137   Записывает в DeviceSpecs->ResolutionY значение DeviceSpecs->ResolutionYImmersiveMode
140 Записывает в Height значение DeviceSpecs->ResolutionY
```

<a id="sym-1066759"></a>

## FPIEPreviewDevice::ComputeContentScaledResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 143 · function

```
void FPIEPreviewDevice::ComputeContentScaledResolution(int32 & Width,int32 & Height)
```

AST · строки 143–177

```
145 Вызывает GetDeviceDefaultResolution(Width, Height)
147 Если (!GetIgnoreMobileContentScaleFactor())
149   Выбор ветви — switch (DeviceSpecs->DevicePlatform)
151     Ветка EPIEPreviewDeviceType::Android
153       Объявляет — ERHIFeatureLevel::Type DeviceFeatureLevel = GetPreviewDeviceFeatureLevel();
154       Вызывает AndroidWindowUtils::ApplyContentScaleFactor(Width, Height)
156       Выходит из ближайшего цикла или switch — break;
158     Ветка EPIEPreviewDeviceType::IOS
160       Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MobileContentScaleFactor"));
161       Объявляет — float RequestedContentScaleFactor = CVar->GetFloat();
163       Если (FMath::IsNearlyZero(RequestedContentScaleFactor))
165         Записывает в RequestedContentScaleFactor значение DeviceSpecs->IOSProperties.NativeScaleFactor
168       Записывает в Width значение FMath::TruncToInt32((float)Width * RequestedContentScaleFactor)
169       Записывает в Height значение FMath::TruncToInt32((float)Height * RequestedContentScaleFactor)
171       Выходит из ближайшего цикла или switch — break;
173     Ветка default
174       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1066760"></a>

## FPIEPreviewDevice::ComputeDeviceResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 179 · function

```
void FPIEPreviewDevice::ComputeDeviceResolution(int32 & Width,int32 & Height)
```

AST · строки 179–185

```
181 Вызывает ComputeContentScaledResolution(Width, Height)
183 Записывает в Width значение FMath::TruncToInt32((float)Width * ResolutionScaleFactor)
184 Записывает в Height значение FMath::TruncToInt32((float)Height * ResolutionScaleFactor)
```

<a id="sym-1066761"></a>

## FPIEPreviewDevice::DetermineScreenOrientationRequirements

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 187 · function

```
void FPIEPreviewDevice::DetermineScreenOrientationRequirements(bool & bNeedPortrait,bool & bNeedLandscape)
```

AST · строки 187–231

```
189 Выбор ветви — switch (DeviceSpecs->DevicePlatform)
191   Ветка EPIEPreviewDeviceType::Android
193     Объявляет — FString Orientation;
194     Вызывает GConfig->GetString(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("Orientation"), Orientation, GEngineIni)
195     Если (Orientation.ToLower().Equals("portrait") || Orientation.ToLower().Equals("reverseportrait") || Orientation.ToLower().Equals("sensorportrait"))
197       Записывает в bNeedPortrait значение true
199     Иначе
199       Если (Orientation.ToLower().Equals("landscape") || Orientation.ToLower().Equals("reverselandscape") || Orientation.ToLower().Equals("sensorlandscape"))
201         Записывает в bNeedLandscape значение true
203       Иначе
203         Если (Orientation.ToLower().Equals("sensor") || Orientation.ToLower().Equals("fullsensor"))
205           Записывает в bNeedPortrait значение true
206           Записывает в bNeedLandscape значение true
208         Иначе
210           Записывает в bNeedPortrait значение true
211           Записывает в bNeedLandscape значение true
214     Выходит из ближайшего цикла или switch — break;
216   Ветка EPIEPreviewDeviceType::IOS
218     Объявляет — bool bSupportsPortraitOrientation;
219     Объявляет — bool bSupportsUpsideDownOrientation;
220     Объявляет — bool bSupportsLandscapeLeftOrientation;
221     Объявляет — bool bSupportsLandscapeRightOrientation;
222     Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsPortraitOrientation"), bSupportsPortraitOrientation, GEngineIni)
223     Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsUpsideDownOrientation"), bSupportsUpsideDownOrientation, GEngineIni)
224     Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsLandscapeLeftOrientation"), bSupportsLandscapeLeftOrientation, GEngineIni)
225     Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsLandscapeRightOrientation"), bSupportsLandscapeRightOrientation, GEngineIni)
226     Записывает в bNeedPortrait значение bSupportsPortraitOrientation || bSupportsUpsideDownOrientation
227     Записывает в bNeedLandscape значение bSupportsLandscapeLeftOrientation || bSupportsLandscapeRightOrientation
229     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1066762"></a>

## FPIEPreviewDevice::GetPreviewDeviceFeatureLevel

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 233 · function

```
ERHIFeatureLevel::Type FPIEPreviewDevice::GetPreviewDeviceFeatureLevel() const
```

AST · строки 233–284

```
235 Выбор ветви — switch (DeviceSpecs->DevicePlatform)
237   Ветка EPIEPreviewDeviceType::Android
239     Объявляет — FString SubVersion;
241     Объявляет — const bool bDeviceSupportsES31 = DeviceSpecs->AndroidProperties.GLVersion.Split(TEXT("OpenGL ES 3."), nullptr, &SubVersion) && FCString::Atoi(*SubVersion) >= 1;
244     Объявляет — bool bProjectBuiltForES31 = false;
245     Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bBuildForES31"), bProjectBuiltForES31, GEngineIni)
248     Вызывает check(bDeviceSupportsES31 && bProjectBuiltForES31)
250     Возвращает ERHIFeatureLevel::ES3_1
252   Ветка EPIEPreviewDeviceType::IOS
253   Ветка EPIEPreviewDeviceType::TVOS
255     Объявляет — bool bProjectBuiltForMetal = false;
256     Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetal"), bProjectBuiltForMetal, GEngineIni)
258     Вызывает check(bProjectBuiltForMetal)
260     Возвращает ERHIFeatureLevel::ES3_1
262   Ветка EPIEPreviewDeviceType::Switch
266     Объявляет — FConfigFile SwitchSettings;
267     Вызывает FConfigCacheIni::LoadLocalIniFile(SwitchSettings, TEXT("Engine"), true, TEXT("Switch"))
268     Объявляет — bool bSupportDesktopRenderer = false;
269     Вызывает SwitchSettings.GetBool(TEXT("/Script/SwitchRuntimeSettings.SwitchRuntimeSettings"), TEXT("bSupportDesktopRenderer"), bSupportDesktopRenderer)
271     Если (bSupportDesktopRenderer)
273       Возвращает ERHIFeatureLevel::SM5
275     Иначе
277       Возвращает ERHIFeatureLevel::ES3_1
282 Вызывает checkNoEntry()
283 Возвращает ERHIFeatureLevel::Num
```

<a id="sym-1066763"></a>

## FPIEPreviewDevice::SetupDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 286 · function

```
void FPIEPreviewDevice::SetupDevice(const int32 InWindowTitleBarSize)
```

AST · строки 286–336

```
288 Записывает в WindowTitleBarSize значение InWindowTitleBarSize
291 Записывает в ResolutionScaleFactor значение 1.0f
294 Объявляет — FString BezelPath = FPaths::EngineContentDir() + TEXT("Editor/PIEPreviewDeviceSpecs/");
295 Если (DeviceSpecs->DevicePlatform == EPIEPreviewDeviceType::Android)
297   Обновляет BezelPath операцией += с TEXT("Android/")
299 Иначе
299   Если (DeviceSpecs->DevicePlatform == EPIEPreviewDeviceType::IOS)
301     Обновляет BezelPath операцией += с TEXT("iOS/")
303 Обновляет BezelPath операцией += с DeviceSpecs->BezelProperties.DeviceBezelFile
306 Записывает в BezelTexture значение FImageUtils::ImportFileAsTexture2D(BezelPath)
307 Если (BezelTexture != nullptr)
309   Вызывает BezelTexture->AddToRoot()
313 Объявляет — FPIEPreviewDeviceBezelViewportRect& ViewportRect = DeviceSpecs->BezelProperties.BezelViewportRect;
314 Если (BezelTexture == nullptr || ViewportRect.Width == 0 || ViewportRect.Height == 0)
316   Записывает в ViewportRect.X значение 0
317   Записывает в ViewportRect.Y значение 0
318   Записывает в ViewportRect.Width значение GetDeviceSpecs()->ResolutionX
319   Записывает в ViewportRect.Height значение GetDeviceSpecs()->ResolutionY
323 Объявляет — bool bPortrait = false, bLandscape = false;
324 Вызывает DetermineScreenOrientationRequirements(bPortrait, bLandscape)
326 Записывает в bAllowRotation значение (bPortrait && bLandscape)
329 Объявляет — bool bSwitchOrientation = bLandscape && DeviceSpecs->ResolutionY > DeviceSpecs->ResolutionX;
330 Обновляет bSwitchOrientation операцией |= с !bLandscape && bPortrait && DeviceSpecs->ResolutionX > DeviceSpecs->ResolutionY
332 Если (bSwitchOrientation)
334   Вызывает SwitchOrientation(true)
```

<a id="sym-1066764"></a>

## FPIEPreviewDevice::ApplyRHIPrerequisitesOverrides

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 338 · function

```
void FPIEPreviewDevice::ApplyRHIPrerequisitesOverrides() const
```

AST · строки 338–341

```
340 Вызывает RHISetMobilePreviewFeatureLevel(GetPreviewDeviceFeatureLevel())
```

<a id="sym-1066765"></a>

## FPIEPreviewDevice::ApplyRHIOverrides

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 343 · function

```
void FPIEPreviewDevice::ApplyRHIOverrides() const
```

AST · строки 343–406

```
345 Объявляет — EShaderPlatform PreviewPlatform = SP_NumPlatforms;
346 Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel = GetPreviewDeviceFeatureLevel();
348 Выбор ветви — switch (DeviceSpecs->DevicePlatform)
350   Ветка EPIEPreviewDeviceType::Android
352     Записывает в PreviewPlatform значение SP_OPENGL_ES3_1_ANDROID
354     Выходит из ближайшего цикла или switch — break;
356   Ветка EPIEPreviewDeviceType::IOS
358     Записывает в PreviewPlatform значение SP_METAL_ES3_1
360     Выходит из ближайшего цикла или switch — break;
362   Ветка EPIEPreviewDeviceType::Switch
365     Объявляет — IConsoleVariable* CVarForwardShading = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForwardShading"));
366     Если (CVarForwardShading)
369       Объявляет — FConfigFile SwitchSettings;
370       Вызывает FConfigCacheIni::LoadLocalIniFile(SwitchSettings, TEXT("Engine"), true, TEXT("Switch"))
372       Объявляет — FString ShadingModeString;
373       Если (GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("ShadingMode"), ShadingModeString, GEngineIni))
376         Если (ShadingModeString.Equals(TEXT("Forward"), ESearchCase::IgnoreCase))
378           Вызывает CVarForwardShading->Set(1)
382         Иначе
382           Если (ShadingModeString.Equals(TEXT("Deferred"), ESearchCase::IgnoreCase))
384             Вызывает CVarForwardShading->Set(0)
391     Выходит из ближайшего цикла или switch — break;
393   Ветка default
394     Выходит из ближайшего цикла или switch — break;
397 Если (PreviewPlatform != SP_NumPlatforms)
399   Объявляет — UMaterialShaderQualitySettings* MaterialShaderQualitySettings = UMaterialShaderQualitySettings::Get();
400   Объявляет — FName QualityPreviewShaderPlatform = LegacyShaderPlatformToShaderFormat(PreviewPlatform);
401   Вызывает MaterialShaderQualitySettings->GetShaderPlatformQualitySettings(QualityPreviewShaderPlatform)
402   Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetMaxSupportedFeatureLevel(PreviewPlatform);
404   Вызывает UMaterialShaderQualitySettings::Get()->SetPreviewPlatform(QualityPreviewShaderPlatform)
```

<a id="sym-1066766"></a>

## FPIEPreviewDevice::GetSelectorPropertyValue

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 408 · function

```
bool FPIEPreviewDevice::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT) const
```

AST · строки 408–423

```
410 Выбор ветви — switch (DeviceSpecs->DevicePlatform)
412   Ветка EPIEPreviewDeviceType::Android
414     Объявляет — IDeviceProfileSelectorModule* AndroidDeviceProfileSelector = FModuleManager::LoadModulePtr<IDeviceProfileSelectorModule>("AndroidDeviceProfileSelector");
415     Если (AndroidDeviceProfileSelector)
417       Возвращает AndroidDeviceProfileSelector->GetSelectorPropertyValue(PropertyType, PropertyValueOUT)
420     Выходит из ближайшего цикла или switch — break;
422 Возвращает false
```

<a id="sym-1066767"></a>

## FPIEPreviewDevice::GetProfile

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 426 · function

```
FString FPIEPreviewDevice::GetProfile() const
```

AST · строки 426–491

```
428 Объявляет — FString Profile;
430 Выбор ветви — switch (DeviceSpecs->DevicePlatform)
432   Ветка EPIEPreviewDeviceType::Android
434     Объявляет — IDeviceProfileSelectorModule* AndroidDeviceProfileSelector = FModuleManager::LoadModulePtr<IDeviceProfileSelectorModule>("AndroidDeviceProfileSelector");
435     Если (AndroidDeviceProfileSelector)
437       Объявляет — FPIEAndroidDeviceProperties& AndroidProperties = DeviceSpecs->AndroidProperties;
439       Объявляет — TMap<FString, FString> DeviceParameters;
440       Вызывает DeviceParameters.Add(TEXT("SRC_GPUFamily"), AndroidProperties.GPUFamily)
441       Вызывает DeviceParameters.Add(TEXT("SRC_GLVersion"), AndroidProperties.GLVersion)
442       Вызывает DeviceParameters.Add(TEXT("SRC_VulkanAvailable"), AndroidProperties.VulkanAvailable ? "true" : "false")
443       Вызывает DeviceParameters.Add(TEXT("SRC_VulkanVersion"), AndroidProperties.VulkanVersion)
444       Вызывает DeviceParameters.Add(TEXT("SRC_AndroidVersion"), AndroidProperties.AndroidVersion)
445       Вызывает DeviceParameters.Add(TEXT("SRC_DeviceMake"), AndroidProperties.DeviceMake)
446       Вызывает DeviceParameters.Add(TEXT("SRC_DeviceModel"), AndroidProperties.DeviceModel)
447       Вызывает DeviceParameters.Add(TEXT("SRC_DeviceBuildNumber"), AndroidProperties.DeviceBuildNumber)
448       Вызывает DeviceParameters.Add(TEXT("SRC_UsingHoudini"), AndroidProperties.UsingHoudini ? "true" : "false")
449       Вызывает DeviceParameters.Add(TEXT("SRC_Hardware"), AndroidProperties.Hardware)
450       Вызывает DeviceParameters.Add(TEXT("SRC_Chipset"), AndroidProperties.Chipset)
451       Вызывает DeviceParameters.Add(TEXT("SRC_HMDSystemName"), AndroidProperties.HMDSystemName)
452       Вызывает DeviceParameters.Add(TEXT("SRC_TotalPhysicalGB"), AndroidProperties.TotalPhysicalGB)
453       Вызывает DeviceParameters.Add(TEXT("SRC_SM5Available"), AndroidProperties.SM5Available ? "true" : "false")
454       Вызывает DeviceParameters.Add(TEXT("SRC_VKQuality"), TEXT(""))
456       Вызывает AndroidDeviceProfileSelector->SetSelectorProperties(DeviceParameters)
457       Объявляет — FString PIEProfileName = AndroidDeviceProfileSelector->GetDeviceProfileName();
458       Если (!PIEProfileName.IsEmpty())
460         Записывает в Profile значение PIEProfileName
463     Выходит из ближайшего цикла или switch — break;
465   Ветка EPIEPreviewDeviceType::IOS
467     Объявляет — FPIEIOSDeviceProperties& IOSProperties = DeviceSpecs->IOSProperties;
468     Записывает в Profile значение IOSProperties.DeviceModel
469     Выходит из ближайшего цикла или switch — break;
471   Ветка EPIEPreviewDeviceType::Switch
474     Объявляет — FConfigFile SwitchSettings;
475     Вызывает FConfigCacheIni::LoadLocalIniFile(SwitchSettings, TEXT("Engine"), true, TEXT("Switch"))
476     Объявляет — bool bSupportDesktopRenderer = false;
477     Вызывает SwitchSettings.GetBool(TEXT("/Script/SwitchRuntimeSettings.SwitchRuntimeSettings"), TEXT("bSupportDesktopRenderer"), bSupportDesktopRenderer)
478     Объявляет — bool bForwardShading = false;
479     Вызывает SwitchSettings.GetBool(TEXT("/Script/SwitchRuntimeSettings.SwitchRuntimeSettings"), TEXT("bUseForwardShading"), bForwardShading)
482     Записывает в Profile значение DeviceSpecs->SwitchProperties.Docked ? ((!bSupportDesktopRenderer || bForwardShading) ? TEXT("Switch_Console_Forward") : TEXT("Switch_Console_Deferred")) : ((!bSupportDesktopRenderer || bForwardShading) ? TEXT("Switch_Handheld_Forward") : TEXT("Switch_Handheld_Deferred"))
486     Выходит из ближайшего цикла или switch — break;
490 Возвращает Profile
```

<a id="sym-1066768"></a>

## FPIEPreviewDevice::GetWindowClientHeight

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.cpp, строка 493 · function

```
int32 FPIEPreviewDevice::GetWindowClientHeight() const
```

AST · строки 493–496

```
495 Возвращает WindowHeight - FMath::TruncToInt32((float)WindowTitleBarSize * DPIScaleFactor)
```

<a id="sym-1066769"></a>

## FPIEPreviewDevice::DetermineScreenOrientationRequirements

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 52 · prototype

```
void FPIEPreviewDevice::DetermineScreenOrientationRequirements(bool & bNeedPortrait,bool & bNeedLandscape)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066761)

Комментарий исходника

```
utility function that will attempt to determine the supported device orientations
```

<a id="sym-1066770"></a>

## FPIEPreviewDevice::GetPreviewDeviceFeatureLevel

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 55 · prototype

```
ERHIFeatureLevel::Type FPIEPreviewDevice::GetPreviewDeviceFeatureLevel() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066762)

Комментарий исходника

```
this should provide the needed RHI feature level based on specified json parameters and Unreal system settings
```

<a id="sym-1066771"></a>

## FPIEPreviewDevice::ApplyRHIOverrides

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 59 · prototype

```
void FPIEPreviewDevice::ApplyRHIOverrides() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066765)

<a id="sym-1066772"></a>

## FPIEPreviewDevice::ComputeViewportSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 62 · prototype

```
void FPIEPreviewDevice::ComputeViewportSize(const bool bClampWindowSize)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066757)

Комментарий исходника

```
function that computes the viewport widget offset and needed window size
```

<a id="sym-1066773"></a>

## FPIEPreviewDevice::FPIEPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 65 · prototype

```
FPIEPreviewDevice::FPIEPreviewDevice()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066755)

<a id="sym-1066774"></a>

## FPIEPreviewDevice::SetupDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 68 · prototype

```
void FPIEPreviewDevice::SetupDevice(const int32 InWindowTitleBarSize)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066763)

Комментарий исходника

```
call this to run device setup -> load the bezel texture, compute appropriate orientation and apply device specific RHI settings
```

<a id="sym-1066775"></a>

## FPIEPreviewDevice::ShutdownDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 70 · prototype

```
void FPIEPreviewDevice::ShutdownDevice()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066756)

<a id="sym-1066776"></a>

## FPIEPreviewDevice::ApplyRHIPrerequisitesOverrides

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 73 · prototype

```
void FPIEPreviewDevice::ApplyRHIPrerequisitesOverrides() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066764)

Комментарий исходника

```
call this before RHI creation to apply needed setup overrides
```

<a id="sym-1066777"></a>

## FPIEPreviewDevice::GetDeviceSpecs

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 75 · prototype

```
TSharedPtr<FPIEPreviewDeviceSpecifications> FPIEPreviewDevice::GetDeviceSpecs()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066798)

<a id="sym-1066778"></a>

## FPIEPreviewDevice::GetViewportMargin

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 78 · prototype

```
FMargin FPIEPreviewDevice::GetViewportMargin() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066799)

Комментарий исходника

```
call this to retrieve the viewport widget padding inside the bezel
```

<a id="sym-1066779"></a>

## FPIEPreviewDevice::GetWindowWidth

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 81 · prototype

```
int32 FPIEPreviewDevice::GetWindowWidth() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066800)

Комментарий исходника

```
functions to retrieve the needed window size
```

<a id="sym-1066780"></a>

## FPIEPreviewDevice::GetWindowHeight

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 82 · prototype

```
int32 FPIEPreviewDevice::GetWindowHeight() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066801)

<a id="sym-1066781"></a>

## FPIEPreviewDevice::GetWindowClientWidth

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 85 · prototype

```
int32 FPIEPreviewDevice::GetWindowClientWidth() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066802)

Комментарий исходника

```
functions to retrieve the window client area size
```

<a id="sym-1066782"></a>

## FPIEPreviewDevice::GetWindowClientHeight

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 86 · prototype

```
int32 FPIEPreviewDevice::GetWindowClientHeight() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066768)

<a id="sym-1066783"></a>

## FPIEPreviewDevice::IsDeviceFlipped

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 89 · prototype

```
bool FPIEPreviewDevice::IsDeviceFlipped() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066803)

Комментарий исходника

```
returns true if the current device was rotated from the original orientation
```

<a id="sym-1066784"></a>

## FPIEPreviewDevice::SwitchOrientation

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 93 · prototype

```
void FPIEPreviewDevice::SwitchOrientation(const bool bClampWindowSize)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066805)

Комментарий исходника

```
call these functions to flag device rotation and specific windows scaling
a call to ComputeViewportSize() is necessary to update the window size
```

<a id="sym-1066785"></a>

## FPIEPreviewDevice::ScaleResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 94 · prototype

```
void FPIEPreviewDevice::ScaleResolution(const float ScreenFactor,const float DPIFactor,const bool bClampWindowSize)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066806)

<a id="sym-1066786"></a>

## FPIEPreviewDevice::SetBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 95 · prototype

```
void FPIEPreviewDevice::SetBezelVisibility(const bool bBezelVisible,const bool bClampWindowSize)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066807)

<a id="sym-1066787"></a>

## FPIEPreviewDevice::GetBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 97 · prototype

```
bool FPIEPreviewDevice::GetBezelVisibility() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066808)

<a id="sym-1066788"></a>

## FPIEPreviewDevice::GetResolutionScale

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 100 · prototype

```
float FPIEPreviewDevice::GetResolutionScale() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066809)

Комментарий исходника

```
returns the current resolution scale factor (float ResolutionScaleFactor)
```

<a id="sym-1066789"></a>

## FPIEPreviewDevice::GetDeviceDefaultResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 103 · prototype

```
void FPIEPreviewDevice::GetDeviceDefaultResolution(int32 & ScreenWidth,int32 & ScreenHeight)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066758)

Комментарий исходника

```
returns the default device resolution, as specified in the json file
```

<a id="sym-1066790"></a>

## FPIEPreviewDevice::IsRotationAllowed

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 106 · prototype

```
bool FPIEPreviewDevice::IsRotationAllowed() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066804)

Комментарий исходника

```
if true the device supports rotations
```

<a id="sym-1066791"></a>

## FPIEPreviewDevice::SetIgnoreMobileContentScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 109 · prototype

```
void FPIEPreviewDevice::SetIgnoreMobileContentScaleFactor(bool bIgnore)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066811)

Комментарий исходника

```
call this to enable or disable mobile content scale factor effects
```

<a id="sym-1066792"></a>

## FPIEPreviewDevice::GetIgnoreMobileContentScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 112 · prototype

```
bool FPIEPreviewDevice::GetIgnoreMobileContentScaleFactor() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066812)

Комментарий исходника

```
call to check if the mobile content scale factor is taken into account
```

<a id="sym-1066793"></a>

## FPIEPreviewDevice::ComputeDeviceResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 115 · prototype

```
void FPIEPreviewDevice::ComputeDeviceResolution(int32 & ScreenWidth,int32 & ScreenHeight)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066760)

Комментарий исходника

```
utility function that computes the viewport resolution
```

<a id="sym-1066794"></a>

## FPIEPreviewDevice::ComputeContentScaledResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 118 · prototype

```
void FPIEPreviewDevice::ComputeContentScaledResolution(int32 & ScreenWidth,int32 & ScreenHeight)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066759)

Комментарий исходника

```
utility function that computes the resolution after applying r.MobileContentScaleFactor
```

<a id="sym-1066795"></a>

## FPIEPreviewDevice::GetProfile

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 120 · prototype

```
FString FPIEPreviewDevice::GetProfile() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066767)

<a id="sym-1066796"></a>

## FPIEPreviewDevice::GetSelectorPropertyValue

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 122 · prototype

```
bool FPIEPreviewDevice::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066766)

<a id="sym-1066797"></a>

## FPIEPreviewDevice::GetBezelTexture

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 124 · prototype

```
UTexture2D * FPIEPreviewDevice::GetBezelTexture()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066810)

<a id="sym-1066798"></a>

## FPIEPreviewDevice::GetDeviceSpecs

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 127 · function

```
TSharedPtr<FPIEPreviewDeviceSpecifications> FPIEPreviewDevice::GetDeviceSpecs()
```

Границы Ctags · строки 127–130

```
129 Возвращает DeviceSpecs
```

<a id="sym-1066799"></a>

## FPIEPreviewDevice::GetViewportMargin

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 132 · function

```
FMargin FPIEPreviewDevice::GetViewportMargin() const
```

AST · строки 132–135

```
134 Возвращает ViewportMargin
```

<a id="sym-1066800"></a>

## FPIEPreviewDevice::GetWindowWidth

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 137 · function

```
int32 FPIEPreviewDevice::GetWindowWidth() const
```

AST · строки 137–140

```
139 Возвращает WindowWidth
```

<a id="sym-1066801"></a>

## FPIEPreviewDevice::GetWindowHeight

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 142 · function

```
int32 FPIEPreviewDevice::GetWindowHeight() const
```

AST · строки 142–145

```
144 Возвращает WindowHeight
```

<a id="sym-1066802"></a>

## FPIEPreviewDevice::GetWindowClientWidth

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 147 · function

```
int32 FPIEPreviewDevice::GetWindowClientWidth() const
```

AST · строки 147–150

```
149 Возвращает WindowWidth
```

<a id="sym-1066803"></a>

## FPIEPreviewDevice::IsDeviceFlipped

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 152 · function

```
bool FPIEPreviewDevice::IsDeviceFlipped() const
```

AST · строки 152–155

```
154 Возвращает bDeviceFlipped
```

<a id="sym-1066804"></a>

## FPIEPreviewDevice::IsRotationAllowed

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 157 · function

```
bool FPIEPreviewDevice::IsRotationAllowed() const
```

AST · строки 157–160

```
159 Возвращает bAllowRotation
```

<a id="sym-1066805"></a>

## FPIEPreviewDevice::SwitchOrientation

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 162 · function

```
void FPIEPreviewDevice::SwitchOrientation(const bool bClampWindowSize)
```

AST · строки 162–167

```
164 Записывает в bDeviceFlipped значение !bDeviceFlipped
166 Вызывает ComputeViewportSize(bClampWindowSize)
```

<a id="sym-1066806"></a>

## FPIEPreviewDevice::ScaleResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 169 · function

```
void FPIEPreviewDevice::ScaleResolution(const float ScreenFactor,const float DPIFactor,const bool bClampWindowSize)
```

AST · строки 169–175

```
171 Записывает в ResolutionScaleFactor значение ScreenFactor
172 Записывает в DPIScaleFactor значение DPIFactor
174 Вызывает ComputeViewportSize(bClampWindowSize)
```

<a id="sym-1066807"></a>

## FPIEPreviewDevice::SetBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 177 · function

```
void FPIEPreviewDevice::SetBezelVisibility(const bool bBezelVisible,const bool bClampWindowSize)
```

AST · строки 177–182

```
179 Записывает в bShowBezel значение bBezelVisible
181 Вызывает ComputeViewportSize(bClampWindowSize)
```

<a id="sym-1066808"></a>

## FPIEPreviewDevice::GetBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 184 · function

```
bool FPIEPreviewDevice::GetBezelVisibility() const
```

AST · строки 184–187

```
186 Возвращает bShowBezel
```

<a id="sym-1066809"></a>

## FPIEPreviewDevice::GetResolutionScale

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 189 · function

```
float FPIEPreviewDevice::GetResolutionScale() const
```

AST · строки 189–192

```
191 Возвращает ResolutionScaleFactor
```

<a id="sym-1066810"></a>

## FPIEPreviewDevice::GetBezelTexture

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 194 · function

```
UTexture2D * FPIEPreviewDevice::GetBezelTexture()
```

AST · строки 194–197

```
196 Возвращает BezelTexture
```

<a id="sym-1066811"></a>

## FPIEPreviewDevice::SetIgnoreMobileContentScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 199 · function

```
void FPIEPreviewDevice::SetIgnoreMobileContentScaleFactor(bool bIgnore)
```

Выполняет присваивание bIgnoreContentScaleFactor из bIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bIgnoreContentScaleFactor значение bIgnore
```

<a id="sym-1066812"></a>

## FPIEPreviewDevice::GetIgnoreMobileContentScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDevice.h, строка 204 · function

```
bool FPIEPreviewDevice::GetIgnoreMobileContentScaleFactor() const
```

AST · строки 204–207

```
206 Возвращает bIgnoreContentScaleFactor
```

<a id="sym-1066813"></a>

## FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications(const FString & RootDir)
```

AST · строки 14–21

```
16 Записывает в RootCategory значение MakeShareable(new FPIEPreviewDeviceContainerCategory(RootDir, FText()))
17 Вызывает DeviceSpecifications.Reset()
18 Вызывает DeviceSpecificationsLocalizedName.Reset()
19 Вызывает EnumerateDeviceSpecifications(RootCategory)
20 Вызывает EnumerateDeviceLocalizedNames()
```

<a id="sym-1066814"></a>

## FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 23 · function

```
void FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications(TSharedPtr<FPIEPreviewDeviceContainerCategory> CurrentCategory)
```

AST · строки 23–46

```
26 Объявляет — const FString& CurrentDirectory = CurrentCategory->GetSubDirectoryPath();
27 Объявляет — TArray<FString> DeviceSpecificationFileNames;
28 Вызывает IFileManager::Get().FindFiles(DeviceSpecificationFileNames, *(CurrentDirectory / TEXT("*.json")), true, false)
31 Записывает в CurrentCategory->DeviceStartIndex значение DeviceSpecifications.Num()
32 Цикл — for (TArray<FString>::TConstIterator It(DeviceSpecificationFileNames); It; ++It)
34   Вызывает DeviceSpecifications.Add(FPaths::GetBaseFilename(*It))
36 Записывает в CurrentCategory->DeviceCount значение DeviceSpecifications.Num() - CurrentCategory->DeviceStartIndex
38 Объявляет — TArray<FString> DeviceSpecificationDirectories;
39 Вызывает IFileManager::Get().FindFiles(DeviceSpecificationDirectories, *(CurrentDirectory / TEXT("*")), false, true)
40 Перебор — for (FString& SubDir : DeviceSpecificationDirectories)
42   Объявляет — TSharedPtr<FPIEPreviewDeviceContainerCategory> SubCategory = MakeShareable(new FPIEPreviewDeviceContainerCategory(CurrentDirectory / SubDir, FText::FromString(SubDir)));
43   Вызывает CurrentCategory->SubCategories.Add(SubCategory)
44   Вызывает EnumerateDeviceSpecifications(SubCategory)
```

<a id="sym-1066815"></a>

## FPIEPreviewDeviceContainer::EnumerateDeviceLocalizedNames

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 48 · function

```
void FPIEPreviewDeviceContainer::EnumerateDeviceLocalizedNames()
```

AST · строки 48–56

```
50 Объявляет — const TArray<FString>& Devices = GetDeviceSpecifications();
52 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); DeviceIndex++)
54   Вызывает DeviceSpecificationsLocalizedName.Add(Devices[DeviceIndex])
```

<a id="sym-1066816"></a>

## FPIEPreviewDeviceContainer::FindDeviceContainingCategory

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 58 · function

```
const TSharedPtr<FPIEPreviewDeviceContainerCategory> FPIEPreviewDeviceContainer::FindDeviceContainingCategory(int32 DeviceIndex) const
```

AST · строки 58–85

```
60 Операция — struct FLocal { static TSharedPtr<FPIEPreviewDeviceContainerCategory> FindDeviceContainingCategory(int32 DeviceIndexIn, TSharedPtr<FPIEPreviewDeviceContainerCategory> PreviewCategory) { int32 StartIndex = PreviewCategory->GetDeviceStartIndex(); int32 EndIndex = StartIndex + PreviewCategory->GetDeviceCount(); if (DeviceIndexIn >= PreviewCategory->GetDeviceStartIndex() && DeviceIndexIn < EndIndex) { return PreviewCategory; } else { for (const auto& SubCategory : PreviewCategory->GetSubCategories()) { TSharedPtr<FPIEPreviewDeviceContainerCategory> ContainingSubcategory = FindDeviceContainingCategory(DeviceIndexIn, SubCategory); if (ContainingSubcategory.IsValid()) { return ContainingSubcategory; } } } return nullptr; } }
84 Возвращает FLocal::FindDeviceContainingCategory(DeviceIndex, GetRootCategory())
```

<a id="sym-1066817"></a>

## FPIEPreviewDeviceContainer::FindDeviceContainingCategory::FLocal::FindDeviceContainingCategory

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 62 · function

```
TSharedPtr<FPIEPreviewDeviceContainerCategory> FPIEPreviewDeviceContainer::FindDeviceContainingCategory::FLocal::FindDeviceContainingCategory(int32 DeviceIndexIn,TSharedPtr<FPIEPreviewDeviceContainerCategory> PreviewCategory)
```

AST · строки 62–82

```
64 Объявляет — int32 StartIndex = PreviewCategory->GetDeviceStartIndex();
65 Объявляет — int32 EndIndex = StartIndex + PreviewCategory->GetDeviceCount();
66 Если (DeviceIndexIn >= PreviewCategory->GetDeviceStartIndex() && DeviceIndexIn < EndIndex)
68   Возвращает PreviewCategory
70 Иначе
72   Перебор — for (const auto& SubCategory : PreviewCategory->GetSubCategories())
74     Объявляет — TSharedPtr<FPIEPreviewDeviceContainerCategory> ContainingSubcategory = FindDeviceContainingCategory(DeviceIndexIn, SubCategory);
75     Если (ContainingSubcategory.IsValid())
77       Возвращает ContainingSubcategory
81 Возвращает nullptr
```

<a id="sym-1066818"></a>

## FPIEPreviewDeviceContainerCategory::GetCategoryName

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 87 · function

```
FName FPIEPreviewDeviceContainerCategory::GetCategoryName()
```

AST · строки 87–90

```
89 Возвращает FName(*FString(CategoryDisplayName.ToString() + "_PIEDevicePreview" ))
```

<a id="sym-1066819"></a>

## FPIEPreviewDeviceContainerCategory::GetCategoryToolTip

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceEnumeration.cpp, строка 92 · function

```
FText FPIEPreviewDeviceContainerCategory::GetCategoryToolTip()
```

AST · строки 92–97

```
94 Объявляет — FFormatNamedArguments Args;
95 Вызывает Args.Add(TEXT("Device"), CategoryDisplayName)
96 Возвращает FText::Format(LOCTEXT("PIEPreviewDeviceCategoryToolTip", "Preview {Device} devices"), Args)
```

<a id="sym-1066820"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 30 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS DECLARE_LOG_CATEGORY_EXTERN(LogPIEPreviewDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1066821"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogPIEPreviewDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1066822"></a>

## IMPLEMENT_MODULE

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FPIEPreviewDeviceModule,PIEPreviewDeviceProfileSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1066823"></a>

## FPIEPreviewDeviceModule::StartupModule

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 34 · function

```
void FPIEPreviewDeviceModule::StartupModule()
```

AST · строки 34–42

```
37 Объявляет — FString PreviewDeviceCmdLine;
38 Если (FParse::Value(FCommandLine::Get(), GetPreviewDeviceCommandSwitch(), PreviewDeviceCmdLine))
40   Вызывает SetPreviewDevice(PreviewDeviceCmdLine)
```

<a id="sym-1066824"></a>

## FPIEPreviewDeviceModule::ShutdownModule

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 44 · function

```
void FPIEPreviewDeviceModule::ShutdownModule()
```

AST · строки 44–67

```
47 Если (EngineInitCompleteDelegate.IsValid())
49   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(EngineInitCompleteDelegate)
52 Если (ViewportCreatedDelegate.IsValid())
54   Вызывает UGameViewportClient::OnViewportCreated().Remove(ViewportCreatedDelegate)
57 Объявляет — TSharedPtr<SPIEPreviewWindow> WindowPtr = WindowWPtr.Pin();
58 Если (WindowPtr.IsValid())
60   Вызывает WindowPtr->PrepareShutdown()
63 Если (Device.IsValid())
65   Вызывает Device->ShutdownDevice()
```

<a id="sym-1066825"></a>

## FPIEPreviewDeviceModule::SetPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 69 · function

```
void FPIEPreviewDeviceModule::SetPreviewDevice(const FString & DeviceName)
```

AST · строки 69–82

```
71 Записывает в PreviewDevice значение DeviceName
72 Объявляет — const FString Filename = FindDeviceSpecificationFilePath(PreviewDevice);
74 Объявляет — FString Json;
75 Если (FFileHelper::LoadFileToString(Json, *Filename))
77   Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(Json);
78   Вызывает FJsonSerializer::Deserialize(JsonReader, JsonRootObject)
81 Вызывает InitPreviewDevice()
```

<a id="sym-1066826"></a>

## FPIEPreviewDeviceModule::GetPreviewPlatformName

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 84 · function

```
FName FPIEPreviewDeviceModule::GetPreviewPlatformName()
```

AST · строки 84–96

```
87 Если (JsonRootObject.IsValid())
89   Объявляет — FString DevicePlatform;
90   Если (JsonRootObject->TryGetStringField(TEXT("DevicePlatform"), DevicePlatform))
92     Возвращает FName(*DevicePlatform)
95 Возвращает NAME_None
```

<a id="sym-1066827"></a>

## FPIEPreviewDeviceModule::GetRuntimeDeviceProfileName

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 98 · function

```
FString const FPIEPreviewDeviceModule::GetRuntimeDeviceProfileName()
```

AST · строки 98–106

```
100 Если (!bInitialized)
102   Вызывает InitPreviewDevice()
105 Возвращает DeviceProfile
```

<a id="sym-1066828"></a>

## FPIEPreviewDeviceModule::GetSelectorPropertyValue

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 108 · function

```
bool FPIEPreviewDeviceModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

Возвращает результат Device->GetSelectorPropertyValue с аргументами PropertyType, PropertyValueOUT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Device->GetSelectorPropertyValue(PropertyType, PropertyValueOUT)
```

<a id="sym-1066829"></a>

## FPIEPreviewDeviceModule::InitPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 113 · function

```
void FPIEPreviewDeviceModule::InitPreviewDevice()
```

AST · строки 113–132

```
115 Записывает в bInitialized значение true
118 Записывает в EngineInitCompleteDelegate значение FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FPIEPreviewDeviceModule::OnEngineInitComplete)
121 Записывает в ViewportCreatedDelegate значение UGameViewportClient::OnViewportCreated().AddRaw(this, &FPIEPreviewDeviceModule::OnViewportCreated)
123 Объявляет — bool bReadSuccess = ReadDeviceSpecification();
124 Вызывает checkf(bReadSuccess, TEXT("Unable to read PIE Preview Device specification"))
127 Если (!GIsEditor)
129   Вызывает Device->ApplyRHIPrerequisitesOverrides()
131 Записывает в DeviceProfile значение Device->GetProfile()
```

<a id="sym-1066830"></a>

## FPIEPreviewDeviceModule::OnEngineInitComplete

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 134 · function

```
void FPIEPreviewDeviceModule::OnEngineInitComplete()
```

AST · строки 134–151

```
136 Объявляет — TSharedPtr<SPIEPreviewWindow> WindowPtr = WindowWPtr.Pin();
139 Объявляет — FString AppTitle = FGlobalTabmanager::Get()->GetApplicationTitle().ToString() + "Previewing: " + PreviewDevice;
140 Вызывает FGlobalTabmanager::Get()->SetApplicationTitle(FText::FromString(AppTitle))
142 Если (WindowPtr.IsValid())
144   Объявляет — int32 TitleBarSize = SPIEPreviewWindow::GetDefaultTitleBarSize();
145   Вызывает Device->SetupDevice(TitleBarSize)
147   Вызывает ReadWindowConfig()
148   Вызывает WindowPtr->PrepareWindow(InitialWindowPosition, InitialWindowScaleValue, Device)
149   Вызывает WindowPtr->ShowWindow()
```

<a id="sym-1066831"></a>

## FPIEPreviewDeviceModule::ReadWindowConfig

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 153 · function

```
bool FPIEPreviewDeviceModule::ReadWindowConfig()
```

AST · строки 153–161

```
155 Объявляет — auto* Settings = GetDefault<UPIEPreviewSettings>();
156 Записывает в InitialWindowScaleValue значение Settings->WindowScalingFactor
158 Вызывает InitialWindowPosition.Set(Settings->WindowPosX, Settings->WindowPosY)
160 Возвращает Settings->WindowPosX > 0 && Settings->WindowPosY > 0
```

<a id="sym-1066832"></a>

## FPIEPreviewDeviceModule::CreatePIEPreviewDeviceWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 163 · function

```
TSharedRef<SWindow> FPIEPreviewDeviceModule::CreatePIEPreviewDeviceWindow(FVector2D ClientSize,FText WindowTitle,EAutoCenter AutoCenterType,FVector2D ScreenPosition,TOptional<float> MaxWindowWidth,TOptional<float> MaxWindowHeight)
```

AST · строки 163–199

```
165 Записывает в InitialWindowPosition значение ScreenPosition
167 Вызывает FPIEPreviewWindowCoreStyle::InitializePIECoreStyle()
169 Объявляет — static FWindowStyle BackgroundlessStyle = FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window");
170 Вызывает BackgroundlessStyle.SetBackgroundBrush(FSlateNoResource())
171 Объявляет — TSharedRef<SPIEPreviewWindow> Window = SNew(SPIEPreviewWindow) .Style(&BackgroundlessStyle) .ClientSize(ClientSize) .Title(WindowTitle) .AutoCenter(AutoCenterType) .ScreenPosition(ScreenPosition) .MaxWidth(MaxWindowWidth) .MaxHeight(MaxWindowHeight) .FocusWhenFirstShown(true) .SaneWindowPlacement(AutoCenterType == EAutoCenter::None) .UseOSWindowBorder(false) .CreateTitleBar(true) .ShouldPreserveAspectRatio(true) .LayoutBorder(FMargin(0)) .SizingRule(ESizingRule::FixedSize) .HasCloseButton(true) .SupportsMinimize(true) .SupportsMaximize(false) .bManualManageDPI(false);
191 Записывает в WindowWPtr значение Window
193 Если (GameLayerManagerWidget.IsValid())
195   Вызывает Window->SetGameLayerManagerWidget(GameLayerManagerWidget)
198 Возвращает Window
```

<a id="sym-1066833"></a>

## FPIEPreviewDeviceModule::UpdateDisplayResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 201 · function

```
void FPIEPreviewDeviceModule::UpdateDisplayResolution()
```

AST · строки 201–215

```
203 Объявляет — TSharedPtr<SPIEPreviewWindow> WindowPtr = WindowWPtr.Pin();
205 Если (!Device.IsValid() || !WindowPtr.IsValid())
207   Завершает вызов без значения
210 Объявляет — const int32 ClientWidth = Device->GetWindowWidth();
211 Объявляет — const int32 ClientHeight = Device->GetWindowHeight() - FMath::TruncToInt32(WindowPtr->GetTitleBarSize().Get());
213 Вызывает FSystemResolution::RequestResolutionChange(ClientWidth, ClientHeight, EWindowMode::Windowed)
214 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1066834"></a>

## FPIEPreviewDeviceModule::OnWindowReady

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 217 · function

```
void FPIEPreviewDeviceModule::OnWindowReady(TSharedRef<SWindow> Window)
```

AST · строки 217–228

```
219 Объявляет — TSharedPtr<SPIEPreviewWindow> WindowPtr = StaticCastSharedRef<SPIEPreviewWindow>(Window);
221 Если (WindowPtr.IsValid())
224   Вызывает WindowPtr->HideWindow()
227 Вызывает FSlateApplication::Get().SetGameIsFakingTouchEvents(true)
```

<a id="sym-1066835"></a>

## FPIEPreviewDeviceModule::ApplyPreviewDeviceState

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 230 · function

```
void FPIEPreviewDeviceModule::ApplyPreviewDeviceState()
```

AST · строки 230–238

```
232 Если (!Device.IsValid())
234   Завершает вызов без значения
237 Вызывает Device->ApplyRHIOverrides()
```

<a id="sym-1066836"></a>

## FPIEPreviewDeviceModule::OnViewportCreated

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 240 · function

```
void FPIEPreviewDeviceModule::OnViewportCreated()
```

AST · строки 240–248

```
243 Если (GEngine->GameViewport != nullptr)
245   Вызывает GEngine->GameViewport->SetMouseCaptureMode(EMouseCaptureMode::NoCapture)
246   Вызывает GEngine->GameViewport->SetMouseLockMode(EMouseLockMode::DoNotLock)
```

<a id="sym-1066837"></a>

## FPIEPreviewDeviceModule::GetPreviewDeviceContainer

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 250 · function

```
const FPIEPreviewDeviceContainer & FPIEPreviewDeviceModule::GetPreviewDeviceContainer()
```

Границы Ctags · строки 250–257

```
252 Если (!EnumeratedDevices.GetRootCategory().IsValid())
254   Вызывает EnumeratedDevices.EnumerateDeviceSpecifications(GetDeviceSpecificationContentDir())
256 Возвращает EnumeratedDevices
```

<a id="sym-1066838"></a>

## FPIEPreviewDeviceModule::GetDeviceSpecificationContentDir

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 259 · function

```
FString FPIEPreviewDeviceModule::GetDeviceSpecificationContentDir()
```

AST · строки 259–262

```
261 Возвращает FPaths::EngineContentDir() / TEXT("Editor") / TEXT("PIEPreviewDeviceSpecs")
```

<a id="sym-1066839"></a>

## FPIEPreviewDeviceModule::FindDeviceSpecificationFilePath

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 264 · function

```
FString FPIEPreviewDeviceModule::FindDeviceSpecificationFilePath(const FString & SearchDevice)
```

AST · строки 264–279

```
266 Объявляет — const FPIEPreviewDeviceContainer& PIEPreviewDeviceContainer = GetPreviewDeviceContainer();
267 Объявляет — FString FoundPath;
269 Объявляет — int32 FoundIndex;
270 Если (PIEPreviewDeviceContainer.GetDeviceSpecifications().Find(SearchDevice, FoundIndex))
272   Объявляет — TSharedPtr<FPIEPreviewDeviceContainerCategory> SubCategory = PIEPreviewDeviceContainer.FindDeviceContainingCategory(FoundIndex);
273   Если (SubCategory.IsValid())
275     Записывает в FoundPath значение SubCategory->GetSubDirectoryPath() / SearchDevice + ".json"
278 Возвращает FoundPath
```

<a id="sym-1066840"></a>

## FPIEPreviewDeviceModule::ReadDeviceSpecification

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 281 · function

```
bool FPIEPreviewDeviceModule::ReadDeviceSpecification()
```

AST · строки 281–304

```
283 Записывает в Device значение nullptr
285 Если (JsonRootObject.IsValid())
288   Вызывает CreatePackage( TEXT("/Script/PIEPreviewDeviceProfileSelector"))
290   Записывает в Device значение MakeShareable(new FPIEPreviewDevice())
292   Если (!FJsonObjectConverter::JsonAttributesToUStruct(JsonRootObject->Values, FPIEPreviewDeviceSpecifications::StaticStruct(), Device->GetDeviceSpecs().Get(), 0, 0))
294     Записывает в Device значение nullptr
297 Объявляет — bool bValidDeviceSpec = Device.IsValid();
298 Если (!bValidDeviceSpec)
300   Вызывает UE_LOGF(LogPIEPreviewDevice, Warning, "Could not load device specifications for preview target device '%ls'", *PreviewDevice)
303 Возвращает bValidDeviceSpec
```

<a id="sym-1066841"></a>

## FPIEPreviewDeviceModule::SetGameLayerManagerWidget

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewDeviceProfileSelectorModule.cpp, строка 306 · function

```
void FPIEPreviewDeviceModule::SetGameLayerManagerWidget(TSharedPtr<class SGameLayerManager> GameLayerManager)
```

AST · строки 306–315

```
308 Записывает в GameLayerManagerWidget значение GameLayerManager
310 Объявляет — TSharedPtr<SPIEPreviewWindow> WindowPtr = WindowWPtr.Pin();
311 Если (WindowPtr.IsValid())
313   Вызывает WindowPtr->SetGameLayerManagerWidget(GameLayerManager)
```

<a id="sym-1066842"></a>

## IPIEPreviewDeviceModule::GetRuntimeDeviceProfileName

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewModule.cpp, строка 6 · function

```
const FString IPIEPreviewDeviceModule::GetRuntimeDeviceProfileName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает FString()
```

<a id="sym-1066843"></a>

## IPIEPreviewDeviceModule::StartupModule

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewModule.cpp, строка 11 · function

```
void IPIEPreviewDeviceModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1066844"></a>

## IPIEPreviewDeviceModule::ShutdownModule

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewModule.cpp, строка 15 · function

```
void IPIEPreviewDeviceModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1066845"></a>

## UPIEPreviewSettings::UPIEPreviewSettings

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewSettings.cpp, строка 7 · function

```
UPIEPreviewSettings::UPIEPreviewSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–13

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в WindowPosX значение -1
11 Записывает в WindowPosY значение -1
12 Записывает в WindowScalingFactor значение 0
```

<a id="sym-1066846"></a>

## SPIEPreviewWindow::SPIEPreviewWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 30 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SPIEPreviewWindow::SPIEPreviewWindow()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1066847"></a>

## SPIEPreviewWindow::~SPIEPreviewWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 34 · function

```
SPIEPreviewWindow::~SPIEPreviewWindow()
```

Передаёт управление PrepareShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает PrepareShutdown()
```

<a id="sym-1066848"></a>

## SPIEPreviewWindow::MakeWindowTitleBar

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 39 · function

```
TSharedRef<SWidget> SPIEPreviewWindow::MakeWindowTitleBar(const TSharedRef<SWindow> & Window,const TSharedPtr<SWidget> & CenterContent,EHorizontalAlignment CenterContentAlignment)
```

AST · строки 39–45

```
41 Записывает в WindowTitleBar значение SNew(SPIEPreviewWindowTitleBar, Window, CenterContent, EHorizontalAlignment::HAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible)
44 Возвращает WindowTitleBar.ToSharedRef()
```

<a id="sym-1066849"></a>

## SPIEPreviewWindow::GetTitleAlignment

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 47 · function

```
EHorizontalAlignment SPIEPreviewWindow::GetTitleAlignment()
```

AST · строки 47–50

```
49 Возвращает EHorizontalAlignment::HAlign_Left
```

<a id="sym-1066850"></a>

## SPIEPreviewWindow::ComputeBezelOrientation

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 52 · function

```
void SPIEPreviewWindow::ComputeBezelOrientation()
```

AST · строки 52–70

```
54 Если (BezelImage.IsValid())
56   Объявляет — float Width = (float)Device->GetWindowClientWidth();
57   Объявляет — float Height = (float)Device->GetWindowClientHeight();
59   Объявляет — bool bBezelRotated = Device->IsDeviceFlipped();
61   Объявляет — float ScaleX = bBezelRotated ? Width / Height : 1.0f;
62   Объявляет — float ScaleY = bBezelRotated ? Inverse(ScaleX) : 1.0f;
64   Объявляет — FScale2D Scale = FScale2D(ScaleX, ScaleY);
65   Объявляет — FQuat2D Rotation = FQuat2D(bBezelRotated ? -PI / 2 : 0);
66   Объявляет — FMatrix2x2 ImageTransformationMatrix = Concatenate(Rotation, Scale);
68   Вызывает BezelImage->SetRenderTransform(FSlateRenderTransform(ImageTransformationMatrix))
```

<a id="sym-1066851"></a>

## SPIEPreviewWindow::BuildSettingsMenu

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 72 · function

```
TSharedRef<SWidget> SPIEPreviewWindow::BuildSettingsMenu()
```

AST · строки 72–245

```
74 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
76 Объявляет — auto ScaleDescriptionWidget = SNew(STextBlock) .Text(FText::FromString(TEXT("Window Scale"))) .Justification(ETextJustify::Center);
80 Вызывает MenuBuilder.AddWidget(ScaleDescriptionWidget, FText())
81 Вызывает MenuBuilder.AddMenuSeparator()
84 Объявляет — TArray<float>& ArrScaleFactors = Device->GetDeviceSpecs()->ScaleFactors;
85 Цикл — for (int32 i = 0; i < ArrScaleFactors.Num(); ++i)
87   Объявляет — const float ScaleFactor = ArrScaleFactors[i];
89   Объявляет — FText EntryText = FText::FromString(FString::SanitizeFloat(ArrScaleFactors[i]) + TEXT("x"));
90   Объявляет — auto IsCheckedFunction = [this, ScaleFactor]() { float WindowScaleFactor = GetWindowScaleFactor(); ECheckBoxState CheckState = FMath::IsNearlyEqual(ScaleFactor, WindowScaleFactor) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; return CheckState; };
98   Объявляет — auto ExecuteActionFunction = [this, ScaleFactor]() { SetWindowScaleFactor(ScaleFactor); };
103   Вызывает CreateMenuEntry(MenuBuilder, MoveTemp(EntryText), MoveTemp(IsCheckedFunction), MoveTemp(ExecuteActionFunction))
107 Если (Device->GetDeviceSpecs()->PPI != 0)
109   Объявляет — FText EntryText = FText::FromString(TEXT("Scale to device size"));
110   Объявляет — auto IsCheckedFunction = [this]() { float WindowScaleFactor = GetWindowScaleFactor(); float DeviceSizeFactor = GetScaleToDeviceSizeFactor(); ECheckBoxState CheckState = FMath::IsNearlyEqual(WindowScaleFactor, DeviceSizeFactor) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; return CheckState; };
119   Объявляет — auto ExecuteActionFunction = [this]() { float WindowScaleFactor = GetScaleToDeviceSizeFactor(); SetWindowScaleFactor(WindowScaleFactor); };
125   Вызывает CreateMenuEntry(MenuBuilder, MoveTemp(EntryText), MoveTemp(IsCheckedFunction), MoveTemp(ExecuteActionFunction))
127   Вызывает MenuBuilder.AddMenuSeparator()
132 Объявляет — FText EntryText = FText::FromString(TEXT("Restrict to desktop size"));
133 Объявляет — auto IsCheckedFunction = [this]() { bool bChecked = IsClampingWindowSize(); return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
139 Объявляет — auto ExecuteActionFunction = [this]() { bool bClamp = IsClampingWindowSize(); SetClampWindowSize(!bClamp); };
145 Вызывает CreateMenuEntry(MenuBuilder, MoveTemp(EntryText), MoveTemp(IsCheckedFunction), MoveTemp(ExecuteActionFunction))
149 Объявляет — FText EntryText = FText::FromString(TEXT("Show phone bezel"));
150 Объявляет — auto IsCheckedFunction = [this]() { bool bBezelVisibility = GetBezelVisibility(); return bBezelVisibility ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
156 Объявляет — auto ExecuteActionFunction = [this]() { FlipBezelVisibility(); };
161 Вызывает CreateMenuEntry(MenuBuilder, MoveTemp(EntryText), MoveTemp(IsCheckedFunction), MoveTemp(ExecuteActionFunction))
164 Вызывает MenuBuilder.AddMenuSeparator()
165 Объявляет — auto ResolutionDescriptionWidget = SNew(STextBlock) .Text(FText::FromString(TEXT("Resolution"))) .Justification(ETextJustify::Center);
169 Вызывает MenuBuilder.AddWidget(ResolutionDescriptionWidget, FText())
173 Объявляет — auto PrintLambda = [Device = Device]() { FString ResolutionText = TEXT("Device - "); if (Device.IsValid()) { int32 ResX, ResY; Device->GetDeviceDefaultResolution(ResX, ResY); if (Device->IsDeviceFlipped()) { Swap(ResX, ResY); } ResolutionText += FString::FromInt(ResX) + TEXT("x") + FString::FromInt(ResY); } return FText::FromString(ResolutionText); };
191 Вызывает CreateTextMenuEntry(MenuBuilder, MoveTemp(PrintLambda))
197 Объявляет — auto PrintLambda = [Device = Device]() { FString ResolutionText = TEXT("Content - "); if (Device.IsValid()) { int32 ResX, ResY; bool bDeviceIgnoresContentFactor = Device->GetIgnoreMobileContentScaleFactor(); Device->SetIgnoreMobileContentScaleFactor(false); Device->ComputeContentScaledResolution(ResX, ResY); Device->SetIgnoreMobileContentScaleFactor(bDeviceIgnoresContentFactor); if (Device->IsDeviceFlipped()) { Swap(ResX, ResY); } ResolutionText += FString::FromInt(ResX) + TEXT("x") + FString::FromInt(ResY); } return FText::FromString(ResolutionText); };
217 Вызывает CreateTextMenuEntry(MenuBuilder, MoveTemp(PrintLambda))
223 Объявляет — auto PrintLambda = [Device = Device]() { FString ResolutionText = TEXT("Window - "); if (Device.IsValid()) { int32 ResX, ResY; Device->ComputeDeviceResolution(ResX, ResY); if (Device->IsDeviceFlipped()) { Swap(ResX, ResY); } ResolutionText += FString::FromInt(ResX) + TEXT("x") + FString::FromInt(ResY); } return FText::FromString(ResolutionText); };
240 Вызывает CreateTextMenuEntry(MenuBuilder, MoveTemp(PrintLambda))
244 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1066852"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0102

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 91 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0102()
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [this, ScaleFactor]
92 Объявляет — float WindowScaleFactor = GetWindowScaleFactor();
93 Объявляет — ECheckBoxState CheckState = FMath::IsNearlyEqual(ScaleFactor, WindowScaleFactor) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
95 Возвращает CheckState
```

<a id="sym-1066853"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0202

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 99 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0202()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this, ScaleFactor]
100 Вызывает SetWindowScaleFactor(ScaleFactor)
```

<a id="sym-1066854"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0302

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 111 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0302()
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [this]
112 Объявляет — float WindowScaleFactor = GetWindowScaleFactor();
113 Объявляет — float DeviceSizeFactor = GetScaleToDeviceSizeFactor();
115 Объявляет — ECheckBoxState CheckState = FMath::IsNearlyEqual(WindowScaleFactor, DeviceSizeFactor) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
116 Возвращает CheckState
```

<a id="sym-1066855"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0402

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 120 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0402()
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this]
121 Объявляет — float WindowScaleFactor = GetScaleToDeviceSizeFactor();
122 Вызывает SetWindowScaleFactor(WindowScaleFactor)
```

<a id="sym-1066856"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0502

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 134 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0502()
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [this]
135 Объявляет — bool bChecked = IsClampingWindowSize();
136 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1066857"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0602

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 140 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0602()
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [this]
141 Объявляет — bool bClamp = IsClampingWindowSize();
142 Вызывает SetClampWindowSize(!bClamp)
```

<a id="sym-1066858"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0702

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 151 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0702()
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — [this]
152 Объявляет — bool bBezelVisibility = GetBezelVisibility();
153 Возвращает bBezelVisibility ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1066859"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0802

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 157 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0802()
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [this]
158 Вызывает FlipBezelVisibility()
```

<a id="sym-1066860"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0902

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 174 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0902()
```

Лямбда AST · строки 174–189

```
173 Захват лямбды — [Device = Device]
175 Объявляет — FString ResolutionText = TEXT("Device - ");
176 Если (Device.IsValid())
178   Объявляет — int32 ResX, ResY;
179   Вызывает Device->GetDeviceDefaultResolution(ResX, ResY)
180   Если (Device->IsDeviceFlipped())
182     Вызывает Swap(ResX, ResY)
185   Обновляет ResolutionText операцией += с FString::FromInt(ResX) + TEXT("x") + FString::FromInt(ResY)
188 Возвращает FText::FromString(ResolutionText)
```

<a id="sym-1066861"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0a02

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 198 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0a02()
```

Лямбда AST · строки 198–215

```
197 Захват лямбды — [Device = Device]
199 Объявляет — FString ResolutionText = TEXT("Content - ");
200 Если (Device.IsValid())
202   Объявляет — int32 ResX, ResY;
203   Объявляет — bool bDeviceIgnoresContentFactor = Device->GetIgnoreMobileContentScaleFactor();
204   Вызывает Device->SetIgnoreMobileContentScaleFactor(false)
205   Вызывает Device->ComputeContentScaledResolution(ResX, ResY)
206   Вызывает Device->SetIgnoreMobileContentScaleFactor(bDeviceIgnoresContentFactor)
207   Если (Device->IsDeviceFlipped())
209     Вызывает Swap(ResX, ResY)
211   Обновляет ResolutionText операцией += с FString::FromInt(ResX) + TEXT("x") + FString::FromInt(ResY)
214 Возвращает FText::FromString(ResolutionText)
```

<a id="sym-1066862"></a>

## SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0b02

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 224 · function

```
SPIEPreviewWindow::BuildSettingsMenu::__anon5b147f5f0b02()
```

Лямбда AST · строки 224–238

```
223 Захват лямбды — [Device = Device]
225 Объявляет — FString ResolutionText = TEXT("Window - ");
226 Если (Device.IsValid())
228   Объявляет — int32 ResX, ResY;
229   Вызывает Device->ComputeDeviceResolution(ResX, ResY)
230   Если (Device->IsDeviceFlipped())
232     Вызывает Swap(ResX, ResY)
234   Обновляет ResolutionText операцией += с FString::FromInt(ResX) + TEXT("x") + FString::FromInt(ResY)
237 Возвращает FText::FromString(ResolutionText)
```

<a id="sym-1066863"></a>

## SPIEPreviewWindow::CreateTextMenuEntry

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 247 · function

```
void SPIEPreviewWindow::CreateTextMenuEntry(class FMenuBuilder & MenuBuilder,TFunction<FText ()> && CreateTextFunction)
```

AST · строки 247–261

```
249 Объявляет — auto Box = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .Justification(ETextJustify::Center) .Text_Lambda(MoveTemp(CreateTextFunction)) ];
260 Вызывает MenuBuilder.AddWidget(Box, FText())
```

<a id="sym-1066864"></a>

## SPIEPreviewWindow::CreateMenuEntry

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 263 · function

```
void SPIEPreviewWindow::CreateMenuEntry(FMenuBuilder & MenuBuilder,FText && TextEntry,TFunction<ECheckBoxState ()> && IsCheckedFunction,TFunction<void ()> && ExecuteActionFunction)
```

AST · строки 263–287

```
265 Объявляет — auto Box = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(FMargin(5.0f, 0.0f)) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .Text(MoveTemp(TextEntry)) ] + SHorizontalBox::Slot() .Padding(FMargin(10.0f, 0.0f)) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SCheckBox) .IsFocusable(false) .IsEnabled(false) .IsChecked_Lambda(MoveTemp(IsCheckedFunction)) ];
286 Вызывает MenuBuilder.AddMenuEntry(FUIAction(FExecuteAction::CreateLambda(MoveTemp(ExecuteActionFunction))), Box)
```

<a id="sym-1066865"></a>

## SPIEPreviewWindow::CreatePIEPreviewBezelOverlay

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 289 · function

```
void SPIEPreviewWindow::CreatePIEPreviewBezelOverlay(UTexture2D * pBezelImage)
```

AST · строки 289–324

```
291 Если (pBezelImage != nullptr)
293   Вызывает BezelBrush.SetResourceObject(pBezelImage)
294   Записывает в BezelBrush.ImageSize значение FVector2D(pBezelImage->GetSizeX(), pBezelImage->GetSizeY())
296   Объявляет — auto GetBezelVisibility = [this]() { EVisibility Visibility = EVisibility::Collapsed; if (Device.IsValid()) { bool bVisible = Device->GetBezelVisibility(); Visibility = bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; } return Visibility; };
309   Записывает в BezelImage значение SNew(SImage) .Image(&BezelBrush) .Visibility_Lambda(GetBezelVisibility) .RenderTransformPivot(FVector2D(.5f, .5f))
314   Операция — AddOverlaySlot() .Padding(0, SWindowDefs::DefaultTitleBarSize, 0, 0) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ BezelImage.ToSharedRef() ]
322   Вызывает ComputeBezelOrientation()
```

<a id="sym-1066866"></a>

## SPIEPreviewWindow::CreatePIEPreviewBezelOverlay::__anon5b147f5f0c02

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 297 · function

```
SPIEPreviewWindow::CreatePIEPreviewBezelOverlay::__anon5b147f5f0c02()
```

Лямбда AST · строки 297–307

```
296 Захват лямбды — [this]
298 Объявляет — EVisibility Visibility = EVisibility::Collapsed;
300 Если (Device.IsValid())
302   Объявляет — bool bVisible = Device->GetBezelVisibility();
303   Записывает в Visibility значение bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
306 Возвращает Visibility
```

<a id="sym-1066867"></a>

## SPIEPreviewWindow::ValidatePosition

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 326 · function

```
void SPIEPreviewWindow::ValidatePosition(FVector2D & WindowPos)
```

AST · строки 326–343

```
328 Записывает в WindowPos.X значение FMath::CeilToInt32(WindowPos.X)
329 Записывает в WindowPos.Y значение FMath::CeilToInt32(WindowPos.Y)
331 Объявляет — FDisplayMetrics DisplayMetrics;
332 Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
334 Объявляет — const int32 Offset = 5;
335 Если ((WindowPos.X - Offset > DisplayMetrics.VirtualDisplayRect.Right) || (WindowPos.X + Device->GetWindowWidth() + Offset < DisplayMetrics.VirtualDisplayRect.Left) || (WindowPos.Y - Offset > DisplayMetrics.VirtualDisplayRect.Bottom) || (WindowPos.Y + Device->GetWindowHeight() + Offset < DisplayMetrics.VirtualDisplayRect.Top))
340   Записывает в WindowPos.X значение (DisplayMetrics.PrimaryDisplayWorkAreaRect.Left + DisplayMetrics.PrimaryDisplayWorkAreaRect.Right) / 2
341   Записывает в WindowPos.Y значение (DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom + DisplayMetrics.PrimaryDisplayWorkAreaRect.Top) / 2
```

<a id="sym-1066868"></a>

## SPIEPreviewWindow::PrepareWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 345 · function

```
void SPIEPreviewWindow::PrepareWindow(FVector2D WindowPosition,const float InitialScaleFactor,TSharedPtr<FPIEPreviewDevice> PreviewDevice)
```

AST · строки 345–370

```
348 Вызывает SetManualManageDPIChanges(true)
350 Вызывает SetDevice(PreviewDevice)
353 Вызывает ValidatePosition(WindowPosition)
354 Вызывает MoveWindowTo(WindowPosition)
355 Вызывает SetWindowScaleFactor(InitialScaleFactor, false)
358 Объявляет — const int32 ClientWidth = Device->GetWindowWidth();
359 Объявляет — const int32 ClientHeight = Device->GetWindowHeight() - FMath::TruncToInt32(GetTitleBarSize().Get());
360 Вызывает FSystemResolution::RequestResolutionChange(ClientWidth, ClientHeight, EWindowMode::Windowed)
361 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
364 Вызывает MoveWindowTo(WindowPosition)
365 Вызывает UpdateWindow()
368 Вызывает SetOnWindowMoved(FOnWindowMoved::CreateSP(this, &SPIEPreviewWindow::OnWindowMoved))
369 Записывает в HandleDPIChange значение FSlateApplication::Get().OnSystemSignalsDPIChanged().AddSP(this, &SPIEPreviewWindow::OnDisplayDPIChanged)
```

<a id="sym-1066869"></a>

## SPIEPreviewWindow::SetWindowScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 372 · function

```
void SPIEPreviewWindow::SetWindowScaleFactor(const float ScaleFactor,const bool bStore)
```

AST · строки 372–385

```
374 Записывает в WindowScalingFactor значение ScaleFactor
377 Если (bStore)
379   Объявляет — auto* Settings = GetMutableDefault<UPIEPreviewSettings>();
380   Записывает в Settings->WindowScalingFactor значение ScaleFactor
381   Вызывает Settings->SaveConfig()
384 Вызывает ScaleWindow(ScaleFactor)
```

<a id="sym-1066870"></a>

## SPIEPreviewWindow::ScaleWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 387 · function

```
void SPIEPreviewWindow::ScaleWindow(float ScaleFactor)
```

AST · строки 387–423

```
389 Если (!Device.IsValid())
391   Завершает вызов без значения
394 Объявляет — bool bScaleToDeviceSize = IsScalingToDeviceSizeFactor(ScaleFactor);
395 Вызывает Device->SetIgnoreMobileContentScaleFactor(bScaleToDeviceSize)
397 Объявляет — float DPIScaleFactor = ComputeDPIScaleFactor();
399 Если (bScaleToDeviceSize)
401   Записывает в ScaleFactor значение ComputeScaleToDeviceSizeFactor()
402   Обновляет ScaleFactor операцией /= с DPIScaleFactor
405 Если (FMath::IsNearlyEqual(ScaleFactor, CachedScaleToDeviceFactor) && FMath::IsNearlyEqual(DPIScaleFactor, CachedDPIScaleFactor))
407   Завершает вызов без значения
410 Записывает в CachedScaleToDeviceFactor значение ScaleFactor
411 Записывает в CachedDPIScaleFactor значение DPIScaleFactor
413 Вызывает SetDPIScaleFactor(CachedDPIScaleFactor)
415 Если (IsManualManageDPIChanges())
417   Вызывает FSlateApplication::Get().HandleDPIScaleChanged(GetNativeWindow().ToSharedRef())
420 Вызывает Device->ScaleResolution(ScaleFactor, DPIScaleFactor, bClampWindowSizeState)
422 Вызывает UpdateWindow()
```

<a id="sym-1066871"></a>

## SPIEPreviewWindow::OnWindowMoved

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 425 · function

```
void SPIEPreviewWindow::OnWindowMoved(const TSharedRef<SWindow> & Window)
```

AST · строки 425–437

```
427 Объявляет — float CurrentScaleFactor = GetWindowScaleFactor();
428 Вызывает ScaleWindow(CurrentScaleFactor)
431 Объявляет — FVector2D WindowPos = GetPositionInScreen();
433 Объявляет — auto* Settings = GetMutableDefault<UPIEPreviewSettings>();
434 Записывает в Settings->WindowPosX значение FMath::CeilToInt32(WindowPos.X)
435 Записывает в Settings->WindowPosY значение FMath::CeilToInt32(WindowPos.Y)
436 Вызывает Settings->SaveConfig()
```

<a id="sym-1066872"></a>

## SPIEPreviewWindow::OnDisplayDPIChanged

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 439 · function

```
void SPIEPreviewWindow::OnDisplayDPIChanged(TSharedRef<SWindow> Window)
```

AST · строки 439–443

```
441 Объявляет — float CurrentScaleFactor = GetWindowScaleFactor();
442 Вызывает SetWindowScaleFactor(CurrentScaleFactor)
```

<a id="sym-1066873"></a>

## SPIEPreviewWindow::ComputeDPIScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 445 · function

```
float SPIEPreviewWindow::ComputeDPIScaleFactor()
```

AST · строки 445–454

```
447 Объявляет — FVector2D WindowPos = GetPositionInScreen();
448 Объявляет — int32 PointX = FMath::RoundToInt32(WindowPos.X);
449 Объявляет — int32 PointY = FMath::RoundToInt32(WindowPos.Y);
451 Объявляет — float DPIFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint((float)PointX, (float)PointY);
453 Возвращает DPIFactor
```

<a id="sym-1066874"></a>

## SPIEPreviewWindow::ComputeScaleToDeviceSizeFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 456 · function

```
float SPIEPreviewWindow::ComputeScaleToDeviceSizeFactor() const
```

AST · строки 456–507

```
458 Объявляет — float OutScreenFactor = 1.0f;
460 Объявляет — FDisplayMetrics DisplayMetrics;
461 Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
463 Объявляет — FVector2D WindowPos = GetPositionInScreen();
464 Объявляет — int32 PointX = FMath::RoundToInt32(WindowPos.X);
465 Объявляет — int32 PointY = FMath::RoundToInt32(WindowPos.Y);
467 Объявляет — FPlatformRect& VirtualDisplayRect = DisplayMetrics.VirtualDisplayRect;
468 Записывает в PointX значение FMath::Clamp(PointX, VirtualDisplayRect.Left, VirtualDisplayRect.Right)
469 Записывает в PointY значение FMath::Clamp(PointY, VirtualDisplayRect.Top, VirtualDisplayRect.Bottom)
471 Объявляет — float RatioMonitorResolution = 1.0f;
472 Объявляет — int32 LocalPPI = 0;
474 Объявляет — TArray<FMonitorInfo>& MonitorInfoArray = DisplayMetrics.MonitorInfo;
475 Цикл — for (int32 i = 0; i < MonitorInfoArray.Num(); ++i)
477   Объявляет — FMonitorInfo& MonitorInfo = MonitorInfoArray[i];
479   Объявляет — const int32 PointOffset = 0;
480   Если (PointX >= MonitorInfo.DisplayRect.Left && PointX <= MonitorInfo.DisplayRect.Right && PointY >= MonitorInfo.DisplayRect.Top && PointY <= MonitorInfo.DisplayRect.Bottom)
485     Объявляет — int32 MonitorWidth = MonitorInfo.DisplayRect.Right - MonitorInfo.DisplayRect.Left;
486     Объявляет — int32 MonitorHeight = MonitorInfo.DisplayRect.Bottom - MonitorInfo.DisplayRect.Top;
488     Объявляет — float MonitorResolutionScale = FMath::Min((float)MonitorWidth / (float)MonitorInfo.NativeWidth, (float)MonitorHeight / (float)MonitorInfo.NativeHeight);
490     Объявляет — float NativeRatio = (float)MonitorInfo.NativeWidth / (float)MonitorInfo.NativeHeight;
491     Объявляет — float CurrentRatio = (float)MonitorWidth / (float)MonitorHeight;
492     Объявляет — float MonitorPixelRatio = NativeRatio / CurrentRatio;
494     Записывает в RatioMonitorResolution значение MonitorResolutionScale * MonitorPixelRatio
496     Записывает в LocalPPI значение MonitorInfo.DPI
498     Выходит из ближайшего цикла или switch — break;
502 Объявляет — const int32 DevicePPI = Device->GetDeviceSpecs()->PPI;
503 Объявляет — float PPIRatio = (!!DevicePPI && !!LocalPPI) ? (float)LocalPPI / (float)DevicePPI : 1.0f;
504 Записывает в OutScreenFactor значение PPIRatio * RatioMonitorResolution
506 Возвращает OutScreenFactor
```

<a id="sym-1066875"></a>

## SPIEPreviewWindow::RotateWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 509 · function

```
void SPIEPreviewWindow::RotateWindow()
```

AST · строки 509–521

```
511 Если (!Device.IsValid())
513   Завершает вызов без значения
516 Вызывает Device->SwitchOrientation(bClampWindowSizeState)
518 Вызывает UpdateGameLayerManagerDefaultViewport()
520 Вызывает UpdateWindow()
```

<a id="sym-1066876"></a>

## SPIEPreviewWindow::FlipBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 523 · function

```
void SPIEPreviewWindow::FlipBezelVisibility()
```

AST · строки 523–534

```
525 Если (!Device.IsValid())
527   Завершает вызов без значения
530 Объявляет — bool bVisible = Device->GetBezelVisibility();
531 Вызывает Device->SetBezelVisibility(!bVisible, bClampWindowSizeState)
533 Вызывает UpdateWindow()
```

<a id="sym-1066877"></a>

## SPIEPreviewWindow::GetBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 536 · function

```
bool SPIEPreviewWindow::GetBezelVisibility() const
```

AST · строки 536–546

```
538 Объявляет — bool bVisible = false;
540 Если (Device.IsValid())
542   Записывает в bVisible значение Device->GetBezelVisibility()
545 Возвращает bVisible
```

<a id="sym-1066878"></a>

## SPIEPreviewWindow::UpdateWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 548 · function

```
void SPIEPreviewWindow::UpdateWindow()
```

AST · строки 548–583

```
550 Если (!Device.IsValid())
552   Завершает вызов без значения
557 Объявляет — FVector2D WindowPos = GetPositionInScreen();
558 Объявляет — int32 PosX = (int32)WindowPos.X;
559 Объявляет — int32 PosY = (int32)WindowPos.Y;
561 Объявляет — FDisplayMetrics DisplayMetrics;
562 Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
564 Если (PosX + Device->GetWindowWidth() > DisplayMetrics.VirtualDisplayRect.Right)
566   Записывает в PosX значение DisplayMetrics.VirtualDisplayRect.Right - Device->GetWindowWidth()
568 Записывает в PosX значение FMath::Max(DisplayMetrics.VirtualDisplayRect.Left, PosX)
570 Если (PosY + Device->GetWindowHeight() > DisplayMetrics.VirtualDisplayRect.Bottom)
572   Записывает в PosY значение DisplayMetrics.VirtualDisplayRect.Bottom - Device->GetWindowHeight() - FMath::TruncToInt32(SWindowDefs::DefaultTitleBarSize)
574 Записывает в PosY значение FMath::Max(DisplayMetrics.VirtualDisplayRect.Top, PosY)
576 Вызывает ReshapeWindow(FVector2D(PosX, PosY), FVector2D(Device->GetWindowWidth(), Device->GetWindowHeight()))
579 Вызывает ContentSlot->SetPadding(Device->GetViewportMargin())
582 Вызывает ComputeBezelOrientation()
```

<a id="sym-1066879"></a>

## SPIEPreviewWindow::SetDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 585 · function

```
void SPIEPreviewWindow::SetDevice(TSharedPtr<FPIEPreviewDevice> InDevice)
```

AST · строки 585–593

```
587 Записывает в Device значение InDevice
589 Если (Device.IsValid())
591   Вызывает CreatePIEPreviewBezelOverlay(InDevice->GetBezelTexture())
```

<a id="sym-1066880"></a>

## SPIEPreviewWindow::PrepareShutdown

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 595 · function

```
void SPIEPreviewWindow::PrepareShutdown()
```

AST · строки 595–616

```
597 Вызывает SetOnWindowMoved(nullptr)
599 Если (HandleDPIChange.IsValid())
601   Если (FSlateApplication::IsInitialized())
603     Вызывает FSlateApplication::Get().OnSystemSignalsDPIChanged().Remove(HandleDPIChange)
607 Если (BezelImage.IsValid())
609   Вызывает RemoveOverlaySlot(BezelImage.ToSharedRef())
611   Вызывает BezelBrush.SetResourceObject(nullptr)
612   Записывает в BezelImage значение nullptr
615 Записывает в Device значение nullptr
```

<a id="sym-1066881"></a>

## SPIEPreviewWindow::GetDefaultTitleBarSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 618 · function

```
int32 SPIEPreviewWindow::GetDefaultTitleBarSize()
```

Возвращает результат FMath::TruncToInt32 с аргументами SWindowDefs::DefaultTitleBarSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает FMath::TruncToInt32(SWindowDefs::DefaultTitleBarSize)
```

<a id="sym-1066882"></a>

## SPIEPreviewWindow::SetGameLayerManagerWidget

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 623 · function

```
void SPIEPreviewWindow::SetGameLayerManagerWidget(TSharedPtr<class SGameLayerManager> GameLayerManager)
```

AST · строки 623–628

```
625 Записывает в GameLayerManagerWidget значение GameLayerManager
627 Вызывает UpdateGameLayerManagerDefaultViewport()
```

<a id="sym-1066883"></a>

## SPIEPreviewWindow::UpdateGameLayerManagerDefaultViewport

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.cpp, строка 630 · function

```
void SPIEPreviewWindow::UpdateGameLayerManagerDefaultViewport()
```

AST · строки 630–644

```
632 Если (Device.IsValid() && GameLayerManagerWidget.IsValid())
634   Объявляет — FIntPoint DeviceResolution;
635   Вызывает Device->GetDeviceDefaultResolution(DeviceResolution.X, DeviceResolution.Y)
637   Если (Device->IsDeviceFlipped())
639     Вызывает Swap(DeviceResolution.X, DeviceResolution.Y)
642   Вызывает GameLayerManagerWidget->SetUseFixedDPIValue(true, DeviceResolution)
```

<a id="sym-1066884"></a>

## SPIEPreviewWindow::SPIEPreviewWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 20 · prototype

```
SPIEPreviewWindow::SPIEPreviewWindow()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066846)

Комментарий исходника

```
Default constructor. Use SNew(SPIEPreviewWindow) instead.
```

<a id="sym-1066885"></a>

## SPIEPreviewWindow::~SPIEPreviewWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 22 · prototype

```
SPIEPreviewWindow::~SPIEPreviewWindow()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066847)

<a id="sym-1066886"></a>

## SPIEPreviewWindow::PrepareWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 25 · prototype

```
void SPIEPreviewWindow::PrepareWindow(FVector2D WindowPosition,const float InitialScaleFactor,TSharedPtr<FPIEPreviewDevice> PreviewDevice)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066868)

Комментарий исходника

```
call this function set the 'preview device' and set initial values for the position and resolution scaling factor
```

<a id="sym-1066887"></a>

## SPIEPreviewWindow::PrepareShutdown

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 28 · prototype

```
void SPIEPreviewWindow::PrepareShutdown()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066880)

Комментарий исходника

```
call this function to perform cleanup
```

<a id="sym-1066888"></a>

## SPIEPreviewWindow::GetDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 31 · prototype

```
TSharedPtr<class FPIEPreviewDevice> SPIEPreviewWindow::GetDevice()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066918)

Комментарий исходника

```
retrieves the display device
```

<a id="sym-1066889"></a>

## SPIEPreviewWindow::GetWindowScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 34 · prototype

```
float SPIEPreviewWindow::GetWindowScaleFactor() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066922)

Комментарий исходника

```
call to retrieve the window current resolution scale factor
```

<a id="sym-1066890"></a>

## SPIEPreviewWindow::SetWindowScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 37 · prototype

```
void SPIEPreviewWindow::SetWindowScaleFactor(const float ScaleFactor,const bool bStore=true)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066869)

Комментарий исходника

```
call to set the window resolution scale factor
```

<a id="sym-1066891"></a>

## SPIEPreviewWindow::RotateWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 40 · prototype

```
void SPIEPreviewWindow::RotateWindow()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066875)

Комментарий исходника

```
call to rotate the window emulating a rotation of the physical device
```

<a id="sym-1066892"></a>

## SPIEPreviewWindow::IsRotationAllowed

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 43 · prototype

```
bool SPIEPreviewWindow::IsRotationAllowed() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066917)

Комментарий исходника

```
wrapper function that will query the same functionality on the device
```

<a id="sym-1066893"></a>

## SPIEPreviewWindow::FlipBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 46 · prototype

```
void SPIEPreviewWindow::FlipBezelVisibility()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066876)

Комментарий исходника

```
call to enable/disable bezel visibility
```

<a id="sym-1066894"></a>

## SPIEPreviewWindow::GetBezelVisibility

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 49 · prototype

```
bool SPIEPreviewWindow::GetBezelVisibility() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066877)

Комментарий исходника

```
call to determine whether or not the phone bezel is displayed
```

<a id="sym-1066895"></a>

## SPIEPreviewWindow::GetDefaultTitleBarSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 51 · prototype

```
int32 SPIEPreviewWindow::GetDefaultTitleBarSize()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066881)

<a id="sym-1066896"></a>

## SPIEPreviewWindow::SetClampWindowSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 54 · prototype

```
void SPIEPreviewWindow::SetClampWindowSize(const bool bClamp)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066919)

Комментарий исходника

```
call with a true argument to restrict the window size to the desktop size
```

<a id="sym-1066897"></a>

## SPIEPreviewWindow::IsClampingWindowSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 55 · prototype

```
bool SPIEPreviewWindow::IsClampingWindowSize() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066920)

<a id="sym-1066898"></a>

## SPIEPreviewWindow::BuildSettingsMenu

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 58 · prototype

```
TSharedRef<SWidget> SPIEPreviewWindow::BuildSettingsMenu()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066851)

Комментарий исходника

```
creates and returns the settings menu
```

<a id="sym-1066899"></a>

## SPIEPreviewWindow::SetGameLayerManagerWidget

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 61 · prototype

```
void SPIEPreviewWindow::SetGameLayerManagerWidget(TSharedPtr<class SGameLayerManager> GameLayerManager)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066882)

Комментарий исходника

```
we need the game layer manager to control the DPI scaling behavior and this function can be called should be called when the manager is available
```

<a id="sym-1066900"></a>

## SPIEPreviewWindow::GetTitleAlignment

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 64 · prototype

```
EHorizontalAlignment SPIEPreviewWindow::GetTitleAlignment()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066849)

<a id="sym-1066901"></a>

## SPIEPreviewWindow::MakeWindowTitleBar

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 65 · prototype

```
TSharedRef<SWidget> SPIEPreviewWindow::MakeWindowTitleBar(const TSharedRef<SWindow> & Window,const TSharedPtr<SWidget> & CenterContent,EHorizontalAlignment CenterContentAlignment)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066848)

<a id="sym-1066902"></a>

## SPIEPreviewWindow::SetDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 68 · prototype

```
void SPIEPreviewWindow::SetDevice(TSharedPtr<class FPIEPreviewDevice> InDevice)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066879)

Комментарий исходника

```
sets the device displayed by this window
```

<a id="sym-1066903"></a>

## SPIEPreviewWindow::IsScalingToDeviceSizeFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 71 · prototype

```
bool SPIEPreviewWindow::IsScalingToDeviceSizeFactor(const float ScaleFactor) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066921)

Комментарий исходника

```
returns whether or not the provided ScaleFactor is a 'scale to physical device size' factor
```

<a id="sym-1066904"></a>

## SPIEPreviewWindow::GetScaleToDeviceSizeFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 74 · prototype

```
float SPIEPreviewWindow::GetScaleToDeviceSizeFactor() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066923)

Комментарий исходника

```
returns the scaling value reserved for 'scale to physical device size' factor
```

<a id="sym-1066905"></a>

## SPIEPreviewWindow::ValidatePosition

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 77 · prototype

```
void SPIEPreviewWindow::ValidatePosition(FVector2D & WindowPos)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066867)

Комментарий исходника

```
utility function used to correct a given window position if it's out of the display area
```

<a id="sym-1066906"></a>

## SPIEPreviewWindow::ScaleWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 80 · prototype

```
void SPIEPreviewWindow::ScaleWindow(float ScaleFactor)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066870)

Комментарий исходника

```
call to perform resolution scaling on the device
```

<a id="sym-1066907"></a>

## SPIEPreviewWindow::ComputeBezelOrientation

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 83 · prototype

```
void SPIEPreviewWindow::ComputeBezelOrientation()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066850)

Комментарий исходника

```
this will properly scale and rotate the bezel to match the orientation of the device
```

<a id="sym-1066908"></a>

## SPIEPreviewWindow::CreatePIEPreviewBezelOverlay

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 86 · prototype

```
void SPIEPreviewWindow::CreatePIEPreviewBezelOverlay(UTexture2D * pBezelImage)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066865)

Комментарий исходника

```
function that adds a widget to display the device's bezel
```

<a id="sym-1066909"></a>

## SPIEPreviewWindow::CreateMenuEntry

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 91 · prototype

```
void SPIEPreviewWindow::CreateMenuEntry(class FMenuBuilder & MenuBuilder,FText && TextEntry,TFunction<ECheckBoxState ()> && IsCheckedFunction,TFunction<void ()> && ExecuteActionFunction)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066864)

Комментарий исходника

```
@ ExecuteActionFunction - function to be called when this menu item is clicked
```

<a id="sym-1066910"></a>

## SPIEPreviewWindow::CreateTextMenuEntry

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 95 · prototype

```
void SPIEPreviewWindow::CreateTextMenuEntry(class FMenuBuilder & MenuBuilder,TFunction<FText ()> && CreateTextFunction)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066863)

Комментарий исходника

```
@ CreateTextFunction - function should return the menu text that we want to display
```

<a id="sym-1066911"></a>

## SPIEPreviewWindow::UpdateWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 98 · prototype

```
void SPIEPreviewWindow::UpdateWindow()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066878)

Комментарий исходника

```
call to compute window size, position on screen and bezel orientation
```

<a id="sym-1066912"></a>

## SPIEPreviewWindow::ComputeScaleToDeviceSizeFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 101 · prototype

```
float SPIEPreviewWindow::ComputeScaleToDeviceSizeFactor() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066874)

Комментарий исходника

```
utility function that will compute a screen and DPI scale factor needed to scale the display window to the physical device size
```

<a id="sym-1066913"></a>

## SPIEPreviewWindow::ComputeDPIScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 104 · prototype

```
float SPIEPreviewWindow::ComputeDPIScaleFactor()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066873)

Комментарий исходника

```
utility function used to retrieve the DPI scaling factor based on window's position
```

<a id="sym-1066914"></a>

## SPIEPreviewWindow::OnWindowMoved

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 107 · prototype

```
void SPIEPreviewWindow::OnWindowMoved(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066871)

Комментарий исходника

```
callback used when DPI value varies, useful when we need to constrain the window to the physical device size
```

<a id="sym-1066915"></a>

## SPIEPreviewWindow::OnDisplayDPIChanged

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 110 · prototype

```
void SPIEPreviewWindow::OnDisplayDPIChanged(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066872)

Комментарий исходника

```
callback used when DPI value varies, useful when we need to constrain the window to the physical device size
```

<a id="sym-1066916"></a>

## SPIEPreviewWindow::UpdateGameLayerManagerDefaultViewport

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 114 · prototype

```
void SPIEPreviewWindow::UpdateGameLayerManagerDefaultViewport()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066883)

Комментарий исходника

```
utility function used to control game layer manager's DPI scaling behavior
this should be called every time the window is rotated
```

<a id="sym-1066917"></a>

## SPIEPreviewWindow::IsRotationAllowed

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 142 · function

```
bool SPIEPreviewWindow::IsRotationAllowed() const
```

AST · строки 142–150

```
144 Если (!Device.IsValid())
146   Возвращает false
149 Возвращает Device->IsRotationAllowed()
```

<a id="sym-1066918"></a>

## SPIEPreviewWindow::GetDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 152 · function

```
TSharedPtr<class FPIEPreviewDevice> SPIEPreviewWindow::GetDevice()
```

Границы Ctags · строки 152–155

```
154 Возвращает Device
```

<a id="sym-1066919"></a>

## SPIEPreviewWindow::SetClampWindowSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 157 · function

```
void SPIEPreviewWindow::SetClampWindowSize(const bool bClamp)
```

Выполняет присваивание bClampWindowSizeState из bClamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в bClampWindowSizeState значение bClamp
```

<a id="sym-1066920"></a>

## SPIEPreviewWindow::IsClampingWindowSize

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 162 · function

```
bool SPIEPreviewWindow::IsClampingWindowSize() const
```

AST · строки 162–165

```
164 Возвращает bClampWindowSizeState
```

<a id="sym-1066921"></a>

## SPIEPreviewWindow::IsScalingToDeviceSizeFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 167 · function

```
bool SPIEPreviewWindow::IsScalingToDeviceSizeFactor(const float ScaleFactor) const
```

AST · строки 167–171

```
169 Объявляет — float DeviceSizeFactor = GetScaleToDeviceSizeFactor();
170 Возвращает FMath::IsNearlyEqual(ScaleFactor, DeviceSizeFactor)
```

<a id="sym-1066922"></a>

## SPIEPreviewWindow::GetWindowScaleFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 173 · function

```
float SPIEPreviewWindow::GetWindowScaleFactor() const
```

AST · строки 173–176

```
175 Возвращает WindowScalingFactor
```

<a id="sym-1066923"></a>

## SPIEPreviewWindow::GetScaleToDeviceSizeFactor

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindow.h, строка 178 · function

```
float SPIEPreviewWindow::GetScaleToDeviceSizeFactor() const
```

AST · строки 178–181

```
180 Возвращает 0.0f
```

<a id="sym-1066924"></a>

## FPIEPreviewWindowCoreStyle::Create

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowCoreStyle.cpp, строка 24 · function

```
TSharedRef<class ISlateStyle> FPIEPreviewWindowCoreStyle::Create(const FName & InStyleSetName)
```

AST · строки 24–50

```
26 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShareable(new FSlateStyleSet(InStyleSetName));
27 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
29 Объявляет — const FButtonStyle Button = FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
31 Объявляет — const FButtonStyle ScreenRotationButtonStyle = FButtonStyle(Button) .SetDisabled(IMAGE_BRUSH("Icons/PIEWindow/WindowButton_Screen_Rotation_Disabled", FVector2D(23.0f, 18.0f))) .SetNormal(IMAGE_BRUSH("Icons/PIEWindow/WindowButton_Screen_Rotation_Normal", FVector2D(23.0f, 18.0f))) .SetHovered(IMAGE_BRUSH("Icons/PIEWindow/WindowButton_Screen_Rotation_Hovered", FVector2D(23.0f, 18.0f))) .SetPressed(IMAGE_BRUSH("Icons/PIEWindow/WindowButton_Screen_Rotation_Pressed", FVector2D(23.0f, 18.0f)));
37 Вызывает Style->Set("PIEWindow", FPIEPreviewWindowStyle() .SetScreenRotationButtonStyle(ScreenRotationButtonStyle))
40 Вызывает Style->Set("PIEWindow.Font", DEFAULT_FONT("Bold", 9))
42 Вызывает Style->Set("PIEWindow.MenuButton", FButtonStyle(Button) .SetNormal(BOX_BRUSH("Icons/PIEWindow/SmallRoundedButton", FMargin(7.f / 16.f), FLinearColor(1, 1, 1, 0.75f))) .SetHovered(BOX_BRUSH("Icons/PIEWindow/SmallRoundedButton", FMargin(7.f / 16.f), FLinearColor(1, 1, 1, 1.0f))) .SetPressed(BOX_BRUSH("Icons/PIEWindow/SmallRoundedButton", FMargin(7.f / 16.f))))
47 Вызывает Style->Set("ComboButton.Arrow", new IMAGE_BRUSH("Common/ComboArrow", FVector2D(8.0f, 8.0f)))
49 Возвращает Style
```

<a id="sym-1066925"></a>

## FPIEPreviewWindowCoreStyle::InitializePIECoreStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowCoreStyle.cpp, строка 52 · function

```
void FPIEPreviewWindowCoreStyle::InitializePIECoreStyle()
```

AST · строки 52–59

```
54 Если (!Instance.IsValid())
56   Записывает в Instance значение Create()
57   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*Instance.Get())
```

<a id="sym-1066926"></a>

## FPIEPreviewWindowCoreStyle::Create

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowCoreStyle.h, строка 14 · prototype

```
TSharedRef<class ISlateStyle> FPIEPreviewWindowCoreStyle::Create(const FName & InStyleSetName="FPIECoreStyle")
```

[Разбор связанной реализации](symbols-1067.md#sym-1066924)

<a id="sym-1066927"></a>

## FPIEPreviewWindowCoreStyle::InitializePIECoreStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowCoreStyle.h, строка 16 · prototype

```
void FPIEPreviewWindowCoreStyle::InitializePIECoreStyle()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066925)

<a id="sym-1066928"></a>

## FPIEPreviewWindowCoreStyle::Get

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowCoreStyle.h, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const ISlateStyle & FPIEPreviewWindowCoreStyle::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает *(Instance.Get())
```

<a id="sym-1066929"></a>

## FPIEPreviewWindowStyle::FPIEPreviewWindowStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPIEPreviewWindowStyle::FPIEPreviewWindowStyle()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1066930"></a>

## FPIEPreviewWindowStyle::GetResources

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.cpp, строка 13 · function

```
void FPIEPreviewWindowStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 13–19

```
15 Вызывает ScreenRotationButtonStyle.GetResources(OutBrushes)
16 Вызывает QuarterMobileContentScaleFactorButtonStyle.GetResources(OutBrushes)
17 Вызывает HalfMobileContentScaleFactorButtonStyle.GetResources(OutBrushes)
18 Вызывает FullMobileContentScaleFactorButtonStyle.GetResources(OutBrushes)
```

<a id="sym-1066931"></a>

## FPIEPreviewWindowStyle::GetDefault

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.cpp, строка 23 · function

```
const FPIEPreviewWindowStyle & FPIEPreviewWindowStyle::GetDefault()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FPIEPreviewWindowStyle Default;
26 Возвращает Default
```

<a id="sym-1066932"></a>

## FPIEPreviewWindowStyle::FPIEPreviewWindowStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 17 · prototype

```
GENERATED_USTRUCT_BODY () FPIEPreviewWindowStyle::FPIEPreviewWindowStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1066933"></a>

## FPIEPreviewWindowStyle::~FPIEPreviewWindowStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 19 · prototype

```
FPIEPreviewWindowStyle::~FPIEPreviewWindowStyle()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066934"></a>

## FPIEPreviewWindowStyle::GetResources

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 21 · prototype

```
void FPIEPreviewWindowStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066930)

<a id="sym-1066935"></a>

## FPIEPreviewWindowStyle::GetTypeName

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 24 · function

```
const FName FPIEPreviewWindowStyle::GetTypeName() const
```

AST · строки 24–24

```
24 Возвращает TypeName
```

<a id="sym-1066936"></a>

## FPIEPreviewWindowStyle::GetDefault

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 26 · prototype

```
const FPIEPreviewWindowStyle & FPIEPreviewWindowStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066931)

<a id="sym-1066937"></a>

## FPIEPreviewWindowStyle::SetScreenRotationButtonStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 31 · function

```
FPIEPreviewWindowStyle & FPIEPreviewWindowStyle::SetScreenRotationButtonStyle(const FButtonStyle & InScreenRotationButtonStyle)
```

Границы Ctags · строки 31–31

```
31 Записывает в ScreenRotationButtonStyle значение InScreenRotationButtonStyle
31 Возвращает *this
```

<a id="sym-1066938"></a>

## FPIEPreviewWindowStyle::SetQuarterMobileContentScaleFactorButtonStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 36 · function

```
FPIEPreviewWindowStyle & FPIEPreviewWindowStyle::SetQuarterMobileContentScaleFactorButtonStyle(const FButtonStyle & InQuarterMobileContentScaleFactorButtonStyle)
```

Границы Ctags · строки 36–36

```
36 Записывает в QuarterMobileContentScaleFactorButtonStyle значение InQuarterMobileContentScaleFactorButtonStyle
36 Возвращает *this
```

<a id="sym-1066939"></a>

## FPIEPreviewWindowStyle::SetHalfMobileContentScaleFactorButtonStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 41 · function

```
FPIEPreviewWindowStyle & FPIEPreviewWindowStyle::SetHalfMobileContentScaleFactorButtonStyle(const FButtonStyle & InHalfMobileContentScaleFactorButtonStyle)
```

Границы Ctags · строки 41–41

```
41 Записывает в HalfMobileContentScaleFactorButtonStyle значение InHalfMobileContentScaleFactorButtonStyle
41 Возвращает *this
```

<a id="sym-1066940"></a>

## FPIEPreviewWindowStyle::SetFullMobileContentScaleFactorButtonStyle

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowStyle.h, строка 46 · function

```
FPIEPreviewWindowStyle & FPIEPreviewWindowStyle::SetFullMobileContentScaleFactorButtonStyle(const FButtonStyle & InFullMobileContentScaleFactorButtonStyle)
```

Границы Ctags · строки 46–46

```
46 Записывает в FullMobileContentScaleFactorButtonStyle значение InFullMobileContentScaleFactorButtonStyle
46 Возвращает *this
```

<a id="sym-1066941"></a>

## SPIEToolbar::SLATE_BEGIN_ARGS

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 15 · function

```
SPIEToolbar::SLATE_BEGIN_ARGS(SPIEToolbar)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1066942"></a>

## SPIEToolbar::SLATE_EVENT

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 16 · prototype

```
SPIEToolbar::SLATE_EVENT(FOnGetContent,OnGetMenuContent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1066943"></a>

## SPIEToolbar::OnMenuClicked

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 20 · prototype

```
FReply SPIEToolbar::OnMenuClicked()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066945)

<a id="sym-1066944"></a>

## SPIEToolbar::Construct

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 26 · function

```
void SPIEToolbar::Construct(const FArguments & InArgs)
```

AST · строки 26–74

```
28 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
30 Объявляет — const FSlateBrush* ImageBrush = FPIEPreviewWindowCoreStyle::Get().GetBrush("ComboButton.Arrow");
32 Объявляет — TSharedPtr<SWidget> ButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled(true) .Cursor(EMouseCursor::Default) [ SNew(SImage) .Image(ImageBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
55 Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .Padding(0) .Placement(MenuPlacement_BelowAnchor) [ SNew(SButton) // Allows users to drag with the mouse to select options after opening the menu */ .ClickMethod(EButtonClickMethod::MouseDown) .ContentPadding(FMargin(2.0f, 2.0f)) .VAlign(VAlign_Center) .ButtonStyle(FPIEPreviewWindowCoreStyle::Get(), "PIEWindow.MenuButton") .OnClicked(this, &SPIEToolbar::OnMenuClicked) [ ButtonContent.ToSharedRef() ] ] .OnGetMenuContent(InArgs._OnGetMenuContent) ]
```

<a id="sym-1066945"></a>

## SPIEToolbar::OnMenuClicked

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 76 · function

```
FReply SPIEToolbar::OnMenuClicked()
```

AST · строки 76–92

```
79 Если (MenuAnchor->ShouldOpenDueToClick())
81   Вызывает MenuAnchor->SetIsOpen(true)
82   Вызывает SetOpenMenu(MenuAnchor)
84 Иначе
86   Вызывает MenuAnchor->SetIsOpen(false)
87   Объявляет — TSharedPtr<SMenuAnchor> NullAnchor;
88   Вызывает SetOpenMenu(NullAnchor)
91 Возвращает FReply::Handled()
```

<a id="sym-1066946"></a>

## SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 95 · function

```
void SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets(TSharedPtr<SWidget> & OutLeftContent,TSharedPtr<SWidget> & OutRightContent)
```

AST · строки 95–176

```
97 Объявляет — TSharedPtr< SWidget > OutRightContentBaseWindow;
98 Вызывает SWindowTitleBar::MakeTitleBarContentWidgets(OutLeftContent, OutRightContentBaseWindow)
100 Записывает в ScreenRotationButton значение SNew(SButton) .IsFocusable(false) .IsEnabled(true) .ContentPadding(0.f) .OnClicked_Lambda ( [this]() { TSharedPtr<SPIEPreviewWindow> PIEWindow = GetOwnerWindow(); check(PIEWindow.IsValid()); PIEWindow->RotateWindow(); return FReply::Handled(); } ) .Cursor(EMouseCursor::Default) .ButtonStyle(FCoreStyle::Get(), "NoBorder") [ SNew(SImage) .Image(this, &SPIEPreviewWindowTitleBar::GetScreenRotationButtonImage) .ColorAndOpacity(this, &SPIEPreviewWindowTitleBar::GetWindowTitleContentColor) ] .IsEnabled_Lambda ( [this]() { TSharedPtr<SPIEPreviewWindow> PIEWindow = GetOwnerWindow(); check(PIEWindow.IsValid()); return PIEWindow->IsRotationAllowed(); } )
134 Объявляет — TSharedRef< SHorizontalBox > WindowTitleBarButtons = SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible);
138 Операция — WindowTitleBarButtons->AddSlot() .AutoWidth() [ ScreenRotationButton.ToSharedRef() ]
145 Операция — WindowTitleBarButtons->AddSlot() .AutoWidth() [ SNew(SPIEToolbar) .OnGetMenuContent_Lambda ( [this]() { TSharedPtr<SPIEPreviewWindow> PIEWindow = GetOwnerWindow(); check(PIEWindow.IsValid()); return PIEWindow->BuildSettingsMenu(); } ) ]
161 Если (OutRightContentBaseWindow.IsValid())
163   Операция — WindowTitleBarButtons->AddSlot() .AutoWidth() [ OutRightContentBaseWindow.ToSharedRef() ]
170 Записывает в OutRightContent значение SNew(SBox) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ WindowTitleBarButtons ]
```

<a id="sym-1066947"></a>

## SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets::__anonc0c0ed360102

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 107 · function

```
SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets::__anonc0c0ed360102()
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — [this]
108 Объявляет — TSharedPtr<SPIEPreviewWindow> PIEWindow = GetOwnerWindow();
109 Вызывает check(PIEWindow.IsValid())
110 Вызывает PIEWindow->RotateWindow()
112 Возвращает FReply::Handled()
```

<a id="sym-1066948"></a>

## SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets::__anonc0c0ed360202

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 125 · function

```
SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets::__anonc0c0ed360202()
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [this]
126 Объявляет — TSharedPtr<SPIEPreviewWindow> PIEWindow = GetOwnerWindow();
127 Вызывает check(PIEWindow.IsValid())
129 Возвращает PIEWindow->IsRotationAllowed()
```

<a id="sym-1066949"></a>

## SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets::__anonc0c0ed360302

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 152 · function

```
SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets::__anonc0c0ed360302()
```

Лямбда AST · строки 152–157

```
151 Захват лямбды — [this]
153 Объявляет — TSharedPtr<SPIEPreviewWindow> PIEWindow = GetOwnerWindow();
154 Вызывает check(PIEWindow.IsValid())
156 Возвращает PIEWindow->BuildSettingsMenu()
```

<a id="sym-1066950"></a>

## SPIEPreviewWindowTitleBar::GetScreenRotationButtonImage

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.cpp, строка 178 · function

```
const FSlateBrush * SPIEPreviewWindowTitleBar::GetScreenRotationButtonImage() const
```

AST · строки 178–199

```
180 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
182 Если (!OwnerWindow.IsValid())
184   Возвращает nullptr
187 Если (ScreenRotationButton->IsPressed())
189   Возвращает &FPIEPreviewWindowCoreStyle::Get().GetWidgetStyle<FPIEPreviewWindowStyle>("PIEWindow").ScreenRotationButtonStyle.Pressed
191 Иначе
191   Если (ScreenRotationButton->IsHovered())
193     Возвращает &FPIEPreviewWindowCoreStyle::Get().GetWidgetStyle<FPIEPreviewWindowStyle>("PIEWindow").ScreenRotationButtonStyle.Hovered
195   Иначе
197     Возвращает &FPIEPreviewWindowCoreStyle::Get().GetWidgetStyle<FPIEPreviewWindowStyle>("PIEWindow").ScreenRotationButtonStyle.Normal
```

<a id="sym-1066951"></a>

## SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.h, строка 23 · prototype

```
void SPIEPreviewWindowTitleBar::MakeTitleBarContentWidgets(TSharedPtr<SWidget> & OutLeftContent,TSharedPtr<SWidget> & OutRightContent)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066946)

Комментарий исходника

```
Creates widgets for this window's title bar area.
```

<a id="sym-1066952"></a>

## SPIEPreviewWindowTitleBar::GetScreenRotationButtonImage

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.h, строка 25 · prototype

```
const FSlateBrush * SPIEPreviewWindowTitleBar::GetScreenRotationButtonImage() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066950)

<a id="sym-1066953"></a>

## SPIEPreviewWindowTitleBar::GetOwnerWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.h, строка 27 · prototype

```
TSharedPtr<class SPIEPreviewWindow> SPIEPreviewWindowTitleBar::GetOwnerWindow() const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066954)

<a id="sym-1066954"></a>

## SPIEPreviewWindowTitleBar::GetOwnerWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Private/PIEPreviewWindowTitleBar.h, строка 37 · function

```
TSharedPtr<class SPIEPreviewWindow> SPIEPreviewWindowTitleBar::GetOwnerWindow() const
```

Границы Ctags · строки 37–43

```
39 Объявляет — TSharedPtr<SWindow> OwnerWindow = OwnerWindowPtr.Pin();
40 Объявляет — TSharedPtr<SPIEPreviewWindow> PIEWindow = StaticCastSharedPtr<SPIEPreviewWindow>(OwnerWindow);
42 Возвращает PIEWindow
```

<a id="sym-1066955"></a>

## FPIEPreviewDeviceContainerCategory::FPIEPreviewDeviceContainerCategory

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 21 · function

```
FPIEPreviewDeviceContainerCategory::FPIEPreviewDeviceContainerCategory(const FString & InSubDirectoryPath,FText DisplayName)
```

AST · строки 21–25

```
21 Инициализирует — : CategoryDisplayName(DisplayName), SubDirectoryPath(InSubDirectoryPath)
24 Пустое тело функции.
```

<a id="sym-1066956"></a>

## FPIEPreviewDeviceContainerCategory::GetCategoryName

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 27 · prototype

```
UE_API FName FPIEPreviewDeviceContainerCategory::GetCategoryName()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066818)

<a id="sym-1066957"></a>

## FPIEPreviewDeviceContainerCategory::GetCategoryToolTip

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 28 · prototype

```
UE_API FText FPIEPreviewDeviceContainerCategory::GetCategoryToolTip()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066819)

<a id="sym-1066958"></a>

## FPIEPreviewDeviceContainerCategory::GetCategoryDisplayName

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 29 · function

```
const FText & FPIEPreviewDeviceContainerCategory::GetCategoryDisplayName() const
```

Границы Ctags · строки 29–29

```
29 Возвращает CategoryDisplayName
```

<a id="sym-1066959"></a>

## FPIEPreviewDeviceContainerCategory::GetSubDirectoryPath

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 30 · function

```
const FString & FPIEPreviewDeviceContainerCategory::GetSubDirectoryPath() const
```

Границы Ctags · строки 30–30

```
30 Возвращает SubDirectoryPath
```

<a id="sym-1066960"></a>

## FPIEPreviewDeviceContainerCategory::GetSubCategories

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 31 · function

```
const TArray<TSharedPtr<FPIEPreviewDeviceContainerCategory>> & FPIEPreviewDeviceContainerCategory::GetSubCategories() const
```

Границы Ctags · строки 31–31

```
31 Возвращает SubCategories
```

<a id="sym-1066961"></a>

## FPIEPreviewDeviceContainerCategory::GetDeviceStartIndex

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 32 · function

```
int FPIEPreviewDeviceContainerCategory::GetDeviceStartIndex() const
```

AST · строки 32–32

```
32 Возвращает DeviceStartIndex
```

<a id="sym-1066962"></a>

## FPIEPreviewDeviceContainerCategory::GetDeviceCount

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 33 · function

```
int FPIEPreviewDeviceContainerCategory::GetDeviceCount() const
```

AST · строки 33–33

```
33 Возвращает DeviceCount
```

<a id="sym-1066963"></a>

## FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 48 · prototype

```
UE_API void FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications(const FString & RootDir)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066813)

Комментарий исходника

```
Recursively iterate through 'RootDir' for all device json files.
Sub directories are recorded as categories.
```

<a id="sym-1066964"></a>

## FPIEPreviewDeviceContainer::GetRootCategory

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 50 · function

```
const TSharedPtr<FPIEPreviewDeviceContainerCategory> FPIEPreviewDeviceContainer::GetRootCategory() const
```

AST · строки 50–50

```
50 Возвращает RootCategory
```

<a id="sym-1066965"></a>

## FPIEPreviewDeviceContainer::GetDeviceSpecifications

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 52 · function

```
const TArray<FString> & FPIEPreviewDeviceContainer::GetDeviceSpecifications() const
```

Границы Ctags · строки 52–52

```
52 Возвращает DeviceSpecifications
```

<a id="sym-1066966"></a>

## FPIEPreviewDeviceContainer::GetDeviceSpecificationsLocalizedName

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 54 · function

```
const TArray<FString> & FPIEPreviewDeviceContainer::GetDeviceSpecificationsLocalizedName() const
```

Границы Ctags · строки 54–54

```
54 Возвращает DeviceSpecificationsLocalizedName
```

<a id="sym-1066967"></a>

## FPIEPreviewDeviceContainer::FindDeviceContainingCategory

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 57 · prototype

```
UE_API const TSharedPtr<FPIEPreviewDeviceContainerCategory> FPIEPreviewDeviceContainer::FindDeviceContainingCategory(int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-1067.md#sym-1066816)

Комментарий исходника

```
return the category that contains DeviceIndex.
```

<a id="sym-1066968"></a>

## FPIEPreviewDeviceContainer::GetDeviceSpecificationRootDir

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 61 · function

```
FString FPIEPreviewDeviceContainer::GetDeviceSpecificationRootDir() const
```

AST · строки 61–61

```
61 Возвращает DeviceSpecificationRootDir
```

<a id="sym-1066969"></a>

## FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 67 · prototype

```
UE_API void FPIEPreviewDeviceContainer::EnumerateDeviceSpecifications(TSharedPtr<FPIEPreviewDeviceContainerCategory> SubCategory)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066814)

<a id="sym-1066970"></a>

## FPIEPreviewDeviceContainer::EnumerateDeviceLocalizedNames

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceEnumeration.h, строка 68 · prototype

```
UE_API void FPIEPreviewDeviceContainer::EnumerateDeviceLocalizedNames()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066815)

<a id="sym-1066971"></a>

## FPIEPreviewDeviceModule::FPIEPreviewDeviceModule

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 20 · function

```
FPIEPreviewDeviceModule::FPIEPreviewDeviceModule()
```

AST · строки 20–22

```
20 Инициализирует — : bInitialized(false)
21 Пустое тело функции.
```

<a id="sym-1066972"></a>

## FPIEPreviewDeviceModule::GetRuntimeDeviceProfileName

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 25 · prototype

```
const FString FPIEPreviewDeviceModule::GetRuntimeDeviceProfileName()
```

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-1066973"></a>

## FPIEPreviewDeviceModule::GetSelectorPropertyValue

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 26 · prototype

```
bool FPIEPreviewDeviceModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066828)

<a id="sym-1066974"></a>

## FPIEPreviewDeviceModule::StartupModule

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 30 · prototype

```
void FPIEPreviewDeviceModule::StartupModule()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066823)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-1066975"></a>

## FPIEPreviewDeviceModule::ShutdownModule

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 31 · prototype

```
void FPIEPreviewDeviceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066824)

<a id="sym-1066976"></a>

## FPIEPreviewDeviceModule::~FPIEPreviewDeviceModule

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 37 · prototype

```
FPIEPreviewDeviceModule::~FPIEPreviewDeviceModule()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1066977"></a>

## FPIEPreviewDeviceModule::GetPreviewPlatformName

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 39 · prototype

```
FName FPIEPreviewDeviceModule::GetPreviewPlatformName()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066826)

<a id="sym-1066978"></a>

## FPIEPreviewDeviceModule::ApplyPreviewDeviceState

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 41 · prototype

```
void FPIEPreviewDeviceModule::ApplyPreviewDeviceState()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066835)

<a id="sym-1066979"></a>

## FPIEPreviewDeviceModule::CreatePIEPreviewDeviceWindow

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 43 · prototype

```
TSharedRef<SWindow> FPIEPreviewDeviceModule::CreatePIEPreviewDeviceWindow(FVector2D ClientSize,FText WindowTitle,EAutoCenter AutoCenterType,FVector2D ScreenPosition,TOptional<float> MaxWindowWidth,TOptional<float> MaxWindowHeight)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066832)

<a id="sym-1066980"></a>

## FPIEPreviewDeviceModule::OnWindowReady

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 46 · prototype

```
void FPIEPreviewDeviceModule::OnWindowReady(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066834)

Комментарий исходника

```
call this after the window is created and registered to the application to setup display related parameters
```

<a id="sym-1066981"></a>

## FPIEPreviewDeviceModule::GetPreviewDeviceContainer

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 48 · prototype

```
const FPIEPreviewDeviceContainer & FPIEPreviewDeviceModule::GetPreviewDeviceContainer()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066837)

<a id="sym-1066982"></a>

## FPIEPreviewDeviceModule::GetPreviewDeviceRootCategory

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 49 · function

```
TSharedPtr<FPIEPreviewDeviceContainerCategory> FPIEPreviewDeviceModule::GetPreviewDeviceRootCategory() const
```

Возвращает результат EnumeratedDevices.GetRootCategory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает EnumeratedDevices.GetRootCategory()
```

<a id="sym-1066983"></a>

## FPIEPreviewDeviceModule::IsRequestingPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 51 · function

```
bool FPIEPreviewDeviceModule::IsRequestingPreviewDevice()
```

AST · строки 51–55

```
53 Объявляет — FString PreviewDeviceDummy;
54 Возвращает FParse::Value(FCommandLine::Get(), GetPreviewDeviceCommandSwitch(), PreviewDeviceDummy)
```

<a id="sym-1066984"></a>

## FPIEPreviewDeviceModule::SetGameLayerManagerWidget

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 58 · prototype

```
void FPIEPreviewDeviceModule::SetGameLayerManagerWidget(TSharedPtr<class SGameLayerManager> GameLayerManager)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066841)

Комментарий исходника

```
we need the game layer manager to control the DPI scaling behavior and this function can be called should be called when the manager is available
```

<a id="sym-1066985"></a>

## FPIEPreviewDeviceModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 60 · prototype

```
FPIEPreviewDeviceModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FAddToDevicePreviewMenu,const FText & DeviceCategoryName,class FMenuBuilder & MenuBuilder)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FAddToDevicePreviewMenu,const FText & DeviceCategoryName,class FMenuBuilder & MenuBuilder). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1066986"></a>

## FPIEPreviewDeviceModule::SetPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 63 · prototype

```
void FPIEPreviewDeviceModule::SetPreviewDevice(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066825)

<a id="sym-1066987"></a>

## FPIEPreviewDeviceModule::GetPreviewDeviceCommandSwitch

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 66 · function

```
const TCHAR * FPIEPreviewDeviceModule::GetPreviewDeviceCommandSwitch()
```

Возвращает результат TEXT с аргументами "MobileTargetDevice=". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает TEXT("MobileTargetDevice=")
```

<a id="sym-1066988"></a>

## FPIEPreviewDeviceModule::OnViewportCreated

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 72 · prototype

```
void FPIEPreviewDeviceModule::OnViewportCreated()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066836)

Комментарий исходника

```
callback function registered in UGameViewportClient::OnViewportCreated needed to disable mouse capture/lock
```

<a id="sym-1066989"></a>

## FPIEPreviewDeviceModule::OnEngineInitComplete

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 75 · prototype

```
void FPIEPreviewDeviceModule::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066830)

Комментарий исходника

```
callback function registered in FCoreDelegates::OnFEngineLoopInitComplete needed to position and show the window
```

<a id="sym-1066990"></a>

## FPIEPreviewDeviceModule::InitPreviewDevice

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 77 · prototype

```
void FPIEPreviewDeviceModule::InitPreviewDevice()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066829)

<a id="sym-1066991"></a>

## FPIEPreviewDeviceModule::GetDeviceSpecificationContentDir

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 78 · prototype

```
FString FPIEPreviewDeviceModule::GetDeviceSpecificationContentDir()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066838)

<a id="sym-1066992"></a>

## FPIEPreviewDeviceModule::ReadDeviceSpecification

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 79 · prototype

```
bool FPIEPreviewDeviceModule::ReadDeviceSpecification()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066840)

<a id="sym-1066993"></a>

## FPIEPreviewDeviceModule::FindDeviceSpecificationFilePath

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 80 · prototype

```
FString FPIEPreviewDeviceModule::FindDeviceSpecificationFilePath(const FString & SearchDevice)
```

[Разбор связанной реализации](symbols-1067.md#sym-1066839)

<a id="sym-1066994"></a>

## FPIEPreviewDeviceModule::UpdateDisplayResolution

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 82 · prototype

```
void FPIEPreviewDeviceModule::UpdateDisplayResolution()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066833)

<a id="sym-1066995"></a>

## FPIEPreviewDeviceModule::ReadWindowConfig

Source/Editor/PIEPreviewDeviceProfileSelector/Public/PIEPreviewDeviceProfileSelectorModule.h, строка 85 · prototype

```
bool FPIEPreviewDeviceModule::ReadWindowConfig()
```

[Разбор связанной реализации](symbols-1067.md#sym-1066831)

Комментарий исходника

```
this function will attempt to load the last known window position and scaling factor
```

<a id="sym-1066996"></a>

## FPIEPreviewDeviceSpecificationModule::StartupModule

Source/Editor/PIEPreviewDeviceSpecification/Private/PIEPreviewDeviceSpecification.cpp, строка 16 · function

```
void FPIEPreviewDeviceSpecificationModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1066997"></a>

## FPIEPreviewDeviceSpecificationModule::ShutdownModule

Source/Editor/PIEPreviewDeviceSpecification/Private/PIEPreviewDeviceSpecification.cpp, строка 17 · function

```
void FPIEPreviewDeviceSpecificationModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1066998"></a>

## IMPLEMENT_MODULE

Source/Editor/PIEPreviewDeviceSpecification/Private/PIEPreviewDeviceSpecification.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FPIEPreviewDeviceSpecificationModule,PIEPreviewDeviceSpecification)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1066999"></a>

## UPIEPreviewDeviceSpecification::UPIEPreviewDeviceSpecification

Source/Editor/PIEPreviewDeviceSpecification/Private/PIEPreviewDeviceSpecification.cpp, строка 23 · function

```
UPIEPreviewDeviceSpecification::UPIEPreviewDeviceSpecification(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-1067000"></a>

## FPIERHIOverrideState::GENERATED_USTRUCT_BODY

Source/Editor/PIEPreviewDeviceSpecification/Public/PIEPreviewDeviceSpecification.h, строка 61 · prototype

```
FPIERHIOverrideState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

