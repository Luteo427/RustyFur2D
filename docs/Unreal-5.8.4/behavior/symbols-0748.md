# Записи 747001–748000

[По модулям](README.md) · [Предыдущий том](symbols-0747.md) · [Следующий том](symbols-0749.md)

<a id="sym-747001"></a>

## USoundNodeModPlayer::GetTitle

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 58 · prototype

```
FText USoundNodeModPlayer::GetTitle() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746989)

<a id="sym-747002"></a>

## USoundNodeModPlayer::LoadAsset

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 63 · prototype

```
void USoundNodeModPlayer::LoadAsset(bool bAddToRoot=false)
```

[Разбор связанной реализации](symbols-0747.md#sym-746982)

Комментарий исходника

```
~ Begin USoundNodeAssetReferencer Interface
```

<a id="sym-747003"></a>

## USoundNodeModPlayer::ClearAssetReferences

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 64 · prototype

```
void USoundNodeModPlayer::ClearAssetReferences()
```

[Разбор связанной реализации](symbols-0747.md#sym-746983)

<a id="sym-747004"></a>

## USoundModImporterFactory::FactoryCreateBinary

Plugins/Runtime/SoundMod/Source/SoundModImporter/Classes/SoundModImporterFactory.h, строка 17 · prototype

```
UObject * USoundModImporterFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0748.md#sym-747026)

Комментарий исходника

```
UFactory interface
```

<a id="sym-747005"></a>

## FAssetTypeActions_SoundMod::GetSupportedClass

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 10 · function

```
UClass * FAssetTypeActions_SoundMod::GetSupportedClass() const
```

Возвращает результат USoundMod::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает USoundMod::StaticClass()
```

<a id="sym-747006"></a>

## FAssetTypeActions_SoundMod::GetActions

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 15 · function

```
void FAssetTypeActions_SoundMod::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 15–40

```
17 Объявляет — auto Sounds = GetTypedWeakObjectPtrs<USoundMod>(InObjects);
19 Вызывает Section.AddMenuEntry( "Sound_PlaySound", LOCTEXT("Sound_PlaySound", "Play"), LOCTEXT("Sound_PlaySoundTooltip", "Plays the selected sound."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_SoundMod::ExecutePlaySound, Sounds), FCanExecuteAction::CreateSP(this, &FAssetTypeActions_SoundMod::CanExecutePlayCommand, Sounds) ) )
30 Вызывает Section.AddMenuEntry( "Sound_StopSound", LOCTEXT("Sound_StopSound", "Stop"), LOCTEXT("Sound_StopSoundTooltip", "Stops the selected sounds."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_SoundMod::ExecuteStopSound, Sounds), FCanExecuteAction() ) )
```

<a id="sym-747007"></a>

## FAssetTypeActions_SoundMod::CanExecutePlayCommand

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 42 · function

```
bool FAssetTypeActions_SoundMod::CanExecutePlayCommand(TArray<TWeakObjectPtr<USoundMod>> Objects) const
```

AST · строки 42–45

```
44 Возвращает Objects.Num() == 1
```

<a id="sym-747008"></a>

## FAssetTypeActions_SoundMod::AssetsActivatedOverride

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 47 · function

```
bool FAssetTypeActions_SoundMod::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

AST · строки 47–84

```
49 Если (ActivationType == EAssetTypeActivationMethod::Previewed)
51   Объявляет — USoundMod* TargetSound = NULL;
53   Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
55     Записывает в TargetSound значение Cast<USoundMod>(*ObjIt)
56     Если (TargetSound)
59       Выходит из ближайшего цикла или switch — break;
63   Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
64   Если (PreviewComp && PreviewComp->IsPlaying())
67     Если (!TargetSound || PreviewComp->Sound == TargetSound)
69       Вызывает StopSound()
71     Иначе
73       Вызывает PlaySound(TargetSound)
76   Иначе
79     Вызывает PlaySound(TargetSound)
81   Возвращает true
83 Возвращает false
```

<a id="sym-747009"></a>

## FAssetTypeActions_SoundMod::ExecutePlaySound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 86 · function

```
void FAssetTypeActions_SoundMod::ExecutePlaySound(TArray<TWeakObjectPtr<USoundMod>> Objects)
```

AST · строки 86–98

```
88 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
90   Объявляет — USoundMod* Sound = (*ObjIt).Get();
91   Если (Sound)
94     Вызывает PlaySound(Sound)
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-747010"></a>

## FAssetTypeActions_SoundMod::ExecuteStopSound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 100 · function

```
void FAssetTypeActions_SoundMod::ExecuteStopSound(TArray<TWeakObjectPtr<USoundMod>> Objects)
```

Передаёт управление StopSound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает StopSound()
```

<a id="sym-747011"></a>

## FAssetTypeActions_SoundMod::PlaySound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 105 · function

```
void FAssetTypeActions_SoundMod::PlaySound(USoundMod * Sound)
```

AST · строки 105–115

```
107 Если (Sound)
109   Вызывает GEditor->PlayPreviewSound(Sound)
111 Иначе
113   Вызывает StopSound()
```

<a id="sym-747012"></a>

## FAssetTypeActions_SoundMod::StopSound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.cpp, строка 117 · function

```
void FAssetTypeActions_SoundMod::StopSound()
```

Передаёт управление GEditor->ResetPreviewAudioComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает GEditor->ResetPreviewAudioComponent()
```

<a id="sym-747013"></a>

## FAssetTypeActions_SoundMod::GetName

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 13 · function

```
FText FAssetTypeActions_SoundMod::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundMod", "Sound Mod". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundMod", "Sound Mod")
```

<a id="sym-747014"></a>

## FAssetTypeActions_SoundMod::GetTypeColor

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 14 · function

```
FColor FAssetTypeActions_SoundMod::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 175, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает FColor(255, 175, 0)
```

<a id="sym-747015"></a>

## FAssetTypeActions_SoundMod::GetSupportedClass

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 15 · prototype

```
UClass * FAssetTypeActions_SoundMod::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747005)

<a id="sym-747016"></a>

## FAssetTypeActions_SoundMod::GetActions

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 16 · prototype

```
void FAssetTypeActions_SoundMod::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0748.md#sym-747006)

<a id="sym-747017"></a>

## FAssetTypeActions_SoundMod::AssetsActivatedOverride

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 17 · prototype

```
bool FAssetTypeActions_SoundMod::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

[Разбор связанной реализации](symbols-0748.md#sym-747008)

<a id="sym-747018"></a>

## FAssetTypeActions_SoundMod::GetCategories

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 18 · function

```
uint32 FAssetTypeActions_SoundMod::GetCategories()
```

AST · строки 18–18

```
18 Возвращает EAssetTypeCategories::Sounds
```

<a id="sym-747019"></a>

## FAssetTypeActions_SoundMod::CanFilter

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 19 · function

```
bool FAssetTypeActions_SoundMod::CanFilter()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-747020"></a>

## FAssetTypeActions_SoundMod::ExecutePlaySound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 23 · prototype

```
void FAssetTypeActions_SoundMod::ExecutePlaySound(TArray<TWeakObjectPtr<USoundMod>> Objects)
```

[Разбор связанной реализации](symbols-0748.md#sym-747009)

Комментарий исходника

```
Handler for when PlaySound is selected
```

<a id="sym-747021"></a>

## FAssetTypeActions_SoundMod::ExecuteStopSound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 26 · prototype

```
void FAssetTypeActions_SoundMod::ExecuteStopSound(TArray<TWeakObjectPtr<USoundMod>> Objects)
```

[Разбор связанной реализации](symbols-0748.md#sym-747010)

Комментарий исходника

```
Handler for when StopSound is selected
```

<a id="sym-747022"></a>

## FAssetTypeActions_SoundMod::CanExecutePlayCommand

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 29 · prototype

```
bool FAssetTypeActions_SoundMod::CanExecutePlayCommand(TArray<TWeakObjectPtr<USoundMod>> Objects) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747007)

Комментарий исходника

```
Returns true if only one sound is selected to play
```

<a id="sym-747023"></a>

## FAssetTypeActions_SoundMod::PlaySound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 32 · prototype

```
void FAssetTypeActions_SoundMod::PlaySound(USoundMod * Sound)
```

[Разбор связанной реализации](symbols-0748.md#sym-747011)

Комментарий исходника

```
Plays the specified sound wave
```

<a id="sym-747024"></a>

## FAssetTypeActions_SoundMod::StopSound

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/AssetTypeActions_SoundMod.h, строка 35 · prototype

```
void FAssetTypeActions_SoundMod::StopSound()
```

[Разбор связанной реализации](symbols-0748.md#sym-747012)

Комментарий исходника

```
Stops any currently playing sounds
```

<a id="sym-747025"></a>

## USoundModImporterFactory::USoundModImporterFactory

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterFactory.cpp, строка 16 · function

```
USoundModImporterFactory::USoundModImporterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–28

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bCreateNew значение false
20 Записывает в SupportedClass значение USoundMod::StaticClass()
22 Записывает в bEditorImport значение true
24 Вызывает Formats.Add(TEXT("mod;Protracker file"))
25 Вызывает Formats.Add(TEXT("s3m;Scream Tracker 3 file"))
26 Вызывает Formats.Add(TEXT("xm;Fast Tracker II file"))
27 Вызывает Formats.Add(TEXT("it;Impulse Tracker file"))
```

<a id="sym-747026"></a>

## USoundModImporterFactory::FactoryCreateBinary

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterFactory.cpp, строка 30 · function

```
UObject * USoundModImporterFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * FileType,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 30–128

```
44 Объявляет — USoundMod* ExistingSound = FindObject<USoundMod>(InParent, *Name.ToString());
47 Объявляет — TArray<UAudioComponent*> ComponentsToRestart;
48 Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
49 Если (AudioDeviceManager && ExistingSound)
55 Объявляет — bool bUseExistingSettings = bSoundModFactorySuppressImportOverwriteDialog;
57 Если (ExistingSound && !bUseExistingSettings && !GIsAutomationTesting)
59   Вызывает DisplayOverwriteOptionsDialog(FText::Format( NSLOCTEXT("SoundModImporterFactory", "ImportOverwriteWarning", "You are about to import '{0}' over an existing sound."), FText::FromName(Name)))
63   Выбор ветви — switch (OverwriteYesOrNoToAllState)
65     Ветка EAppReturnType::Yes
66     Ветка EAppReturnType::YesAll
69       Записывает в bUseExistingSettings значение false
70       Выходит из ближайшего цикла или switch — break;
72     Ветка EAppReturnType::No
73     Ветка EAppReturnType::NoAll
76       Записывает в bUseExistingSettings значение true
77       Выходит из ближайшего цикла или switch — break;
79     Ветка default
81       Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, NULL)
82       Возвращает NULL
88 Записывает в bSoundModFactorySuppressImportOverwriteDialog значение false
90 Объявляет — TArray<uint8> RawModData;
91 Вызывает RawModData.Empty(BufferEnd - Buffer)
92 Вызывает RawModData.AddUninitialized(BufferEnd - Buffer)
93 Вызывает FMemory::Memcpy(RawModData.GetData(), Buffer, RawModData.Num())
96 Объявляет — xmp_context xmpContext = xmp_create_context();
97 Если (xmp_load_module_from_memory(xmpContext, RawModData.GetData(), RawModData.Num()) != 0)
99   Возвращает NULL
101 Объявляет — xmp_module_info xmpModuleInfo;
102 Вызывает xmp_get_module_info(xmpContext, &xmpModuleInfo)
106 Объявляет — USoundMod* Sound = (bUseExistingSettings && ExistingSound) ? ExistingSound : NewObject<USoundMod>(InParent, Name, Flags);
108 Записывает в Sound->Duration значение xmpModuleInfo.seq_data->duration / 1000.f
110 Вызывает xmp_release_module(xmpContext)
111 Вызывает xmp_free_context(xmpContext)
113 Вызывает Sound->RawData.Lock(LOCK_READ_WRITE)
114 Объявляет — void* LockedData = Sound->RawData.Realloc(BufferEnd - Buffer);
115 Вызывает FMemory::Memcpy(LockedData, Buffer, BufferEnd - Buffer)
116 Вызывает Sound->RawData.Unlock()
118 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Sound)
120 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentsToRestart.Num(); ++ComponentIndex)
122   Вызывает ComponentsToRestart[ComponentIndex]->Play()
125 Вызывает Audio::Analytics::RecordEvent_Usage("SoundModule.BinaryCreated")
127 Возвращает Sound
```

<a id="sym-747027"></a>

## FSoundModImporterModule::StartupModule

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterModule.cpp, строка 16 · function

```
void FSoundModImporterModule::StartupModule()
```

AST · строки 16–21

```
19 Записывает в SoundModAssetTypeActions значение MakeShareable(new FAssetTypeActions_SoundMod)
20 Вызывает FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get().RegisterAssetTypeActions(SoundModAssetTypeActions.ToSharedRef())
```

<a id="sym-747028"></a>

## FSoundModImporterModule::ShutdownModule

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterModule.cpp, строка 23 · function

```
void FSoundModImporterModule::ShutdownModule()
```

AST · строки 23–37

```
25 Если (!UObjectInitialized())
27   Завершает вызов без значения
31 Вызывает check(SoundModAssetTypeActions.IsValid())
32 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
34   Вызывает FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get().UnregisterAssetTypeActions(SoundModAssetTypeActions.ToSharedRef())
36 Вызывает SoundModAssetTypeActions.Reset()
```

<a id="sym-747029"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterModule.cpp, строка 42 · prototype

```
IMPLEMENT_MODULE(FSoundModImporterModule,SoundModImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-747030"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterModule.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogSoundModImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-747031"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SoundMod/Source/SoundModImporter/Private/SoundModImporterPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSoundModImporter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-747032"></a>

## USoundSimple::CacheValues

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 9 · function

```
void USoundSimple::CacheValues()
```

AST · строки 9–32

```
11 Записывает в MaxDistance значение 0.0f
12 Записывает в Duration значение 0.0f
14 Цикл — for (int32 i = 0; i < Variations.Num(); ++i)
16   Объявляет — USoundWave* SoundWaveVariation = Variations[i].SoundWave;
17   Если (SoundWaveVariation)
19     Объявляет — float SoundWaveMaxAudibleDistance = SoundWaveVariation->GetMaxDistance();
20     Если (SoundWaveMaxAudibleDistance > MaxDistance)
22       Записывает в MaxDistance значение SoundWaveMaxAudibleDistance
25     Объявляет — float SoundWaveMaxDuration = SoundWaveVariation->GetDuration();
26     Если (SoundWaveMaxDuration > Duration)
28       Записывает в Duration значение SoundWaveMaxDuration
```

<a id="sym-747033"></a>

## USoundSimple::PostLoad

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 34 · function

```
void USoundSimple::PostLoad()
```

AST · строки 34–39

```
36 Вызывает Super::PostLoad()
38 Вызывает CacheValues()
```

<a id="sym-747034"></a>

## USoundSimple::Serialize

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 41 · function

```
void USoundSimple::Serialize(FArchive & Ar)
```

AST · строки 41–50

```
44 Если (Ar.IsSaving() || Ar.IsCooking())
46   Вызывает CacheValues()
49 Вызывает Super::Serialize(Ar)
```

<a id="sym-747035"></a>

## USoundSimple::IsPlayable

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 52 · function

```
bool USoundSimple::IsPlayable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-747036"></a>

## USoundSimple::Parse

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 57 · function

```
void USoundSimple::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 57–72

```
59 Объявляет — FWaveInstance* WaveInstance = ActiveSound.FindWaveInstance(NodeWaveInstanceHash);
60 Если (!WaveInstance)
62   Вызывает ChooseSoundWave()
65 Если (!SoundWave)
67   Завершает вызов без значения
71 Вызывает SoundWave->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-747037"></a>

## USoundSimple::ChooseSoundWave

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 74 · function

```
void USoundSimple::ChooseSoundWave()
```

AST · строки 74–124

```
76 Если (!Variations.Num())
78   Завершает вызов без значения
81 Объявляет — float ProbabilitySum = 0.0f;
82 Цикл — for (int32 i = 0; i < Variations.Num(); ++i)
84   Если (Variations[i].SoundWave)
86     Обновляет ProbabilitySum операцией += с Variations[i].ProbabilityWeight
90 Объявляет — float Choice = FMath::FRandRange(0.0f, ProbabilitySum);
93 Записывает в ProbabilitySum значение 0.0f
94 Объявляет — int32 ChosenIndex = 0;
95 Цикл — for (int32 i = 0; i < Variations.Num(); ++i)
97   Если (Variations[i].SoundWave)
99     Объявляет — float NextSum = ProbabilitySum + Variations[i].ProbabilityWeight;
101     Если (Choice >= ProbabilitySum && Choice < NextSum)
103       Записывает в ChosenIndex значение i
104       Выходит из ближайшего цикла или switch — break;
107     Записывает в ProbabilitySum значение NextSum
111 Вызывает check(ChosenIndex < Variations.Num())
112 Объявляет — FSoundVariation& SoundVariation = Variations[ChosenIndex];
114 Вызывает check(SoundVariation.SoundWave)
117 Объявляет — float Volume = FMath::FRandRange(SoundVariation.VolumeRange[0], SoundVariation.VolumeRange[1]);
118 Объявляет — float Pitch = FMath::FRandRange(SoundVariation.PitchRange[0], SoundVariation.PitchRange[1]);
121 Записывает в SoundWave значение SoundVariation.SoundWave
122 Записывает в SoundWave->Volume значение Volume
123 Записывает в SoundWave->Pitch значение Pitch
```

<a id="sym-747038"></a>

## USoundSimple::GetMaxDistance

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 126 · function

```
float USoundSimple::GetMaxDistance() const
```

AST · строки 126–129

```
128 Возвращает MaxDistance
```

<a id="sym-747039"></a>

## USoundSimple::GetDuration

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundSimple.cpp, строка 131 · function

```
float USoundSimple::GetDuration() const
```

AST · строки 131–134

```
133 Возвращает Duration
```

<a id="sym-747040"></a>

## USoundUtilitiesBPFunctionLibrary::GetBeatTempo

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 11 · function

```
float USoundUtilitiesBPFunctionLibrary::GetBeatTempo(float BeatsPerMinute,int32 BeatMultiplier,int32 DivisionsOfWholeNote)
```

AST · строки 11–15

```
13 Объявляет — const float QuarterNoteTime = 60.0f / FMath::Max(1.0f, BeatsPerMinute);
14 Возвращает 4.0f * (float)BeatMultiplier * QuarterNoteTime / FMath::Max(1, DivisionsOfWholeNote)
```

<a id="sym-747041"></a>

## USoundUtilitiesBPFunctionLibrary::GetFrequencyFromMIDIPitch

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 17 · function

```
float USoundUtilitiesBPFunctionLibrary::GetFrequencyFromMIDIPitch(const int32 MidiNote)
```

AST · строки 17–20

```
19 Возвращает Audio::GetFrequencyFromMidi(FMath::Clamp(MidiNote, MIDI_MIN, MIDI_MAX))
```

<a id="sym-747042"></a>

## USoundUtilitiesBPFunctionLibrary::GetMIDIPitchFromFrequency

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 22 · function

```
int32 USoundUtilitiesBPFunctionLibrary::GetMIDIPitchFromFrequency(const float Frequency)
```

AST · строки 22–25

```
24 Возвращает FMath::Clamp((int32)Audio::GetMidiFromFrequency(Frequency), MIDI_MIN, MIDI_MAX)
```

<a id="sym-747043"></a>

## USoundUtilitiesBPFunctionLibrary::GetPitchScaleFromMIDIPitch

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 27 · function

```
float USoundUtilitiesBPFunctionLibrary::GetPitchScaleFromMIDIPitch(const int32 BaseMidiNote,const int32 TargetMidiNote)
```

AST · строки 27–30

```
29 Возвращает Audio::GetPitchScaleFromMIDINote(FMath::Clamp(BaseMidiNote, MIDI_MIN, MIDI_MAX), FMath::Clamp(TargetMidiNote, MIDI_MIN, MIDI_MAX))
```

<a id="sym-747044"></a>

## USoundUtilitiesBPFunctionLibrary::GetGainFromMidiVelocity

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 32 · function

```
float USoundUtilitiesBPFunctionLibrary::GetGainFromMidiVelocity(int InVelocity)
```

AST · строки 32–35

```
34 Возвращает Audio::GetGainFromVelocity(FMath::Clamp(InVelocity, MIDI_MIN, MIDI_MAX))
```

<a id="sym-747045"></a>

## USoundUtilitiesBPFunctionLibrary::ConvertLinearToDecibels

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 37 · function

```
float USoundUtilitiesBPFunctionLibrary::ConvertLinearToDecibels(const float InLinear,const float InFloor)
```

AST · строки 37–40

```
39 Возвращает Audio::ConvertToDecibels(InLinear, FMath::Max(SMALL_NUMBER, InFloor))
```

<a id="sym-747046"></a>

## USoundUtilitiesBPFunctionLibrary::ConvertDecibelsToLinear

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 42 · function

```
float USoundUtilitiesBPFunctionLibrary::ConvertDecibelsToLinear(const float InDecibels)
```

Возвращает результат Audio::ConvertToLinear с аргументами InDecibels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Audio::ConvertToLinear(InDecibels)
```

<a id="sym-747047"></a>

## USoundUtilitiesBPFunctionLibrary::GetLogFrequencyClamped

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 47 · function

```
float USoundUtilitiesBPFunctionLibrary::GetLogFrequencyClamped(const float InValue,const FVector2D & InDomain,const FVector2D & InRange)
```

AST · строки 47–52

```
49 Объявляет — FVector2D ClampedRange = InRange.ClampAxes(SMALL_NUMBER, BIG_NUMBER);
51 Возвращает Audio::GetLogFrequencyClamped(InValue, InDomain, ClampedRange)
```

<a id="sym-747048"></a>

## USoundUtilitiesBPFunctionLibrary::GetLinearFrequencyClamped

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 54 · function

```
float USoundUtilitiesBPFunctionLibrary::GetLinearFrequencyClamped(const float InValue,const FVector2D & InDomain,const FVector2D & InRange)
```

AST · строки 54–59

```
56 Объявляет — FVector2D ClampedRange = InRange.ClampAxes(SMALL_NUMBER, BIG_NUMBER);
58 Возвращает Audio::GetLinearFrequencyClamped(InValue, InDomain, InRange)
```

<a id="sym-747049"></a>

## USoundUtilitiesBPFunctionLibrary::GetFrequencyMultiplierFromSemitones

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 61 · function

```
float USoundUtilitiesBPFunctionLibrary::GetFrequencyMultiplierFromSemitones(const float InPitchSemitones)
```

Возвращает результат Audio::GetFrequencyMultiplier с аргументами InPitchSemitones. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Audio::GetFrequencyMultiplier(InPitchSemitones)
```

<a id="sym-747050"></a>

## USoundUtilitiesBPFunctionLibrary::GetBandwidthFromQ

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 66 · function

```
float USoundUtilitiesBPFunctionLibrary::GetBandwidthFromQ(const float InQ)
```

Возвращает результат Audio::GetBandwidthFromQ с аргументами InQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Audio::GetBandwidthFromQ(InQ)
```

<a id="sym-747051"></a>

## USoundUtilitiesBPFunctionLibrary::GetQFromBandwidth

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilities.cpp, строка 71 · function

```
float USoundUtilitiesBPFunctionLibrary::GetQFromBandwidth(const float InBandwidth)
```

Возвращает результат Audio::GetQFromBandwidth с аргументами InBandwidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Audio::GetQFromBandwidth(InBandwidth)
```

<a id="sym-747052"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilitiesModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSoundUtilities)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-747053"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilitiesModule.cpp, строка 8 · function

```
IMPLEMENT_MODULE(FSoundUtilitiesModule,SoundUtilities)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-747054"></a>

## FSoundUtilitiesModule::ShutdownModule

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Private/SoundUtilitiesModule.cpp, строка 14 · function

```
void FSoundUtilitiesModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-747055"></a>

## FSoundVariation::GENERATED_USTRUCT_BODY

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 16 · prototype

```
FSoundVariation::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-747056"></a>

## FSoundVariation::FSoundVariation

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 34 · function

```
FSoundVariation::FSoundVariation()
```

AST · строки 34–40

```
35 Инициализирует — : SoundWave(nullptr) , ProbabilityWeight(1.0f) , VolumeRange(1.0f, 1.0f) , PitchRange(1.0f, 1.0f)
39 Пустое тело функции.
```

<a id="sym-747057"></a>

## USoundSimple::PostLoad

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 56 · prototype

```
UE_API void USoundSimple::PostLoad()
```

[Разбор связанной реализации](symbols-0748.md#sym-747033)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-747058"></a>

## USoundSimple::Serialize

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 57 · prototype

```
UE_API void USoundSimple::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0748.md#sym-747034)

<a id="sym-747059"></a>

## USoundSimple::IsPlayable

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 61 · prototype

```
UE_API bool USoundSimple::IsPlayable() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747035)

Комментарий исходника

```
~ Begin USoundBase Interface.
```

<a id="sym-747060"></a>

## USoundSimple::Parse

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 62 · prototype

```
UE_API void USoundSimple::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-0748.md#sym-747036)

<a id="sym-747061"></a>

## USoundSimple::GetMaxDistance

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 63 · prototype

```
UE_API float USoundSimple::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747038)

<a id="sym-747062"></a>

## USoundSimple::GetDuration

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 64 · prototype

```
UE_API float USoundSimple::GetDuration() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747039)

<a id="sym-747063"></a>

## USoundSimple::ChooseSoundWave

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 68 · prototype

```
UE_API void USoundSimple::ChooseSoundWave()
```

[Разбор связанной реализации](symbols-0748.md#sym-747037)

<a id="sym-747064"></a>

## USoundSimple::CacheValues

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundSimple.h, строка 69 · prototype

```
UE_API void USoundSimple::CacheValues()
```

[Разбор связанной реализации](symbols-0748.md#sym-747032)

<a id="sym-747065"></a>

## USoundUtilitiesBPFunctionLibrary::GetBeatTempo

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 18 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetBeatTempo(float BeatsPerMinute=120.0f,int32 BeatMultiplier=1,int32 DivisionsOfWholeNote=4)
```

[Разбор связанной реализации](symbols-0748.md#sym-747040)

Комментарий исходника

```
Calculates a beat time in seconds from the given BPM, beat multiplier and divisions of a whole note.
```

<a id="sym-747066"></a>

## USoundUtilitiesBPFunctionLibrary::GetFrequencyFromMIDIPitch

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 26 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetFrequencyFromMIDIPitch(const int32 MidiNote)
```

[Разбор связанной реализации](symbols-0748.md#sym-747041)

Комментарий исходника

```
Calculates Frequency values based on MIDI Pitch input
@param MidiNote	The MIDI note to calculate the frequency of
@return			The frequency in Hz that corresponds to the MIDI input
```

<a id="sym-747067"></a>

## USoundUtilitiesBPFunctionLibrary::GetMIDIPitchFromFrequency

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 34 · prototype

```
int32 USoundUtilitiesBPFunctionLibrary::GetMIDIPitchFromFrequency(const float Frequency)
```

[Разбор связанной реализации](symbols-0748.md#sym-747042)

Комментарий исходника

```
Calculates MIDI Pitch values based on frequency input
@param Frequency		The frequency in Hz to convert into MIDI
@return				The MIDI note closest to the inputted frequency
```

<a id="sym-747068"></a>

## USoundUtilitiesBPFunctionLibrary::GetPitchScaleFromMIDIPitch

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 44 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetPitchScaleFromMIDIPitch(const int32 BaseMidiNote,const int32 TargetMidiNote)
```

[Разбор связанной реализации](symbols-0748.md#sym-747043)

Комментарий исходника

```
Calculates Pitch Scalar based on starting frequency and desired MIDI Pitch output 
@param BaseMidiNote		The MIDI note corresponding to the starting frequency
@param TargetMidiNote	The MIDI note corresponding to the desired final frequency
@return					The amount to scale the pitch of the base note by, in order
						for its pitch to match the target MIDI note
```

<a id="sym-747069"></a>

## USoundUtilitiesBPFunctionLibrary::GetGainFromMidiVelocity

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 52 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetGainFromMidiVelocity(int InVelocity)
```

[Разбор связанной реализации](symbols-0748.md#sym-747044)

Комментарий исходника

```
Given a velocity value [0,127], return the linear gain 
@param InVelocity	The MIDI velocity value to calculate the gain of
@return				The gain corresponding to the MIDI value
```

<a id="sym-747070"></a>

## USoundUtilitiesBPFunctionLibrary::ConvertLinearToDecibels

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 61 · prototype

```
float USoundUtilitiesBPFunctionLibrary::ConvertLinearToDecibels(const float InLinear,const float InFloor)
```

[Разбор связанной реализации](symbols-0748.md#sym-747045)

Комментарий исходника

```
Converts linear scale volume to decibels 
@param InLinear					The linear scalar value to convert to decibels
@param InFloor					The floor value to check against
@return							The decibel value of the inputted linear scale
```

<a id="sym-747071"></a>

## USoundUtilitiesBPFunctionLibrary::ConvertDecibelsToLinear

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 69 · prototype

```
float USoundUtilitiesBPFunctionLibrary::ConvertDecibelsToLinear(const float InDecibels)
```

[Разбор связанной реализации](symbols-0748.md#sym-747046)

Комментарий исходника

```
Converts decibel to linear scale 
@param InDecibels	The decibels to convert to a linear gain scalar
@return				The resulting linear gain
```

<a id="sym-747072"></a>

## USoundUtilitiesBPFunctionLibrary::GetLogFrequencyClamped

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 79 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetLogFrequencyClamped(const float InValue,const FVector2D & InDomain,const FVector2D & InRange)
```

[Разбор связанной реализации](symbols-0748.md#sym-747047)

Комментарий исходника

```
Returns the log frequency of the input value. Maps linear domain and range values to log output (good for linear slider controlling frequency) 
@param InValue					The linear value to convert to logarithmic frequency
@param InDomain					The domain to use when converting between linear and logarithmic scales
@param InRange					The range to use when converting between linear and logarithmic scales
@return							The log frequency of the given input
```

<a id="sym-747073"></a>

## USoundUtilitiesBPFunctionLibrary::GetLinearFrequencyClamped

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 90 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetLinearFrequencyClamped(const float InValue,const FVector2D & InDomain,const FVector2D & InRange)
```

[Разбор связанной реализации](symbols-0748.md#sym-747048)

Комментарий исходника

```
Returns the linear frequency of the input value. Maps log domain and range values to linear output (good for linear 
slider representation/visualization of log frequency). Reverse of GetLogFrequencyClamped. 
@param InValue					The logarithmic value to convert to linear frequency
@param InDomain					The domain to use when converting between linear and logarithmic scales
@param InRange					The range to use when converting between linear and logarithmic scales
@return							The linear frequency of the given logarithmic input
```

<a id="sym-747074"></a>

## USoundUtilitiesBPFunctionLibrary::GetFrequencyMultiplierFromSemitones

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 98 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetFrequencyMultiplierFromSemitones(const float InPitchSemitones)
```

[Разбор связанной реализации](symbols-0748.md#sym-747049)

Комментарий исходника

```
Returns the frequency multiplier to scale a base frequency given the input semitones 
@param InPitchSemitones	The amount of semitones to alter a frequency by
@return					The frequency multiplier that corresponds to the given change in semitones
```

<a id="sym-747075"></a>

## USoundUtilitiesBPFunctionLibrary::GetBandwidthFromQ

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 106 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetBandwidthFromQ(const float InQ)
```

[Разбор связанной реализации](symbols-0748.md#sym-747050)

Комментарий исходника

```
Helper function to get bandwidth from Q 
@param InQ	The Q value to convert to bandwidth
@return		The bandwidth value that corresponds to the given Q value
```

<a id="sym-747076"></a>

## USoundUtilitiesBPFunctionLibrary::GetQFromBandwidth

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilities.h, строка 114 · prototype

```
float USoundUtilitiesBPFunctionLibrary::GetQFromBandwidth(const float InBandwidth)
```

[Разбор связанной реализации](symbols-0748.md#sym-747051)

Комментарий исходника

```
Helper function to get Q from bandwidth
@param InBandwidth	The bandwidth value to convert to Q
@return				The Q value that corresponds to the given bandwidth value
```

<a id="sym-747077"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilitiesModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSoundUtilities,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-747078"></a>

## FSoundUtilitiesModule::StartupModule

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilitiesModule.h, строка 15 · prototype

```
void FSoundUtilitiesModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-747079"></a>

## FSoundUtilitiesModule::ShutdownModule

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/Public/SoundUtilitiesModule.h, строка 16 · prototype

```
void FSoundUtilitiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747054)

<a id="sym-747080"></a>

## FAssetTypeActions_SoundSimple::GetSupportedClass

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/AssetTypeActions_SoundSimple.cpp, строка 6 · function

```
UClass * FAssetTypeActions_SoundSimple::GetSupportedClass() const
```

Возвращает результат USoundSimple::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает USoundSimple::StaticClass()
```

<a id="sym-747081"></a>

## FAssetTypeActions_SoundSimple::GetName

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/AssetTypeActions_SoundSimple.h, строка 11 · function

```
FText FAssetTypeActions_SoundSimple::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundSimple", "Simple Sound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–11

```
11 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundSimple", "Simple Sound")
```

<a id="sym-747082"></a>

## FAssetTypeActions_SoundSimple::GetTypeColor

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/AssetTypeActions_SoundSimple.h, строка 12 · function

```
FColor FAssetTypeActions_SoundSimple::GetTypeColor() const
```

Возвращает результат FColor с аргументами 212, 97, 85. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает FColor(212, 97, 85)
```

<a id="sym-747083"></a>

## FAssetTypeActions_SoundSimple::GetSupportedClass

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/AssetTypeActions_SoundSimple.h, строка 13 · prototype

```
UClass * FAssetTypeActions_SoundSimple::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747080)

<a id="sym-747084"></a>

## FAssetTypeActions_SoundSimple::CanFilter

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/AssetTypeActions_SoundSimple.h, строка 14 · function

```
bool FAssetTypeActions_SoundSimple::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-747085"></a>

## USoundSimpleFactory::USoundSimpleFactory

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundSimpleFactory.cpp, строка 10 · function

```
USoundSimpleFactory::USoundSimpleFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SupportedClass значение USoundSimple::StaticClass()
15 Записывает в bCreateNew значение false
16 Записывает в bEditorImport значение false
17 Записывает в bEditAfterNew значение true
```

<a id="sym-747086"></a>

## USoundSimpleFactory::FactoryCreateNew

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundSimpleFactory.cpp, строка 20 · function

```
UObject * USoundSimpleFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–46

```
22 Объявляет — USoundSimple* SoundSimple = NewObject<USoundSimple>(InParent, Name, Flags);
24 Объявляет — float Duration = 0.0f;
27 Цикл — for (int32 i = 0; i < SoundWaves.Num(); ++i)
29   Объявляет — FSoundVariation NewVariation;
30   Записывает в NewVariation.SoundWave значение SoundWaves[i]
32   Если (SoundWaves[i]->Duration > Duration)
34     Записывает в Duration значение SoundWaves[i]->Duration
37   Вызывает SoundSimple->Variations.Add(NewVariation)
41 Записывает в SoundSimple->Duration значение Duration
43 Вызывает Audio::Analytics::RecordEvent_Usage("SoundUtilities.SimpleSoundCreated")
45 Возвращает SoundSimple
```

<a id="sym-747087"></a>

## USoundSimpleFactory::FactoryCreateNew

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundSimpleFactory.h, строка 16 · prototype

```
UObject * USoundSimpleFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0748.md#sym-747086)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-747088"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundUtilitiesEditorModule.cpp, строка 8 · function

```
IMPLEMENT_MODULE(FSoundUtilitiesEditorModule,SoundUtilitiesEditor)
```

Границы Ctags · строки 8–19

```
12 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
13 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
16 Вызывает AssetTools.RegisterAssetTypeActions(MakeShareable(new FAssetTypeActions_SoundSimple))
18 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FSoundUtilitiesEditorModule::RegisterMenus))
```

<a id="sym-747089"></a>

## FSoundUtilitiesEditorModule::ShutdownModule

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundUtilitiesEditorModule.cpp, строка 21 · function

```
void FSoundUtilitiesEditorModule::ShutdownModule()
```

AST · строки 21–26

```
23 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
24 Вызывает UToolMenus::UnRegisterStartupCallback(this)
25 Вызывает UToolMenus::UnregisterOwner("SoundUtilities")
```

<a id="sym-747090"></a>

## FSoundUtilitiesEditorModule::RegisterMenus

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundUtilitiesEditorModule.cpp, строка 28 · function

```
void FSoundUtilitiesEditorModule::RegisterMenus()
```

AST · строки 28–32

```
30 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
31 Вызывает FSoundWaveAssetActionExtender::RegisterMenus()
```

<a id="sym-747091"></a>

## FSoundWaveAssetActionExtender::RegisterMenus

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundWaveAssetActionExtender.cpp, строка 27 · function

```
void FSoundWaveAssetActionExtender::RegisterMenus()
```

AST · строки 27–68

```
29 Если (!UToolMenus::IsToolMenuUIEnabled())
31   Завершает вызов без значения
34 Объявляет — FToolMenuOwnerScoped MenuOwner("SoundUtilities");
36 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
37 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
38 Вызывает check(Section)
40 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { if (Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ return AssetData.IsInstanceOf<USoundWaveProcedural>(); })) { return; } FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound); const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSimpleSound", "Create Simple Sound"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateSimpleSoundTooltip", "Creates a simple sound asset using the selected sound waves."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundSimple"); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext&) { if (const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>()) { if (AudioSettings->bEnableLegacyAssetTypes) { return true; } } return FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift); }); InSection.AddMenuEntry("SoundWave_CreateSimpleSound", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-747092"></a>

## FSoundWaveAssetActionExtender::RegisterMenus::__anon6c65832c0102

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundWaveAssetActionExtender.cpp, строка 41 · function

```
FSoundWaveAssetActionExtender::RegisterMenus::__anon6c65832c0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 41–67

```
40 Захват лямбды — []
42 Если (UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
44   Если (Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ return AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
46     Завершает вызов без значения
49   Объявляет — FToolUIAction UIAction;
50   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound)
51   Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSimpleSound", "Create Simple Sound");
52   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateSimpleSoundTooltip", "Creates a simple sound asset using the selected sound waves.");
53   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundSimple");
54   Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext&) { if (const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>()) { if (AudioSettings->bEnableLegacyAssetTypes) { return true; } } return FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift); })
65   Вызывает InSection.AddMenuEntry("SoundWave_CreateSimpleSound", Label, ToolTip, Icon, UIAction)
```

<a id="sym-747093"></a>

## FSoundWaveAssetActionExtender::RegisterMenus::__anon6c65832c0102::__anon6c65832c0202

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundWaveAssetActionExtender.cpp, строка 44 · function

```
FSoundWaveAssetActionExtender::RegisterMenus::__anon6c65832c0102::__anon6c65832c0202(const FAssetData& AssetData)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-747094"></a>

## FSoundWaveAssetActionExtender::RegisterMenus::__anon6c65832c0102::__anon6c65832c0302

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundWaveAssetActionExtender.cpp, строка 55 · function

```
FSoundWaveAssetActionExtender::RegisterMenus::__anon6c65832c0102::__anon6c65832c0302(const FToolMenuContext&)
```

Лямбда AST · строки 55–64

```
54 Захват лямбды — []
56 Если (const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>())
58   Если (AudioSettings->bEnableLegacyAssetTypes)
60     Возвращает true
63 Возвращает FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift)
```

<a id="sym-747095"></a>

## FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundWaveAssetActionExtender.cpp, строка 70 · function

```
void FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound(const FToolMenuContext & MenuContext)
```

AST · строки 70–95

```
72 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
74   Объявляет — const FString DefaultSuffix = TEXT("_SimpleSound");
76   Объявляет — TArray<USoundWave*> SoundWaves = Context->LoadSelectedObjectsIf<USoundWave>([](const FAssetData& AssetData) { return !AssetData.IsInstanceOf<USoundWaveProcedural>(); });
78   Если (!SoundWaves.IsEmpty())
81     Объявляет — FString Name;
82     Объявляет — FString PackagePath;
84     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
85     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(SoundWaves[0]->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
88     Объявляет — USoundSimpleFactory* Factory = NewObject<USoundSimpleFactory>();
89     Записывает в Factory->SoundWaves значение SoundWaves
91     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
92     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), USoundSimple::StaticClass(), Factory)
```

<a id="sym-747096"></a>

## FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound::__anon6c65832c0402

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Private/SoundWaveAssetActionExtender.cpp, строка 76 · function

```
FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound::__anon6c65832c0402(const FAssetData& AssetData)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает !AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-747097"></a>

## FSoundUtilitiesEditorModule::StartupModule

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Public/SoundUtilitiesEditorModule.h, строка 13 · prototype

```
void FSoundUtilitiesEditorModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-747098"></a>

## FSoundUtilitiesEditorModule::ShutdownModule

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Public/SoundUtilitiesEditorModule.h, строка 14 · prototype

```
void FSoundUtilitiesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747089)

<a id="sym-747099"></a>

## FSoundUtilitiesEditorModule::RegisterMenus

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Public/SoundUtilitiesEditorModule.h, строка 17 · prototype

```
void FSoundUtilitiesEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0748.md#sym-747090)

<a id="sym-747100"></a>

## FSoundWaveAssetActionExtender::RegisterMenus

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Public/SoundWaveAssetActionExtender.h, строка 8 · prototype

```
void FSoundWaveAssetActionExtender::RegisterMenus()
```

[Разбор связанной реализации](symbols-0748.md#sym-747091)

<a id="sym-747101"></a>

## FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/Public/SoundWaveAssetActionExtender.h, строка 9 · prototype

```
void FSoundWaveAssetActionExtender::ExecuteCreateSimpleSound(const struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0748.md#sym-747095)

<a id="sym-747102"></a>

## USoundscapeBPFunctionLibrary::SpawnSoundscapeColor

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScape.cpp, строка 7 · function

```
bool USoundscapeBPFunctionLibrary::SpawnSoundscapeColor(UObject * WorldContextObject,class USoundscapeColor * SoundscapeColorIn,UActiveSoundscapeColor * & ActiveSoundscapeColor)
```

AST · строки 7–27

```
10 Если (SoundscapeColorIn && WorldContextObject)
13   Записывает в ActiveSoundscapeColor значение NewObject<UActiveSoundscapeColor>(WorldContextObject)
16   Вызывает ActiveSoundscapeColor->SetParameterValues(SoundscapeColorIn)
18   Ветка препроцессора — #if WITH_EDITOR
20     Вызывает ActiveSoundscapeColor->BindToParameterChangeDelegate(SoundscapeColorIn)
23   Возвращает true
26 Возвращает false
```

<a id="sym-747103"></a>

## USoundscapeBPFunctionLibrary::SpawnSoundscapePalette

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScape.cpp, строка 29 · function

```
bool USoundscapeBPFunctionLibrary::SpawnSoundscapePalette(UObject * WorldContextObject,class USoundscapePalette * SoundscapePaletteIn,UActiveSoundscapePalette * & ActiveSoundscapePaletteOut)
```

AST · строки 29–44

```
32 Если (SoundscapePaletteIn && WorldContextObject)
35   Записывает в ActiveSoundscapePaletteOut значение NewObject<UActiveSoundscapePalette>(WorldContextObject)
38   Вызывает ActiveSoundscapePaletteOut->InitializeSettings(WorldContextObject, SoundscapePaletteIn)
40   Возвращает true
43 Возвращает false
```

<a id="sym-747104"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapeModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSoundscape)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-747105"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapeModule.cpp, строка 8 · function

```
IMPLEMENT_MODULE(FSoundscapeModule,Soundscape)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-747106"></a>

## FSoundscapeModule::ShutdownModule

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapeModule.cpp, строка 14 · function

```
void FSoundscapeModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-747107"></a>

## USoundscapePalette::USoundscapePalette

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapePalette.cpp, строка 6 · function

```
USoundscapePalette::USoundscapePalette()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-747108"></a>

## USoundscapePalette::PostLoad

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapePalette.cpp, строка 10 · function

```
void USoundscapePalette::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Super::PostLoad()
```

<a id="sym-747109"></a>

## USoundscapePalette::Serialize

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapePalette.cpp, строка 15 · function

```
void USoundscapePalette::Serialize(FArchive & Ar)
```

Передаёт управление Super::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Super::Serialize(Ar)
```

<a id="sym-747110"></a>

## UActiveSoundscapePalette::InitializeSettings

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapePalette.cpp, строка 20 · function

```
void UActiveSoundscapePalette::InitializeSettings(UObject * WorldContextObject,USoundscapePalette * SoundscapePalette)
```

AST · строки 20–55

```
22 Если (SoundscapePalette && WorldContextObject)
25   Перебор — for (FSoundscapePaletteColor& SoundscapePaletteColor : SoundscapePalette->Colors)
27     Если (USoundscapeColor* SoundscapeColor = SoundscapePaletteColor.SoundscapeColor)
30       Если (SoundscapeColor)
33         Объявляет — UActiveSoundscapeColor* ActiveSoundscapeColor = NewObject<UActiveSoundscapeColor>(WorldContextObject);
36         Вызывает ActiveSoundscapeColor->SetParameterValues(SoundscapeColor)
38         Ветка препроцессора — #if WITH_EDITOR
39           Вызывает ActiveSoundscapeColor->BindToParameterChangeDelegate(SoundscapeColor)
41         Записывает в ActiveSoundscapeColor->VolumeMod значение SoundscapePaletteColor.ColorVolume
42         Записывает в ActiveSoundscapeColor->PitchMod значение SoundscapePaletteColor.ColorPitch
43         Записывает в ActiveSoundscapeColor->FadeInMin значение SoundscapePaletteColor.ColorFadeIn
46         Записывает в ActiveSoundscapeColor->FadeOutMin значение SoundscapePaletteColor.ColorFadeOut
49         Вызывает ActiveSoundscapeColors.Add(ActiveSoundscapeColor)
```

<a id="sym-747111"></a>

## UActiveSoundscapePalette::Play

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapePalette.cpp, строка 57 · function

```
void UActiveSoundscapePalette::Play()
```

AST · строки 57–66

```
59 Перебор — for (UActiveSoundscapeColor* ActiveSoundscapeColor : ActiveSoundscapeColors)
61   Если (ActiveSoundscapeColor)
63     Вызывает ActiveSoundscapeColor->PlayNative()
```

<a id="sym-747112"></a>

## UActiveSoundscapePalette::Stop

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundScapePalette.cpp, строка 68 · function

```
void UActiveSoundscapePalette::Stop()
```

AST · строки 68–78

```
70 Перебор — for (UActiveSoundscapeColor* ActiveSoundscapeColor : ActiveSoundscapeColors)
72   Если (ActiveSoundscapeColor)
74     Вызывает ActiveSoundscapeColor->StopNative()
```

<a id="sym-747113"></a>

## USoundscapeColor::USoundscapeColor

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 11 · function

```
USoundscapeColor::USoundscapeColor()
```

AST · строки 11–15

```
12 Инициализирует — : VolumeBase(1.0f) , PitchBase(1.0f)
14 Пустое тело функции.
```

<a id="sym-747114"></a>

## USoundscapeColor::PostLoad

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 17 · function

```
void USoundscapeColor::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::PostLoad()
```

<a id="sym-747115"></a>

## USoundscapeColor::Serialize

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 22 · function

```
void USoundscapeColor::Serialize(FArchive & Ar)
```

Передаёт управление Super::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Super::Serialize(Ar)
```

<a id="sym-747116"></a>

## USoundscapeColor::PostEditChangeProperty

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 28 · function

```
void USoundscapeColor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 28–34

```
31 Вызывает OnSoundscapeColorParameterChanges.Broadcast(this)
33 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-747117"></a>

## UActiveSoundscapeColorVoice::BeginDestroy

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 37 · function

```
void UActiveSoundscapeColorVoice::BeginDestroy()
```

AST · строки 37–46

```
39 Если (UWorld* World = GetWorld())
42   Вызывает World->GetTimerManager().ClearTimer(TimerHandle)
45 Вызывает Super::BeginDestroy()
```

<a id="sym-747118"></a>

## UActiveSoundscapeColorVoice::StopLimitedDurationVoice

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 48 · function

```
void UActiveSoundscapeColorVoice::StopLimitedDurationVoice(float FadeOutTime)
```

AST · строки 48–54

```
50 Если (AudioComponent)
52   Вызывает AudioComponent->FadeOut(FadeOutTime, 0.0f)
```

<a id="sym-747119"></a>

## UActiveSoundscapeColor::BeginDestroy

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 56 · function

```
void UActiveSoundscapeColor::BeginDestroy()
```

AST · строки 56–65

```
58 Если (UWorld* World = GetWorld())
61   Вызывает World->GetTimerManager().ClearTimer(UpdateTimer)
64 Вызывает Super::BeginDestroy()
```

<a id="sym-747120"></a>

## UActiveSoundscapeColor::SetParameterValues

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 67 · function

```
void UActiveSoundscapeColor::SetParameterValues(const USoundscapeColor * SoundscapeColor)
```

AST · строки 67–80

```
69 Если (SoundscapeColor)
71   Записывает в Sound значение SoundscapeColor->Sound
73   Записывает в VolumeBase значение SoundscapeColor->VolumeBase
74   Записывает в PitchBase значение SoundscapeColor->PitchBase
76   Записывает в ModulationBehavior значение SoundscapeColor->ModulationBehavior
77   Записывает в PlaybackBehavior значение SoundscapeColor->PlaybackBehavior
78   Записывает в SpawnBehavior значение SoundscapeColor->SpawnBehavior
```

<a id="sym-747121"></a>

## UActiveSoundscapeColor::BindToParameterChangeDelegate

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 83 · function

```
void UActiveSoundscapeColor::BindToParameterChangeDelegate(USoundscapeColor * SoundscapeColor)
```

AST · строки 83–90

```
86 Ветка препроцессора — #if WITH_EDITORONLY_DATA
87   Вызывает SoundscapeParameterChangeDelegate.BindUFunction(this, TEXT("OnSoundscapeColorParameterChange"))
88   Вызывает SoundscapeColor->OnSoundscapeColorParameterChanges.Add(SoundscapeParameterChangeDelegate)
```

<a id="sym-747122"></a>

## UActiveSoundscapeColor::OnSoundscapeColorParameterChange

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 94 · function

```
void UActiveSoundscapeColor::OnSoundscapeColorParameterChange(const USoundscapeColor * SoundscapeColor)
```

Передаёт управление SetParameterValues с аргументами SoundscapeColor. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает SetParameterValues(SoundscapeColor)
```

<a id="sym-747123"></a>

## UActiveSoundscapeColor::PlayNative

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 100 · function

```
void UActiveSoundscapeColor::PlayNative()
```

AST · строки 100–111

```
102 Если (bIsPlaying)
105   Завершает вызов без значения
109 Вызывает StartPlaying()
```

<a id="sym-747124"></a>

## UActiveSoundscapeColor::StopNative

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 113 · function

```
void UActiveSoundscapeColor::StopNative()
```

AST · строки 113–124

```
115 Если (bIsPlaying == false)
118   Завершает вызов без значения
122 Вызывает StopPlaying()
```

<a id="sym-747125"></a>

## UActiveSoundscapeColor::Play

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 126 · function

```
void UActiveSoundscapeColor::Play(float ColorVolume,float ColorPitch,float ColorFadeInTime)
```

AST · строки 126–141

```
128 Если (bIsPlaying)
131   Завершает вызов без значения
135 Записывает в VolumeMod значение ColorVolume
136 Записывает в PitchMod значение ColorPitch
137 Записывает в FadeInMin значение ColorFadeInTime
140 Вызывает StartPlaying()
```

<a id="sym-747126"></a>

## UActiveSoundscapeColor::Stop

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 143 · function

```
void UActiveSoundscapeColor::Stop(float ColorFadeOutTime)
```

AST · строки 143–156

```
145 Если (bIsPlaying == false)
148   Завершает вызов без значения
152 Записывает в FadeOutMin значение ColorFadeOutTime
155 Вызывает StopPlaying()
```

<a id="sym-747127"></a>

## UActiveSoundscapeColor::IsPlaying

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 158 · function

```
bool UActiveSoundscapeColor::IsPlaying()
```

AST · строки 158–161

```
160 Возвращает bIsPlaying
```

<a id="sym-747128"></a>

## UActiveSoundscapeColor::UpdateSoundscapeColor

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 163 · function

```
void UActiveSoundscapeColor::UpdateSoundscapeColor()
```

AST · строки 163–169

```
165 Если (bIsPlaying)
167   Вызывает Update()
```

<a id="sym-747129"></a>

## UActiveSoundscapeColor::SpawnSoundByTrace

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 171 · function

```
FTraceHandle UActiveSoundscapeColor::SpawnSoundByTrace()
```

AST · строки 171–198

```
174 Вызывает TraceDelegate.BindUObject(this, &UActiveSoundscapeColor::OnTraceCompleted)
176 Если (UWorld* World = GetWorld())
179   Объявляет — FVector TraceStart = NewSoundParams.Location;
180   Объявляет — FVector TraceEnd = TraceStart + (SpawnBehavior.TraceDistance * SpawnBehavior.TraceVector);
183   Записывает в bTracing значение true
186   Возвращает World->AsyncLineTraceByChannel( EAsyncTraceType::Single , TraceStart , TraceEnd , SpawnBehavior.TraceChannel , FCollisionQueryParams::DefaultQueryParam , FCollisionResponseParams::DefaultResponseParam , &TraceDelegate )
197 Возвращает FTraceHandle()
```

<a id="sym-747130"></a>

## UActiveSoundscapeColor::OnTraceCompleted

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 200 · function

```
void UActiveSoundscapeColor::OnTraceCompleted(const FTraceHandle & Handle,FTraceDatum & Data)
```

AST · строки 200–221

```
203 Записывает в bTracing значение false
206 Если (Data.OutHits.Num() > 0)
209   Если (Data.OutHits[0].bBlockingHit)
212     Записывает в NewSoundParams.Location значение Data.OutHits[0].ImpactPoint
214     Если (EvaluateColorPointDensity())
217       Вызывает SpawnSoundscapeColorVoice()
```

<a id="sym-747131"></a>

## UActiveSoundscapeColor::StartPlaying

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 224 · function

```
void UActiveSoundscapeColor::StartPlaying()
```

AST · строки 224–244

```
227 Записывает в bIsPlaying значение true
228 Записывает в bFirstSpawn значение true
231 Объявляет — float FirstDelayTime = 0.0001f;
233 Если (SpawnBehavior.bDelayFirstSpawn)
236   Записывает в FirstDelayTime значение FMath::FRandRange(SpawnBehavior.MinFirstSpawnDelay, SpawnBehavior.MaxFirstSpawnDelay)
239 Если (UWorld* World = GetWorld())
242   Вызывает World->GetTimerManager().SetTimer(UpdateTimer, this, &UActiveSoundscapeColor::UpdateSoundscapeColor, FirstDelayTime)
```

<a id="sym-747132"></a>

## UActiveSoundscapeColor::StopPlaying

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 246 · function

```
void UActiveSoundscapeColor::StopPlaying()
```

AST · строки 246–272

```
249 Перебор — for (UActiveSoundscapeColorVoice* SoundscapeColorVoice : SoundscapeColorVoicePool)
251   Если (SoundscapeColorVoice)
254     Если (UAudioComponent* VoiceAudioComponent = SoundscapeColorVoice->AudioComponent)
256       Если (EAudioComponentPlayState::Stopped != VoiceAudioComponent->GetPlayState())
258         Вызывает VoiceAudioComponent->FadeOut(FadeOutMin, 0.0f)
261       Если (UWorld* World = GetWorld())
264         Вызывает World->GetTimerManager().ClearTimer(SoundscapeColorVoice->TimerHandle)
271 Записывает в bIsPlaying значение false
```

<a id="sym-747133"></a>

## UActiveSoundscapeColor::Update

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 274 · function

```
void UActiveSoundscapeColor::Update()
```

AST · строки 274–378

```
276 Объявляет — UWorld* World = GetWorld();
277 Объявляет — bool bNeedToSpawnSound = false;
278 Записывает в bVoiceInPoolFree значение false
279 Объявляет — int32 ActiveVoicesPlaying = 0;
281 Объявляет — FVector ListenerLocation = FVector::ZeroVector;
282 Объявляет — FVector ListenerForward = FVector::ZeroVector;
283 Объявляет — FVector ListenerUp = FVector::ZeroVector;
285 Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
288   Объявляет — TArray<FListenerProxy>& ListenerProxies = AudioDevice->ListenerProxies;
291   Если (ListenerProxies.Num())
294     Объявляет — const FTransform ListenerTransform = ListenerProxies[0].Transform;
295     Записывает в ListenerLocation значение ListenerTransform.GetLocation()
296     Записывает в ListenerForward значение ListenerTransform.GetRotation().GetForwardVector()
297     Записывает в ListenerUp значение ListenerTransform.GetRotation().GetUpVector()
302 Перебор — for (UActiveSoundscapeColorVoice* SoundscapeColorVoice : SoundscapeColorVoicePool)
304   Если (SoundscapeColorVoice)
307     Если (UAudioComponent* VoiceAudioComponent = SoundscapeColorVoice->AudioComponent)
310       Объявляет — FVector DistanceRelativeToListener = VoiceAudioComponent->GetComponentTransform().GetLocation() - ListenerLocation;
311       Записывает в DistanceRelativeToListener.Z значение (SpawnBehavior.bCullByMaxSpawnDistance && SpawnBehavior.bIgnoreZAxisWhenCullingByMaxDistance) ? 0.0f : DistanceRelativeToListener.Z
312       Объявляет — const float DistanceFromListener = DistanceRelativeToListener.Length();
315       Если (DistanceFromListener > (SpawnBehavior.MaxSpawnDistance * 1.01f) && SpawnBehavior.bCullByMaxSpawnDistance)
317         Объявляет — const float FadeTime = FMath::Max(1.0f, ModulationBehavior.MinFadeOutTime);
318         Вызывает VoiceAudioComponent->FadeOut(FadeTime, 0.0f)
321       Если (EAudioComponentPlayState::Stopped == VoiceAudioComponent->GetPlayState())
324         Записывает в SoundscapeColorVoice->bFree значение true
327         Записывает в bVoiceInPoolFree значение true
329       Иначе
332         Операция — ++ActiveVoicesPlaying
339 Если (ActiveVoicesPlaying < SpawnBehavior.MaxNumberOfSpawnedElements)
341   Записывает в bNeedToSpawnSound значение true
345 Если (SpawnBehavior.bContinuouslyRespawn)
348   Объявляет — float SpawnDelayTime = FMath::Max(0.0001f, FMath::FRandRange(SpawnBehavior.MinSpawnDelay, SpawnBehavior.MaxSpawnDelay));
351   Если (World)
353     Вызывает World->GetTimerManager().SetTimer(UpdateTimer, this, &UActiveSoundscapeColor::UpdateSoundscapeColor, SpawnDelayTime)
358 Если (Sound && bNeedToSpawnSound && World)
361   Вызывает CalculateSpawnParams()
364   Если (SpawnBehavior.bPositionByTrace == false && EvaluateColorPointDensity())
367     Вызывает SpawnSoundscapeColorVoice()
369   Иначе
369     Если (bTracing == false)
372       Записывает в TraceHandle значение SpawnSoundByTrace()
377 Записывает в bFirstSpawn значение false
```

<a id="sym-747134"></a>

## UActiveSoundscapeColor::CalculateSpawnParams

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 380 · function

```
void UActiveSoundscapeColor::CalculateSpawnParams()
```

AST · строки 380–462

```
382 Если (UWorld* World = GetWorld())
385   Если (Sound)
388     Объявляет — float NewRandVolume = ModulationBehavior.bRandomizeVolume ? FMath::FRandRange(ModulationBehavior.VolumeMin, ModulationBehavior.VolumeMax) : 1.0f;
389     Записывает в NewSoundParams.Volume значение VolumeMod * VolumeBase * NewRandVolume
392     Объявляет — float NewRandPitch = ModulationBehavior.bRandomizePitch ? FMath::FRandRange(ModulationBehavior.PitchMin, ModulationBehavior.PitchMax) : 1.0f;
393     Записывает в NewSoundParams.Pitch значение PitchMod * PitchBase * NewRandPitch
396     Объявляет — float NewRandFadeIn = ModulationBehavior.bFadeVolume ? FMath::FRandRange(ModulationBehavior.MinFadeInTime, ModulationBehavior.MaxFadeInTime) : 0.0f;
397     Записывает в NewSoundParams.FadeInTime значение bFirstSpawn ? FMath::Max(FadeInMin, NewRandFadeIn) : NewRandFadeIn
398     Записывает в NewSoundParams.FadeInTime значение (bFirstSpawn && ModulationBehavior.bOnlyFadeInOnRetrigger) ? 0.0f : NewSoundParams.FadeInTime
401     Записывает в NewSoundParams.StartTime значение PlaybackBehavior.bRandomizeStartingSeekTime ? FMath::FRandRange(0.0f, Sound->Duration) : 0.0f
403     Объявляет — FVector ListenerLocation = FVector::ZeroVector;
404     Объявляет — FVector ListenerForward = FVector::ZeroVector;
405     Объявляет — FVector ListenerUp = FVector::ZeroVector;
407     Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
410       Объявляет — TArray<FListenerProxy>& ListenerProxies = AudioDevice->ListenerProxies;
413       Если (ListenerProxies.Num())
416         Объявляет — const FTransform ListenerTransform = ListenerProxies[0].Transform;
417         Записывает в ListenerLocation значение ListenerTransform.GetLocation()
418         Записывает в ListenerForward значение ListenerTransform.GetRotation().GetForwardVector()
419         Записывает в ListenerUp значение ListenerTransform.GetRotation().GetUpVector()
424     Объявляет — float NewSpawnDistance = FMath::RandRange(SpawnBehavior.MinSpawnDistance, SpawnBehavior.MaxSpawnDistance);
427     Объявляет — float NewSpawnAngle = FMath::RandRange(SpawnBehavior.MinSpawnAngle, SpawnBehavior.MaxSpawnAngle);
430     Объявляет — float AltitudinalClampOffset = 0.0f;
432     Если (SpawnBehavior.ClampMode == ESoundscapeColorAltitudeClampMode::Relative)
434       Записывает в AltitudinalClampOffset значение ListenerLocation.Z
438     Если (FMath::RandBool())
440       Записывает в NewSpawnAngle значение NewSpawnAngle * (-1.0f)
444     Записывает в NewSoundParams.Location значение ListenerForward.RotateAngleAxis(NewSpawnAngle, ListenerUp)
447     Записывает в NewSoundParams.Location.Z значение FMath::RandRange(-1.0f, 1.0f)
450     Записывает в NewSoundParams.Location значение (NewSoundParams.Location * NewSpawnDistance) + ListenerLocation
453     Записывает в NewSoundParams.Location.Z значение SpawnBehavior.bClampHeight ? FMath::Clamp(NewSoundParams.Location.Z, AltitudinalClampOffset + SpawnBehavior.MinSpawnHeightClamp, AltitudinalClampOffset + SpawnBehavior.MaxSpawnHeightClamp) : NewSoundParams.Location.Z
455     Если (SpawnBehavior.bRotateSoundSource)
457       Записывает в NewSoundParams.Rotation.Yaw значение FMath::Max(0.0f, FMath::FRandRange(SpawnBehavior.MinAzimuthalRotationAngle, SpawnBehavior.MaxAzimuthalRotationAngle))
458       Записывает в NewSoundParams.Rotation.Pitch значение FMath::Max(0.0f, FMath::FRandRange(SpawnBehavior.MinAltitudinalRotationAngle, SpawnBehavior.MaxAltitudinalRotationAngle))
```

<a id="sym-747135"></a>

## UActiveSoundscapeColor::EvaluateColorPointDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 464 · function

```
bool UActiveSoundscapeColor::EvaluateColorPointDensity()
```

AST · строки 464–514

```
467 Если (SpawnBehavior.bFilterByColorPointDensity)
470   Объявляет — UWorld* World = GetWorld();
473   Если (!World)
475     Возвращает false
479   Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
481   Если (!GameInstance)
483     Возвращает false
487   Если (USoundscapeSubsystem* SoundscapeSubsystem = GameInstance->GetSubsystem<USoundscapeSubsystem>())
490     Объявляет — int32 ColorPointDensity = SoundscapeSubsystem->CheckColorPointDensity(NewSoundParams.Location, SpawnBehavior.ColorPoint);
493     Если (SpawnBehavior.MinColorPointNumber > ColorPointDensity)
496       Вызывает SoundscapeSubsystem->DrawDebugCell(NewSoundParams.Location, false)
499       Возвращает false
503     Вызывает SoundscapeSubsystem->DrawDebugCell(NewSoundParams.Location, true)
506     Возвращает true
510   Возвращает false
513 Возвращает true
```

<a id="sym-747136"></a>

## UActiveSoundscapeColor::SpawnSoundscapeColorVoice

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColor.cpp, строка 517 · function

```
void UActiveSoundscapeColor::SpawnSoundscapeColorVoice()
```

AST · строки 517–597

```
519 Если (UWorld* World = GetWorld())
522   Если (Sound)
525     Объявляет — UActiveSoundscapeColorVoice* NewActiveSoundscapeColorVoice = nullptr;
526     Объявляет — UAudioComponent* NewAudioComponent = nullptr;
529     Если (bVoiceInPoolFree)
531       Перебор — for (UActiveSoundscapeColorVoice* ActiveSoundscapeColorVoice : SoundscapeColorVoicePool)
533         Если (ActiveSoundscapeColorVoice)
536           Если (ActiveSoundscapeColorVoice->bFree)
539             Записывает в NewActiveSoundscapeColorVoice значение ActiveSoundscapeColorVoice
541             Выходит из ближайшего цикла или switch — break;
549     Если (NewActiveSoundscapeColorVoice == nullptr)
552       Записывает в NewActiveSoundscapeColorVoice значение NewObject<UActiveSoundscapeColorVoice>(World)
555       Вызывает SoundscapeColorVoicePool.Add(NewActiveSoundscapeColorVoice)
559     Если (NewActiveSoundscapeColorVoice->AudioComponent == nullptr)
561       Записывает в NewActiveSoundscapeColorVoice->AudioComponent значение NewObject<UAudioComponent>(World)
565     Записывает в NewAudioComponent значение NewActiveSoundscapeColorVoice->AudioComponent
568     Вызывает NewAudioComponent->SetWorldLocationAndRotation(NewSoundParams.Location, NewSoundParams.Rotation.Quaternion())
571     Вызывает NewAudioComponent->SetPitchMultiplier(NewSoundParams.Pitch)
572     Вызывает NewAudioComponent->SetSound(Sound)
574     Записывает в NewAudioComponent->bAutoDestroy значение false
577     Вызывает NewAudioComponent->FadeIn(NewSoundParams.FadeInTime, NewSoundParams.Volume, NewSoundParams.StartTime)
580     Записывает в NewActiveSoundscapeColorVoice->bFree значение false
583     Если (PlaybackBehavior.bLimitPlaybackDuration)
585       Объявляет — float FadeOutDuration = FMath::Max(0.0001f, FMath::FRandRange(ModulationBehavior.MinFadeOutTime, ModulationBehavior.MaxFadeOutTime));
586       Объявляет — float LimitedDuration = FMath::Max(0.0001f, FMath::FRandRange(PlaybackBehavior.MinPlaybackDuration, PlaybackBehavior.MaxPlaybackDuration));
587       Объявляет — FTimerDelegate TimerDelegate;
589       Вызывает TimerDelegate.BindUFunction(NewActiveSoundscapeColorVoice, FName("StopLimitedDurationVoice"), FadeOutDuration)
590       Вызывает GetWorld()->GetTimerManager().SetTimer(NewActiveSoundscapeColorVoice->TimerHandle, TimerDelegate, LimitedDuration, false)
```

<a id="sym-747137"></a>

## USoundscapeColorPointComponent::USoundscapeColorPointComponent

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColorPoint.cpp, строка 10 · function

```
USoundscapeColorPointComponent::USoundscapeColorPointComponent()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–16

```
14 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-747138"></a>

## USoundscapeColorPointComponent::GetInfo

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColorPoint.cpp, строка 19 · function

```
void USoundscapeColorPointComponent::GetInfo(FGameplayTag & ColorPointOut,FVector & LocationOut) const
```

AST · строки 19–28

```
22 Если (const AActor* Owner = GetOwner())
25   Записывает в LocationOut значение Owner->GetActorLocation()
26   Записывает в ColorPointOut значение ColorPoint
```

<a id="sym-747139"></a>

## USoundscapeColorPointComponent::BeginPlay

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColorPoint.cpp, строка 31 · function

```
void USoundscapeColorPointComponent::BeginPlay()
```

AST · строки 31–46

```
34 Если (const UWorld* World = GetWorld())
36   Если (const UGameInstance* GameInstance = World->GetGameInstance())
38     Если (USoundscapeSubsystem* SoundscapeSubsystem = GameInstance->GetSubsystem<USoundscapeSubsystem>())
40       Вызывает SoundscapeSubsystem->AddActiveColorPoint(this)
45 Вызывает Super::BeginPlay()
```

<a id="sym-747140"></a>

## USoundscapeColorPointComponent::EndPlay

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeColorPoint.cpp, строка 48 · function

```
void USoundscapeColorPointComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 48–63

```
51 Если (const UWorld* World = GetWorld())
53   Если (const UGameInstance* GameInstance = World->GetGameInstance())
55     Если (USoundscapeSubsystem* SoundscapeSubsystem = GameInstance->GetSubsystem<USoundscapeSubsystem>())
57       Вызывает SoundscapeSubsystem->RemoveActiveColorPoint(this)
62 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-747141"></a>

## USoundscapeSettings::USoundscapeSettings

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSettings.cpp, строка 6 · function

```
USoundscapeSettings::USoundscapeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–10

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-747142"></a>

## USoundscapeSettings::PostEditChangeProperty

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSettings.cpp, строка 13 · function

```
void USoundscapeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-747143"></a>

## __anon6a666d500102

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 20 · function

```
__anon6a666d500102(UWorld* World)
```

Лямбда AST · строки 20–33

```
19 Захват лямбды — []
21 Если (!World)
23   Завершает вызов без значения
26 Если (const UGameInstance* GameInstance = World->GetGameInstance())
28   Если (USoundscapeSubsystem* SoundscapeSubsystem = GameInstance->GetSubsystem<USoundscapeSubsystem>())
30     Вызывает SoundscapeSubsystem->RestartSoundscape()
```

<a id="sym-747144"></a>

## USoundscapeColorPointHashMap::InitializeHash

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 35 · function

```
void USoundscapeColorPointHashMap::InitializeHash(float HashCellSizeIn,FVector GridCenterIn)
```

AST · строки 35–54

```
38 Записывает в HashCellSize значение FMath::Max(HashCellSizeIn, 1.0f)
41 Записывает в GridWidth значение FMath::FloorToInt(MaxGridWidth / HashCellSize)
44 Записывает в NumCells значение int64(GridWidth) * int64(GridWidth) * int64(GridWidth)
47 Записывает в HashCellFactor значение 1 / HashCellSize
50 Записывает в GridCenter значение GridCenterIn
53 Записывает в GridOriginOffset значение GridCenter - FVector(float(HalfMaxGridWidth), float(HalfMaxGridWidth), float(HalfMaxGridWidth))
```

<a id="sym-747145"></a>

## USoundscapeColorPointHashMap::ClearHash

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 56 · function

```
void USoundscapeColorPointHashMap::ClearHash()
```

AST · строки 56–70

```
59 Цикл — for (auto It = ColorPointHashMap.CreateIterator(); It; ++It)
62   Если (USoundscapeColorPointHashCellDensity* ColorPointHashCell = It->Value)
64     Вызывает ColorPointHashCell->ColorPointHashCellDensity.Empty()
69 Вызывает ColorPointHashMap.Empty()
```

<a id="sym-747146"></a>

## USoundscapeColorPointHashMap::NumColorPointsInCell

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 72 · function

```
int32 USoundscapeColorPointHashMap::NumColorPointsInCell(const FVector & Location,const FGameplayTag ColorPoint)
```

AST · строки 72–97

```
75 Если (TObjectPtr<USoundscapeColorPointHashCellDensity>* ColorPointHashCellPtr = ColorPointHashMap.Find(ColorPoint))
78   Если (USoundscapeColorPointHashCellDensity* ColorPointHashCell = *ColorPointHashCellPtr)
81     Если (ColorPointHashCell != nullptr)
84       Объявляет — int32* CellDensity = ColorPointHashCell->ColorPointHashCellDensity.Find(CalculateHashIndex(Location));
87       Если (CellDensity != nullptr)
89         Возвращает *CellDensity
96 Возвращает 0
```

<a id="sym-747147"></a>

## USoundscapeColorPointHashMap::AddColorPointToHash

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 99 · function

```
bool USoundscapeColorPointHashMap::AddColorPointToHash(const FVector & Location,const FGameplayTag ColorPoint)
```

AST · строки 99–152

```
104 Если (FMath::Abs(GridCenter.X + Location.X) > HalfMaxGridWidth || FMath::Abs(GridCenter.Y + Location.Y) > HalfMaxGridWidth || FMath::Abs(GridCenter.Z + Location.Z) > HalfMaxGridWidth)
108   Вызывает UE_LOGF(LogSoundscapeSubsystem, Warning, "Location out of Hash Bounds")
111   Возвращает false
115 Объявляет — USoundscapeColorPointHashCellDensity* ColorPointDensityMap = GetColorPointDensityMap(ColorPoint);
118 Если (ColorPointDensityMap == nullptr)
121   Записывает в ColorPointDensityMap значение NewObject<USoundscapeColorPointHashCellDensity>(this)
124   Вызывает ColorPointHashMap.Add(ColorPoint, ColorPointDensityMap)
129 Если (ColorPointDensityMap)
132   Объявляет — uint64 HashIndex = CalculateHashIndex(Location);
135   Объявляет — int32* ColorPointDensity = ColorPointDensityMap->ColorPointHashCellDensity.Find(HashIndex);
138   Если (ColorPointDensity != nullptr)
141     Операция — ++(*ColorPointDensity)
143   Иначе
146     Вызывает ColorPointDensityMap->ColorPointHashCellDensity.Add(HashIndex, 1)
151 Возвращает true
```

<a id="sym-747148"></a>

## USoundscapeColorPointHashMap::AddColorPointArrayToHash

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 154 · function

```
void USoundscapeColorPointHashMap::AddColorPointArrayToHash(const TArray<FVector> & Locations,const FGameplayTag ColorPoint)
```

AST · строки 154–218

```
158 Объявляет — TArray<uint64> HashIndices;
161 Объявляет — USoundscapeColorPointHashCellDensity* ColorPointDensityMap = GetColorPointDensityMap(ColorPoint);
164 Если (ColorPointDensityMap == nullptr)
167   Записывает в ColorPointDensityMap значение NewObject<USoundscapeColorPointHashCellDensity>(this)
170   Вызывает ColorPointHashMap.Add(ColorPoint, ColorPointDensityMap)
175 Если (ColorPointDensityMap)
178   Цикл — for (auto IndividualLocation = Locations.CreateConstIterator(); IndividualLocation; ++IndividualLocation)
181     Если (FMath::Abs(GridCenter.X + IndividualLocation->X) <= HalfMaxGridWidth && FMath::Abs(GridCenter.Y + IndividualLocation->Y) <= HalfMaxGridWidth && FMath::Abs(GridCenter.Z + IndividualLocation->Z) <= HalfMaxGridWidth)
186       Вызывает HashIndices.Add(CalculateHashIndex(*IndividualLocation))
188     Иначе
191       Вызывает UE_LOGF(LogSoundscapeSubsystem, Warning, "Location out of Hash Bounds")
196   Цикл — for (auto HashIndex = HashIndices.CreateConstIterator(); HashIndex; ++HashIndex)
199     Объявляет — uint64 NewKey = *HashIndex;
202     Объявляет — int32* ColorPointDensity = ColorPointDensityMap->ColorPointHashCellDensity.Find(NewKey);
205     Если (ColorPointDensity != nullptr)
208       Операция — ++(*ColorPointDensity)
210     Иначе
213       Вызывает ColorPointDensityMap->ColorPointHashCellDensity.Add(NewKey, 1)
```

<a id="sym-747149"></a>

## USoundscapeColorPointHashMap::CalculateHashIndex

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 220 · function

```
uint64 USoundscapeColorPointHashMap::CalculateHashIndex(const FVector & Location)
```

AST · строки 220–228

```
222 Объявляет — const FVector OffsetLocation = Location - GridOriginOffset;
223 Объявляет — uint64 HashX = uint64(FMath::FloorToInt(OffsetLocation.X * HashCellFactor));
224 Объявляет — uint64 HashY = uint64(FMath::FloorToInt(OffsetLocation.Y * HashCellFactor)) * uint64(GridWidth);
225 Объявляет — uint64 HashZ = uint64(FMath::FloorToInt(OffsetLocation.Z * HashCellFactor)) * (uint64(GridWidth) * uint64(GridWidth));
227 Возвращает HashX + HashY + HashZ
```

<a id="sym-747150"></a>

## USoundscapeColorPointHashMap::SetGridCenterpoint

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 230 · function

```
void USoundscapeColorPointHashMap::SetGridCenterpoint(const FVector & Location)
```

AST · строки 230–237

```
233 Записывает в GridCenter значение Location
236 Записывает в GridOriginOffset значение Location - FVector(float(HalfMaxGridWidth), float(HalfMaxGridWidth), float(HalfMaxGridWidth))
```

<a id="sym-747151"></a>

## USoundscapeColorPointHashMap::GetHashMapColorPointDensitySummary

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 239 · function

```
TMap<FGameplayTag,int32> USoundscapeColorPointHashMap::GetHashMapColorPointDensitySummary()
```

AST · строки 239–264

```
241 Объявляет — TMap<FGameplayTag, int32> DensitySummary;
243 Цикл — for (auto It = ColorPointHashMap.CreateConstIterator(); It; ++It)
245   Объявляет — FGameplayTag ColorPoint = It.Key();
247   Если (ColorPoint.IsValid())
249     Объявляет — int32 ColorDensity = 0;
251     Если (USoundscapeColorPointHashCellDensity* ColorPointHashLayer = It.Value())
253       Цикл — for (auto Jt = ColorPointHashLayer->ColorPointHashCellDensity.CreateConstIterator(); Jt; ++Jt)
255         Обновляет ColorDensity операцией += с Jt.Value()
259     Вызывает DensitySummary.Add(ColorPoint, ColorDensity)
263 Возвращает DensitySummary
```

<a id="sym-747152"></a>

## USoundscapeColorPointHashMap::GetColorPointDensityMap

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 266 · function

```
USoundscapeColorPointHashCellDensity * USoundscapeColorPointHashMap::GetColorPointDensityMap(FGameplayTag ColorPoint)
```

AST · строки 266–275

```
268 Если (TObjectPtr<USoundscapeColorPointHashCellDensity>* ColorPointHashCellPtr = ColorPointHashMap.Find(ColorPoint))
271   Возвращает *ColorPointHashCellPtr
274 Возвращает nullptr
```

<a id="sym-747153"></a>

## USoundscapeColorPointHashMap::GetHashCellCenterpoint

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 277 · function

```
const FVector USoundscapeColorPointHashMap::GetHashCellCenterpoint(FVector Location)
```

AST · строки 277–288

```
279 Объявляет — const int32 LocationX = FMath::FloorToInt((Location.X - GridOriginOffset.X) / HashCellSize);
280 Объявляет — const int32 LocationY = FMath::FloorToInt((Location.Y - GridOriginOffset.Y) / HashCellSize);
281 Объявляет — const int32 LocationZ = FMath::FloorToInt((Location.Z - GridOriginOffset.Z) / HashCellSize);
283 Объявляет — const float HalfHashCellSize = HashCellSize * 0.5;
285 Возвращает FVector(((float)LocationX * HashCellSize) + HalfHashCellSize + GridOriginOffset.X , ((float)LocationY * HashCellSize) + HalfHashCellSize + GridOriginOffset.Y , ((float)LocationZ * HashCellSize) + HalfHashCellSize + GridOriginOffset.Z)
```

<a id="sym-747154"></a>

## USoundscapeColorPointHashMap::GetHashCellWidth

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 290 · function

```
const float USoundscapeColorPointHashMap::GetHashCellWidth()
```

AST · строки 290–293

```
292 Возвращает HashCellSize
```

<a id="sym-747155"></a>

## USoundscapeColorPointHashMapCollection::InitializeCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 295 · function

```
void USoundscapeColorPointHashMapCollection::InitializeCollection()
```

AST · строки 295–325

```
298 Если (const USoundscapeSettings* ProjectSettings = GetDefault<USoundscapeSettings>())
301   Записывает в LOD1ColorPointHashWidth значение FMath::Max(ProjectSettings->LOD1ColorPointHashWidth, 1.0f)
304   Записывает в LOD1ColorPointHashDistance значение FMath::Max(ProjectSettings->LOD1ColorPointHashDistance, 1.0f)
307   Записывает в LOD2ColorPointHashWidth значение FMath::Max(ProjectSettings->LOD2ColorPointHashWidth, 1.0f)
310   Записывает в LOD2ColorPointHashDistance значение FMath::Max(ProjectSettings->LOD2ColorPointHashDistance, 1.0f)
313   Записывает в LOD3ColorPointHashWidth значение FMath::Max(ProjectSettings->LOD3ColorPointHashWidth, 1.0f)
317 Записывает в ColorPointHashMapLOD1 значение NewObject<USoundscapeColorPointHashMap>(this)
318 Вызывает ColorPointHashMapLOD1->InitializeHash(LOD1ColorPointHashWidth, FVector::ZeroVector)
320 Записывает в ColorPointHashMapLOD2 значение NewObject<USoundscapeColorPointHashMap>(this)
321 Вызывает ColorPointHashMapLOD2->InitializeHash(LOD2ColorPointHashWidth, FVector::ZeroVector)
323 Записывает в ColorPointHashMapLOD3 значение NewObject<USoundscapeColorPointHashMap>(this)
324 Вызывает ColorPointHashMapLOD3->InitializeHash(LOD3ColorPointHashWidth, FVector::ZeroVector)
```

<a id="sym-747156"></a>

## USoundscapeColorPointHashMapCollection::AddColorPointArrayToHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 327 · function

```
void USoundscapeColorPointHashMapCollection::AddColorPointArrayToHashMapCollection(const TArray<FVector> & Locations,const FGameplayTag ColorPoint)
```

AST · строки 327–343

```
329 Если (ColorPointHashMapLOD1)
331   Вызывает ColorPointHashMapLOD1->AddColorPointArrayToHash(Locations, ColorPoint)
334 Если (ColorPointHashMapLOD2)
336   Вызывает ColorPointHashMapLOD2->AddColorPointArrayToHash(Locations, ColorPoint)
339 Если (ColorPointHashMapLOD3)
341   Вызывает ColorPointHashMapLOD3->AddColorPointArrayToHash(Locations, ColorPoint)
```

<a id="sym-747157"></a>

## USoundscapeColorPointHashMapCollection::ClearColorPointHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 345 · function

```
void USoundscapeColorPointHashMapCollection::ClearColorPointHashMapCollection()
```

AST · строки 345–361

```
347 Если (ColorPointHashMapLOD1)
349   Вызывает ColorPointHashMapLOD1->ClearHash()
352 Если (ColorPointHashMapLOD2)
354   Вызывает ColorPointHashMapLOD2->ClearHash()
357 Если (ColorPointHashMapLOD3)
359   Вызывает ColorPointHashMapLOD3->ClearHash()
```

<a id="sym-747158"></a>

## USoundscapeColorPointHashMapCollection::GetColorPointHashMapCollectionDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 363 · function

```
int32 USoundscapeColorPointHashMapCollection::GetColorPointHashMapCollectionDensity(const FVector Location,const FGameplayTag ColorPoint,const ESoundscapeLOD SoundscapeLOD)
```

AST · строки 363–381

```
365 Если (ColorPointHashMapLOD1 && ColorPointHashMapLOD2 && ColorPointHashMapLOD3)
367   Выбор ветви — switch (SoundscapeLOD)
369     Ветка ESoundscapeLOD::LOD1
370       Возвращает ColorPointHashMapLOD1->NumColorPointsInCell(Location, ColorPoint)
372     Ветка ESoundscapeLOD::LOD2
373       Возвращает ColorPointHashMapLOD2->NumColorPointsInCell(Location, ColorPoint)
375     Ветка ESoundscapeLOD::LOD3
376       Возвращает ColorPointHashMapLOD3->NumColorPointsInCell(Location, ColorPoint)
380 Возвращает 0
```

<a id="sym-747159"></a>

## USoundscapeColorPointHashMapCollection::CalculateTotalColorPointDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 383 · function

```
void USoundscapeColorPointHashMapCollection::CalculateTotalColorPointDensity(TMap<FGameplayTag,int32> & TotalHashMapColorPointDensity,ESoundscapeLOD SoundscapeLOD)
```

AST · строки 383–399

```
385 Если (ColorPointHashMapLOD1 && ColorPointHashMapLOD2 && ColorPointHashMapLOD3)
387   Выбор ветви — switch (SoundscapeLOD)
389     Ветка ESoundscapeLOD::LOD1
390       Записывает в TotalHashMapColorPointDensity значение ColorPointHashMapLOD1->GetHashMapColorPointDensitySummary()
392     Ветка ESoundscapeLOD::LOD2
393       Записывает в TotalHashMapColorPointDensity значение ColorPointHashMapLOD2->GetHashMapColorPointDensitySummary()
395     Ветка ESoundscapeLOD::LOD3
396       Записывает в TotalHashMapColorPointDensity значение ColorPointHashMapLOD3->GetHashMapColorPointDensitySummary()
```

<a id="sym-747160"></a>

## USoundscapeSubsystem::Initialize

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 401 · function

```
void USoundscapeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 401–485

```
403 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Subsystem Initializing")
406 Объявляет — UWorld* World = GetWorld();
409 Записывает в AudioDeviceID значение INDEX_NONE
412 Если (World)
415   Объявляет — FAudioDevice* AudioDevice = World->GetAudioDeviceRaw();
417   Если (AudioDevice)
419     Записывает в AudioDeviceID значение AudioDevice->DeviceID
425 Если (const USoundscapeSettings* ProjectSettings = GetDefault<USoundscapeSettings>())
427   Если (ProjectSettings->SoundscapePaletteCollection.IsEmpty() == false)
429     Объявляет — FSoundscapePaletteCollection PaletteCollectionToAdd;
431     Записывает в PaletteCollectionToAdd.SoundscapePaletteCollection значение ProjectSettings->SoundscapePaletteCollection
433     Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Project settings Soundscape Palette Collection is valid")
435     Вызывает AddPaletteCollection(FName("GlobalPaletteCollection"), PaletteCollectionToAdd)
437   Иначе
439     Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Project settings Soundscape Palette Collection is empty")
442   Записывает в bDebugMode значение ProjectSettings->bDebugDraw
445   Записывает в LOD1ColorPointHashWidth значение FMath::Max(ProjectSettings->LOD1ColorPointHashWidth, 1.0f)
448   Записывает в LOD1ColorPointHashDistance значение FMath::Max(ProjectSettings->LOD1ColorPointHashDistance, 1.0f)
451   Записывает в LOD2ColorPointHashWidth значение FMath::Max(ProjectSettings->LOD2ColorPointHashWidth, 1.0f)
454   Записывает в LOD2ColorPointHashDistance значение FMath::Max(ProjectSettings->LOD2ColorPointHashDistance, 1.0f)
457   Записывает в LOD3ColorPointHashWidth значение FMath::Max(ProjectSettings->LOD3ColorPointHashWidth, 1.0f)
460   Записывает в ActiveColorPointHashWidth значение FMath::Max(ProjectSettings->ActiveColorPointHashWidth, 1.0f)
463   Записывает в ActiveColorPointHashUpdateTimeSeconds значение FMath::Max(ProjectSettings->ActiveColorPointHashUpdateTimeSeconds, 0.2f)
465 Иначе
467   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Invalid Project Settings")
471 Записывает в ColorPointHashMapLOD1 значение NewObject<USoundscapeColorPointHashMap>(this)
472 Вызывает ColorPointHashMapLOD1->InitializeHash(LOD1ColorPointHashWidth, FVector::ZeroVector)
474 Записывает в ColorPointHashMapLOD2 значение NewObject<USoundscapeColorPointHashMap>(this)
475 Вызывает ColorPointHashMapLOD2->InitializeHash(LOD2ColorPointHashWidth, FVector::ZeroVector)
477 Записывает в ColorPointHashMapLOD3 значение NewObject<USoundscapeColorPointHashMap>(this)
478 Вызывает ColorPointHashMapLOD3->InitializeHash(LOD3ColorPointHashWidth, FVector::ZeroVector)
481 Записывает в ActiveColorPointHashMap значение NewObject<USoundscapeColorPointHashMap>(this)
482 Вызывает ActiveColorPointHashMap->InitializeHash(ActiveColorPointHashWidth, FVector::ZeroVector)
484 Вызывает UpdateActiveColorPointHashMap()
```

<a id="sym-747161"></a>

## USoundscapeSubsystem::Deinitialize

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 487 · function

```
void USoundscapeSubsystem::Deinitialize()
```

AST · строки 487–503

```
489 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Subsystem Deinitializing")
491 Вызывает ActiveColorPointUpdateTimer.Invalidate()
493 Перебор — for(const TPair<FName, TSharedPtr<FStreamableHandle>>& HandleSharedPtr : ActiveAssetLoadHandles)
495   Если (HandleSharedPtr.Value.IsValid())
497     Если (FStreamableHandle* HandlePtr = HandleSharedPtr.Value.Get())
499       Вызывает HandlePtr->CancelHandle()
```

<a id="sym-747162"></a>

## USoundscapeSubsystem::ShouldCreateSubsystem

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 505 · function

```
bool USoundscapeSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 505–531

```
508 Если (Super::ShouldCreateSubsystem(Outer) == false)
510   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Subsystem will not be created based on parent rules")
512   Возвращает false
516 Если (UWorld* OuterWorld = Outer->GetWorld())
518   Если (FAudioDevice* OuterAudioDevice = OuterWorld->GetAudioDeviceRaw())
520     Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Audio device valid, will create subsystem")
523     Возвращает true
527 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Subsystem will not be created")
530 Возвращает false
```

<a id="sym-747163"></a>

## USoundscapeSubsystem::SetState

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 533 · function

```
void USoundscapeSubsystem::SetState(FGameplayTag SoundscapeState)
```

AST · строки 533–548

```
535 Если (SoundscapeState.IsValid())
538   Вызывает SubsystemState.AddLeafTag(SoundscapeState)
540   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Set State called")
542   Вызывает UpdateState()
544 Иначе
546   Вызывает UE_LOGF(LogSoundscapeSubsystem, Warning, "Set State called with invalid State Tag")
```

<a id="sym-747164"></a>

## USoundscapeSubsystem::ClearState

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 550 · function

```
void USoundscapeSubsystem::ClearState(FGameplayTag SoundscapeState)
```

AST · строки 550–565

```
552 Если (SoundscapeState.IsValid())
555   Вызывает SubsystemState.RemoveTag(SoundscapeState)
557   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Clear State called")
559   Вызывает UpdateState()
561 Иначе
563   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Clear State called with invalid State Tag")
```

<a id="sym-747165"></a>

## USoundscapeSubsystem::RestartSoundscape

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 567 · function

```
void USoundscapeSubsystem::RestartSoundscape()
```

AST · строки 567–581

```
570 Перебор — for (const TPair<USoundscapePalette*, UActiveSoundscapePalette*> ActiveSoundscapePalettePair : ActivePalettes)
572   Объявляет — USoundscapePalette* SoundscapePalette = ActiveSoundscapePalettePair.Key;
573   Объявляет — UActiveSoundscapePalette* ActiveSoundscapePalette = ActiveSoundscapePalettePair.Value;
575   Если (SoundscapePalette && ActiveSoundscapePalette)
577     Вызывает ActiveSoundscapePalette->Stop()
578     Вызывает ActiveSoundscapePalette->Play()
```

<a id="sym-747166"></a>

## USoundscapeSubsystem::AddPaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 583 · function

```
bool USoundscapeSubsystem::AddPaletteCollection(FName PaletteCollectionName,FSoundscapePaletteCollection PaletteCollection)
```

AST · строки 583–597

```
585 Если (UnloadedPaletteCollections.Contains(PaletteCollectionName) == false)
587   Вызывает UnloadedPaletteCollections.Add(PaletteCollectionName, PaletteCollection)
589   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Palette Collection %ls added", *PaletteCollectionName.ToString())
591   Возвращает LoadPaletteCollection(PaletteCollectionName)
594 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Add Palette Collection called with empty Palette Collection")
596 Возвращает false
```

<a id="sym-747167"></a>

## USoundscapeSubsystem::RemovePaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 599 · function

```
bool USoundscapeSubsystem::RemovePaletteCollection(FName PaletteCollectionName)
```

AST · строки 599–633

```
601 Если (UnloadedPaletteCollections.Find(PaletteCollectionName))
603   Если (UnloadPaletteCollection(PaletteCollectionName))
606     Если (TSharedPtr<FStreamableHandle>* AssetHandlePtr = ActiveAssetLoadHandles.Find(PaletteCollectionName))
608       Объявляет — TSharedPtr<FStreamableHandle> AssetHandle = *AssetHandlePtr;
610       Если (AssetHandle.IsValid())
612         Вызывает AssetHandle.Get()->CancelHandle()
613         Вызывает AssetHandle.Reset()
616       Вызывает ActiveAssetLoadHandles.Remove(PaletteCollectionName)
620     Вызывает UnloadedPaletteCollections.Remove(PaletteCollectionName)
622     Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Palette Collection %ls removed", *PaletteCollectionName.ToString())
624     Вызывает UpdateState()
626     Возвращает true
630 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Remove Palette Collection called, but the name could not be found")
632 Возвращает false
```

<a id="sym-747168"></a>

## USoundscapeSubsystem::LoadPaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 635 · function

```
bool USoundscapeSubsystem::LoadPaletteCollection(FName PaletteCollectionName)
```

AST · строки 635–678

```
637 Если (UnloadedPaletteCollections.Contains(PaletteCollectionName))
639   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Attempting to load Palette Collection %ls", *PaletteCollectionName.ToString())
641   Объявляет — FSoundscapePaletteCollection PaletteCollectionToLoad = UnloadedPaletteCollections.FindRef(PaletteCollectionName);
644   Если (PaletteCollectionToLoad.SoundscapePaletteCollection.Num() <= 0)
646     Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Attempted to load Palette Collection %ls but Collection Empty", *PaletteCollectionName.ToString())
648     Возвращает false
653   Объявляет — TArray<FSoftObjectPath> AssetsToLoad;
654   Вызывает AssetsToLoad.Reserve(PaletteCollectionToLoad.SoundscapePaletteCollection.Num())
657   Перебор — for (FSoftObjectPath AssetPath : PaletteCollectionToLoad.SoundscapePaletteCollection)
659     Вызывает AssetsToLoad.Add(AssetPath)
663   Объявляет — FStreamableDelegate AssetLoadingDelegate = FStreamableDelegate::CreateUObject(this, &USoundscapeSubsystem::CompleteAsyncLoading, PaletteCollectionName);
666   Объявляет — TSharedPtr<FStreamableHandle> AssetHandle;
667   Записывает в AssetHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad(MoveTemp(AssetsToLoad), MoveTemp(AssetLoadingDelegate))
670   Вызывает ActiveAssetLoadHandles.Add(PaletteCollectionName, AssetHandle)
672   Возвращает true
675 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Attempted to load Palette Collection %ls but failed", *PaletteCollectionName.ToString())
677 Возвращает false
```

<a id="sym-747169"></a>

## USoundscapeSubsystem::CompleteAsyncLoading

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 680 · function

```
void USoundscapeSubsystem::CompleteAsyncLoading(FName PaletteCollectionName)
```

AST · строки 680–723

```
682 Объявляет — FSoundscapePaletteCollection PaletteCollectionToLoad = UnloadedPaletteCollections.FindRef(PaletteCollectionName);
684 Перебор — for (FSoftObjectPath& ObjPath : PaletteCollectionToLoad.SoundscapePaletteCollection)
686   Если (UObject* Object = ObjPath.ResolveObject())
688     Объявляет — USoundscapePalette* SoundscapePalette = Cast<USoundscapePalette>(Object);
690     Если (SoundscapePalette)
693       Вызывает LoadedPaletteCollectionSet.Add(SoundscapePalette)
695       Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Valid Soundscape Palette %ls in Palette Collection %ls", *SoundscapePalette->GetFullName(), *PaletteCollectionName.ToString())
697     Иначе
699       Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Invalid Soundscape Palette in Palette Collection %ls", *PaletteCollectionName.ToString())
702   Иначе
704     Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Failed to load %ls", *ObjPath.ToString())
709 Если (TSharedPtr<FStreamableHandle>* AssetHandlePtr = ActiveAssetLoadHandles.Find(PaletteCollectionName))
711   Объявляет — TSharedPtr<FStreamableHandle> AssetHandle = *AssetHandlePtr;
713   Если (AssetHandle.IsValid())
715     Вызывает AssetHandle.Reset()
718   Вызывает ActiveAssetLoadHandles.Remove(PaletteCollectionName)
722 Вызывает UpdateState()
```

<a id="sym-747170"></a>

## USoundscapeSubsystem::UnloadPaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 725 · function

```
bool USoundscapeSubsystem::UnloadPaletteCollection(FName PaletteCollectionName)
```

AST · строки 725–794

```
727 Если (UnloadedPaletteCollections.Find(PaletteCollectionName))
729   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Attempting to unload Palette Collection %ls", *PaletteCollectionName.ToString())
732   Объявляет — FSoundscapePaletteCollection PaletteCollectionToUnload = UnloadedPaletteCollections.FindRef(PaletteCollectionName);
733   Объявляет — TSet<FSoftObjectPath> PaletteCollectionSetToUnload;
734   Вызывает PaletteCollectionSetToUnload.Append(PaletteCollectionToUnload.SoundscapePaletteCollection)
735   Объявляет — TSet<FSoftObjectPath> PaletteCollectionSetToKeep;
738   Перебор — for (TPair<FName, FSoundscapePaletteCollection>& UnloadedCollectionName : UnloadedPaletteCollections)
740     Если (UnloadedCollectionName.Key != PaletteCollectionName)
742       Вызывает PaletteCollectionSetToKeep.Append(UnloadedCollectionName.Value.SoundscapePaletteCollection.Intersect(PaletteCollectionSetToUnload))
747   Записывает в PaletteCollectionSetToUnload значение PaletteCollectionSetToUnload.Difference(PaletteCollectionSetToKeep)
750   Объявляет — decltype(LoadedPaletteCollectionSet) PalettesToUnloadStopAndRemove;
753   Перебор — for (FSoftObjectPath& ObjPath : PaletteCollectionSetToUnload)
755     Если (UObject* PalettePath = ObjPath.TryLoad())
757       Объявляет — USoundscapePalette* SoundscapePalette = Cast<USoundscapePalette>(PalettePath);
759       Если (SoundscapePalette)
762         Вызывает PalettesToUnloadStopAndRemove.Add(SoundscapePalette)
768   Перебор — for (USoundscapePalette* PaletteKeyToStop : PalettesToUnloadStopAndRemove)
770     Если (PaletteKeyToStop)
772       Если (UActiveSoundscapePalette* ActiveSoundscapePalette = ActivePalettes.FindRef(PaletteKeyToStop))
774         Вызывает ActiveSoundscapePalette->Stop()
776         Вызывает ActivePalettes.Remove(PaletteKeyToStop)
778         Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Soundscape Palette %ls stopped", *ActiveSoundscapePalette->GetFullName())
784   Записывает в LoadedPaletteCollectionSet значение LoadedPaletteCollectionSet.Difference(PalettesToUnloadStopAndRemove)
786   Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Palette Collection %ls unloaded", *PaletteCollectionName.ToString())
788   Возвращает true
791 Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Attempted to unload Palette Collection %ls but could not find matching collection", *PaletteCollectionName.ToString())
793 Возвращает false
```

<a id="sym-747171"></a>

## USoundscapeSubsystem::AddColorPointCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 796 · function

```
void USoundscapeSubsystem::AddColorPointCollection(FName ColorPointCollectionName,FSoundscapeColorPointCollection ColorPointCollection)
```

AST · строки 796–803

```
798 Вызывает ColorPointCollections.Add(ColorPointCollectionName, ColorPointCollection)
800 Вызывает UpdateColorPointHashMap(*ColorPointHashMapLOD1)
801 Вызывает UpdateColorPointHashMap(*ColorPointHashMapLOD2)
802 Вызывает UpdateColorPointHashMap(*ColorPointHashMapLOD3)
```

<a id="sym-747172"></a>

## USoundscapeSubsystem::RemoveColorPointCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 805 · function

```
bool USoundscapeSubsystem::RemoveColorPointCollection(FName ColorPointCollectionName)
```

AST · строки 805–808

```
807 Возвращает (ColorPointCollections.Remove(ColorPointCollectionName) > 0)
```

<a id="sym-747173"></a>

## USoundscapeSubsystem::CheckColorPointDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 810 · function

```
int32 USoundscapeSubsystem::CheckColorPointDensity(FVector Location,FGameplayTag ColorPoint)
```

AST · строки 810–877

```
812 Объявляет — FVector ListenerLocation;
813 Объявляет — int32 ColorPointDensity = 0;
814 Объявляет — ESoundscapeLOD CurrentLOD = ESoundscapeLOD::LOD1;
816 Если (UWorld* World = GetWorld())
818   Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
821     Объявляет — TArray<FListenerProxy>& ListenerProxies = AudioDevice->ListenerProxies;
824     Если (ListenerProxies.Num())
827       Объявляет — FTransform& ListenerTransform = ListenerProxies[0].Transform;
828       Записывает в ListenerLocation значение ListenerTransform.GetLocation()
834 Объявляет — FVector RelativeLocation = Location - ListenerLocation;
837 Если (RelativeLocation.Length() < LOD1ColorPointHashDistance)
839   Записывает в CurrentLOD значение ESoundscapeLOD::LOD1
840   Записывает в ColorPointDensity значение ColorPointDensity + ColorPointHashMapLOD1->NumColorPointsInCell(Location, ColorPoint)
842 Иначе
842   Если (RelativeLocation.Length() < LOD2ColorPointHashDistance)
844     Записывает в CurrentLOD значение ESoundscapeLOD::LOD2
846     Записывает в ColorPointDensity значение ColorPointDensity + ColorPointHashMapLOD2->NumColorPointsInCell(Location, ColorPoint)
848   Иначе
850     Записывает в CurrentLOD значение ESoundscapeLOD::LOD3
852     Записывает в ColorPointDensity значение ColorPointDensity + ColorPointHashMapLOD3->NumColorPointsInCell(Location, ColorPoint)
856 Записывает в ColorPointDensity значение ColorPointDensity + ActiveColorPointHashMap->NumColorPointsInCell(Location, ColorPoint)
859 Если (ColorPointHashMapCollections.Num() > 0)
861   Цикл — for (auto It = ColorPointHashMapCollections.CreateConstIterator(); It; ++It)
863     Если (It)
865       Объявляет — USoundscapeColorPointHashMapCollection* HashMapCollection = *It;
867       Если (HashMapCollection)
869         Записывает в ColorPointDensity значение ColorPointDensity + HashMapCollection->GetColorPointHashMapCollectionDensity(Location, ColorPoint, CurrentLOD)
876 Возвращает ColorPointDensity
```

<a id="sym-747174"></a>

## USoundscapeSubsystem::AddColorPointHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 879 · function

```
void USoundscapeSubsystem::AddColorPointHashMapCollection(USoundscapeColorPointHashMapCollection * ColorPointHashMapCollection)
```

AST · строки 879–885

```
881 Если (ColorPointHashMapCollection)
883   Вызывает ColorPointHashMapCollections.Add(ColorPointHashMapCollection)
```

<a id="sym-747175"></a>

## USoundscapeSubsystem::RemoveColorPointHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 887 · function

```
bool USoundscapeSubsystem::RemoveColorPointHashMapCollection(USoundscapeColorPointHashMapCollection * ColorPointHashMapCollection)
```

AST · строки 887–897

```
889 Если (ColorPointHashMapCollection)
891   Вызывает ColorPointHashMapCollections.RemoveSingleSwap(ColorPointHashMapCollection, EAllowShrinking::Yes)
893   Возвращает true
896 Возвращает false
```

<a id="sym-747176"></a>

## USoundscapeSubsystem::DrawDebugCell

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 899 · function

```
void USoundscapeSubsystem::DrawDebugCell(FVector Location,bool bSuccess)
```

AST · строки 899–943

```
901 Если (bDebugMode)
903   Объявляет — FVector ListenerLocation;
904   Объявляет — TPair<FVector, FVector> BoxDimensions;
906   Если (UWorld* World = GetWorld())
908     Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
911       Объявляет — TArray<FListenerProxy>& ListenerProxies = AudioDevice->ListenerProxies;
914       Если (ListenerProxies.Num())
917         Объявляет — FTransform& ListenerTransform = ListenerProxies[0].Transform;
918         Записывает в ListenerLocation значение ListenerTransform.GetLocation()
924   Объявляет — FVector RelativeLocation = Location - ListenerLocation;
927   Если (RelativeLocation.Length() < LOD1ColorPointHashDistance)
929     Записывает в BoxDimensions значение CalculateDebugCellDimensions(Location, ESoundscapeLOD::LOD1)
931   Иначе
931     Если (RelativeLocation.Length() < LOD2ColorPointHashDistance)
933       Записывает в BoxDimensions значение CalculateDebugCellDimensions(Location, ESoundscapeLOD::LOD2)
935     Иначе
937       Записывает в BoxDimensions значение CalculateDebugCellDimensions(Location, ESoundscapeLOD::LOD3)
940   Объявляет — FColor BoxColor = bSuccess ? FColor::Green : FColor::Red;
941   Вызывает DrawDebugBox(GetWorld(), BoxDimensions.Key, BoxDimensions.Value * 0.5f, BoxColor, false, 5.0f, '\000', 5.0f)
```

<a id="sym-747177"></a>

## USoundscapeSubsystem::CalculateDebugCellDimensions

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 945 · function

```
TPair<FVector,FVector> USoundscapeSubsystem::CalculateDebugCellDimensions(FVector Location,ESoundscapeLOD SoundscapeLOD)
```

AST · строки 945–973

```
947 Объявляет — USoundscapeColorPointHashMap* LODHashMap = nullptr;
948 Объявляет — TPair<FVector, FVector> BoxResults = { FVector::ZeroVector, FVector::ZeroVector };
951 Выбор ветви — switch (SoundscapeLOD)
953   Ветка ESoundscapeLOD::LOD1
954     Записывает в LODHashMap значение ColorPointHashMapLOD1
955     Выходит из ближайшего цикла или switch — break;
956   Ветка ESoundscapeLOD::LOD2
957     Записывает в LODHashMap значение ColorPointHashMapLOD2
958     Выходит из ближайшего цикла или switch — break;
959   Ветка ESoundscapeLOD::LOD3
960     Записывает в LODHashMap значение ColorPointHashMapLOD3
963 Если (LODHashMap)
965   Объявляет — FVector BoxCenter = LODHashMap->GetHashCellCenterpoint(Location);
966   Объявляет — float BoxWidth = LODHashMap->GetHashCellWidth();
968   Записывает в BoxResults.Key значение BoxCenter
969   Записывает в BoxResults.Value значение FVector(BoxWidth, BoxWidth, BoxWidth)
972 Возвращает BoxResults
```

<a id="sym-747178"></a>

## USoundscapeSubsystem::AddActiveColorPoint

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 975 · function

```
void USoundscapeSubsystem::AddActiveColorPoint(const USoundscapeColorPointComponent * SoundscapeColorPointComponent)
```

AST · строки 975–981

```
977 Если (SoundscapeColorPointComponent)
979   Вызывает ActiveSoundscapeColorPointComponents.AddUnique(SoundscapeColorPointComponent)
```

<a id="sym-747179"></a>

## USoundscapeSubsystem::RemoveActiveColorPoint

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 983 · function

```
void USoundscapeSubsystem::RemoveActiveColorPoint(const USoundscapeColorPointComponent * SoundscapeColorPointComponent)
```

AST · строки 983–989

```
985 Если (SoundscapeColorPointComponent)
987   Вызывает ActiveSoundscapeColorPointComponents.RemoveSingleSwap(SoundscapeColorPointComponent, EAllowShrinking::Yes)
```

<a id="sym-747180"></a>

## USoundscapeSubsystem::UpdateState

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 991 · function

```
void USoundscapeSubsystem::UpdateState()
```

AST · строки 991–1049

```
994 Объявляет — decltype(ActivePalettes) ActivePalettesToKeep;
997 Перебор — for (const TPair<USoundscapePalette*, UActiveSoundscapePalette*> ActiveSoundscapePalettePair : ActivePalettes)
999   Объявляет — USoundscapePalette* SoundscapePalette = ActiveSoundscapePalettePair.Key;
1000   Объявляет — UActiveSoundscapePalette* ActiveSoundscapePalette = ActiveSoundscapePalettePair.Value;
1002   Если (SoundscapePalette && ActiveSoundscapePalette)
1004     Если (SoundscapePalette->SoundscapePalettePlaybackConditions.IsEmpty() || SoundscapePalette->SoundscapePalettePlaybackConditions.Matches(SubsystemState))
1006       Вызывает ActivePalettesToKeep.Add(SoundscapePalette, ActiveSoundscapePalette)
1008     Иначе
1010       Вызывает ActiveSoundscapePalette->Stop()
1012       Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Soundscape Palette %ls stopped", *ActiveSoundscapePalette->GetFullName())
1018 Вызывает ActivePalettes.Empty()
1019 Вызывает ActivePalettes.Append(ActivePalettesToKeep)
1022 Цикл — for (auto PaletteIterator = LoadedPaletteCollectionSet.CreateConstIterator(); PaletteIterator; ++PaletteIterator)
1024   Если (USoundscapePalette* SoundscapePalette = *PaletteIterator)
1027     Если ((SoundscapePalette->SoundscapePalettePlaybackConditions.IsEmpty() || SoundscapePalette->SoundscapePalettePlaybackConditions.Matches(SubsystemState)) && ActivePalettes.Contains(SoundscapePalette) == false)
1029       Объявляет — UWorld* World = GetWorld();
1031       Если (World)
1034         Объявляет — UActiveSoundscapePalette* ActiveSoundscapePalette = NewObject<UActiveSoundscapePalette>(World);
1037         Вызывает ActiveSoundscapePalette->InitializeSettings(World, SoundscapePalette)
1039         Вызывает ActiveSoundscapePalette->Play()
1041         Вызывает UE_LOGF(LogSoundscapeSubsystem, Verbose, "Soundscape Palette %ls started", *ActiveSoundscapePalette->GetFullName())
1043         Вызывает ActivePalettes.Add(SoundscapePalette, ActiveSoundscapePalette)
```

<a id="sym-747181"></a>

## USoundscapeSubsystem::UpdateColorPointHashMap

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 1051 · function

```
void USoundscapeSubsystem::UpdateColorPointHashMap(USoundscapeColorPointHashMap & SoundscapeColorPointHashMap)
```

AST · строки 1051–1072

```
1054 Вызывает SoundscapeColorPointHashMap.ClearHash()
1057 Объявляет — TArray<FSoundscapeColorPointCollection> ColorPointCollectionArray;
1060 Вызывает ColorPointCollections.GenerateValueArray(ColorPointCollectionArray)
1063 Цикл — for (auto Collection = ColorPointCollectionArray.CreateConstIterator(); Collection; ++Collection)
1066   Цикл — for (auto ColorPointVectorArray = Collection->ColorPointCollection.CreateConstIterator(); ColorPointVectorArray; ++ColorPointVectorArray)
1069     Вызывает SoundscapeColorPointHashMap.AddColorPointArrayToHash(ColorPointVectorArray->Locations, ColorPointVectorArray->ColorPoint)
```

<a id="sym-747182"></a>

## USoundscapeSubsystem::UpdateActiveColorPointHashMap

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 1074 · function

```
void USoundscapeSubsystem::UpdateActiveColorPointHashMap()
```

AST · строки 1074–1102

```
1076 Вызывает ActiveColorPointHashMap->ClearHash()
1078 Цикл — for (auto It = ActiveSoundscapeColorPointComponents.CreateConstIterator(); It; ++It)
1080   Если (It)
1082     Если (const USoundscapeColorPointComponent* ActiveColorPointComponent = *It)
1084       Объявляет — FVector ColorPointLocation;
1085       Объявляет — FGameplayTag ColorPointValue;
1087       Вызывает ActiveColorPointComponent->GetInfo(ColorPointValue, ColorPointLocation)
1089       Вызывает ActiveColorPointHashMap->AddColorPointToHash(ColorPointLocation, ColorPointValue)
1095 Объявляет — float DelayTime = FMath::Max(0.2f, ActiveColorPointHashUpdateTimeSeconds);
1097 Если (UWorld* World = GetWorld())
1100   Вызывает World->GetTimerManager().SetTimer(ActiveColorPointUpdateTimer, this, &USoundscapeSubsystem::UpdateActiveColorPointHashMap, DelayTime)
```

<a id="sym-747183"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Soundscape/Source/SoundScape/Private/SoundscapeSubsystem.cpp, строка 1104 · prototype

```
DEFINE_LOG_CATEGORY(LogSoundscapeSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-747184"></a>

## USoundscapeBPFunctionLibrary::SpawnSoundscapeColor

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScape.h, строка 19 · prototype

```
bool USoundscapeBPFunctionLibrary::SpawnSoundscapeColor(UObject * WorldContextObject,class USoundscapeColor * SoundscapeColorIn,UActiveSoundscapeColor * & ActiveSoundscapeColor)
```

[Разбор связанной реализации](symbols-0748.md#sym-747102)

Комментарий исходника

```
Spawns, but does not play, a new Soundscape Elemental Agent. Returns true if spawn was successful. "Play" can be called on the resulting Active Soundscape Color
```

<a id="sym-747185"></a>

## USoundscapeBPFunctionLibrary::SpawnSoundscapePalette

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScape.h, строка 23 · prototype

```
bool USoundscapeBPFunctionLibrary::SpawnSoundscapePalette(UObject * WorldContextObject,class USoundscapePalette * SoundscapePaletteIn,UActiveSoundscapePalette * & SoundscapePaletteAgentsOut)
```

[Разбор связанной реализации](symbols-0748.md#sym-747103)

Комментарий исходника

```
Spawns a new Soundscape Palette Agent. Returns true if spawn was successful.
```

<a id="sym-747186"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapeModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSoundscape,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-747187"></a>

## FSoundscapeModule::StartupModule

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapeModule.h, строка 15 · prototype

```
void FSoundscapeModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-747188"></a>

## FSoundscapeModule::ShutdownModule

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapeModule.h, строка 16 · prototype

```
void FSoundscapeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747106)

<a id="sym-747189"></a>

## USoundscapePalette::USoundscapePalette

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapePalette.h, строка 48 · prototype

```
USoundscapePalette::USoundscapePalette()
```

[Разбор связанной реализации](symbols-0748.md#sym-747107)

<a id="sym-747190"></a>

## USoundscapePalette::PostLoad

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapePalette.h, строка 58 · prototype

```
void USoundscapePalette::PostLoad()
```

[Разбор связанной реализации](symbols-0748.md#sym-747108)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-747191"></a>

## USoundscapePalette::Serialize

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapePalette.h, строка 59 · prototype

```
void USoundscapePalette::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0748.md#sym-747109)

<a id="sym-747192"></a>

## UActiveSoundscapePalette::InitializeSettings

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapePalette.h, строка 70 · prototype

```
void UActiveSoundscapePalette::InitializeSettings(UObject * WorldContextObject,USoundscapePalette * SoundscapePalette)
```

[Разбор связанной реализации](symbols-0748.md#sym-747110)

<a id="sym-747193"></a>

## UActiveSoundscapePalette::Play

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapePalette.h, строка 73 · prototype

```
void UActiveSoundscapePalette::Play()
```

[Разбор связанной реализации](symbols-0748.md#sym-747111)

<a id="sym-747194"></a>

## UActiveSoundscapePalette::Stop

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundScapePalette.h, строка 76 · prototype

```
void UActiveSoundscapePalette::Stop()
```

[Разбор связанной реализации](symbols-0748.md#sym-747112)

<a id="sym-747195"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSoundscapeColorParameterChanges,const class USoundscapeColor *,SoundscapeColor)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSoundscapeColorParameterChanges,const class USoundscapeColor *,SoundscapeColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-747196"></a>

## USoundscapeColor::USoundscapeColor

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 259 · prototype

```
USoundscapeColor::USoundscapeColor()
```

[Разбор связанной реализации](symbols-0748.md#sym-747113)

<a id="sym-747197"></a>

## USoundscapeColor::PostLoad

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 262 · prototype

```
void USoundscapeColor::PostLoad()
```

[Разбор связанной реализации](symbols-0748.md#sym-747114)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-747198"></a>

## USoundscapeColor::Serialize

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 263 · prototype

```
void USoundscapeColor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0748.md#sym-747115)

<a id="sym-747199"></a>

## USoundscapeColor::PostEditChangeProperty

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 266 · prototype

```
void USoundscapeColor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0748.md#sym-747116)

<a id="sym-747200"></a>

## UActiveSoundscapeColorVoice::BeginDestroy

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 308 · prototype

```
void UActiveSoundscapeColorVoice::BeginDestroy()
```

[Разбор связанной реализации](symbols-0748.md#sym-747117)

Комментарий исходника

```
~UObject Interface
```

<a id="sym-747201"></a>

## UActiveSoundscapeColorVoice::StopLimitedDurationVoice

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 322 · prototype

```
void UActiveSoundscapeColorVoice::StopLimitedDurationVoice(float FadeOutTime)
```

[Разбор связанной реализации](symbols-0748.md#sym-747118)

Комментарий исходника

```
Limited duration timer
```

<a id="sym-747202"></a>

## UActiveSoundscapeColor::BeginDestroy

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 333 · prototype

```
void UActiveSoundscapeColor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0748.md#sym-747119)

Комментарий исходника

```
~UObject Interface
```

<a id="sym-747203"></a>

## UActiveSoundscapeColor::SetParameterValues

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 337 · prototype

```
void UActiveSoundscapeColor::SetParameterValues(const USoundscapeColor * SoundscapeColor)
```

[Разбор связанной реализации](symbols-0748.md#sym-747120)

Комментарий исходника

```
Initializes parameters based on SoundscapeColor settings
```

<a id="sym-747204"></a>

## UActiveSoundscapeColor::BindToParameterChangeDelegate

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 345 · prototype

```
void UActiveSoundscapeColor::BindToParameterChangeDelegate(USoundscapeColor * SoundscapeColor)
```

[Разбор связанной реализации](symbols-0748.md#sym-747121)

Комментарий исходника

```
Setup to bind to parameter change delegate
```

<a id="sym-747205"></a>

## UActiveSoundscapeColor::OnSoundscapeColorParameterChange

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 349 · prototype

```
void UActiveSoundscapeColor::OnSoundscapeColorParameterChange(const USoundscapeColor * SoundscapeColor)
```

[Разбор связанной реализации](symbols-0748.md#sym-747122)

Комментарий исходника

```
Function bound to the Parameter change delegate
```

<a id="sym-747206"></a>

## UActiveSoundscapeColor::PlayNative

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 390 · prototype

```
void UActiveSoundscapeColor::PlayNative()
```

[Разбор связанной реализации](symbols-0748.md#sym-747123)

Комментарий исходника

```
Native play function
```

<a id="sym-747207"></a>

## UActiveSoundscapeColor::StopNative

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 393 · prototype

```
void UActiveSoundscapeColor::StopNative()
```

[Разбор связанной реализации](symbols-0748.md#sym-747124)

Комментарий исходника

```
Native stop function
```

<a id="sym-747208"></a>

## UActiveSoundscapeColor::Play

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 397 · prototype

```
void UActiveSoundscapeColor::Play(float ColorVolume=1.0f,float ColorPitch=1.0f,float ColorFadeInTime=1.0f)
```

[Разбор связанной реализации](symbols-0748.md#sym-747125)

Комментарий исходника

```
Play Active Soundscape Color
```

<a id="sym-747209"></a>

## UActiveSoundscapeColor::Stop

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 401 · prototype

```
void UActiveSoundscapeColor::Stop(float ColorFadeOutTime=1.0f)
```

[Разбор связанной реализации](symbols-0748.md#sym-747126)

Комментарий исходника

```
Stop Active Soundscape Color
```

<a id="sym-747210"></a>

## UActiveSoundscapeColor::IsPlaying

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 405 · prototype

```
bool UActiveSoundscapeColor::IsPlaying()
```

[Разбор связанной реализации](symbols-0748.md#sym-747127)

Комментарий исходника

```
Is playing
```

<a id="sym-747211"></a>

## UActiveSoundscapeColor::UpdateSoundscapeColor

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 409 · prototype

```
void UActiveSoundscapeColor::UpdateSoundscapeColor()
```

[Разбор связанной реализации](symbols-0748.md#sym-747128)

Комментарий исходника

```
Timer Update Call
```

<a id="sym-747212"></a>

## UActiveSoundscapeColor::SpawnSoundByTrace

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 417 · prototype

```
FTraceHandle UActiveSoundscapeColor::SpawnSoundByTrace()
```

[Разбор связанной реализации](symbols-0748.md#sym-747129)

Комментарий исходника

```
Call an async trace
```

<a id="sym-747213"></a>

## UActiveSoundscapeColor::OnTraceCompleted

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 420 · prototype

```
void UActiveSoundscapeColor::OnTraceCompleted(const FTraceHandle & Handle,FTraceDatum & Data)
```

[Разбор связанной реализации](symbols-0748.md#sym-747130)

Комментарий исходника

```
Function called on completion of trace
```

<a id="sym-747214"></a>

## UActiveSoundscapeColor::StartPlaying

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 427 · prototype

```
void UActiveSoundscapeColor::StartPlaying()
```

[Разбор связанной реализации](symbols-0748.md#sym-747131)

Комментарий исходника

```
Internal begin playing and bind FTimer Delegate set first time delays
```

<a id="sym-747215"></a>

## UActiveSoundscapeColor::StopPlaying

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 430 · prototype

```
void UActiveSoundscapeColor::StopPlaying()
```

[Разбор связанной реализации](symbols-0748.md#sym-747132)

Комментарий исходника

```
Internal stop playing, tear down FTimer delegate, etc.
```

<a id="sym-747216"></a>

## UActiveSoundscapeColor::Update

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 433 · prototype

```
void UActiveSoundscapeColor::Update()
```

[Разбор связанной реализации](symbols-0748.md#sym-747133)

Комментарий исходника

```
Internal update call
```

<a id="sym-747217"></a>

## UActiveSoundscapeColor::CalculateSpawnParams

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 436 · prototype

```
void UActiveSoundscapeColor::CalculateSpawnParams()
```

[Разбор связанной реализации](symbols-0748.md#sym-747134)

Комментарий исходника

```
Calculate spawning parameters
```

<a id="sym-747218"></a>

## UActiveSoundscapeColor::EvaluateColorPointDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 439 · prototype

```
bool UActiveSoundscapeColor::EvaluateColorPointDensity()
```

[Разбор связанной реализации](symbols-0748.md#sym-747135)

Комментарий исходника

```
Evaluate color point density meets threshold, returns true if evaluation passes or if we are not filtering by color point density
```

<a id="sym-747219"></a>

## UActiveSoundscapeColor::SpawnSoundscapeColorVoice

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColor.h, строка 442 · prototype

```
void UActiveSoundscapeColor::SpawnSoundscapeColorVoice()
```

[Разбор связанной реализации](symbols-0748.md#sym-747136)

Комментарий исходника

```
Spawn a Color Voice
```

<a id="sym-747220"></a>

## USoundscapeColorPointComponent::USoundscapeColorPointComponent

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColorPoint.h, строка 41 · prototype

```
USoundscapeColorPointComponent::USoundscapeColorPointComponent()
```

[Разбор связанной реализации](symbols-0748.md#sym-747137)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-747221"></a>

## USoundscapeColorPointComponent::GetInfo

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColorPoint.h, строка 48 · prototype

```
void USoundscapeColorPointComponent::GetInfo(FGameplayTag & ColorPoint,FVector & Location) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747138)

Комментарий исходника

```
Outputs information about this Active Color Point (Color Point value and Location of Parent Actor)
```

<a id="sym-747222"></a>

## USoundscapeColorPointComponent::BeginPlay

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColorPoint.h, строка 52 · prototype

```
void USoundscapeColorPointComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0748.md#sym-747139)

Комментарий исходника

```
Called when the game starts
```

<a id="sym-747223"></a>

## USoundscapeColorPointComponent::EndPlay

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeColorPoint.h, строка 55 · prototype

```
void USoundscapeColorPointComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0748.md#sym-747140)

Комментарий исходника

```
Called when the game ends
```

<a id="sym-747224"></a>

## USoundscapeSettings::GetCategoryName

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSettings.h, строка 58 · function

```
FName USoundscapeSettings::GetCategoryName() const
```

AST · строки 58–58

```
58 Возвращает FName(TEXT("Game"))
```

<a id="sym-747225"></a>

## USoundscapeSettings::GetSectionText

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSettings.h, строка 60 · function

```
FText USoundscapeSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "SoundscapePlugin", "SoundscapeSettingsSection", "Soundscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает NSLOCTEXT("SoundscapePlugin", "SoundscapeSettingsSection", "Soundscape")
```

<a id="sym-747226"></a>

## USoundscapeSettings::PostEditChangeProperty

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSettings.h, строка 66 · prototype

```
void USoundscapeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0748.md#sym-747142)

<a id="sym-747227"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSoundscapeSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-747228"></a>

## USoundscapeColorPointHashMap::InitializeHash

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 73 · prototype

```
void USoundscapeColorPointHashMap::InitializeHash(float HashCellSizeIn,FVector GridCenterIn)
```

[Разбор связанной реализации](symbols-0748.md#sym-747144)

Комментарий исходника

```
Clears and initializes hash map, sizes grid to HashCellWidth in Uunits
```

<a id="sym-747229"></a>

## USoundscapeColorPointHashMap::ClearHash

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 77 · prototype

```
void USoundscapeColorPointHashMap::ClearHash()
```

[Разбор связанной реализации](symbols-0748.md#sym-747145)

Комментарий исходника

```
Clears hash map
```

<a id="sym-747230"></a>

## USoundscapeColorPointHashMap::NumColorPointsInCell

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 81 · prototype

```
int32 USoundscapeColorPointHashMap::NumColorPointsInCell(const FVector & Location,const FGameplayTag ColorPoint)
```

[Разбор связанной реализации](symbols-0748.md#sym-747146)

Комментарий исходника

```
Returns the number of ColorPoints in a Cell containing the Location
```

<a id="sym-747231"></a>

## USoundscapeColorPointHashMap::AddColorPointToHash

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 85 · prototype

```
bool USoundscapeColorPointHashMap::AddColorPointToHash(const FVector & Location,const FGameplayTag ColorPoint)
```

[Разбор связанной реализации](symbols-0748.md#sym-747147)

Комментарий исходника

```
Returns true if ColorPoint added to hash, false if failed (likely location is out of Hash Bounds)
```

<a id="sym-747232"></a>

## USoundscapeColorPointHashMap::AddColorPointArrayToHash

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 89 · prototype

```
void USoundscapeColorPointHashMap::AddColorPointArrayToHash(const TArray<FVector> & Locations,const FGameplayTag ColorPoint)
```

[Разбор связанной реализации](symbols-0748.md#sym-747148)

Комментарий исходника

```
Returns true if ColorPoint added to hash, false if failed (likely location is out of Hash Bounds)
```

<a id="sym-747233"></a>

## USoundscapeColorPointHashMap::CalculateHashIndex

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 93 · prototype

```
uint64 USoundscapeColorPointHashMap::CalculateHashIndex(const FVector & Location)
```

[Разбор связанной реализации](symbols-0748.md#sym-747149)

Комментарий исходника

```
Calculates Hash Index
```

<a id="sym-747234"></a>

## USoundscapeColorPointHashMap::SetGridCenterpoint

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 97 · prototype

```
void USoundscapeColorPointHashMap::SetGridCenterpoint(const FVector & Location)
```

[Разбор связанной реализации](symbols-0748.md#sym-747150)

Комментарий исходника

```
Sets ceterpoint of grid to Location
```

<a id="sym-747235"></a>

## USoundscapeColorPointHashMap::GetHashMapColorPointDensitySummary

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 99 · prototype

```
TMap<FGameplayTag,int32> USoundscapeColorPointHashMap::GetHashMapColorPointDensitySummary()
```

[Разбор связанной реализации](symbols-0748.md#sym-747151)

<a id="sym-747236"></a>

## USoundscapeColorPointHashMap::GetColorPointDensityMap

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 103 · prototype

```
USoundscapeColorPointHashCellDensity * USoundscapeColorPointHashMap::GetColorPointDensityMap(FGameplayTag ColorPoint)
```

[Разбор связанной реализации](symbols-0748.md#sym-747152)

Комментарий исходника

```
Returns ColorPointDensityMap from Hash Map given a Color Point
```

<a id="sym-747237"></a>

## USoundscapeColorPointHashMap::GetHashCellCenterpoint

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 139 · prototype

```
const FVector USoundscapeColorPointHashMap::GetHashCellCenterpoint(FVector Location)
```

[Разбор связанной реализации](symbols-0748.md#sym-747153)

<a id="sym-747238"></a>

## USoundscapeColorPointHashMap::GetHashCellWidth

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 140 · prototype

```
const float USoundscapeColorPointHashMap::GetHashCellWidth()
```

[Разбор связанной реализации](symbols-0748.md#sym-747154)

<a id="sym-747239"></a>

## USoundscapeColorPointHashMapCollection::InitializeCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 158 · prototype

```
void USoundscapeColorPointHashMapCollection::InitializeCollection()
```

[Разбор связанной реализации](symbols-0748.md#sym-747155)

<a id="sym-747240"></a>

## USoundscapeColorPointHashMapCollection::AddColorPointArrayToHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 160 · prototype

```
void USoundscapeColorPointHashMapCollection::AddColorPointArrayToHashMapCollection(const TArray<FVector> & Locations,const FGameplayTag ColorPoint)
```

[Разбор связанной реализации](symbols-0748.md#sym-747156)

<a id="sym-747241"></a>

## USoundscapeColorPointHashMapCollection::ClearColorPointHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 162 · prototype

```
void USoundscapeColorPointHashMapCollection::ClearColorPointHashMapCollection()
```

[Разбор связанной реализации](symbols-0748.md#sym-747157)

<a id="sym-747242"></a>

## USoundscapeColorPointHashMapCollection::GetColorPointHashMapCollectionDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 164 · prototype

```
int32 USoundscapeColorPointHashMapCollection::GetColorPointHashMapCollectionDensity(const FVector Location,const FGameplayTag ColorPoint,const ESoundscapeLOD SoundscapeLOD)
```

[Разбор связанной реализации](symbols-0748.md#sym-747158)

<a id="sym-747243"></a>

## USoundscapeColorPointHashMapCollection::CalculateTotalColorPointDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 167 · prototype

```
void USoundscapeColorPointHashMapCollection::CalculateTotalColorPointDensity(TMap<FGameplayTag,int32> & TotalHashMapColorPointDensity,ESoundscapeLOD SoundscapeLOD)
```

[Разбор связанной реализации](symbols-0748.md#sym-747159)

<a id="sym-747244"></a>

## USoundscapeSubsystem::Initialize

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 211 · prototype

```
void USoundscapeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0748.md#sym-747160)

Комментарий исходника

```
Begin USubsystem
```

<a id="sym-747245"></a>

## USoundscapeSubsystem::Deinitialize

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 212 · prototype

```
void USoundscapeSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0748.md#sym-747161)

<a id="sym-747246"></a>

## USoundscapeSubsystem::ShouldCreateSubsystem

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 213 · prototype

```
bool USoundscapeSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747162)

<a id="sym-747247"></a>

## USoundscapeSubsystem::SetState

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 221 · prototype

```
void USoundscapeSubsystem::SetState(FGameplayTag SoundscapeState)
```

[Разбор связанной реализации](symbols-0748.md#sym-747163)

<a id="sym-747248"></a>

## USoundscapeSubsystem::ClearState

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 224 · prototype

```
void USoundscapeSubsystem::ClearState(FGameplayTag SoundscapeState)
```

[Разбор связанной реализации](symbols-0748.md#sym-747164)

<a id="sym-747249"></a>

## USoundscapeSubsystem::RestartSoundscape

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 227 · prototype

```
void USoundscapeSubsystem::RestartSoundscape()
```

[Разбор связанной реализации](symbols-0748.md#sym-747165)

<a id="sym-747250"></a>

## USoundscapeSubsystem::AddPaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 230 · prototype

```
bool USoundscapeSubsystem::AddPaletteCollection(FName PaletteCollectionName,FSoundscapePaletteCollection PaletteCollection)
```

[Разбор связанной реализации](symbols-0748.md#sym-747166)

<a id="sym-747251"></a>

## USoundscapeSubsystem::RemovePaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 233 · prototype

```
bool USoundscapeSubsystem::RemovePaletteCollection(FName PaletteCollectionName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747167)

<a id="sym-747252"></a>

## USoundscapeSubsystem::LoadPaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 250 · prototype

```
bool USoundscapeSubsystem::LoadPaletteCollection(FName PaletteCollectionName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747168)

Комментарий исходника

```
Start Asynchronous Loading
```

<a id="sym-747253"></a>

## USoundscapeSubsystem::CompleteAsyncLoading

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 251 · prototype

```
void USoundscapeSubsystem::CompleteAsyncLoading(FName PaletteCollectionName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747169)

<a id="sym-747254"></a>

## USoundscapeSubsystem::UnloadPaletteCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 255 · prototype

```
bool USoundscapeSubsystem::UnloadPaletteCollection(FName PaletteCollectionName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747170)

<a id="sym-747255"></a>

## USoundscapeSubsystem::UpdateState

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 257 · prototype

```
void USoundscapeSubsystem::UpdateState()
```

[Разбор связанной реализации](symbols-0748.md#sym-747180)

<a id="sym-747256"></a>

## USoundscapeSubsystem::AddColorPointCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 267 · prototype

```
void USoundscapeSubsystem::AddColorPointCollection(FName ColorPointCollectionName,FSoundscapeColorPointCollection ColorPointCollection)
```

[Разбор связанной реализации](symbols-0748.md#sym-747171)

Комментарий исходника

```
Add a Color Point Collection to the Subsystem, returns true if successful
```

<a id="sym-747257"></a>

## USoundscapeSubsystem::RemoveColorPointCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 271 · prototype

```
bool USoundscapeSubsystem::RemoveColorPointCollection(FName ColorPointCollectionName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747172)

Комментарий исходника

```
Remove a Color Point Collection from the Subsystem, returns true if successful
```

<a id="sym-747258"></a>

## USoundscapeSubsystem::CheckColorPointDensity

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 275 · prototype

```
int32 USoundscapeSubsystem::CheckColorPointDensity(FVector Location,FGameplayTag ColorPoint)
```

[Разбор связанной реализации](symbols-0748.md#sym-747173)

Комментарий исходника

```
Check Color Point Density for a Location Cell
```

<a id="sym-747259"></a>

## USoundscapeSubsystem::AddColorPointHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 278 · prototype

```
void USoundscapeSubsystem::AddColorPointHashMapCollection(USoundscapeColorPointHashMapCollection * ColorPointHashMapCollection)
```

[Разбор связанной реализации](symbols-0748.md#sym-747174)

Комментарий исходника

```
Add Hash Map Collection
```

<a id="sym-747260"></a>

## USoundscapeSubsystem::RemoveColorPointHashMapCollection

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 281 · prototype

```
bool USoundscapeSubsystem::RemoveColorPointHashMapCollection(USoundscapeColorPointHashMapCollection * ColorPointHashMapCollection)
```

[Разбор связанной реализации](symbols-0748.md#sym-747175)

Комментарий исходника

```
Add Hash Map Collection
```

<a id="sym-747261"></a>

## USoundscapeSubsystem::DrawDebugCell

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 284 · prototype

```
void USoundscapeSubsystem::DrawDebugCell(FVector Location,bool bSuccess)
```

[Разбор связанной реализации](symbols-0748.md#sym-747176)

Комментарий исходника

```
Draw Debug Cell
```

<a id="sym-747262"></a>

## USoundscapeSubsystem::CalculateDebugCellDimensions

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 287 · prototype

```
TPair<FVector,FVector> USoundscapeSubsystem::CalculateDebugCellDimensions(FVector Location,ESoundscapeLOD SoundscapeLOD)
```

[Разбор связанной реализации](symbols-0748.md#sym-747177)

Комментарий исходника

```
Calculate Debug Cell Dimensions
```

<a id="sym-747263"></a>

## USoundscapeSubsystem::AddActiveColorPoint

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 290 · prototype

```
void USoundscapeSubsystem::AddActiveColorPoint(const USoundscapeColorPointComponent * SoundscapeColorPointComponent)
```

[Разбор связанной реализации](symbols-0748.md#sym-747178)

Комментарий исходника

```
Add Active Color Point
```

<a id="sym-747264"></a>

## USoundscapeSubsystem::RemoveActiveColorPoint

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 293 · prototype

```
void USoundscapeSubsystem::RemoveActiveColorPoint(const USoundscapeColorPointComponent * SoundscapeColorPointComponent)
```

[Разбор связанной реализации](symbols-0748.md#sym-747179)

Комментарий исходника

```
Remove Active Color Point
```

<a id="sym-747265"></a>

## USoundscapeSubsystem::UpdateColorPointHashMap

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 339 · prototype

```
void USoundscapeSubsystem::UpdateColorPointHashMap(USoundscapeColorPointHashMap & SoundscapeColorPointHashMap)
```

[Разбор связанной реализации](symbols-0748.md#sym-747181)

Комментарий исходника

```
Update Hash Map
```

<a id="sym-747266"></a>

## USoundscapeSubsystem::UpdateActiveColorPointHashMap

Plugins/Runtime/Soundscape/Source/SoundScape/Public/SoundscapeSubsystem.h, строка 342 · prototype

```
void USoundscapeSubsystem::UpdateActiveColorPointHashMap()
```

[Разбор связанной реализации](symbols-0748.md#sym-747182)

Комментарий исходника

```
Update Active Hash Map
```

<a id="sym-747267"></a>

## UAssetDefinition_SoundScapeColor::GetAssetDisplayName

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapeColor.h, строка 14 · function

```
FText UAssetDefinition_SoundScapeColor::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundscapeColor", "Soundscape Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundscapeColor", "Soundscape Color")
```

<a id="sym-747268"></a>

## UAssetDefinition_SoundScapeColor::GetAssetColor

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapeColor.h, строка 15 · function

```
FLinearColor UAssetDefinition_SoundScapeColor::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 175, 175. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(0, 175, 175)
```

<a id="sym-747269"></a>

## UAssetDefinition_SoundScapeColor::GetAssetClass

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapeColor.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundScapeColor::GetAssetClass() const
```

Возвращает результат USoundscapeColor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает USoundscapeColor::StaticClass()
```

<a id="sym-747270"></a>

## UAssetDefinition_SoundScapeColor::GetAssetCategories

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapeColor.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundScapeColor::GetAssetCategories() const
```

AST · строки 17–26

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundscapeColorSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundscapeColorSubMenuSection", "SoundScape"), ECategoryMenuType::Section)) };
25 Возвращает Categories
```

<a id="sym-747271"></a>

## UAssetDefinition_SoundScapePalette::GetAssetDisplayName

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapePalette.h, строка 14 · function

```
FText UAssetDefinition_SoundScapePalette::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SoundScapePalette", "Soundscape Palette". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundScapePalette", "Soundscape Palette")
```

<a id="sym-747272"></a>

## UAssetDefinition_SoundScapePalette::GetAssetColor

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapePalette.h, строка 15 · function

```
FLinearColor UAssetDefinition_SoundScapePalette::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 125, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(0, 125, 255)
```

<a id="sym-747273"></a>

## UAssetDefinition_SoundScapePalette::GetAssetClass

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapePalette.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundScapePalette::GetAssetClass() const
```

Возвращает результат USoundscapePalette::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает USoundscapePalette::StaticClass()
```

<a id="sym-747274"></a>

## UAssetDefinition_SoundScapePalette::GetAssetCategories

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/AssetDefinition_SoundScapePalette.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundScapePalette::GetAssetCategories() const
```

AST · строки 17–26

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundScapePaletteSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_SoundScapePaletteSubMenuSection", "SoundScape"), ECategoryMenuType::Section)) };
25 Возвращает Categories
```

<a id="sym-747275"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundScapeEditorModule.cpp, строка 5 · function

```
IMPLEMENT_MODULE(FSoundscapeEditorModule,SoundscapeEditor)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-747276"></a>

## FSoundscapeEditorModule::ShutdownModule

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundScapeEditorModule.cpp, строка 11 · function

```
void FSoundscapeEditorModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-747277"></a>

## USoundscapePaletteFactory::USoundscapePaletteFactory

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundScapePaletteFactory.cpp, строка 6 · function

```
USoundscapePaletteFactory::USoundscapePaletteFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–14

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в SupportedClass значение USoundscapePalette::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditorImport значение false
13 Записывает в bEditAfterNew значение true
```

<a id="sym-747278"></a>

## USoundscapePaletteFactory::FactoryCreateNew

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundScapePaletteFactory.cpp, строка 16 · function

```
UObject * USoundscapePaletteFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–21

```
18 Объявляет — USoundscapePalette* SoundscapePalette = NewObject<USoundscapePalette>(InParent, Name, Flags);
20 Возвращает SoundscapePalette
```

<a id="sym-747279"></a>

## USoundscapePaletteFactory::FactoryCreateNew

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundScapePaletteFactory.h, строка 14 · prototype

```
UObject * USoundscapePaletteFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0748.md#sym-747278)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-747280"></a>

## USoundscapePaletteFactory::ShouldShowInNewMenu

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundScapePaletteFactory.h, строка 16 · function

```
bool USoundscapePaletteFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-747281"></a>

## USoundscapeColorFactory::USoundscapeColorFactory

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundscapeColorFactory.cpp, строка 6 · function

```
USoundscapeColorFactory::USoundscapeColorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–14

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в SupportedClass значение USoundscapeColor::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditorImport значение false
13 Записывает в bEditAfterNew значение true
```

<a id="sym-747282"></a>

## USoundscapeColorFactory::FactoryCreateNew

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundscapeColorFactory.cpp, строка 16 · function

```
UObject * USoundscapeColorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–21

```
18 Объявляет — USoundscapeColor* SoundscapeColor = NewObject<USoundscapeColor>(InParent, Name, Flags);
20 Возвращает SoundscapeColor
```

<a id="sym-747283"></a>

## USoundscapeColorFactory::FactoryCreateNew

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundscapeColorFactory.h, строка 14 · prototype

```
UObject * USoundscapeColorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0748.md#sym-747282)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-747284"></a>

## USoundscapeColorFactory::ShouldShowInNewMenu

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Private/SoundscapeColorFactory.h, строка 16 · function

```
bool USoundscapeColorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-747285"></a>

## FSoundscapeEditorModule::StartupModule

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Public/SoundScapeEditorModule.h, строка 14 · prototype

```
void FSoundscapeEditorModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-747286"></a>

## FSoundscapeEditorModule::ShutdownModule

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/Public/SoundScapeEditorModule.h, строка 15 · prototype

```
void FSoundscapeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747276)

<a id="sym-747287"></a>

## FSourceSpatializer::FSourceSpatializer

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 44 · function

```
FSourceSpatializer::FSourceSpatializer()
```

AST · строки 44–47

```
45 Пустое тело функции.
```

<a id="sym-747288"></a>

## FSourceSpatializer::FSourceSpatializer

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 49 · function

```
FSourceSpatializer::FSourceSpatializer(float InSampleRate)
```

AST · строки 49–75

```
52 Объявляет — const float MaxDelay = 0.5f;
53 Объявляет — const float EaseFactor = Audio::FExponentialEase::GetFactorForTau(InterpolationTauCVar, InSampleRate);
55 Вызывает LeftDelays.Reset()
56 Вызывает LeftDelays.AddDefaulted(2)
58 Вызывает RightDelays.Reset()
59 Вызывает RightDelays.AddDefaulted(2)
61 Перебор — for (Audio::FDelay& Delay : LeftDelays)
63   Вызывает Delay.Init(InSampleRate, MaxDelay)
64   Вызывает Delay.SetEaseFactor(EaseFactor)
67 Перебор — for (Audio::FDelay& Delay : RightDelays)
69   Вызывает Delay.Init(InSampleRate, MaxDelay)
70   Вызывает Delay.SetEaseFactor(EaseFactor)
73 Вызывает LeftGain.SetEaseFactor(EaseFactor)
74 Вызывает RightGain.SetEaseFactor(EaseFactor)
```

<a id="sym-747289"></a>

## FSourceSpatializer::~FSourceSpatializer

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 77 · function

```
FSourceSpatializer::~FSourceSpatializer()
```

AST · строки 77–81

```
80 Объявляет — FScopeLock ScopeLock(&DestructorCriticalSection);
```

<a id="sym-747290"></a>

## FSourceSpatializer::ProcessSource

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 83 · function

```
void FSourceSpatializer::ProcessSource(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 83–116

```
85 Если (!DestructorCriticalSection.TryLock())
87   Завершает вызов без значения
90 Ветка препроцессора — #if DEBUG_BYPASS_ITD
91   Вызывает FMemory::Memcpy(OutputData.AudioBuffer.GetData(), InputData.AudioBuffer->GetData(), OutputData.AudioBuffer.Num() * sizeof(float))
92   Ветка препроцессора — #else
93     Вызывает EvaluateGainDestinations(InputData)
94     Вызывает EvaluateDelayDestinations(InputData)
96     Объявляет — const float* InAudio = InputData.AudioBuffer->GetData();
97     Объявляет — float* OutAudio = OutputData.AudioBuffer.GetData();
99     Объявляет — const int32 NumInputChannels = InputData.NumChannels;
101     Объявляет — int32 OutFrameIndex = 0;
103     Цикл — for (int32 InFrameIndex = 0; InFrameIndex < InputData.AudioBuffer->Num(); InFrameIndex += NumInputChannels)
105       Цикл — for (int32 InChannelIndex = 0; InChannelIndex < NumInputChannels; InChannelIndex++)
107         Обновляет OutAudio[OutFrameIndex] операцией += с LeftDelays[InChannelIndex].ProcessAudioSample(InAudio[InFrameIndex + InChannelIndex]) * LeftGain.GetNextValue()
108         Обновляет OutAudio[OutFrameIndex + 1] операцией += с RightDelays[InChannelIndex].ProcessAudioSample(InAudio[InFrameIndex + InChannelIndex]) * RightGain.GetNextValue()
111       Обновляет OutFrameIndex операцией += с NumOutputChannels
115 Вызывает DestructorCriticalSection.Unlock()
```

<a id="sym-747291"></a>

## FSourceSpatializer::ZeroOut

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 118 · function

```
void FSourceSpatializer::ZeroOut()
```

AST · строки 118–134

```
120 Объявляет — FScopeLock ScopeLock(&DestructorCriticalSection);
122 Перебор — for (Audio::FDelay& Delay : LeftDelays)
124   Вызывает Delay.Reset()
127 Перебор — for (Audio::FDelay& Delay : RightDelays)
129   Вызывает Delay.Reset()
132 Вызывает LeftGain.SetValue(1.0f, true)
133 Вызывает RightGain.SetValue(1.0f, true)
```

<a id="sym-747292"></a>

## FSourceSpatializer::SetILDCurve

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 136 · function

```
void FSourceSpatializer::SetILDCurve(const FRuntimeFloatCurve & InCurve)
```

Выполняет присваивание CurrentILDCurve из InCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в CurrentILDCurve значение InCurve
```

<a id="sym-747293"></a>

## FSourceSpatializer::EvaluateGainDestinations

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 141 · function

```
void FSourceSpatializer::EvaluateGainDestinations(const FAudioPluginSourceInputData & InputData)
```

AST · строки 141–165

```
143 Объявляет — const FRichCurve* InRichCurve = CurrentILDCurve.GetRichCurveConst();
145 Если (!EnableILDCVar || !InRichCurve)
147   Вызывает LeftGain.SetValue(1.0f)
148   Вызывает RightGain.SetValue(1.0f)
149   Завершает вызов без значения
152 Объявляет — const float DistanceFactor = FMath::Clamp<float>(InRichCurve->Eval(InputData.SpatializationParams->Distance, 0.0f), 0.0f, 1.0f);
154 Объявляет — const float HeadRadius = (HeadWidthCVar / 100.0f) * 0.5f;
157 Объявляет — const float NormalizedPanValue = (FMath::Clamp<float>(InputData.SpatializationParams->EmitterPosition.Y, -1.0f * HeadRadius, HeadRadius) / HeadRadius + 1.0f) * 0.5f;
158 Объявляет — const float GainDelta = 0.5f * NormalizedPanValue * DistanceFactor;
163 Вызывает LeftGain.SetValue(0.5f - GainDelta)
164 Вызывает RightGain.SetValue(0.5f + GainDelta)
```

<a id="sym-747294"></a>

## FSourceSpatializer::EvaluateDelayDestinations

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 167 · function

```
void FSourceSpatializer::EvaluateDelayDestinations(const FAudioPluginSourceInputData & InputData)
```

AST · строки 167–178

```
169 Если (InputData.NumChannels == 1)
171   Вызывает EvaluateDelayDestinationForInputChannel(0, InputData.SpatializationParams->EmitterPosition.X, InputData.SpatializationParams->EmitterPosition.Y)
173 Иначе
173   Если (InputData.NumChannels == 2)
175     Вызывает EvaluateDelayDestinationForInputChannel(0, InputData.SpatializationParams->LeftChannelPosition.X, InputData.SpatializationParams->LeftChannelPosition.Y)
176     Вызывает EvaluateDelayDestinationForInputChannel(1, InputData.SpatializationParams->RightChannelPosition.X, InputData.SpatializationParams->RightChannelPosition.Y)
```

<a id="sym-747295"></a>

## FSourceSpatializer::EvaluateDelayDestinationForInputChannel

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 180 · function

```
void FSourceSpatializer::EvaluateDelayDestinationForInputChannel(int32 ChannelIndex,float X,float Y)
```

AST · строки 180–199

```
182 Объявляет — const float HeadRadius = (HeadWidthCVar / 100.0f) * 0.5f;
184 Объявляет — const float DistanceToLeftEar = FMath::Sqrt((X * X) + FMath::Square(HeadRadius + Y));
185 Объявляет — const float DistanceToRightEar = FMath::Sqrt((X * X) + FMath::Square(HeadRadius - Y));
187 Объявляет — const float DeltaInSeconds = (DistanceToLeftEar - DistanceToRightEar) / SpeedOfSoundCVar;
189 Если (DeltaInSeconds > 0)
191   Вызывает LeftDelays[ChannelIndex].SetEasedDelayMsec(DeltaInSeconds * 1000.0f)
192   Вызывает RightDelays[ChannelIndex].SetEasedDelayMsec(0.0f)
194 Иначе
196   Вызывает LeftDelays[ChannelIndex].SetEasedDelayMsec(0.0f)
197   Вызывает RightDelays[ChannelIndex].SetEasedDelayMsec(DeltaInSeconds * -1000.0f)
```

<a id="sym-747296"></a>

## FITDSpatialization::FITDSpatialization

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 201 · function

```
FITDSpatialization::FITDSpatialization()
```

AST · строки 201–205

```
202 Инициализирует — : SampleRate(0.0f)
203 Пустое тело функции.
```

<a id="sym-747297"></a>

## FITDSpatialization::~FITDSpatialization

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 207 · function

```
FITDSpatialization::~FITDSpatialization()
```

AST · строки 207–209

```
208 Пустое тело функции.
```

<a id="sym-747298"></a>

## FITDSpatialization::Initialize

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 211 · function

```
void FITDSpatialization::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

AST · строки 211–220

```
213 Записывает в SampleRate значение InitializationParams.SampleRate
215 Вызывает Sources.Reset()
216 Цикл — for (uint32 Index = 0; Index < InitializationParams.NumSources; Index++)
218   Вызывает Sources.Emplace(SampleRate)
```

<a id="sym-747299"></a>

## FITDSpatialization::Shutdown

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 222 · function

```
void FITDSpatialization::Shutdown()
```

Передаёт управление Sources.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Sources.Reset()
```

<a id="sym-747300"></a>

## FITDSpatialization::OnInitSource

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 227 · function

```
void FITDSpatialization::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,USpatializationPluginSourceSettingsBase * InSettings)
```

AST · строки 227–237

```
229 Вызывает Sources[SourceId].ZeroOut()
231 Объявляет — UITDSpatializationSourceSettings* SourceSettings = Cast<UITDSpatializationSourceSettings>(InSettings);
233 Если (SourceSettings && SourceSettings->bEnableILD)
235   Вызывает Sources[SourceId].SetILDCurve(SourceSettings->PanningIntensityOverDistance)
```

<a id="sym-747301"></a>

## FITDSpatialization::OnReleaseSource

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 239 · function

```
void FITDSpatialization::OnReleaseSource(const uint32 SourceId)
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-747302"></a>

## FITDSpatialization::ProcessAudio

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 243 · function

```
void FITDSpatialization::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 243–246

```
245 Вызывает Sources[InputData.SourceId].ProcessSource(InputData, OutputData)
```

<a id="sym-747303"></a>

## FITDSpatializationPluginFactory::GetCustomSpatializationSettingsClass

Plugins/Runtime/Spatialization/Source/Spatialization/Private/ITDSpatializer.cpp, строка 248 · function

```
UClass * FITDSpatializationPluginFactory::GetCustomSpatializationSettingsClass() const
```

Возвращает результат UITDSpatializationSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает UITDSpatializationSourceSettings::StaticClass()
```

<a id="sym-747304"></a>

## FSpatializationModule::StartupModule

Plugins/Runtime/Spatialization/Source/Spatialization/Private/SpatializationModule.cpp, строка 8 · function

```
void FSpatializationModule::StartupModule()
```

AST · строки 8–11

```
10 Вызывает IModularFeatures::Get().RegisterModularFeature(FITDSpatializationPluginFactory::GetModularFeatureName(), &PluginFactory)
```

<a id="sym-747305"></a>

## FSpatializationModule::ShutdownModule

Plugins/Runtime/Spatialization/Source/Spatialization/Private/SpatializationModule.cpp, строка 13 · function

```
void FSpatializationModule::ShutdownModule()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-747306"></a>

## FSourceSpatializer::FSourceSpatializer

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 12 · prototype

```
FSourceSpatializer::FSourceSpatializer(float InSampleRate)
```

[Разбор связанной реализации](symbols-0748.md#sym-747288)

<a id="sym-747307"></a>

## FSourceSpatializer::~FSourceSpatializer

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 13 · prototype

```
FSourceSpatializer::~FSourceSpatializer()
```

[Разбор связанной реализации](symbols-0748.md#sym-747289)

<a id="sym-747308"></a>

## FSourceSpatializer::ProcessSource

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 15 · prototype

```
void FSourceSpatializer::ProcessSource(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0748.md#sym-747290)

<a id="sym-747309"></a>

## FSourceSpatializer::ZeroOut

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 18 · prototype

```
void FSourceSpatializer::ZeroOut()
```

[Разбор связанной реализации](symbols-0748.md#sym-747291)

Комментарий исходника

```
Zeros out all delay lines.
```

<a id="sym-747310"></a>

## FSourceSpatializer::SetILDCurve

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 20 · prototype

```
void FSourceSpatializer::SetILDCurve(const FRuntimeFloatCurve & InCurve)
```

[Разбор связанной реализации](symbols-0748.md#sym-747292)

<a id="sym-747311"></a>

## FSourceSpatializer::FSourceSpatializer

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 23 · prototype

```
FSourceSpatializer::FSourceSpatializer()
```

[Разбор связанной реализации](symbols-0748.md#sym-747287)

<a id="sym-747312"></a>

## FSourceSpatializer::EvaluateGainDestinations

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 25 · prototype

```
void FSourceSpatializer::EvaluateGainDestinations(const FAudioPluginSourceInputData & InputData)
```

[Разбор связанной реализации](symbols-0748.md#sym-747293)

<a id="sym-747313"></a>

## FSourceSpatializer::EvaluateDelayDestinations

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 26 · prototype

```
void FSourceSpatializer::EvaluateDelayDestinations(const FAudioPluginSourceInputData & InputData)
```

[Разбор связанной реализации](symbols-0748.md#sym-747294)

<a id="sym-747314"></a>

## FSourceSpatializer::EvaluateDelayDestinationForInputChannel

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 27 · prototype

```
void FSourceSpatializer::EvaluateDelayDestinationForInputChannel(int32 ChannelIndex,float X,float Y)
```

[Разбор связанной реализации](symbols-0748.md#sym-747295)

<a id="sym-747315"></a>

## FITDSpatialization::FITDSpatialization

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 45 · prototype

```
FITDSpatialization::FITDSpatialization()
```

[Разбор связанной реализации](symbols-0748.md#sym-747296)

<a id="sym-747316"></a>

## FITDSpatialization::~FITDSpatialization

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 46 · prototype

```
FITDSpatialization::~FITDSpatialization()
```

[Разбор связанной реализации](symbols-0748.md#sym-747297)

<a id="sym-747317"></a>

## FITDSpatialization::Initialize

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 49 · prototype

```
void FITDSpatialization::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

[Разбор связанной реализации](symbols-0748.md#sym-747298)

Комментарий исходника

```
IAudioSpatialization implementation
```

<a id="sym-747318"></a>

## FITDSpatialization::Shutdown

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 50 · prototype

```
void FITDSpatialization::Shutdown()
```

[Разбор связанной реализации](symbols-0748.md#sym-747299)

<a id="sym-747319"></a>

## FITDSpatialization::OnInitSource

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 51 · prototype

```
void FITDSpatialization::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,USpatializationPluginSourceSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0748.md#sym-747300)

<a id="sym-747320"></a>

## FITDSpatialization::OnReleaseSource

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 52 · prototype

```
void FITDSpatialization::OnReleaseSource(const uint32 SourceId)
```

[Разбор связанной реализации](symbols-0748.md#sym-747301)

<a id="sym-747321"></a>

## FITDSpatialization::ProcessAudio

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 53 · prototype

```
void FITDSpatialization::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0748.md#sym-747302)

<a id="sym-747322"></a>

## FITDSpatializationPluginFactory::GetDisplayName

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 65 · function

```
FString FITDSpatializationPluginFactory::GetDisplayName()
```

AST · строки 65–69

```
67 Объявляет — static FString DisplayName = FString(TEXT("Simple ITD"));
68 Возвращает DisplayName
```

<a id="sym-747323"></a>

## FITDSpatializationPluginFactory::SupportsPlatform

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 71 · function

```
bool FITDSpatializationPluginFactory::SupportsPlatform(const FString & PlatformName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-747324"></a>

## FITDSpatializationPluginFactory::CreateNewSpatializationPlugin

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 76 · function

```
TAudioSpatializationPtr FITDSpatializationPluginFactory::CreateNewSpatializationPlugin(FAudioDevice * OwningDevice)
```

AST · строки 76–79

```
78 Возвращает TAudioSpatializationPtr(new FITDSpatialization())
```

<a id="sym-747325"></a>

## FITDSpatializationPluginFactory::GetMaxSupportedChannels

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 81 · function

```
int32 FITDSpatializationPluginFactory::GetMaxSupportedChannels()
```

AST · строки 81–84

```
83 Возвращает 2
```

<a id="sym-747326"></a>

## FITDSpatializationPluginFactory::GetCustomSpatializationSettingsClass

Plugins/Runtime/Spatialization/Source/Spatialization/Public/ITDSpatializer.h, строка 86 · prototype

```
UClass * FITDSpatializationPluginFactory::GetCustomSpatializationSettingsClass() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747303)

<a id="sym-747327"></a>

## FSpatializationModule::StartupModule

Plugins/Runtime/Spatialization/Source/Spatialization/Public/SpatializationModule.h, строка 13 · prototype

```
void FSpatializationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747304)

<a id="sym-747328"></a>

## FSpatializationModule::ShutdownModule

Plugins/Runtime/Spatialization/Source/Spatialization/Public/SpatializationModule.h, строка 15 · prototype

```
void FSpatializationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747305)

<a id="sym-747329"></a>

## UAssetDefinition_ITDSpatializationSettings::GetAssetDisplayName

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/AssetDefinition_ITDSpatializationSettings.h, строка 14 · function

```
FText UAssetDefinition_ITDSpatializationSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_ITDSpatializationSettings", "ITD Source Spatialization Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ITDSpatializationSettings", "ITD Source Spatialization Settings")
```

<a id="sym-747330"></a>

## UAssetDefinition_ITDSpatializationSettings::GetAssetColor

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/AssetDefinition_ITDSpatializationSettings.h, строка 15 · function

```
FLinearColor UAssetDefinition_ITDSpatializationSettings::GetAssetColor() const
```

Возвращает результат FColor с аргументами 145, 145, 145. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(145, 145, 145)
```

<a id="sym-747331"></a>

## UAssetDefinition_ITDSpatializationSettings::GetAssetClass

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/AssetDefinition_ITDSpatializationSettings.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ITDSpatializationSettings::GetAssetClass() const
```

Возвращает результат UITDSpatializationSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UITDSpatializationSourceSettings::StaticClass()
```

<a id="sym-747332"></a>

## UAssetDefinition_ITDSpatializationSettings::GetAssetCategories

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/AssetDefinition_ITDSpatializationSettings.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ITDSpatializationSettings::GetAssetCategories() const
```

AST · строки 17–27

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_ITDSpatializationSettingsSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_ITDSpatializationSettingsSubMenuSection", "Binaural Spatialization"), ECategoryMenuType::Section)) };
26 Возвращает Categories
```

<a id="sym-747333"></a>

## UITDSpatializationSettingsFactory::UITDSpatializationSettingsFactory

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/ITDSpatializationSourceSettingsFactory.cpp, строка 9 · function

```
UITDSpatializationSettingsFactory::UITDSpatializationSettingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UITDSpatializationSourceSettings::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditorImport значение false
16 Записывает в bEditAfterNew значение true
```

<a id="sym-747334"></a>

## UITDSpatializationSettingsFactory::FactoryCreateNew

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/ITDSpatializationSourceSettingsFactory.cpp, строка 19 · function

```
UObject * UITDSpatializationSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–24

```
22 Вызывает Audio::Analytics::RecordEvent_Usage("Spatialization.SettingsCreated")
23 Возвращает NewObject<UITDSpatializationSourceSettings>(InParent, InName, Flags)
```

<a id="sym-747335"></a>

## UITDSpatializationSettingsFactory::GetMenuCategories

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/ITDSpatializationSourceSettingsFactory.cpp, строка 26 · function

```
uint32 UITDSpatializationSettingsFactory::GetMenuCategories() const
```

AST · строки 26–29

```
28 Возвращает EAssetTypeCategories::Sounds
```

<a id="sym-747336"></a>

## FSpatializationEditorModule::StartupModule

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/SpatializationEditorModule.cpp, строка 5 · function

```
void FSpatializationEditorModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-747337"></a>

## FSpatializationEditorModule::ShutdownModule

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Private/SpatializationEditorModule.cpp, строка 9 · function

```
void FSpatializationEditorModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-747338"></a>

## UITDSpatializationSettingsFactory::FactoryCreateNew

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Public/ITDSpatializationSourceSettingsFactory.h, строка 15 · prototype

```
UObject * UITDSpatializationSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0748.md#sym-747334)

<a id="sym-747339"></a>

## UITDSpatializationSettingsFactory::GetMenuCategories

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Public/ITDSpatializationSourceSettingsFactory.h, строка 18 · prototype

```
uint32 UITDSpatializationSettingsFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747335)

<a id="sym-747340"></a>

## FSpatializationEditorModule::StartupModule

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Public/SpatializationEditorModule.h, строка 10 · prototype

```
void FSpatializationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747336)

<a id="sym-747341"></a>

## FSpatializationEditorModule::ShutdownModule

Plugins/Runtime/Spatialization/Source/SpatializationEditor/Public/SpatializationEditorModule.h, строка 12 · prototype

```
void FSpatializationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0748.md#sym-747337)

<a id="sym-747342"></a>

## UE::StateTree::Editor::CompactTreeView::FStateItemDebuggerData::FStateItemDebuggerData

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 24 · prototype

```
UE::StateTree::Editor::CompactTreeView::FStateItemDebuggerData::FStateItemDebuggerData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-747343"></a>

## UE::StateTree::Editor::CompactTreeView::FStateItemDebuggerData::FStateItemDebuggerData

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 25 · function

```
UE::StateTree::Editor::CompactTreeView::FStateItemDebuggerData::FStateItemDebuggerData(const bool bIsActive)
```

AST · строки 25–28

```
26 Инициализирует — : bIsActive(bIsActive)
27 Пустое тело функции.
```

<a id="sym-747344"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 50 · prototype

```
UE::StateTree::Editor::SCompactTreeDebuggerView::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TConstArrayView<FGuid>)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TConstArrayView<FGuid>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-747345"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 52 · function

```
UE::StateTree::Editor::SCompactTreeDebuggerView::SLATE_BEGIN_ARGS(SCompactTreeDebuggerView)
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-747346"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::SLATE_ATTRIBUTE

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 54 · prototype

```
UE::StateTree::Editor::SCompactTreeDebuggerView::SLATE_ATTRIBUTE(FStateTreeTraceActiveStates,ActiveStates)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-747347"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CreateStateItemInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 60 · prototype

```
UE_API TSharedRef<FStateItem> UE::StateTree::Editor::SCompactTreeDebuggerView::CreateStateItemInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-747348"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStatesInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 61 · prototype

```
UE_API void UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStatesInternal()
```

[Разбор связанной реализации](symbols-0748.md#sym-747386)

<a id="sym-747349"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 62 · prototype

```
UE_API TSharedRef<SWidget> UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal(TSharedPtr<FStateItem> Item) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747392)

<a id="sym-747350"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::FProcessedState::operator ==

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 66 · prototype

```
bool UE::StateTree::Editor::SCompactTreeDebuggerView::FProcessedState::operator ==(const FProcessedState & Other) const
```

Явное объявление · строки 66–66

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-747351"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SCompactTreeDebuggerView.h, строка 72 · prototype

```
void UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive(TNotNull<const FStateTreeTraceActiveStates::FAssetActiveStates * > InAssetActiveStates,TSharedPtr<FStateItem> InParentItem,const uint16 InStateIdx,TArray<FProcessedState> & OutProcessedStates)
```

[Разбор связанной реализации](symbols-0748.md#sym-747388)

<a id="sym-747352"></a>

## UE::StateTreeDebugger::SFrameEventsView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SStateTreeFrameEventsView.h, строка 28 · function

```
UE::StateTreeDebugger::SFrameEventsView::SLATE_BEGIN_ARGS(SFrameEventsView)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-747353"></a>

## UE::StateTreeDebugger::SFrameEventsView::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SStateTreeFrameEventsView.h, строка 29 · prototype

```
UE::StateTreeDebugger::SFrameEventsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-747354"></a>

## UE::StateTreeDebugger::SFrameEventsView::SelectByPredicate

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SStateTreeFrameEventsView.h, строка 34 · prototype

```
UE_API void UE::StateTreeDebugger::SFrameEventsView::SelectByPredicate(TFunctionRef<bool (const FStateTreeTraceEventVariantType & Event)> InPredicate)
```

[Разбор связанной реализации](symbols-0748.md#sym-747413)

Комментарий исходника

```
Selects an element in the list based on a predicate applied on the currently displayed events
```

<a id="sym-747355"></a>

## UE::StateTreeDebugger::SFrameEventsView::RequestRefresh

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SStateTreeFrameEventsView.h, строка 37 · prototype

```
UE_API void UE::StateTreeDebugger::SFrameEventsView::RequestRefresh(const FScrubState & InScrubState)
```

[Разбор связанной реализации](symbols-0748.md#sym-747419)

Комментарий исходника

```
Rebuilds the view from events for a given frame
```

<a id="sym-747356"></a>

## UE::StateTreeDebugger::SFrameEventsView::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SStateTreeFrameEventsView.h, строка 41 · prototype

```
void UE::StateTreeDebugger::SFrameEventsView::ExpandAll(const TArray<TSharedPtr<FFrameEventTreeElement>> & Items)
```

[Разбор связанной реализации](symbols-0748.md#sym-747418)

Комментарий исходника

```
Recursively sets tree items as expanded.
```

<a id="sym-747357"></a>

## UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Debugger/SStateTreeFrameEventsView.h, строка 43 · prototype

```
void UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties(const FStateTreeTraceEventVariantType & Event,const TSharedRef<FFrameEventTreeElement> & ParentElement)
```

[Разбор связанной реализации](symbols-0748.md#sym-747415)

<a id="sym-747358"></a>

## UE::StateTree::Editor::SCompactTreeView::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 45 · prototype

```
UE::StateTree::Editor::SCompactTreeView::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TConstArrayView<FGuid>)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TConstArrayView<FGuid>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-747359"></a>

## UE::StateTree::Editor::SCompactTreeView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 47 · function

```
UE::StateTree::Editor::SCompactTreeView::SLATE_BEGIN_ARGS(SCompactTreeView)
```

AST · строки 47–50

```
48 Инициализирует — : _TextStyle(nullptr) , _SelectionMode(ESelectionMode::Single)
50 Пустое тело функции.
```

<a id="sym-747360"></a>

## UE::StateTree::Editor::SCompactTreeView::SLATE_STYLE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 51 · prototype

```
UE::StateTree::Editor::SCompactTreeView::SLATE_STYLE_ARGUMENT(FTextBlockStyle,TextStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-747361"></a>

## UE::StateTree::Editor::SCompactTreeView::GetWidgetToFocusOnOpen

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 60 · prototype

```
UE_API TSharedPtr<SWidget> UE::StateTree::Editor::SCompactTreeView::GetWidgetToFocusOnOpen()
```

[Разбор связанной реализации](symbols-0748.md#sym-747441)

Комментарий исходника

```
@returns widget to focus (search box) when the picker is opened.
```

<a id="sym-747362"></a>

## UE::StateTree::Editor::SCompactTreeView::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 62 · prototype

```
UE_API void UE::StateTree::Editor::SCompactTreeView::SetSelection(TConstArrayView<FGuid> Selection)
```

[Разбор связанной реализации](symbols-0748.md#sym-747439)

<a id="sym-747363"></a>

## UE::StateTree::Editor::SCompactTreeView::GetSelection

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 63 · prototype

```
UE_API TArray<FGuid> UE::StateTree::Editor::SCompactTreeView::GetSelection() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747440)

<a id="sym-747364"></a>

## UE::StateTree::Editor::SCompactTreeView::Refresh

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 65 · prototype

```
UE_API void UE::StateTree::Editor::SCompactTreeView::Refresh()
```

[Разбор связанной реализации](symbols-0748.md#sym-747438)

<a id="sym-747365"></a>

## UE::StateTree::Editor::SCompactTreeView::FStateItem::FStateItem

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 71 · prototype

```
UE::StateTree::Editor::SCompactTreeView::FStateItem::FStateItem()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-747366"></a>

## UE::StateTree::Editor::SCompactTreeView::FStateItem::FStateItem

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 72 · function

```
UE::StateTree::Editor::SCompactTreeView::FStateItem::FStateItem(const FText & InDesc,const FText & InTooltipText,const FSlateBrush * InIcon)
```

AST · строки 72–77

```
73 Инициализирует — : Desc(InDesc) , TooltipText(InTooltipText) , Icon(InIcon)
76 Пустое тело функции.
```

<a id="sym-747367"></a>

## UE::StateTree::Editor::SCompactTreeView::CreateStateItemInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 94 · prototype

```
UE_API TSharedRef<FStateItem> UE::StateTree::Editor::SCompactTreeView::CreateStateItemInternal() const
```

Комментарий исходника

```
Creates the item to represent the State in the tree view.
Can be overridden to create with some specific type of custom data.
Default implementation returns an item without a custom data struct.
```

<a id="sym-747368"></a>

## UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRowInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 100 · prototype

```
UE_API TSharedRef<STableRow<TSharedPtr<FStateItem>>> UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRowInternal(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<SHorizontalBox> Box)
```

Комментарий исходника

```
Called by GenerateStateItemRow to create the table row for a given item using the provided box.
Derived classes can override to add extra slots to the box and to customize the row.
```

<a id="sym-747369"></a>

## UE::StateTree::Editor::SCompactTreeView::OnSelectionChangedInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 106 · prototype

```
UE_API void UE::StateTree::Editor::SCompactTreeView::OnSelectionChangedInternal(TConstArrayView<TSharedPtr<FStateItem>> SelectedStates)
```

[Разбор связанной реализации](symbols-0748.md#sym-747448)

Комментарий исходника

```
Callback to allow derived classes to perform additional operations when selection changed.
```

<a id="sym-747370"></a>

## UE::StateTree::Editor::SCompactTreeView::OnUpdatingFilteredRootInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 109 · prototype

```
UE_API void UE::StateTree::Editor::SCompactTreeView::OnUpdatingFilteredRootInternal()
```

[Разбор связанной реализации](symbols-0748.md#sym-747449)

Комментарий исходника

```
Callback to allow derived classes to perform additional operations when filtered root is about to get updated and the tree refreshed.
```

<a id="sym-747371"></a>

## UE::StateTree::Editor::SCompactTreeView::CacheStatesInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 112 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::CacheStatesInternal()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-747372"></a>

## UE::StateTree::Editor::SCompactTreeView::CreateNameWidgetInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 119 · prototype

```
UE_API TSharedRef<SWidget> UE::StateTree::Editor::SCompactTreeView::CreateNameWidgetInternal(TSharedPtr<FStateItem> Item) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747443)

Комментарий исходника

```
Create widget to represent the state name.
Base implementation creates a text block with search highlighting and enabled status.
Derived classes can override to add extra layer (e.g., borders)
```

<a id="sym-747373"></a>

## UE::StateTree::Editor::SCompactTreeView::FindStatesByIDRecursive

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 121 · prototype

```
UE_API void UE::StateTree::Editor::SCompactTreeView::FindStatesByIDRecursive(const TSharedPtr<FStateItem> & Item,TConstArrayView<FGuid> StateIDs,TArray<TSharedPtr<FStateItem>> & OutStates)
```

[Разбор связанной реализации](symbols-0748.md#sym-747460)

<a id="sym-747374"></a>

## UE::StateTree::Editor::SCompactTreeView::CacheStates

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 135 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::CacheStates()
```

[Разбор связанной реализации](symbols-0748.md#sym-747442)

<a id="sym-747375"></a>

## UE::StateTree::Editor::SCompactTreeView::GetStateItemChildren

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 136 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::GetStateItemChildren(TSharedPtr<FStateItem> Item,TArray<TSharedPtr<FStateItem>> & OutItems) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747450)

<a id="sym-747376"></a>

## UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRow

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 137 · prototype

```
TSharedRef<ITableRow> UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRow(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0748.md#sym-747445)

<a id="sym-747377"></a>

## UE::StateTree::Editor::SCompactTreeView::OnStateItemSelected

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 139 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::OnStateItemSelected(TSharedPtr<FStateItem> SelectedItem,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0748.md#sym-747451)

<a id="sym-747378"></a>

## UE::StateTree::Editor::SCompactTreeView::OnStateItemExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 140 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::OnStateItemExpansionChanged(TSharedPtr<FStateItem> ExpandedItem,bool bInExpanded) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747452)

<a id="sym-747379"></a>

## UE::StateTree::Editor::SCompactTreeView::OnSearchBoxTextChanged

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 141 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::OnSearchBoxTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0748.md#sym-747453)

<a id="sym-747380"></a>

## UE::StateTree::Editor::SCompactTreeView::UpdateFilteredRoot

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 143 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::UpdateFilteredRoot(bool bRestoreSelection=true)
```

[Разбор связанной реализации](symbols-0748.md#sym-747455)

<a id="sym-747381"></a>

## UE::StateTree::Editor::SCompactTreeView::FilterStateItemChildren

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 145 · prototype

```
int32 UE::StateTree::Editor::SCompactTreeView::FilterStateItemChildren(const TArray<FString> & FilterStrings,const bool bParentMatches,const TArray<TSharedPtr<FStateItem>> & SourceArray,TArray<TSharedPtr<FStateItem>> & OutDestArray)
```

[Разбор связанной реализации](symbols-0748.md#sym-747456)

<a id="sym-747382"></a>

## UE::StateTree::Editor::SCompactTreeView::FindStateByIDRecursive

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 146 · prototype

```
bool UE::StateTree::Editor::SCompactTreeView::FindStateByIDRecursive(const TSharedPtr<FStateItem> & Item,const FGuid StateID,TArray<TSharedPtr<FStateItem>> & OutPath)
```

[Разбор связанной реализации](symbols-0748.md#sym-747459)

<a id="sym-747383"></a>

## UE::StateTree::Editor::SCompactTreeView::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 148 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::ExpandAll(const TArray<TSharedPtr<FStateItem>> & Items)
```

[Разбор связанной реализации](symbols-0748.md#sym-747458)

<a id="sym-747384"></a>

## UE::StateTree::Editor::SCompactTreeView::RestoreExpansionState

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Internal/Widgets/SCompactTreeView.h, строка 149 · prototype

```
void UE::StateTree::Editor::SCompactTreeView::RestoreExpansionState()
```

[Разбор связанной реализации](symbols-0748.md#sym-747461)

<a id="sym-747385"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::Construct

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 15 · function

```
void UE::StateTree::Editor::SCompactTreeDebuggerView::Construct(const FArguments & InArgs,const TNotNull<const UStateTree * > StateTree)
```

AST · строки 15–24

```
17 Записывает в AllActiveStates значение InArgs._ActiveStates
19 Вызывает SCompactTreeView::Construct( SCompactTreeView::FArguments() .SelectionMode(ESelectionMode::Single) .TextStyle(&FStateTreeStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.State.Title")) , StateTree)
```

<a id="sym-747386"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStatesInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 26 · function

```
void UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStatesInternal()
```

AST · строки 26–43

```
28 Если (const UStateTree* StateTree = WeakStateTree.Get())
30   Объявляет — const FStateTreeTraceActiveStates::FAssetActiveStates* PerAssetActiveStates = AllActiveStates.Get().PerAssetStates.FindByPredicate( [StateTree](const FStateTreeTraceActiveStates::FAssetActiveStates& AssetActiveStates) { return AssetActiveStates.WeakStateTree == StateTree; });
36   Если (PerAssetActiveStates && PerAssetActiveStates->ActiveStates.Num() > 0)
38     Объявляет — FStateTreeTraceActiveStates::FAssetActiveStates AssetActiveStates = *PerAssetActiveStates;
39     Объявляет — TArray<FProcessedState> ProcessedStates;
40     Вызывает CacheStateRecursive(&AssetActiveStates, RootItem, AssetActiveStates.ActiveStates[0].Index, ProcessedStates)
```

<a id="sym-747387"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStatesInternal::__anonb2d920680102

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 32 · function

```
UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStatesInternal::__anonb2d920680102(const FStateTreeTraceActiveStates::FAssetActiveStates& AssetActiveStates)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [StateTree]
33 Возвращает AssetActiveStates.WeakStateTree == StateTree
```

<a id="sym-747388"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 45 · function

```
void UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive(TNotNull<const FStateTreeTraceActiveStates::FAssetActiveStates * > InAssetActiveStates,TSharedPtr<FStateItem> InParentItem,const uint16 InStateIdx,TArray<FProcessedState> & OutProcessedStates)
```

AST · строки 45–127

```
51 Объявляет — TNotNull<const UStateTree*> StateTree = InAssetActiveStates->WeakStateTree.Get();
52 Объявляет — const FProcessedState ProcessedState(StateTree, InStateIdx);
53 Если (OutProcessedStates.Contains(ProcessedState))
55   Завершает вызов без значения
58 Вызывает OutProcessedStates.Add(ProcessedState)
60 Объявляет — const FCompactStateTreeState& State = StateTree->GetStates()[InStateIdx];
61 Объявляет — FString StringForDebug = State.Name.ToString();
63 Объявляет — const bool bIsActiveState = InAssetActiveStates->ActiveStates.Contains(FStateTreeStateHandle(InStateIdx));
64 Объявляет — auto AddStateItem = [&InParentItem, State, StateTree, InStateIdx](const TSharedRef<FStateItem>& StateItem, const bool bIsActiveState) { StateItem->Desc = FText::FromName(State.Name); StateItem->StateID = StateTree->GetStateIdFromHandle(FStateTreeStateHandle(InStateIdx)); StateItem->TooltipText = FText::FromName(State.Name); StateItem->bIsEnabled = State.bEnabled; StateItem->CustomData.GetMutable<CompactTreeView::FStateItemDebuggerData>().bIsActive = bIsActiveState; StateItem->Color = FStateTreeStyle::Get().GetSlateColor("StateTree.CompactView.State"); StateItem->Icon = FStateTreeStyle::GetBrushForSelectionBehaviorType(State.SelectionBehavior, State.HasChildren(), State.Type); InParentItem->Children.Add(StateItem); InParentItem = StateItem; };
79 Если (State.LinkedState.IsValid())
81   Вызывает AddStateItem(CreateStateItemInternal(), bIsActiveState)
84   Если (bIsActiveState)
86     Вызывает CacheStateRecursive(InAssetActiveStates, InParentItem, State.LinkedState.Index, OutProcessedStates)
90 Иначе
90   Если (State.LinkedAsset)
92     Вызывает AddStateItem(CreateStateItemInternal(), bIsActiveState)
95     Если (bIsActiveState)
97       Объявляет — const TConstArrayView<FCompactStateTreeState> States = State.LinkedAsset->GetStates();
98       Если (States.Num())
100         Объявляет — const FStateTreeTraceActiveStates::FAssetActiveStates* LinkedAssetActiveStates = AllActiveStates.Get().PerAssetStates.FindByPredicate( [StateTree = State.LinkedAsset](const FStateTreeTraceActiveStates::FAssetActiveStates& AssetActiveStates) { return AssetActiveStates.WeakStateTree == StateTree; });
105         Если (LinkedAssetActiveStates && LinkedAssetActiveStates->ActiveStates.Num() > 0)
107           Объявляет — FStateTreeTraceActiveStates::FAssetActiveStates AssetActiveStates = *LinkedAssetActiveStates;
108           Объявляет — TArray<FProcessedState> ProcessedStates;
109           Вызывает CacheStateRecursive(&AssetActiveStates, InParentItem, AssetActiveStates.ActiveStates[0].Index, OutProcessedStates)
115   Иначе
115     Если (!(State.Type == EStateTreeStateType::Group && !State.HasChildren()))
117       Вызывает AddStateItem(CreateStateItemInternal(), bIsActiveState)
119       Если (State.HasChildren())
121         Цикл — for (uint16 ChildIdx = State.ChildrenBegin; ChildIdx < State.ChildrenEnd; ChildIdx++)
123           Вызывает CacheStateRecursive(InAssetActiveStates, InParentItem, ChildIdx, OutProcessedStates)
```

<a id="sym-747389"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive::__anonb2d920680202

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 65 · function

```
UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive::__anonb2d920680202(const TSharedRef<FStateItem>& StateItem, const bool bIsActiveState)
```

Лямбда AST · строки 65–76

```
64 Захват лямбды — [&InParentItem, State, StateTree, InStateIdx]
66 Записывает в StateItem->Desc значение FText::FromName(State.Name)
67 Записывает в StateItem->StateID значение StateTree->GetStateIdFromHandle(FStateTreeStateHandle(InStateIdx))
68 Записывает в StateItem->TooltipText значение FText::FromName(State.Name)
69 Записывает в StateItem->bIsEnabled значение State.bEnabled
70 Записывает в StateItem->CustomData.GetMutable<CompactTreeView::FStateItemDebuggerData>().bIsActive значение bIsActiveState
71 Записывает в StateItem->Color значение FStateTreeStyle::Get().GetSlateColor("StateTree.CompactView.State")
72 Записывает в StateItem->Icon значение FStateTreeStyle::GetBrushForSelectionBehaviorType(State.SelectionBehavior, State.HasChildren(), State.Type)
74 Вызывает InParentItem->Children.Add(StateItem)
75 Записывает в InParentItem значение StateItem
```

<a id="sym-747390"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive::__anonb2d920680302

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 102 · function

```
UE::StateTree::Editor::SCompactTreeDebuggerView::CacheStateRecursive::__anonb2d920680302(const FStateTreeTraceActiveStates::FAssetActiveStates& AssetActiveStates)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [StateTree = State.LinkedAsset]
103 Возвращает AssetActiveStates.WeakStateTree == StateTree
```

<a id="sym-747391"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CreateStateItemInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 129 · function

```
TSharedRef<SCompactTreeView::FStateItem> UE::StateTree::Editor::SCompactTreeDebuggerView::CreateStateItemInternal() const
```

AST · строки 129–134

```
131 Объявляет — const TSharedRef<FStateItem> StateItem = MakeShared<FStateItem>();
132 Записывает в StateItem->CustomData значение TInstancedStruct<CompactTreeView::FStateItemDebuggerData>::Make({})
133 Возвращает StateItem
```

<a id="sym-747392"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 136 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal(TSharedPtr<FStateItem> Item) const
```

AST · строки 136–171

```
138 Возвращает SNew(SBox) .VAlign(VAlign_Fill) .Padding(0.f, 2.f) [ SNew(SBorder) .BorderImage(FStateTreeStyle::Get().GetBrush("StateTree.State.Border")) .BorderBackgroundColor_Lambda( [Item] { if (const FStateItem* StateItem = Item.Get()) { if (StateItem->CustomData.Get<CompactTreeView::FStateItemDebuggerData>().bIsActive) { return FStateTreeStyle::Get().GetSlateColor("StateTree.Debugger.State.Active"); } } return FSlateColor(FLinearColor::Transparent); }) [ SNew(SBorder) .BorderImage(FStateTreeStyle::Get().GetBrush("StateTree.State")) .BorderBackgroundColor(FStateTreeStyle::Get().GetSlateColor("StateTree.CompactView.State")) .Padding(FMargin(0.f, 0.f, 12.f, 0.f)) .ToolTipText(Item->TooltipText) .IsEnabled_Lambda([Item] { return Item && Item->bIsEnabled; }) [ SCompactTreeView::CreateNameWidgetInternal(Item) ] ] ]
```

<a id="sym-747393"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal::__anonb2d920680402

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 146 · function

```
UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal::__anonb2d920680402
```

Лямбда AST · строки 146–155

```
145 Захват лямбды — [Item]
147 Если (const FStateItem* StateItem = Item.Get())
149   Если (StateItem->CustomData.Get<CompactTreeView::FStateItemDebuggerData>().bIsActive)
151     Возвращает FStateTreeStyle::Get().GetSlateColor("StateTree.Debugger.State.Active")
154 Возвращает FSlateColor(FLinearColor::Transparent)
```

<a id="sym-747394"></a>

## UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal::__anonb2d920680502

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SCompactTreeDebuggerView.cpp, строка 163 · function

```
UE::StateTree::Editor::SCompactTreeDebuggerView::CreateNameWidgetInternal::__anonb2d920680502
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [Item]
164 Возвращает Item && Item->bIsEnabled
```

<a id="sym-747395"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::Construct

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 14 · function

```
void UE::StateTreeDebugger::SFrameEventViewRow::Construct(const FArguments & InArgs,const TSharedPtr<STableViewBase> & InOwnerTableView,const TSharedPtr<FFrameEventTreeElement> & InElement)
```

AST · строки 14–63

```
18 Записывает в Item значение InElement
19 Вызывает STableRow::Construct(InArgs, InOwnerTableView.ToSharedRef())
21 Объявляет — const TSharedPtr<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
22 Вызывает HorizontalBox->SetToolTipText(GetEventTooltip())
24 Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(false) .IndentAmount(32) .BaseIndentLevel(0) ]
35 Объявляет — const TSharedPtr<SWidget> EventImage = CreateImageForEvent();
36 Если (EventImage.IsValid())
38   Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ EventImage.ToSharedRef() ]
47 Операция — HorizontalBox->AddSlot() .Padding(2) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .TextStyle(&GetEventTextStyle()) .Text(GetEventDescription()) ]
58 Операция — this->ChildSlot .HAlign(HAlign_Fill) [ HorizontalBox.ToSharedRef() ]
```

<a id="sym-747396"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::CreateImageForEvent

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 65 · function

```
TSharedPtr<SWidget> UE::StateTreeDebugger::SFrameEventViewRow::CreateImageForEvent() const
```

AST · строки 65–165

```
67 Объявляет — const FStateTreeStyle& StyleSet = FStateTreeStyle::Get();
70 Если (const FStateTreeTracePhaseEvent* PhaseEvent = Item->Event.TryGet<FStateTreeTracePhaseEvent>())
72   Объявляет — const FSlateBrush* Image = nullptr;
73   Выбор ветви — switch (PhaseEvent->Phase)
75     Ветка EStateTreeUpdatePhase::EnterStates
75       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.State.Enter")
75       Выходит из ближайшего цикла или switch — break;
76     Ветка EStateTreeUpdatePhase::ExitStates
76       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.State.Exit")
76       Выходит из ближайшего цикла или switch — break;
77     Ветка EStateTreeUpdatePhase::StateCompleted
77       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.State.Completed")
77       Выходит из ближайшего цикла или switch — break;
78     Ветка default
79       Возвращает nullptr
82   Возвращает SNew(SImage).Image(Image)
86 Если (const FStateTreeTraceLogEvent* LogEvent = Item->Event.TryGet<FStateTreeTraceLogEvent>())
88   Объявляет — const FSlateBrush* Image = nullptr;
89   Выбор ветви — switch (LogEvent->Verbosity)
91     Ветка ELogVerbosity::Fatal
92     Ветка ELogVerbosity::Error
92       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Log.Error")
92       Выходит из ближайшего цикла или switch — break;
93     Ветка ELogVerbosity::Warning
93       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Log.Warning")
93       Выходит из ближайшего цикла или switch — break;
94     Ветка default
95       Возвращает nullptr
98   Возвращает SNew(SImage).Image(Image)
102 Если (const FStateTreeTraceStateEvent* StateEvent = Item->Event.TryGet<FStateTreeTraceStateEvent>())
104   Объявляет — const FSlateBrush* Image = nullptr;
106   Выбор ветви — switch (StateEvent->EventType)
108     Ветка EStateTreeTraceEventType::OnStateSelected
108       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.State.Selected")
108       Выходит из ближайшего цикла или switch — break;
109     Ветка default
110       Возвращает nullptr
113   Возвращает SNew(SImage).Image(Image)
117 Если (const FStateTreeTraceTaskEvent* TaskEvent = Item->Event.TryGet<FStateTreeTraceTaskEvent>())
119   Объявляет — const FSlateBrush* Image = nullptr;
121   Выбор ветви — switch (TaskEvent->EventType)
123     Ветка EStateTreeTraceEventType::OnEntered
124     Ветка EStateTreeTraceEventType::OnTaskCompleted
125     Ветка EStateTreeTraceEventType::OnTicked
126       Выбор ветви — switch (TaskEvent->Status)
128         Ветка EStateTreeRunStatus::Failed
128           Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Task.Failed")
128           Выходит из ближайшего цикла или switch — break;
129         Ветка EStateTreeRunStatus::Succeeded
129           Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Task.Succeeded")
129           Выходит из ближайшего цикла или switch — break;
130         Ветка EStateTreeRunStatus::Stopped
130           Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Task.Stopped")
130           Выходит из ближайшего цикла или switch — break;
131         Ветка default
132           Возвращает nullptr
134       Выходит из ближайшего цикла или switch — break;
135     Ветка default
136       Возвращает nullptr
139   Возвращает SNew(SImage).Image(Image)
143 Если (Item->Event.IsType<FStateTreeTraceConditionEvent>())
145   Объявляет — const FStateTreeTraceConditionEvent& ConditionEvent = Item->Event.Get<FStateTreeTraceConditionEvent>();
146   Объявляет — const FSlateBrush* Image = nullptr;
148   Выбор ветви — switch (ConditionEvent.EventType)
150     Ветка EStateTreeTraceEventType::Passed
150       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.Passed")
150       Выходит из ближайшего цикла или switch — break;
151     Ветка EStateTreeTraceEventType::ForcedSuccess
151       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.Passed")
151       Выходит из ближайшего цикла или switch — break;
152     Ветка EStateTreeTraceEventType::Failed
152       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.Failed")
152       Выходит из ближайшего цикла или switch — break;
153     Ветка EStateTreeTraceEventType::ForcedFailure
153       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.Failed")
153       Выходит из ближайшего цикла или switch — break;
154     Ветка EStateTreeTraceEventType::InternalForcedFailure
154       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.Failed")
154       Выходит из ближайшего цикла или switch — break;
155     Ветка EStateTreeTraceEventType::OnEvaluating
155       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.OnEvaluating")
155       Выходит из ближайшего цикла или switch — break;
156     Ветка EStateTreeTraceEventType::OnTransition
156       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Condition.OnTransition")
156       Выходит из ближайшего цикла или switch — break;
157     Ветка default
158       Записывает в Image значение StyleSet.GetBrush("StateTreeEditor.Debugger.Unset")
161   Возвращает SNew(SImage).Image(Image)
164 Возвращает nullptr
```

<a id="sym-747397"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventTextStyle

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 167 · function

```
const FTextBlockStyle & UE::StateTreeDebugger::SFrameEventViewRow::GetEventTextStyle() const
```

Границы Ctags · строки 167–191

```
169 Объявляет — const FStateTreeStyle& StyleSet = FStateTreeStyle::Get();
171 Если (Item->Event.IsType<FStateTreeTracePhaseEvent>())
173   Возвращает StyleSet.GetWidgetStyle<FTextBlockStyle>("StateTreeDebugger.Element.Bold")
176 Если (Item->Event.IsType<FStateTreeTracePropertyEvent>())
178   Возвращает StyleSet.GetWidgetStyle<FTextBlockStyle>("StateTreeDebugger.Element.Subdued")
181 Если (const FStateTreeTraceLogEvent* LogEvent = Item->Event.TryGet<FStateTreeTraceLogEvent>())
184   Если (LogEvent->Verbosity >= ELogVerbosity::Verbose)
186     Возвращает StyleSet.GetWidgetStyle<FTextBlockStyle>("StateTreeDebugger.Element.Subdued")
190 Возвращает StyleSet.GetWidgetStyle<FTextBlockStyle>("StateTreeDebugger.Element.Normal")
```

<a id="sym-747398"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 193 · function

```
FText UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription() const
```

AST · строки 193–228

```
195 Объявляет — FString EventDescription;
196 Если (Item->Description.IsEmpty())
198   Если (const UStateTree* StateTree = Item->WeakStateTree.Get())
201     Если (Item->Event.IsType<FStateTreeTraceStateEvent>() || Item->Event.IsType<FStateTreeTraceTaskEvent>() || Item->Event.IsType<FStateTreeTraceEvaluatorEvent>() || Item->Event.IsType<FStateTreeTracePropertyEvent>() || Item->Event.IsType<FStateTreeTraceConditionEvent>() || Item->Event.IsType<FStateTreeTraceLogEvent>())
208       Вызывает Visit([&EventDescription, StateTree](auto& TypedEvent) { EventDescription = TypedEvent.GetValueString(*StateTree); }, Item->Event)
213     Иначе
215       Вызывает Visit([&EventDescription, StateTree](auto& TypedEvent) { EventDescription = TypedEvent.ToFullString(*StateTree); }, Item->Event)
222 Иначе
224   Записывает в EventDescription значение Item->Description
227 Возвращает FText::FromString(EventDescription)
```

<a id="sym-747399"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription::__anon5416d19a0102

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 209 · function

```
UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription::__anon5416d19a0102(auto& TypedEvent)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&EventDescription, StateTree]
210 Записывает в EventDescription значение TypedEvent.GetValueString(*StateTree)
```

<a id="sym-747400"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription::__anon5416d19a0202

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 216 · function

```
UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription::__anon5416d19a0202(auto& TypedEvent)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [&EventDescription, StateTree]
217 Записывает в EventDescription значение TypedEvent.ToFullString(*StateTree)
```

<a id="sym-747401"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventTooltip

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 230 · function

```
FText UE::StateTreeDebugger::SFrameEventViewRow::GetEventTooltip() const
```

AST · строки 230–242

```
232 Объявляет — FString Tooltip;
233 Если (const UStateTree* StateTree = Item->WeakStateTree.Get())
235   Вызывает Visit([&Tooltip, StateTree](auto& TypedEvent) { Tooltip = TypedEvent.ToFullString(*StateTree); }, Item->Event)
241 Возвращает FText::FromString(Tooltip)
```

<a id="sym-747402"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventTooltip::__anon5416d19a0302

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.cpp, строка 236 · function

```
UE::StateTreeDebugger::SFrameEventViewRow::GetEventTooltip::__anon5416d19a0302(auto& TypedEvent)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&Tooltip, StateTree]
237 Записывает в Tooltip значение TypedEvent.ToFullString(*StateTree)
```

<a id="sym-747403"></a>

## UE::StateTreeDebugger::FFrameEventTreeElement::FFrameEventTreeElement

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.h, строка 22 · function

```
UE::StateTreeDebugger::FFrameEventTreeElement::FFrameEventTreeElement(const TraceServices::FFrame & Frame,const FStateTreeTraceEventVariantType & Event,const UStateTree * StateTree)
```

AST · строки 22–25

```
23 Инициализирует — : Frame(Frame), Event(Event), WeakStateTree(StateTree)
24 Пустое тело функции.
```

<a id="sym-747404"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::Construct

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.h, строка 41 · prototype

```
void UE::StateTreeDebugger::SFrameEventViewRow::Construct(const FArguments & InArgs,const TSharedPtr<STableViewBase> & InOwnerTableView,const TSharedPtr<FFrameEventTreeElement> & InElement)
```

[Разбор связанной реализации](symbols-0748.md#sym-747395)

<a id="sym-747405"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::CreateImageForEvent

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.h, строка 46 · prototype

```
TSharedPtr<SWidget> UE::StateTreeDebugger::SFrameEventViewRow::CreateImageForEvent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747396)

<a id="sym-747406"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventTextStyle

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.h, строка 47 · prototype

```
const FTextBlockStyle & UE::StateTreeDebugger::SFrameEventViewRow::GetEventTextStyle() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747397)

<a id="sym-747407"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.h, строка 48 · prototype

```
FText UE::StateTreeDebugger::SFrameEventViewRow::GetEventDescription() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747398)

<a id="sym-747408"></a>

## UE::StateTreeDebugger::SFrameEventViewRow::GetEventTooltip

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeDebuggerViewRow.h, строка 49 · prototype

```
FText UE::StateTreeDebugger::SFrameEventViewRow::GetEventTooltip() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747401)

<a id="sym-747409"></a>

## UE::StateTreeDebugger::VisitEventTreeElements

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 21 · function

```
void UE::StateTreeDebugger::VisitEventTreeElements(const TConstArrayView<TSharedPtr<FFrameEventTreeElement>> Elements,TFunctionRef<bool (TSharedPtr<FFrameEventTreeElement> & VisitedElement)> InFunc)
```

AST · строки 21–62

```
24 Объявляет — TArray<TSharedPtr<FFrameEventTreeElement>> Stack;
25 Объявляет — bool bContinue = true;
27 Перебор — for (const TSharedPtr<FFrameEventTreeElement>& RootElement : Elements)
29   Если (RootElement == nullptr)
31     Переходит к следующей итерации — continue;
34   Вызывает Stack.Add(RootElement)
36   Цикл с условием — while (!Stack.IsEmpty() && bContinue)
38     Объявляет — TSharedPtr<FFrameEventTreeElement> StackedElement = Stack[0];
39     Вызывает check(StackedElement)
41     Вызывает Stack.RemoveAt(0)
43     Записывает в bContinue значение InFunc(StackedElement)
45     Если (bContinue)
47       Перебор — for (const TSharedPtr<FFrameEventTreeElement>& Child : StackedElement->Children)
49         Если (Child.IsValid())
51           Вызывает Stack.Add(Child)
57   Если (!bContinue)
59     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-747410"></a>

## UE::StateTreeDebugger::SFrameEventsView::Construct

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 69 · function

```
void UE::StateTreeDebugger::SFrameEventsView::Construct(const FArguments & InArgs,TNotNull<const UStateTree * > InStateTree)
```

AST · строки 69–146

```
71 Записывает в WeakStateTree значение InStateTree
74 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
78 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
83 Записывает в EventsTreeView значение SNew(STreeView<TSharedPtr<FFrameEventTreeElement>>) .OnGenerateRow_Lambda([this](const TSharedPtr<FFrameEventTreeElement>& InElement, const TSharedRef<STableViewBase>& InOwnerTableView) { return SNew(SFrameEventViewRow, InOwnerTableView, InElement); }) .OnGetChildren_Lambda([](const TSharedPtr<const FFrameEventTreeElement>& InParent, TArray<TSharedPtr<FFrameEventTreeElement>>& OutChildren) { if (const FFrameEventTreeElement* Parent = InParent.Get()) { OutChildren.Append(Parent->Children); } }) .TreeItemsSource(&EventsTreeElements) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(VerticalScrollBar)
99 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) + SScrollBox::Slot() .FillSize(1.0f) [ EventsTreeView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ] ] ] ]
```

<a id="sym-747411"></a>

## UE::StateTreeDebugger::SFrameEventsView::Construct::__anone6e4801d0102

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 85 · function

```
UE::StateTreeDebugger::SFrameEventsView::Construct::__anone6e4801d0102(const TSharedPtr<FFrameEventTreeElement>& InElement, const TSharedRef<STableViewBase>& InOwnerTableView)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Возвращает SNew(SFrameEventViewRow, InOwnerTableView, InElement)
```

<a id="sym-747412"></a>

## UE::StateTreeDebugger::SFrameEventsView::Construct::__anone6e4801d0202

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 89 · function

```
UE::StateTreeDebugger::SFrameEventsView::Construct::__anone6e4801d0202(const TSharedPtr<const FFrameEventTreeElement>& InParent, TArray<TSharedPtr<FFrameEventTreeElement>>& OutChildren)
```

Лямбда AST · строки 89–94

```
88 Захват лямбды — []
90 Если (const FFrameEventTreeElement* Parent = InParent.Get())
92   Вызывает OutChildren.Append(Parent->Children)
```

<a id="sym-747413"></a>

## UE::StateTreeDebugger::SFrameEventsView::SelectByPredicate

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 148 · function

```
void UE::StateTreeDebugger::SFrameEventsView::SelectByPredicate(TFunctionRef<bool (const FStateTreeTraceEventVariantType & Event)> InPredicate)
```

AST · строки 148–166

```
150 Объявляет — TSharedPtr<FFrameEventTreeElement> MatchingElement = nullptr;
151 Вызывает VisitEventTreeElements(EventsTreeElements, [&MatchingElement, InPredicate](const TSharedPtr<FFrameEventTreeElement>& VisitedElement) { if (InPredicate(VisitedElement->Event)) { MatchingElement = VisitedElement; } // Continue visit until we find a matching event return MatchingElement.IsValid() == false; })
162 Если (MatchingElement.IsValid())
164   Вызывает EventsTreeView->SetSelection(MatchingElement)
```

<a id="sym-747414"></a>

## UE::StateTreeDebugger::SFrameEventsView::SelectByPredicate::__anone6e4801d0302

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 152 · function

```
UE::StateTreeDebugger::SFrameEventsView::SelectByPredicate::__anone6e4801d0302(const TSharedPtr<FFrameEventTreeElement>& VisitedElement)
```

Лямбда AST · строки 152–160

```
151 Захват лямбды — [&MatchingElement, InPredicate]
153 Если (InPredicate(VisitedElement->Event))
155   Записывает в MatchingElement значение VisitedElement
159 Возвращает MatchingElement.IsValid() == false
```

<a id="sym-747415"></a>

## UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 168 · function

```
void UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties(const FStateTreeTraceEventVariantType & Event,const TSharedRef<FFrameEventTreeElement> & ParentElement)
```

AST · строки 168–266

```
170 Объявляет — FString TypePath;
171 Объявляет — FString InstanceDataAsString;
172 Объявляет — FString DebugText;
174 Вызывает Visit([&TypePath, &InstanceDataAsString, &DebugText](auto& TypedEvent) { TypePath = TypedEvent.GetDataTypePath(); InstanceDataAsString = TypedEvent.GetDataAsText(); DebugText = TypedEvent.GetDebugText(); }, Event)
181 Объявляет — auto CreateTreeElement = [ParentElement]<typename EventType>(const FString& Line) { // Create new event EventType Event(/*RecordingWorldTime*/0, ELogVerbosity::Verbose, *Line); // Create Tree element to hold the event const TSharedPtr<FFrameEventTreeElement> NewChildElement = MakeShareable(new FFrameEventTreeElement( ParentElement->Frame, FStateTreeTraceEventVariantType(TInPlaceType<EventType>(), Event), ParentElement->WeakStateTree.Get())); ParentElement->Children.Add(NewChildElement); };
195 Если (!InstanceDataAsString.IsEmpty())
197   Объявляет — auto CreatePropertyElement = [&CreateTreeElement](const FStringView Line, const int32 NestedCount = 0) { constexpr int32 Indent = 4; FString ConvertedString = FString::Printf(TEXT("%*s"), NestedCount * Indent, TEXT("")); ConvertedString.Append(Line); ConvertedString.ReplaceInline(TEXT("="), TEXT(" = ")); ConvertedString.ReplaceInline(TEXT("\""), TEXT("")); CreateTreeElement.operator()<FStateTreeTracePropertyEvent>(ConvertedString); };
208   Если (InstanceDataAsString.StartsWith("(") && InstanceDataAsString.EndsWith(")"))
210     Объявляет — const FStringView View(GetData(InstanceDataAsString) + 1, InstanceDataAsString.Len() - 2);
211     Объявляет — const TCHAR* ViewIt = View.GetData();
212     Объявляет — const TCHAR* const ViewEnd = ViewIt + View.Len();
213     Объявляет — const TCHAR* NextToken = ViewIt;
214     Объявляет — int32 NestedCount = 0;
216     Цикл — for (; ViewIt != ViewEnd; ++ViewIt)
218       Объявляет — int32 LocalNestedCount = 0;
219       Если (*ViewIt == TCHAR('('))
221         Операция — LocalNestedCount++
223       Иначе
223         Если (*ViewIt == TCHAR(')'))
225           Операция — LocalNestedCount--
227         Иначе
227           Если (*ViewIt != TCHAR(','))
229             Переходит к следующей итерации — continue;
232       Если (ViewIt != NextToken)
234         Вызывает CreatePropertyElement(FStringView(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)), NestedCount)
236       Записывает в NextToken значение ViewIt + 1
237       Обновляет NestedCount операцией += с LocalNestedCount
240     Если (ViewIt != NextToken)
242       Вызывает CreatePropertyElement(FStringView(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)), NestedCount)
245   Иначе
247     Объявляет — const TCHAR* Buffer = *InstanceDataAsString;
248     Вызывает FParse::Next(&Buffer)
249     Объявляет — FString StrLine;
250     Цикл с условием — while (FParse::Line(&Buffer, StrLine))
252       Объявляет — const TCHAR* Str = *StrLine;
253       Если (!FParse::Command(&Str, TEXT("BEGIN OBJECT")) && !FParse::Command(&Str, TEXT("END OBJECT")))
256         Вызывает CreatePropertyElement(Str)
262 Если (!DebugText.IsEmpty())
264   Вызывает CreateTreeElement.operator()<FStateTreeTraceLogEvent>(DebugText)
```

<a id="sym-747416"></a>

## UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties::__anone6e4801d0402

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 175 · function

```
UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties::__anone6e4801d0402(auto& TypedEvent)
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — [&TypePath, &InstanceDataAsString, &DebugText]
176 Записывает в TypePath значение TypedEvent.GetDataTypePath()
177 Записывает в InstanceDataAsString значение TypedEvent.GetDataAsText()
178 Записывает в DebugText значение TypedEvent.GetDebugText()
```

<a id="sym-747417"></a>

## UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties::__anone6e4801d0502

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 198 · function

```
UE::StateTreeDebugger::SFrameEventsView::GenerateElementsForProperties::__anone6e4801d0502(const FStringView Line, const int32 NestedCount = 0)
```

Лямбда AST · строки 198–205

```
197 Захват лямбды — [&CreateTreeElement]
199 Объявляет — constexpr int32 Indent = 4;
200 Объявляет — FString ConvertedString = FString::Printf(TEXT("%*s"), NestedCount * Indent, TEXT(""));
201 Вызывает ConvertedString.Append(Line)
202 Вызывает ConvertedString.ReplaceInline(TEXT("="), TEXT(" = "))
203 Вызывает ConvertedString.ReplaceInline(TEXT("\""), TEXT(""))
204 Вызывает CreateTreeElement.operator()<FStateTreeTracePropertyEvent>(ConvertedString)
```

<a id="sym-747418"></a>

## UE::StateTreeDebugger::SFrameEventsView::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 268 · function

```
void UE::StateTreeDebugger::SFrameEventsView::ExpandAll(const TArray<TSharedPtr<FFrameEventTreeElement>> & Items)
```

AST · строки 268–295

```
270 Перебор — for (const TSharedPtr<FFrameEventTreeElement>& Item : Items)
272   Объявляет — bool bExpand = true;
273   Если (Item->Children.Num() > 0)
275     Если (const FFrameEventTreeElement* FirstChild = Item->Children[0].Get())
277       Если (const FStateTreeTraceLogEvent* LogEvent = FirstChild->Event.TryGet<FStateTreeTraceLogEvent>())
280         Записывает в bExpand значение (LogEvent->Verbosity < ELogVerbosity::Verbose)
282       Иначе
282         Если (FirstChild->Event.IsType<FStateTreeTracePropertyEvent>())
284           Записывает в bExpand значение false
289   Если (bExpand)
291     Вызывает EventsTreeView->SetItemExpansion(Item, true)
292     Вызывает ExpandAll(Item->Children)
```

<a id="sym-747419"></a>

## UE::StateTreeDebugger::SFrameEventsView::RequestRefresh

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Debugger/SStateTreeFrameEventsView.cpp, строка 297 · function

```
void UE::StateTreeDebugger::SFrameEventsView::RequestRefresh(const FScrubState & InScrubState)
```

AST с фрагментами · строки 297–422

```
299 Объявляет — const FInstanceEventCollection& EventCollection = InScrubState.GetEventCollection();
300 Если (EventCollection.IsInvalid())
302   Завершает вызов без значения
306 Вызывает EventsTreeElements.Reset()
307 Операция — ON_SCOPE_EXIT { EventsTreeView->ClearExpandedItems()
310 Вызывает ExpandAll(EventsTreeElements)
311 Вызывает EventsTreeView->RequestTreeRefresh()
```

<a id="sym-747420"></a>

## FStateTreeDeveloperModule::StartupModule

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeDeveloperModule.cpp, строка 12 · function

```
void FStateTreeDeveloperModule::StartupModule()
```

AST · строки 12–20

```
14 Вызывает FStateTreeStyle::Register()
16 Ветка препроцессора — #if WITH_STATETREE_TRACE
17   Записывает в RewindDebuggerRecordingExtension значение MakeUnique<UE::StateTreeDebugger::FRewindDebuggerRecordingExtension>()
18   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RewindDebuggerRecordingExtension.Get())
```

<a id="sym-747421"></a>

## FStateTreeDeveloperModule::ShutdownModule

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeDeveloperModule.cpp, строка 22 · function

```
void FStateTreeDeveloperModule::ShutdownModule()
```

AST · строки 22–29

```
24 Вызывает FStateTreeStyle::Unregister()
26 Ветка препроцессора — #if WITH_STATETREE_TRACE
27   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RewindDebuggerRecordingExtension.Get())
```

<a id="sym-747422"></a>

## UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStarted

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeRewindDebuggerRecordingExtension.cpp, строка 15 · function

```
void UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStarted()
```

AST · строки 15–25

```
19 Вызывает StateTree::Delegates::OnTracingStateChanged.Broadcast(EStateTreeTraceStatus::TracesStarted)
21 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(StateTreeDebugChannel))
23   Вызывает Trace::ToggleChannel(TEXT("StateTreeDebugChannel"), true)
```

<a id="sym-747423"></a>

## UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStopped

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeRewindDebuggerRecordingExtension.cpp, строка 27 · function

```
void UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStopped()
```

AST · строки 27–35

```
30 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(StateTreeDebugChannel))
32   Вызывает StateTree::Delegates::OnTracingStateChanged.Broadcast(EStateTreeTraceStatus::StoppingTrace)
33   Вызывает Trace::ToggleChannel(TEXT("StateTreeDebugChannel"), false)
```

<a id="sym-747424"></a>

## UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::Clear

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeRewindDebuggerRecordingExtension.cpp, строка 37 · function

```
void UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::Clear()
```

Передаёт управление StateTree::Delegates::OnTracingStateChanged.Broadcast с аргументами EStateTreeTraceStatus::Cleared. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает StateTree::Delegates::OnTracingStateChanged.Broadcast(EStateTreeTraceStatus::Cleared)
```

<a id="sym-747425"></a>

## UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStarted

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeRewindDebuggerRecordingExtension.h, строка 12 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStarted()
```

[Разбор связанной реализации](symbols-0748.md#sym-747422)

<a id="sym-747426"></a>

## UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStopped

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeRewindDebuggerRecordingExtension.h, строка 13 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::RecordingStopped()
```

[Разбор связанной реализации](symbols-0748.md#sym-747423)

<a id="sym-747427"></a>

## UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::Clear

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeRewindDebuggerRecordingExtension.h, строка 14 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerRecordingExtension::Clear()
```

[Разбор связанной реализации](symbols-0748.md#sym-747424)

<a id="sym-747428"></a>

## FPaths::EngineContentDir

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 13 · prototype

```
const FString FStateTreeStyle::EngineSlateContentDir (/TEXT ("Slate")) FPaths::EngineContentDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-747429"></a>

## FPaths::EnginePluginsDir

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 14 · prototype

```
const FString FStateTreeStyle::StateTreePluginContentDir (/TEXT ("Runtime/StateTree/Resources")) FPaths::EnginePluginsDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-747430"></a>

## FStateTreeStyle::FStateTreeStyle

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 16 · function

```
FStateTreeStyle::FStateTreeStyle()
```

AST · строки 16–18

```
16 Инициализирует — : FStateTreeStyle(TEXT("StateTreeStyle"))
17 Пустое тело функции.
```

<a id="sym-747431"></a>

## FStateTreeStyle::FStateTreeStyle

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 20 · function

```
FStateTreeStyle::FStateTreeStyle(const FName & InStyleSetName)
```

AST · строки 20–107

```
21 Инициализирует — : FSlateStyleSet(InStyleSetName)
23 Вызывает SetCoreContentRoot(EngineSlateContentDir)
24 Вызывает SetContentRoot(StateTreePluginContentDir)
26 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
30 Вызывает Set("StateTreeDebugger.Element.Normal", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)))
34 Вызывает Set("StateTreeDebugger.Element.Bold", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 10)))
38 Вызывает Set("StateTreeDebugger.Element.Subdued", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(FSlateColor::UseSubduedForeground()))
46 Объявляет — const FTextBlockStyle StateTitle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 12)) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f, 0.9f));
49 Вызывает Set(StateTitleTextStyleName, StateTitle)
51 Вызывает Set("StateTree.State", new FSlateRoundedBoxBrush(FLinearColor::White, 2.0f))
52 Вызывает Set("StateTree.State.Border", new FSlateRoundedBoxBrush(FLinearColor::White, 2.0f))
53 Вызывает Set("StateTree.Debugger.State.Active", FSlateColor(FColor::Yellow))
54 Вызывает Set("StateTree.CompactView.State", FSlateColor(FLinearColor(FColor(10, 100, 120))))
59 Вызывает Set("Normal.Normal", FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetFont(DEFAULT_FONT("Regular", 10)))
63 Вызывает Set("Normal.Bold", FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetFont(DEFAULT_FONT("Bold", 10)))
67 Вызывает Set("Normal.Italic", FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetFont(DEFAULT_FONT("Italic", 10)))
71 Вызывает Set("Normal.Subdued", FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseSubduedForeground()) .SetFont(DEFAULT_FONT("Regular", 10)))
78 Вызывает Set("StateTreeEditor.SelectNone", new IMAGE_BRUSH_SVG("Icons/Select_None", CoreStyleConstants::Icon16x16))
79 Вызывает Set("StateTreeEditor.TryEnterState", new IMAGE_BRUSH_SVG("Icons/Try_Enter_State", CoreStyleConstants::Icon16x16))
80 Вызывает Set("StateTreeEditor.TrySelectChildrenInOrder", new IMAGE_BRUSH_SVG("Icons/Try_Select_Children_In_Order", CoreStyleConstants::Icon16x16))
81 Вызывает Set("StateTreeEditor.TrySelectChildrenAtRandom", new IMAGE_BRUSH_SVG("Icons/Try_Select_Children_At_Random", CoreStyleConstants::Icon16x16))
82 Вызывает Set("StateTreeEditor.TryFollowTransitions", new IMAGE_BRUSH_SVG("Icons/Try_Follow_Transitions", CoreStyleConstants::Icon16x16))
84 Вызывает Set("StateTreeEditor.Debugger.Condition.OnTransition", new IMAGE_BRUSH_SVG("Icons/State_Conditions", CoreStyleConstants::Icon16x16, FStyleColors::AccentGray))
89 Объявляет — FContentRootScope Scope(this, EngineSlateContentDir);
90 Вызывает Set("StateTreeEditor.Debugger.State.Enter", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-right", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
91 Вызывает Set("StateTreeEditor.Debugger.State.Exit", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-left", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
92 Вызывает Set("StateTreeEditor.Debugger.State.Completed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check", CoreStyleConstants::Icon16x16, FStyleColors::AccentGreen))
93 Вызывает Set("StateTreeEditor.Debugger.State.Selected", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-right", CoreStyleConstants::Icon16x16, FStyleColors::AccentYellow))
95 Вызывает Set("StateTreeEditor.Debugger.Log.Warning", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-circle", CoreStyleConstants::Icon16x16, FStyleColors::AccentYellow))
96 Вызывает Set("StateTreeEditor.Debugger.Log.Error", new CORE_IMAGE_BRUSH_SVG("Starship/Common/x-circle", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
98 Вызывает Set("StateTreeEditor.Debugger.Task.Failed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
99 Вызывает Set("StateTreeEditor.Debugger.Task.Succeeded", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check", CoreStyleConstants::Icon16x16, FStyleColors::AccentGreen))
100 Вызывает Set("StateTreeEditor.Debugger.Task.Stopped", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
102 Вызывает Set("StateTreeEditor.Debugger.Condition.Passed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check", CoreStyleConstants::Icon16x16, FStyleColors::AccentGreen))
103 Вызывает Set("StateTreeEditor.Debugger.Condition.Failed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
104 Вызывает Set("StateTreeEditor.Debugger.Condition.OnEvaluating", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Update", CoreStyleConstants::Icon16x16, FStyleColors::AccentYellow))
```

<a id="sym-747432"></a>

## FStateTreeStyle::Register

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 109 · function

```
void FStateTreeStyle::Register()
```

AST · строки 109–112

```
111 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-747433"></a>

## FStateTreeStyle::Unregister

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 114 · function

```
void FStateTreeStyle::Unregister()
```

AST · строки 114–117

```
116 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-747434"></a>

## FStateTreeStyle::Get

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 119 · function

```
FStateTreeStyle & FStateTreeStyle::Get()
```

Границы Ctags · строки 119–123

```
121 Объявляет — static FStateTreeStyle Instance;
122 Возвращает Instance
```

<a id="sym-747435"></a>

## FStateTreeStyle::GetBrushForSelectionBehaviorType

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/StateTreeStyle.cpp, строка 125 · function

```
const FSlateBrush * FStateTreeStyle::GetBrushForSelectionBehaviorType(const EStateTreeStateSelectionBehavior InSelectionBehavior,const bool bInHasChildren,const EStateTreeStateType InStateType)
```

AST · строки 125–163

```
127 Если (InSelectionBehavior == EStateTreeStateSelectionBehavior::None)
129   Возвращает Get().GetBrush("StateTreeEditor.SelectNone")
132 Если (InSelectionBehavior == EStateTreeStateSelectionBehavior::TryEnterState)
134   Возвращает Get().GetBrush("StateTreeEditor.TryEnterState")
137 Если (InSelectionBehavior == EStateTreeStateSelectionBehavior::TrySelectChildrenInOrder || InSelectionBehavior == EStateTreeStateSelectionBehavior::TrySelectChildrenWithHighestUtility || InSelectionBehavior == EStateTreeStateSelectionBehavior::TrySelectChildrenAtRandomWeightedByUtility)
141   Если (!bInHasChildren || InStateType == EStateTreeStateType::Linked || InStateType == EStateTreeStateType::LinkedAsset)
145     Возвращает Get().GetBrush("StateTreeEditor.TryEnterState")
148   Возвращает Get().GetBrush("StateTreeEditor.TrySelectChildrenInOrder")
152 Если (InSelectionBehavior == EStateTreeStateSelectionBehavior::TrySelectChildrenAtRandom)
154   Возвращает Get().GetBrush("StateTreeEditor.TrySelectChildrenAtRandom")
157 Если (InSelectionBehavior == EStateTreeStateSelectionBehavior::TryFollowTransitions)
159   Возвращает Get().GetBrush("StateTreeEditor.TryFollowTransitions")
162 Возвращает nullptr
```

<a id="sym-747436"></a>

## UE::StateTree::Editor::SCompactTreeView::Construct

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 21 · function

```
void UE::StateTree::Editor::SCompactTreeView::Construct(const FArguments & InArgs,const TNotNull<const UStateTree * > StateTree)
```

AST · строки 21–64

```
23 Записывает в WeakStateTree значение StateTree
24 Записывает в TextStyle значение InArgs._TextStyle ? InArgs._TextStyle : &FStateTreeStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")
25 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
26 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
28 Вызывает CacheStates()
30 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(4.f, 2.f, 4.f, 2.f) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SCompactTreeView::OnSearchBoxTextChanged) ] + SVerticalBox::Slot() [ SAssignNew(StateItemTree, STreeView<TSharedPtr<FStateItem>>) .SelectionMode(InArgs._SelectionMode) .TreeItemsSource(&FilteredRootItem->Children) .OnGenerateRow(this, &SCompactTreeView::GenerateStateItemRow) .OnGetChildren(this, &SCompactTreeView::GetStateItemChildren) .OnSelectionChanged(this, &SCompactTreeView::OnStateItemSelected) .OnExpansionChanged(this, &SCompactTreeView::OnStateItemExpansionChanged) .OnContextMenuOpening_Lambda([this]() { if (OnContextMenuOpening.IsBound()) { return OnContextMenuOpening.Execute(); } return SNullWidget::NullWidget.ToSharedPtr(); }) ] ]
63 Вызывает RestoreExpansionState()
```

<a id="sym-747437"></a>

## UE::StateTree::Editor::SCompactTreeView::Construct::__anone775a8550102

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 52 · function

```
UE::StateTree::Editor::SCompactTreeView::Construct::__anone775a8550102()
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [this]
53 Если (OnContextMenuOpening.IsBound())
55   Возвращает OnContextMenuOpening.Execute()
57 Возвращает SNullWidget::NullWidget.ToSharedPtr()
```

<a id="sym-747438"></a>

## UE::StateTree::Editor::SCompactTreeView::Refresh

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 66 · function

```
void UE::StateTree::Editor::SCompactTreeView::Refresh()
```

AST · строки 66–79

```
68 Если (!StateItemTree)
70   Завершает вызов без значения
73 Объявляет — TArray<FGuid> SelectedItemIDs = GetSelection();
75 Вызывает CacheStates()
76 Вызывает UpdateFilteredRoot(/*bRestoreSelection*/false)
78 Вызывает SetSelection(SelectedItemIDs)
```

<a id="sym-747439"></a>

## UE::StateTree::Editor::SCompactTreeView::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 81 · function

```
void UE::StateTree::Editor::SCompactTreeView::SetSelection(const TConstArrayView<FGuid> Selection)
```

AST · строки 81–109

```
83 Если (!StateItemTree)
85   Завершает вызов без значения
88 Если (bIsSettingSelection)
90   Завершает вызов без значения
93 Объявляет — TArray<TSharedPtr<FStateItem>> SelectedStates;
94 Вызывает FindStatesByIDRecursive(FilteredRootItem, Selection, SelectedStates)
96 Записывает в bIsSettingSelection значение true
98 Вызывает StateItemTree->ClearSelection()
99 Вызывает StateItemTree->SetItemSelection(SelectedStates, true)
101 Вызывает OnSelectionChangedInternal(SelectedStates)
103 Если (SelectedStates.Num() == 1)
105   Вызывает StateItemTree->RequestScrollIntoView(SelectedStates[0])
108 Записывает в bIsSettingSelection значение false
```

<a id="sym-747440"></a>

## UE::StateTree::Editor::SCompactTreeView::GetSelection

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 111 · function

```
TArray<FGuid> UE::StateTree::Editor::SCompactTreeView::GetSelection() const
```

AST · строки 111–125

```
113 Объявляет — TArray<FGuid> SelectedItemIDs;
115 Объявляет — TArray<TSharedPtr<FStateItem>> SelectedItems = StateItemTree->GetSelectedItems();
116 Перебор — for (const TSharedPtr<FStateItem>& Item : SelectedItems)
118   Если (Item)
120     Вызывает SelectedItemIDs.Add(Item->StateID)
124 Возвращает SelectedItemIDs
```

<a id="sym-747441"></a>

## UE::StateTree::Editor::SCompactTreeView::GetWidgetToFocusOnOpen

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 127 · function

```
TSharedPtr<SWidget> UE::StateTree::Editor::SCompactTreeView::GetWidgetToFocusOnOpen()
```

AST · строки 127–130

```
129 Возвращает SearchBox
```

<a id="sym-747442"></a>

## UE::StateTree::Editor::SCompactTreeView::CacheStates

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 132 · function

```
void UE::StateTree::Editor::SCompactTreeView::CacheStates()
```

AST · строки 132–139

```
134 Записывает в RootItem значение CreateStateItemInternal()
136 Вызывает CacheStatesInternal()
138 Записывает в FilteredRootItem значение RootItem
```

<a id="sym-747443"></a>

## UE::StateTree::Editor::SCompactTreeView::CreateNameWidgetInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 141 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::SCompactTreeView::CreateNameWidgetInternal(TSharedPtr<FStateItem> Item) const
```

AST · строки 141–150

```
143 Возвращает SNew(STextBlock) .Margin(FVector4f{4.f, 0.f, 0.f, 0.f}) .Text(Item->Desc) .TextStyle(TextStyle) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .IsEnabled(Item->bIsEnabled) .HighlightText_Lambda([this]() { return SearchBox.IsValid() ? SearchBox->GetText() : FText::GetEmpty(); })
```

<a id="sym-747444"></a>

## UE::StateTree::Editor::SCompactTreeView::CreateNameWidgetInternal::__anone775a8550202

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 149 · function

```
UE::StateTree::Editor::SCompactTreeView::CreateNameWidgetInternal::__anone775a8550202()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Возвращает SearchBox.IsValid() ? SearchBox->GetText() : FText::GetEmpty()
```

<a id="sym-747445"></a>

## UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRow

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 152 · function

```
TSharedRef<ITableRow> UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRow(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 152–182

```
154 Объявляет — TSharedRef<SHorizontalBox> Container = SNew(SHorizontalBox) .ToolTipText(Item->TooltipText) // Icon + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f, 4.0f, 2.0f) .AutoWidth() [ SNew(SImage) .Visibility(Item->Icon ? EVisibility::Visible : EVisibility::Collapsed) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(Item->Icon) .ColorAndOpacity(Item->Color) .IsEnabled(Item->bIsEnabled) ] // Name + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ CreateNameWidgetInternal(Item) ];
181 Возвращает GenerateStateItemRowInternal(Item, OwnerTable, Container)
```

<a id="sym-747446"></a>

## UE::StateTree::Editor::SCompactTreeView::CreateStateItemInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 184 · function

```
TSharedRef<SCompactTreeView::FStateItem> UE::StateTree::Editor::SCompactTreeView::CreateStateItemInternal() const
```

AST · строки 184–187

```
186 Возвращает MakeShared<FStateItem>()
```

<a id="sym-747447"></a>

## UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRowInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 189 · function

```
TSharedRef<STableRow<TSharedPtr<SCompactTreeView::FStateItem>>> UE::StateTree::Editor::SCompactTreeView::GenerateStateItemRowInternal(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<SHorizontalBox> Box)
```

AST · строки 189–196

```
192 Возвращает SNew(STableRow<TSharedPtr<FStateItem>>, OwnerTable) [ Box ]
```

<a id="sym-747448"></a>

## UE::StateTree::Editor::SCompactTreeView::OnSelectionChangedInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 198 · function

```
void UE::StateTree::Editor::SCompactTreeView::OnSelectionChangedInternal(TConstArrayView<TSharedPtr<FStateItem>> SelectedStates)
```

AST · строки 198–201

```
199 Пустое тело функции.
```

<a id="sym-747449"></a>

## UE::StateTree::Editor::SCompactTreeView::OnUpdatingFilteredRootInternal

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 203 · function

```
void UE::StateTree::Editor::SCompactTreeView::OnUpdatingFilteredRootInternal()
```

AST · строки 203–206

```
204 Пустое тело функции.
```

<a id="sym-747450"></a>

## UE::StateTree::Editor::SCompactTreeView::GetStateItemChildren

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 208 · function

```
void UE::StateTree::Editor::SCompactTreeView::GetStateItemChildren(TSharedPtr<FStateItem> Item,TArray<TSharedPtr<FStateItem>> & OutItems) const
```

AST · строки 208–214

```
210 Если (Item.IsValid())
212   Записывает в OutItems значение Item->Children
```

<a id="sym-747451"></a>

## UE::StateTree::Editor::SCompactTreeView::OnStateItemSelected

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 216 · function

```
void UE::StateTree::Editor::SCompactTreeView::OnStateItemSelected(TSharedPtr<FStateItem> SelectedItem,const ESelectInfo::Type Type)
```

AST · строки 216–244

```
219 Если (Type == ESelectInfo::Direct)
221   Завершает вызов без значения
224 Если (bIsSettingSelection)
226   Завершает вызов без значения
229 Если (OnSelectionChanged.IsBound())
231   Объявляет — TArray<FGuid> SelectedStateIDs;
233   Объявляет — TArray<TSharedPtr<FStateItem>> Selection = StateItemTree->GetSelectedItems();
234   Перебор — for (const TSharedPtr<FStateItem>& Item : Selection)
236     Если (Item)
238       Вызывает SelectedStateIDs.Add(Item->StateID)
242   Вызывает OnSelectionChanged.Execute(SelectedStateIDs)
```

<a id="sym-747452"></a>

## UE::StateTree::Editor::SCompactTreeView::OnStateItemExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 246 · function

```
void UE::StateTree::Editor::SCompactTreeView::OnStateItemExpansionChanged(TSharedPtr<FStateItem> ExpandedItem,const bool bInExpanded) const
```

AST · строки 246–266

```
249 Если (bIsRestoringExpansion || FilteredRootItem != RootItem)
251   Завершает вызов без значения
254 Если (ExpandedItem.IsValid() && ExpandedItem->StateID.IsValid())
256   Объявляет — FStateExpansionState& ExpansionState = StateExpansionStates.FindOrAdd(FObjectKey(WeakStateTree.Get()));
257   Если (bInExpanded)
259     Вызывает ExpansionState.CollapsedStates.Remove(ExpandedItem->StateID)
261   Иначе
263     Вызывает ExpansionState.CollapsedStates.Add(ExpandedItem->StateID)
```

<a id="sym-747453"></a>

## UE::StateTree::Editor::SCompactTreeView::OnSearchBoxTextChanged

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 268 · function

```
void UE::StateTree::Editor::SCompactTreeView::OnSearchBoxTextChanged(const FText & NewText)
```

AST · строки 268–279

```
270 Если (!StateItemTree.IsValid())
272   Завершает вызов без значения
275 Вызывает NewText.ToString().ParseIntoArrayWS(FilterStrings)
276 Вызывает FilterStrings.RemoveAll([](const FString& String) { return String.IsEmpty(); })
278 Вызывает UpdateFilteredRoot()
```

<a id="sym-747454"></a>

## UE::StateTree::Editor::SCompactTreeView::OnSearchBoxTextChanged::__anone775a8550302

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 276 · function

```
UE::StateTree::Editor::SCompactTreeView::OnSearchBoxTextChanged::__anone775a8550302(const FString& String)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — []
276 Возвращает String.IsEmpty()
```

<a id="sym-747455"></a>

## UE::StateTree::Editor::SCompactTreeView::UpdateFilteredRoot

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 281 · function

```
void UE::StateTree::Editor::SCompactTreeView::UpdateFilteredRoot(const bool bRestoreSelection)
```

AST · строки 281–315

```
283 Вызывает OnUpdatingFilteredRootInternal()
285 Вызывает FilteredRootItem.Reset()
287 Объявляет — TArray<FGuid> Selection;
288 Если (bRestoreSelection)
290   Записывает в Selection значение GetSelection()
293 Если (FilterStrings.IsEmpty())
296   Записывает в FilteredRootItem значение RootItem
297   Вызывает StateItemTree->SetTreeItemsSource(&FilteredRootItem->Children)
298   Вызывает RestoreExpansionState()
300 Иначе
302   Записывает в FilteredRootItem значение CreateStateItemInternal()
303   Вызывает FilterStateItemChildren(FilterStrings, /*bParentMatches*/false, RootItem->Children, FilteredRootItem->Children)
305   Вызывает StateItemTree->SetTreeItemsSource(&FilteredRootItem->Children)
306   Вызывает ExpandAll(FilteredRootItem->Children)
309 Если (bRestoreSelection)
311   Вызывает SetSelection(Selection)
314 Вызывает StateItemTree->RequestTreeRefresh()
```

<a id="sym-747456"></a>

## UE::StateTree::Editor::SCompactTreeView::FilterStateItemChildren

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 317 · function

```
int32 UE::StateTree::Editor::SCompactTreeView::FilterStateItemChildren(const TArray<FString> & FilterStrings,const bool bParentMatches,const TArray<TSharedPtr<FStateItem>> & SourceArray,TArray<TSharedPtr<FStateItem>> & OutDestArray)
```

AST · строки 317–362

```
319 Объявляет — int32 NumFound = 0;
321 Объявляет — auto MatchFilter = [&FilterStrings](const TSharedPtr<FStateItem>& SourceItem) { const FString ItemName = SourceItem->Desc.ToString(); for (const FString& Filter : FilterStrings) { if (ItemName.Contains(Filter)) { return true; } } return false; };
334 Перебор — for (const TSharedPtr<FStateItem>& SourceItem : SourceArray)
338   Объявляет — const bool bMatchesFilters = bParentMatches || MatchFilter(SourceItem);
340   Объявляет — int32 NumChildren = 0;
341   Если (bMatchesFilters)
343     Операция — NumChildren++
347   Объявляет — TArray<TSharedPtr<FStateItem>> FilteredChildren;
348   Обновляет NumChildren операцией += с FilterStateItemChildren(FilterStrings, bMatchesFilters, SourceItem->Children, FilteredChildren)
351   Если (NumChildren > 0)
353     Объявляет — TSharedPtr<FStateItem>& NewItem = OutDestArray.Add_GetRef(MakeShared<FStateItem>());
354     Записывает в *NewItem значение *SourceItem
355     Записывает в NewItem->Children значение FilteredChildren
357     Обновляет NumFound операцией += с NumChildren
361 Возвращает NumFound
```

<a id="sym-747457"></a>

## UE::StateTree::Editor::SCompactTreeView::FilterStateItemChildren::__anone775a8550402

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 322 · function

```
UE::StateTree::Editor::SCompactTreeView::FilterStateItemChildren::__anone775a8550402(const TSharedPtr<FStateItem>& SourceItem)
```

Лямбда AST · строки 322–332

```
321 Захват лямбды — [&FilterStrings]
323 Объявляет — const FString ItemName = SourceItem->Desc.ToString();
324 Перебор — for (const FString& Filter : FilterStrings)
326   Если (ItemName.Contains(Filter))
328     Возвращает true
331 Возвращает false
```

<a id="sym-747458"></a>

## UE::StateTree::Editor::SCompactTreeView::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 364 · function

```
void UE::StateTree::Editor::SCompactTreeView::ExpandAll(const TArray<TSharedPtr<FStateItem>> & Items)
```

AST · строки 364–371

```
366 Перебор — for (const TSharedPtr<FStateItem>& Item : Items)
368   Вызывает StateItemTree->SetItemExpansion(Item, true)
369   Вызывает ExpandAll(Item->Children)
```

<a id="sym-747459"></a>

## UE::StateTree::Editor::SCompactTreeView::FindStateByIDRecursive

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 373 · function

```
bool UE::StateTree::Editor::SCompactTreeView::FindStateByIDRecursive(const TSharedPtr<FStateItem> & Item,const FGuid StateID,TArray<TSharedPtr<FStateItem>> & OutPath)
```

AST · строки 373–393

```
375 Вызывает OutPath.Push(Item)
377 Если (Item->StateID == StateID)
379   Возвращает true
382 Перебор — for (const TSharedPtr<FStateItem>& ChildItem : Item->Children)
384   Если (FindStateByIDRecursive(ChildItem, StateID, OutPath))
386     Возвращает true
390 Вызывает OutPath.Pop()
392 Возвращает false
```

<a id="sym-747460"></a>

## UE::StateTree::Editor::SCompactTreeView::FindStatesByIDRecursive

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 395 · function

```
void UE::StateTree::Editor::SCompactTreeView::FindStatesByIDRecursive(const TSharedPtr<FStateItem> & Item,const TConstArrayView<FGuid> StateIDs,TArray<TSharedPtr<FStateItem>> & OutStates)
```

AST · строки 395–406

```
397 Если (StateIDs.Contains(Item->StateID))
399   Вызывает OutStates.Add(Item)
402 Перебор — for (const TSharedPtr<FStateItem>& ChildItem : Item->Children)
404   Вызывает FindStatesByIDRecursive(ChildItem, StateIDs, OutStates)
```

<a id="sym-747461"></a>

## UE::StateTree::Editor::SCompactTreeView::RestoreExpansionState

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Private/Widgets/SCompactTreeView.cpp, строка 408 · function

```
void UE::StateTree::Editor::SCompactTreeView::RestoreExpansionState()
```

AST · строки 408–431

```
410 Если (!StateItemTree.IsValid())
412   Завершает вызов без значения
415 Объявляет — const FStateExpansionState& ExpansionState = StateExpansionStates.FindOrAdd(FObjectKey(WeakStateTree.Get()));
417 Объявляет — TGuardValue RestoringExpansionGuard(bIsRestoringExpansion, true);
420 Вызывает ExpandAll(FilteredRootItem->Children)
423 Перебор — for (const FGuid& StateID : ExpansionState.CollapsedStates)
425   Объявляет — TArray<TSharedPtr<FStateItem>> Path;
426   Если (FindStateByIDRecursive(FilteredRootItem, StateID, Path))
428     Вызывает StateItemTree->SetItemExpansion(Path.Last(), false)
```

<a id="sym-747462"></a>

## FStateTreeStyle::Get

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 17 · prototype

```
UE_API FStateTreeStyle & FStateTreeStyle::Get()
```

[Разбор связанной реализации](symbols-0748.md#sym-747434)

<a id="sym-747463"></a>

## FStateTreeStyle::GetBrushForSelectionBehaviorType

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 19 · prototype

```
UE_API const FSlateBrush * FStateTreeStyle::GetBrushForSelectionBehaviorType(EStateTreeStateSelectionBehavior InSelectionBehavior,bool bInHasChildren,EStateTreeStateType InStateType)
```

[Разбор связанной реализации](symbols-0748.md#sym-747435)

<a id="sym-747464"></a>

## FStateTreeStyle::FContentRootScope::FContentRootScope

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 24 · function

```
FStateTreeStyle::FContentRootScope::FContentRootScope(FSlateStyleSet * InStyle,const FString & NewContentRoot)
```

AST · строки 24–29

```
25 Инициализирует — : Style(InStyle) , PreviousContentRoot(InStyle->GetContentRootDir())
28 Вызывает Style->SetContentRoot(NewContentRoot)
```

<a id="sym-747465"></a>

## FStateTreeStyle::FContentRootScope::~FContentRootScope

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 31 · function

```
FStateTreeStyle::FContentRootScope::~FContentRootScope()
```

Передаёт управление Style->SetContentRoot с аргументами PreviousContentRoot. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Style->SetContentRoot(PreviousContentRoot)
```

<a id="sym-747466"></a>

## FStateTreeStyle::FStateTreeStyle

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 42 · prototype

```
UE_API FStateTreeStyle::FStateTreeStyle(const FName & InStyleSetName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747431)

<a id="sym-747467"></a>

## FStateTreeStyle::Register

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 44 · prototype

```
UE_API void FStateTreeStyle::Register()
```

[Разбор связанной реализации](symbols-0748.md#sym-747432)

<a id="sym-747468"></a>

## FStateTreeStyle::Unregister

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 45 · prototype

```
UE_API void FStateTreeStyle::Unregister()
```

[Разбор связанной реализации](symbols-0748.md#sym-747433)

<a id="sym-747469"></a>

## FStateTreeStyle::FStateTreeStyle

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/Public/StateTreeStyle.h, строка 51 · prototype

```
UE_API FStateTreeStyle::FStateTreeStyle()
```

[Разбор связанной реализации](symbols-0748.md#sym-747430)

<a id="sym-747470"></a>

## UAssetDefinition_StateTree::GetAssetDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.cpp, строка 13 · function

```
FText UAssetDefinition_StateTree::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FAssetTypeActions_StateTree", "StateTree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("FAssetTypeActions_StateTree", "StateTree")
```

<a id="sym-747471"></a>

## UAssetDefinition_StateTree::GetAssetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_StateTree::GetAssetColor() const
```

Возвращает результат FColor с аргументами 201, 185, 29. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FColor(201, 185, 29)
```

<a id="sym-747472"></a>

## UAssetDefinition_StateTree::GetAssetClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.cpp, строка 23 · function

```
TSoftClassPtr<> UAssetDefinition_StateTree::GetAssetClass() const
```

Возвращает результат UStateTree::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UStateTree::StaticClass()
```

<a id="sym-747473"></a>

## UAssetDefinition_StateTree::GetAssetCategories

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StateTree::GetAssetCategories() const
```

AST · строки 28–37

```
30 Объявляет — static FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_StateTreeSubMenu_AI", "NPC"), ECategoryMenuType::Section), FAssetCategoryPath(EAssetCategoryPaths::Gameplay, LOCTEXT("StateTree_SubMenu_Gameplay", "Other"), ECategoryMenuType::Section) };
36 Возвращает Categories
```

<a id="sym-747474"></a>

## UAssetDefinition_StateTree::OpenAssets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.cpp, строка 39 · function

```
EAssetCommandResult UAssetDefinition_StateTree::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 39–47

```
41 Объявляет — FStateTreeEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FStateTreeEditorModule>("StateTreeEditorModule");
42 Перебор — for (UStateTree* StateTree : OpenArgs.LoadObjects<UStateTree>())
44   Вызывает EditorModule.CreateStateTreeEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, StateTree)
46 Возвращает EAssetCommandResult::Handled
```

<a id="sym-747475"></a>

## UAssetDefinition_StateTree::PerformAssetDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.cpp, строка 49 · function

```
EAssetCommandResult UAssetDefinition_StateTree::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 49–61

```
51 Объявляет — const UStateTree* OldStateTree = Cast<UStateTree>(DiffArgs.OldAsset);
52 Объявляет — const UStateTree* NewStateTree = Cast<UStateTree>(DiffArgs.NewAsset);
54 Если (OldStateTree == nullptr || NewStateTree == nullptr)
56   Возвращает EAssetCommandResult::Unhandled
59 Вызывает UE::StateTree::Diff::SDiffWidget::CreateDiffWindow(OldStateTree, NewStateTree, DiffArgs.OldRevision, DiffArgs.NewRevision, UStateTree::StaticClass())
60 Возвращает EAssetCommandResult::Handled
```

<a id="sym-747476"></a>

## UAssetDefinition_StateTree::GetAssetDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.h, строка 15 · prototype

```
FText UAssetDefinition_StateTree::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747470)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-747477"></a>

## UAssetDefinition_StateTree::GetAssetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_StateTree::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747471)

<a id="sym-747478"></a>

## UAssetDefinition_StateTree::GetAssetClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_StateTree::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-747479"></a>

## UAssetDefinition_StateTree::GetAssetCategories

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StateTree::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747473)

<a id="sym-747480"></a>

## UAssetDefinition_StateTree::OpenAssets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_StateTree::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747474)

<a id="sym-747481"></a>

## UAssetDefinition_StateTree::PerformAssetDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AssetDefinition_StateTree.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_StateTree::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747475)

<a id="sym-747482"></a>

## UE::StateTree::Diff::AreObjectsEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 14 · function

```
bool UE::StateTree::Diff::AreObjectsEqual(const UObject * ObjectA,const UObject * ObjectB)
```

AST · строки 14–40

```
16 Если (!ObjectA || !ObjectB)
18   Возвращает ObjectA == ObjectB
21 Если (ObjectA->GetClass() != ObjectB->GetClass())
23   Возвращает false
26 Если (ObjectA != ObjectB)
28   Объявляет — const FProperty* ClassProperty = ObjectA->GetClass()->PropertyLink;
29   Цикл с условием — while (ClassProperty)
31     Если (!ClassProperty->Identical_InContainer(ObjectA, ObjectB, /*ArrayIndex*/ 0, PPF_DeepComparison | PPF_ForDiff))
33       Возвращает false
35     Записывает в ClassProperty значение ClassProperty->PropertyLinkNext
39 Возвращает true
```

<a id="sym-747483"></a>

## UE::StateTree::Diff::AreNodesEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 42 · function

```
bool UE::StateTree::Diff::AreNodesEqual(const FStateTreeEditorNode & NodeA,const FStateTreeEditorNode & NodeB)
```

AST · строки 42–75

```
44 Объявляет — auto CompareDataView = [](FStateTreeDataView ViewA, FStateTreeDataView ViewB) { bool bInstanceEqual = false; if (ViewA.GetStruct() == ViewB.GetStruct()) { if (Cast<UClass>(ViewA.GetStruct())) { bInstanceEqual = AreObjectsEqual(static_cast<const UObject*>(ViewA.GetMemory()), static_cast<const UObject*>(ViewB.GetMemory())); } else if (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(ViewA.GetStruct())) { bInstanceEqual = ScriptStruct->CompareScriptStruct(ViewA.GetMemory(), ViewB.GetMemory(), PPF_DeepComparison | PPF_ForDiff); } } return bInstanceEqual; };
60 Объявляет — auto CompareStructView = [](FStructView ViewA, FStructView ViewB) { bool bEqual = false; if (ViewA.GetScriptStruct() == ViewB.GetScriptStruct()) { bEqual = ViewA.GetScriptStruct() == nullptr || ViewA.GetScriptStruct()->CompareScriptStruct(ViewA.GetMemory(), ViewB.GetMemory(), PPF_DeepComparison | PPF_ForDiff); } return bEqual; };
70 Возвращает CompareDataView(NodeA.GetInstance(), NodeB.GetInstance()) && CompareDataView(NodeA.GetExecutionRuntimeData(), NodeB.GetExecutionRuntimeData()) && CompareStructView(NodeA.GetNode(), NodeB.GetNode()) && NodeA.ExpressionIndent == NodeB.ExpressionIndent && NodeA.ExpressionOperand == NodeB.ExpressionOperand
```

<a id="sym-747484"></a>

## UE::StateTree::Diff::AreNodesEqual::__anon721fa1190102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 45 · function

```
UE::StateTree::Diff::AreNodesEqual::__anon721fa1190102(FStateTreeDataView ViewA, FStateTreeDataView ViewB)
```

Лямбда AST · строки 45–59

```
44 Захват лямбды — []
46 Объявляет — bool bInstanceEqual = false;
47 Если (ViewA.GetStruct() == ViewB.GetStruct())
49   Если (Cast<UClass>(ViewA.GetStruct()))
51     Записывает в bInstanceEqual значение AreObjectsEqual(static_cast<const UObject*>(ViewA.GetMemory()), static_cast<const UObject*>(ViewB.GetMemory()))
53   Иначе
53     Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(ViewA.GetStruct()))
55       Записывает в bInstanceEqual значение ScriptStruct->CompareScriptStruct(ViewA.GetMemory(), ViewB.GetMemory(), PPF_DeepComparison | PPF_ForDiff)
58 Возвращает bInstanceEqual
```

<a id="sym-747485"></a>

## UE::StateTree::Diff::AreNodesEqual::__anon721fa1190202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 61 · function

```
UE::StateTree::Diff::AreNodesEqual::__anon721fa1190202(FStructView ViewA, FStructView ViewB)
```

Лямбда AST · строки 61–68

```
60 Захват лямбды — []
62 Объявляет — bool bEqual = false;
63 Если (ViewA.GetScriptStruct() == ViewB.GetScriptStruct())
65   Записывает в bEqual значение ViewA.GetScriptStruct() == nullptr || ViewA.GetScriptStruct()->CompareScriptStruct(ViewA.GetMemory(), ViewB.GetMemory(), PPF_DeepComparison | PPF_ForDiff)
67 Возвращает bEqual
```

<a id="sym-747486"></a>

## UE::StateTree::Diff::AreNodeArraysEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 77 · function

```
bool UE::StateTree::Diff::AreNodeArraysEqual(const TArray<FStateTreeEditorNode> & ArrayA,const TArray<FStateTreeEditorNode> & ArrayB)
```

AST · строки 77–92

```
79 Объявляет — const int32 Count = ArrayA.Num();
80 Если (Count != ArrayB.Num())
82   Возвращает false
84 Цикл — for (int32 Index = 0; Index < Count; Index++)
86   Если (!AreNodesEqual(ArrayA[Index], ArrayB[Index]))
88     Возвращает false
91 Возвращает true
```

<a id="sym-747487"></a>

## UE::StateTree::Diff::AreStateTreeStatePropertyBagsEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 93 · function

```
bool UE::StateTree::Diff::AreStateTreeStatePropertyBagsEqual(const FInstancedPropertyBag & ParametersA,const FInstancedPropertyBag & ParametersB)
```

AST · строки 93–137

```
95 Если (ParametersA.GetNumPropertiesInBag() != ParametersB.GetNumPropertiesInBag())
97   Возвращает false
100 Объявляет — const UPropertyBag* BagA = ParametersA.GetPropertyBagStruct();
101 Объявляет — const UPropertyBag* BagB = ParametersB.GetPropertyBagStruct();
102 Если (!BagA || !BagB)
104   Возвращает BagA == BagB
107 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> DescsA = BagA->GetPropertyDescs();
108 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> DescsB = BagB->GetPropertyDescs();
109 Объявляет — const int32 Count = DescsA.Num();
110 Цикл — for (int32 Index = 0; Index < Count; Index++)
112   Если (DescsA[Index].Name != DescsB[Index].Name || !DescsA[Index].CompatibleType(DescsB[Index]))
115     Возвращает false
118   Объявляет — const FName Name = DescsA[Index].Name;
119   Объявляет — TValueOrError<FString, EPropertyBagResult> SerializedA = ParametersA.GetValueSerializedString(Name);
120   Объявляет — TValueOrError<FString, EPropertyBagResult> SerializedB = ParametersB.GetValueSerializedString(Name);
121   Если (SerializedA.HasError() || SerializedB.HasError())
123     Возвращает false
126   Если (SerializedA.HasValue() != SerializedB.HasValue())
128     Возвращает false
131   Если (SerializedA.GetValue() != SerializedB.GetValue())
133     Возвращает false
136 Возвращает true
```

<a id="sym-747488"></a>

## UE::StateTree::Diff::AreStateTreeStateParametersEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 139 · function

```
bool UE::StateTree::Diff::AreStateTreeStateParametersEqual(const FStateTreeStateParameters & ParametersA,const FStateTreeStateParameters & ParametersB)
```

AST · строки 139–151

```
141 Если (!AreStateTreeStatePropertyBagsEqual(ParametersA.Parameters, ParametersB.Parameters))
143   Возвращает false
145 Если (ParametersA.PropertyOverrides != ParametersB.PropertyOverrides)
147   Возвращает false
150 Возвращает true
```

<a id="sym-747489"></a>

## UE::StateTree::Diff::ArePropertiesEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 153 · function

```
bool UE::StateTree::Diff::ArePropertiesEqual(const UStateTreeState * StateA,const UStateTreeState * StateB)
```

AST · строки 153–165

```
155 Если (!StateA || !StateB)
157   Возвращает StateA == StateB
160 Возвращает StateA->Name == StateB->Name && StateA->Tag == StateB->Tag && StateA->ColorRef == StateB->ColorRef && StateA->Type == StateB->Type && StateA->SelectionBehavior == StateB->SelectionBehavior
```

<a id="sym-747490"></a>

## UE::StateTree::Diff::AreParametersEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 167 · function

```
bool UE::StateTree::Diff::AreParametersEqual(const UStateTreeState * StateA,const UStateTreeState * StateB)
```

Возвращает результат AreStateTreeStateParametersEqual с аргументами StateA->Parameters, StateB->Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает AreStateTreeStateParametersEqual(StateA->Parameters, StateB->Parameters)
```

<a id="sym-747491"></a>

## UE::StateTree::Diff::AreConditionsEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 172 · function

```
bool UE::StateTree::Diff::AreConditionsEqual(const UStateTreeState * StateA,const UStateTreeState * StateB)
```

Возвращает результат AreNodeArraysEqual с аргументами StateA->EnterConditions, StateB->EnterConditions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает AreNodeArraysEqual(StateA->EnterConditions, StateB->EnterConditions)
```

<a id="sym-747492"></a>

## UE::StateTree::Diff::AreConsiderationsEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 177 · function

```
bool UE::StateTree::Diff::AreConsiderationsEqual(const UStateTreeState * StateA,const UStateTreeState * StateB)
```

Возвращает результат AreNodeArraysEqual с аргументами StateA->Considerations, StateB->Considerations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает AreNodeArraysEqual(StateA->Considerations, StateB->Considerations)
```

<a id="sym-747493"></a>

## UE::StateTree::Diff::AreTasksEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 182 · function

```
bool UE::StateTree::Diff::AreTasksEqual(const UStateTreeState * StateA,const UStateTreeState * StateB)
```

Возвращает результат AreNodeArraysEqual с аргументами StateA->Tasks, StateB->Tasks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает AreNodeArraysEqual(StateA->Tasks, StateB->Tasks)
```

<a id="sym-747494"></a>

## UE::StateTree::Diff::AreTransitionsEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 187 · function

```
bool UE::StateTree::Diff::AreTransitionsEqual(const UStateTreeState * StateA,const UStateTreeState * StateB)
```

AST · строки 187–210

```
189 Если (StateA->Transitions.Num() != StateB->Transitions.Num())
191   Возвращает false
194 Цикл — for (int32 Index = 0; Index < StateA->Transitions.Num(); Index++)
196   Объявляет — const FStateTreeTransition* TransitionA = &StateA->Transitions[Index];
197   Объявляет — const FStateTreeTransition* TransitionB = &StateB->Transitions[Index];
198   Если (!TransitionA || !TransitionB)
200     Возвращает TransitionA == TransitionB
203   Объявляет — const bool bEqual = FStateTreeTransition::StaticStruct()->CompareScriptStruct(TransitionA, TransitionB, 0);
204   Если (!bEqual)
206     Возвращает false
209 Возвращает true
```

<a id="sym-747495"></a>

## UE::StateTree::Diff::AreStateTreePropertiesEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 212 · function

```
bool UE::StateTree::Diff::AreStateTreePropertiesEqual(const UStateTreeEditorData * StateTreeDataA,const UStateTreeEditorData * StateTreeDataB)
```

AST · строки 212–257

```
215 Объявляет — bool bBindingsEqual = StateTreeDataA->EditorBindings.GetBindings().Num() == StateTreeDataB->EditorBindings.GetBindings().Num();
216 Если (bBindingsEqual)
218   Перебор — for (const FPropertyBindingBinding& PropertyPathBinding : StateTreeDataA->EditorBindings.GetBindings())
220     Объявляет — const FPropertyBindingPath& PropertyPathTarget = PropertyPathBinding.GetTargetPath();
221     Если (StateTreeDataB->EditorBindings.HasBinding(PropertyPathBinding.GetTargetPath()))
223       Если (*StateTreeDataA->EditorBindings.GetBindingSource(PropertyPathTarget) != *StateTreeDataB->EditorBindings.GetBindingSource(PropertyPathTarget))
225         Записывает в bBindingsEqual значение false
226         Выходит из ближайшего цикла или switch — break;
229     Иначе
231       Записывает в bBindingsEqual значение false
232       Выходит из ближайшего цикла или switch — break;
236 Если (!bBindingsEqual)
238   Возвращает false
242 Если (!AreNodeArraysEqual(StateTreeDataA->Evaluators, StateTreeDataB->Evaluators))
244   Возвращает false
246 Если (!AreNodeArraysEqual(StateTreeDataA->GlobalTasks, StateTreeDataB->GlobalTasks))
248   Возвращает false
252 Если (!AreStateTreeStatePropertyBagsEqual(StateTreeDataA->GetRootParametersPropertyBag(), StateTreeDataB->GetRootParametersPropertyBag()))
254   Возвращает false
256 Возвращает true
```

<a id="sym-747496"></a>

## UE::StateTree::Diff::GetPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 259 · function

```
FPropertySoftPath UE::StateTree::Diff::GetPropertyPath(const FPropertyBindingPath & StateTreePropertyPath,const UStateTreeState * StateTreeState)
```

AST · строки 259–308

```
261 Объявляет — TArray<FName> Path;
262 Объявляет — auto CheckNodes = [&StateTreePropertyPath, &Path](const TArray<FStateTreeEditorNode>& List, FName PathSegmentName) { for (int i = 0; i < List.Num(); i++) { if (List[i].ID == StateTreePropertyPath.GetStructID()) { Path.Add(PathSegmentName); Path.Add(FName(FString::FromInt(i))); const FStateTreeDataView Instance = List[i].GetInstance(); if (Cast<UClass>(Instance.GetStruct())) { Path.Add(FName("InstanceObject")); } else { Path.Add(FName("Instance")); } return true; } } return false; };
284 Объявляет — auto CheckTransitions = [StateTreePropertyPath, &Path](const TArray<FStateTreeTransition>& List, FName PathSegmentName) { for (int i = 0; i < List.Num(); i++) { if (List[i].ID == StateTreePropertyPath.GetStructID()) { Path.Add(PathSegmentName); Path.Add(FName(FString::FromInt(i))); return true; } } return false; };
297 Если (CheckNodes(StateTreeState->EnterConditions, "EnterConditions") || CheckNodes(StateTreeState->Tasks, "Tasks") || CheckTransitions(StateTreeState->Transitions, "Transitions"))
301   Перебор — for (const FPropertyBindingPathSegment& PropertySegment : StateTreePropertyPath.GetSegments())
303     Вызывает Path.Add(PropertySegment.GetName())
307 Возвращает FPropertySoftPath(Path)
```

<a id="sym-747497"></a>

## UE::StateTree::Diff::GetPropertyPath::__anon721fa1190302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 263 · function

```
UE::StateTree::Diff::GetPropertyPath::__anon721fa1190302(const TArray<FStateTreeEditorNode>& List, FName PathSegmentName)
```

Лямбда AST · строки 263–283

```
262 Захват лямбды — [&StateTreePropertyPath, &Path]
264 Цикл — for (int i = 0; i < List.Num(); i++)
266   Если (List[i].ID == StateTreePropertyPath.GetStructID())
268     Вызывает Path.Add(PathSegmentName)
269     Вызывает Path.Add(FName(FString::FromInt(i)))
270     Объявляет — const FStateTreeDataView Instance = List[i].GetInstance();
271     Если (Cast<UClass>(Instance.GetStruct()))
273       Вызывает Path.Add(FName("InstanceObject"))
275     Иначе
277       Вызывает Path.Add(FName("Instance"))
279     Возвращает true
282 Возвращает false
```

<a id="sym-747498"></a>

## UE::StateTree::Diff::GetPropertyPath::__anon721fa1190402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 285 · function

```
UE::StateTree::Diff::GetPropertyPath::__anon721fa1190402(const TArray<FStateTreeTransition>& List, FName PathSegmentName)
```

Лямбда AST · строки 285–296

```
284 Захват лямбды — [StateTreePropertyPath, &Path]
286 Цикл — for (int i = 0; i < List.Num(); i++)
288   Если (List[i].ID == StateTreePropertyPath.GetStructID())
290     Вызывает Path.Add(PathSegmentName)
291     Вызывает Path.Add(FName(FString::FromInt(i)))
292     Возвращает true
295 Возвращает false
```

<a id="sym-747499"></a>

## UE::StateTree::Diff::GetBindingsDifferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 310 · function

```
void UE::StateTree::Diff::GetBindingsDifferences(UStateTreeEditorData * StateTreeDataA,UStateTreeEditorData * StateTreeDataB,TArray<FSingleDiffEntry> & OutDiffEntries)
```

AST · строки 310–380

```
312 Операция — struct FBindingDiff { FPropertyBindingPath TargetPath; FPropertyBindingPath SourcePathA; FPropertyBindingPath SourcePathB; }
319 Объявляет — TArray<FBindingDiff> BindingDiffs;
321 Перебор — for (const FPropertyBindingBinding& PropertyPathBinding : StateTreeDataA->EditorBindings.GetBindings())
323   Объявляет — FPropertyBindingPath PropertyPathTarget = PropertyPathBinding.GetTargetPath();
324   Объявляет — FPropertyBindingPath PropertyPathSource = PropertyPathBinding.GetSourcePath();
326   Объявляет — FBindingDiff Entry;
327   Записывает в Entry.TargetPath значение PropertyPathTarget
328   Записывает в Entry.SourcePathA значение PropertyPathSource
329   Вызывает BindingDiffs.Add(Entry)
331 Перебор — for (const FPropertyBindingBinding& PropertyPathBinding : StateTreeDataB->EditorBindings.GetBindings())
333   Объявляет — FPropertyBindingPath PropertyPathTarget = PropertyPathBinding.GetTargetPath();
334   Объявляет — FPropertyBindingPath PropertyPathSource = PropertyPathBinding.GetSourcePath();
335   Объявляет — bool bFound = false;
336   Перебор — for (FBindingDiff& Diff : BindingDiffs)
338     Если (Diff.TargetPath == PropertyPathTarget)
340       Записывает в Diff.SourcePathB значение PropertyPathSource
341       Записывает в bFound значение true
342       Выходит из ближайшего цикла или switch — break;
345   Если (!bFound)
347     Объявляет — FBindingDiff Entry;
348     Записывает в Entry.TargetPath значение PropertyPathTarget
349     Записывает в Entry.SourcePathB значение PropertyPathSource
350     Вызывает BindingDiffs.Add(Entry)
354 Перебор — for (const FBindingDiff& DiffEntry : BindingDiffs)
356   Если (DiffEntry.SourcePathA != DiffEntry.SourcePathB)
358     Объявляет — const UStateTreeState* TargetStateA = StateTreeDataA->GetStateByStructID(DiffEntry.TargetPath.GetStructID());
359     Объявляет — const UStateTreeState* TargetStateB = StateTreeDataB->GetStateByStructID(DiffEntry.TargetPath.GetStructID());
361     Если (TargetStateA && TargetStateB)
363       Объявляет — FStateSoftPath StatePathA(TargetStateA);
364       Объявляет — FStateSoftPath StatePathB(TargetStateB);
365       Объявляет — FPropertySoftPath PropertyPath = GetPropertyPath(DiffEntry.TargetPath, TargetStateA);
367       Объявляет — EStateDiffType StateTreeDiffType = EStateDiffType::BindingChanged;
368       Если (DiffEntry.SourcePathA.IsPathEmpty())
370         Записывает в StateTreeDiffType значение EStateDiffType::BindingAddedToB
372       Иначе
372         Если (DiffEntry.SourcePathB.IsPathEmpty())
374           Записывает в StateTreeDiffType значение EStateDiffType::BindingAddedToA
376       Вызывает OutDiffEntries.Add(FSingleDiffEntry(StatePathA, StatePathB, StateTreeDiffType, PropertyPath))
```

<a id="sym-747500"></a>

## UE::StateTree::Diff::FAsyncDiff::FAsyncDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 382 · function

```
UE::StateTree::Diff::FAsyncDiff::FAsyncDiff(const TSharedRef<SStateTreeView> & LeftTree,const TSharedRef<SStateTreeView> & RightTree)
```

AST · строки 382–386

```
383 Инициализирует — : TAsyncTreeDifferences(RootNodesAttribute(LeftTree), RootNodesAttribute(RightTree)) , LeftView(LeftTree) , RightView(RightTree)
386 Пустое тело функции.
```

<a id="sym-747501"></a>

## UE::StateTree::Diff::FAsyncDiff::RootNodesAttribute

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 388 · function

```
TAttribute<TArray<TWeakObjectPtr<UStateTreeState>>> UE::StateTree::Diff::FAsyncDiff::RootNodesAttribute(TWeakPtr<SStateTreeView> StateTreeView)
```

AST · строки 388–400

```
390 Возвращает TAttribute<TArray<TWeakObjectPtr<UStateTreeState>>>::CreateLambda([StateTreeView]() { if (const TSharedPtr<SStateTreeView> TreeView = StaticCastSharedPtr<SStateTreeView>(StateTreeView.Pin())) { TArray<TWeakObjectPtr<UStateTreeState>> SubTrees; TreeView->GetViewModel()->GetSubTrees(SubTrees); return SubTrees; } return TArray<TWeakObjectPtr<UStateTreeState>>(); })
```

<a id="sym-747502"></a>

## UE::StateTree::Diff::FAsyncDiff::RootNodesAttribute::__anon721fa1190502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 391 · function

```
UE::StateTree::Diff::FAsyncDiff::RootNodesAttribute::__anon721fa1190502()
```

Лямбда AST · строки 391–399

```
390 Захват лямбды — [StateTreeView]
392 Если (const TSharedPtr<SStateTreeView> TreeView = StaticCastSharedPtr<SStateTreeView>(StateTreeView.Pin()))
394   Объявляет — TArray<TWeakObjectPtr<UStateTreeState>> SubTrees;
395   Вызывает TreeView->GetViewModel()->GetSubTrees(SubTrees)
396   Возвращает SubTrees
398 Возвращает TArray<TWeakObjectPtr<UStateTreeState>>()
```

<a id="sym-747503"></a>

## UE::StateTree::Diff::FAsyncDiff::GetStatesDifferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 402 · function

```
void UE::StateTree::Diff::FAsyncDiff::GetStatesDifferences(TArray<FSingleDiffEntry> & OutDiffEntries) const
```

AST · строки 402–491

```
404 Объявляет — TArray<FString> RemovedStates;
405 Объявляет — TArray<FString> AddedStates;
406 Вызывает ForEach(ETreeTraverseOrder::PreOrder, [&](const TUniquePtr<DiffNodeType>& Node) -> ETreeTraverseControl { FStateSoftPath StatePath; UStateTreeState* LeftState = Node->ValueA.Get(); UStateTreeState* RightState = Node->ValueB.Get(); if (LeftState) { StatePath = FStateSoftPath(LeftState); } else if (RightState) { StatePath = FStateSoftPath(RightState); } EStateDiffType StateTreeDiffType = EStateDiffType::Invalid; bool bSkipChildren = false; switch (Node->DiffResult) { case ETreeDiffResult::MissingFromTree1: StateTreeDiffType = EStateDiffType::StateAddedToB; AddedStates.Add(StatePath.ToDisplayName(true)); if (RemovedStates.Contains(StatePath.ToDisplayName(true))) { StateTreeDiffType = EStateDiffType::StateMoved; } bSkipChildren = true; break; case ETreeDiffResult::MissingFromTree2: StateTreeDiffType = EStateDiffType::StateAddedToA; RemovedStates.Add(StatePath.ToDisplayName(true)); if (AddedStates.Contains(StatePath.ToDisplayName(true))) { StateTreeDiffType = EStateDiffType::StateMoved; } bSkipChildren = true; break; case ETreeDiffResult::DifferentValues: StateTreeDiffType = EStateDiffType::StateChanged; break; case ETreeDiffResult::Identical: StateTreeDiffType = EStateDiffType::Identical; if (LeftState && RightState) { if (LeftState->bEnabled != RightState->bEnabled) { StateTreeDiffType = RightState->bEnabled ? EStateDiffType::StateEnabled : EStateDiffType::StateDisabled; } } break; default: return ETreeTraverseControl::Continue; } if (StateTreeDiffType == EStateDiffType::Identical) { return ETreeTraverseControl::Continue; } if (StateTreeDiffType == EStateDiffType::StateMoved) { for (FSingleDiffEntry& DiffEntry : OutDiffEntries) { if (DiffEntry.Identifier.ToDisplayName(true) == StatePath.ToDisplayName(true)) { if (DiffEntry.DiffType == EStateDiffType::StateAddedToA) { DiffEntry.SecondaryIdentifier = StatePath; } else { DiffEntry.SecondaryIdentifier = DiffEntry.Identifier; DiffEntry.Identifier = StatePath; } DiffEntry.DiffType = EStateDiffType::StateMoved; // For now, we are skipping children, we may need to revisit that return ETreeTraverseControl::SkipChildren; } } } OutDiffEntries.Add(FSingleDiffEntry(StatePath, StateTreeDiffType)); return bSkipChildren ? ETreeTraverseControl::SkipChildren : ETreeTraverseControl::Continue; })
```

<a id="sym-747504"></a>

## UE::StateTree::Diff::FAsyncDiff::GetStatesDifferences::__anon721fa1190602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 407 · function

```
ETreeTraverseControl UE::StateTree::Diff::FAsyncDiff::GetStatesDifferences::__anon721fa1190602(const TUniquePtr<DiffNodeType>& Node)
```

Лямбда AST · строки 407–490

```
406 Захват лямбды — [&]
408 Объявляет — FStateSoftPath StatePath;
409 Объявляет — UStateTreeState* LeftState = Node->ValueA.Get();
410 Объявляет — UStateTreeState* RightState = Node->ValueB.Get();
411 Если (LeftState)
413   Записывает в StatePath значение FStateSoftPath(LeftState)
415 Иначе
415   Если (RightState)
417     Записывает в StatePath значение FStateSoftPath(RightState)
420 Объявляет — EStateDiffType StateTreeDiffType = EStateDiffType::Invalid;
421 Объявляет — bool bSkipChildren = false;
422 Выбор ветви — switch (Node->DiffResult)
424   Ветка ETreeDiffResult::MissingFromTree1
425     Записывает в StateTreeDiffType значение EStateDiffType::StateAddedToB
426     Вызывает AddedStates.Add(StatePath.ToDisplayName(true))
427     Если (RemovedStates.Contains(StatePath.ToDisplayName(true)))
429       Записывает в StateTreeDiffType значение EStateDiffType::StateMoved
431     Записывает в bSkipChildren значение true
432     Выходит из ближайшего цикла или switch — break;
433   Ветка ETreeDiffResult::MissingFromTree2
434     Записывает в StateTreeDiffType значение EStateDiffType::StateAddedToA
435     Вызывает RemovedStates.Add(StatePath.ToDisplayName(true))
436     Если (AddedStates.Contains(StatePath.ToDisplayName(true)))
438       Записывает в StateTreeDiffType значение EStateDiffType::StateMoved
440     Записывает в bSkipChildren значение true
441     Выходит из ближайшего цикла или switch — break;
442   Ветка ETreeDiffResult::DifferentValues
443     Записывает в StateTreeDiffType значение EStateDiffType::StateChanged
444     Выходит из ближайшего цикла или switch — break;
445   Ветка ETreeDiffResult::Identical
446     Записывает в StateTreeDiffType значение EStateDiffType::Identical
447     Если (LeftState && RightState)
449       Если (LeftState->bEnabled != RightState->bEnabled)
451         Записывает в StateTreeDiffType значение RightState->bEnabled ? EStateDiffType::StateEnabled : EStateDiffType::StateDisabled
454     Выходит из ближайшего цикла или switch — break;
455   Ветка default
456     Возвращает ETreeTraverseControl::Continue
459 Если (StateTreeDiffType == EStateDiffType::Identical)
461   Возвращает ETreeTraverseControl::Continue
464 Если (StateTreeDiffType == EStateDiffType::StateMoved)
466   Перебор — for (FSingleDiffEntry& DiffEntry : OutDiffEntries)
468     Если (DiffEntry.Identifier.ToDisplayName(true) == StatePath.ToDisplayName(true))
470       Если (DiffEntry.DiffType == EStateDiffType::StateAddedToA)
472         Записывает в DiffEntry.SecondaryIdentifier значение StatePath
474       Иначе
476         Записывает в DiffEntry.SecondaryIdentifier значение DiffEntry.Identifier
477         Записывает в DiffEntry.Identifier значение StatePath
479       Записывает в DiffEntry.DiffType значение EStateDiffType::StateMoved
482       Возвращает ETreeTraverseControl::SkipChildren
487 Вызывает OutDiffEntries.Add(FSingleDiffEntry(StatePath, StateTreeDiffType))
489 Возвращает bSkipChildren ? ETreeTraverseControl::SkipChildren : ETreeTraverseControl::Continue
```

<a id="sym-747505"></a>

## UE::StateTree::Diff::FAsyncDiff::GetStateTreeDifferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 493 · function

```
void UE::StateTree::Diff::FAsyncDiff::GetStateTreeDifferences(TArray<FSingleDiffEntry> & OutDiffEntries) const
```

AST · строки 493–515

```
495 Если (LeftView && RightView)
497   Объявляет — const FStateTreeViewModel* LeftViewModel = LeftView->GetViewModel().Get();
498   Объявляет — const FStateTreeViewModel* RightViewModel = RightView->GetViewModel().Get();
499   Если (LeftViewModel && RightViewModel)
501     Объявляет — UStateTreeEditorData* LeftEditorData = Cast<UStateTreeEditorData>(LeftViewModel->GetStateTree()->EditorData);
502     Объявляет — UStateTreeEditorData* RightEditorData = Cast<UStateTreeEditorData>(RightViewModel->GetStateTree()->EditorData);
503     Если (!AreStateTreePropertiesEqual(LeftEditorData, RightEditorData))
505       Вызывает OutDiffEntries.Add(FSingleDiffEntry( /*Identifier*/FStateSoftPath(), EStateDiffType::StateTreePropertiesChanged))
510     Вызывает GetStatesDifferences(OutDiffEntries)
512     Вызывает GetBindingsDifferences(LeftEditorData, RightEditorData, OutDiffEntries)
```

<a id="sym-747506"></a>

## TTreeDiffSpecification::AreValuesEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 520 · function

```
bool TTreeDiffSpecification::AreValuesEqual(const TWeakObjectPtr<UStateTreeState> & StateTreeNodeA,const TWeakObjectPtr<UStateTreeState> & StateTreeNodeB,TArray<FPropertySoftPath> *) const
```

AST · строки 520–539

```
522 Объявляет — const TStrongObjectPtr<UStateTreeState> StrongStateA = StateTreeNodeA.Pin();
523 Объявляет — const TStrongObjectPtr<UStateTreeState> StrongStateB = StateTreeNodeB.Pin();
524 Объявляет — const UStateTreeState* StateA = StrongStateA.Get();
525 Объявляет — const UStateTreeState* StateB = StrongStateB.Get();
527 Если (!StateA || !StateB)
529   Возвращает StateA == StateB
532 Объявляет — using namespace UE::StateTree::Diff;
533 Возвращает ArePropertiesEqual(StateA, StateB) && AreParametersEqual(StateA, StateB) && AreConditionsEqual(StateA, StateB) && AreTasksEqual(StateA, StateB) && AreTransitionsEqual(StateA, StateB) && AreConsiderationsEqual(StateA, StateB)
```

<a id="sym-747507"></a>

## TTreeDiffSpecification::AreMatching

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 541 · function

```
bool TTreeDiffSpecification::AreMatching(const TWeakObjectPtr<UStateTreeState> & StateTreeNodeA,const TWeakObjectPtr<UStateTreeState> & StateTreeNodeB,TArray<FPropertySoftPath> *) const
```

AST · строки 541–553

```
543 Объявляет — const TStrongObjectPtr<UStateTreeState> StrongStateA = StateTreeNodeA.Pin();
544 Объявляет — const TStrongObjectPtr<UStateTreeState> StrongStateB = StateTreeNodeB.Pin();
545 Объявляет — const UStateTreeState* StateA = StrongStateA.Get();
546 Объявляет — const UStateTreeState* StateB = StrongStateB.Get();
547 Если (!StateA || !StateB)
549   Возвращает StateA == StateB
552 Возвращает StateA->ID == StateB->ID
```

<a id="sym-747508"></a>

## TTreeDiffSpecification::GetChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.cpp, строка 555 · function

```
void TTreeDiffSpecification::GetChildren(const TWeakObjectPtr<UStateTreeState> & InParent,TArray<TWeakObjectPtr<UStateTreeState>> & OutChildren) const
```

AST · строки 555–566

```
557 Объявляет — const TStrongObjectPtr<UStateTreeState> StrongParent = InParent.Pin();
558 Если (UStateTreeState* InParentPtr = StrongParent.Get())
560   Вызывает OutChildren.Reserve(InParentPtr->Children.Num())
561   Перебор — for (const TObjectPtr<UStateTreeState>& Child : InParentPtr->Children)
563     Вызывает OutChildren.Add(Child)
```

<a id="sym-747509"></a>

## UE::StateTree::Diff::FAsyncDiff::FAsyncDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 18 · prototype

```
UE_API UE::StateTree::Diff::FAsyncDiff::FAsyncDiff(const TSharedRef<SStateTreeView> & LeftTree,const TSharedRef<SStateTreeView> & RightTree)
```

[Разбор связанной реализации](symbols-0748.md#sym-747500)

<a id="sym-747510"></a>

## UE::StateTree::Diff::FAsyncDiff::GetStateTreeDifferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 20 · prototype

```
UE_API void UE::StateTree::Diff::FAsyncDiff::GetStateTreeDifferences(TArray<FSingleDiffEntry> & OutDiffEntries) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747505)

<a id="sym-747511"></a>

## UE::StateTree::Diff::FAsyncDiff::GetStatesDifferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 23 · prototype

```
UE_API void UE::StateTree::Diff::FAsyncDiff::GetStatesDifferences(TArray<FSingleDiffEntry> & OutDiffEntries) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747503)

<a id="sym-747512"></a>

## UE::StateTree::Diff::FAsyncDiff::RootNodesAttribute

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 25 · prototype

```
UE_API TAttribute<TArray<TWeakObjectPtr<UStateTreeState>>> UE::StateTree::Diff::FAsyncDiff::RootNodesAttribute(TWeakPtr<SStateTreeView> StateTreeView)
```

[Разбор связанной реализации](symbols-0748.md#sym-747501)

<a id="sym-747513"></a>

## TTreeDiffSpecification::AreValuesEqual

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 37 · prototype

```
UE_API bool TTreeDiffSpecification::AreValuesEqual(const TWeakObjectPtr<UStateTreeState> & StateTreeNodeA,const TWeakObjectPtr<UStateTreeState> & StateTreeNodeB,TArray<FPropertySoftPath> * OutDifferingProperties=nullptr) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747506)

<a id="sym-747514"></a>

## TTreeDiffSpecification::AreMatching

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 39 · prototype

```
UE_API bool TTreeDiffSpecification::AreMatching(const TWeakObjectPtr<UStateTreeState> & StateTreeNodeA,const TWeakObjectPtr<UStateTreeState> & StateTreeNodeB,TArray<FPropertySoftPath> * OutDifferingProperties=nullptr) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747507)

<a id="sym-747515"></a>

## TTreeDiffSpecification::GetChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 41 · prototype

```
UE_API void TTreeDiffSpecification::GetChildren(const TWeakObjectPtr<UStateTreeState> & InParent,TArray<TWeakObjectPtr<UStateTreeState>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747508)

<a id="sym-747516"></a>

## TTreeDiffSpecification::ShouldMatchByValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 43 · function

```
bool TTreeDiffSpecification::ShouldMatchByValue(const TWeakObjectPtr<UStateTreeState> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-747517"></a>

## TTreeDiffSpecification::ShouldInheritEqualFromChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/AsyncStateTreeDiff.h, строка 48 · function

```
bool TTreeDiffSpecification::ShouldInheritEqualFromChildren(const TWeakObjectPtr<UStateTreeState> &,const TWeakObjectPtr<UStateTreeState> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-747518"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStateTreeCompile,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-747519"></a>

## UStateTreeCompileAllCommandlet::UStateTreeCompileAllCommandlet

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.cpp, строка 20 · function

```
UStateTreeCompileAllCommandlet::UStateTreeCompileAllCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-747520"></a>

## UStateTreeCompileAllCommandlet::Main

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.cpp, строка 25 · function

```
int32 UStateTreeCompileAllCommandlet::Main(const FString & Params)
```

AST · строки 25–70

```
28 Объявляет — TArray<FString> Tokens;
29 Объявляет — TArray<FString> Switches;
32 Объявляет — const FString ParamsUpperCase = Params.ToUpper();
33 Объявляет — const TCHAR* Parms = *ParamsUpperCase;
34 Вызывает ParseCommandLine(Parms, Tokens, Switches)
37 Объявляет — bool bNoSourceControl = Switches.Contains(TEXT("nosourcecontrol"));
38 Объявляет — FScopedSourceControl SourceControl;
39 Записывает в SourceControlProvider значение bNoSourceControl ? nullptr : &SourceControl.GetProvider()
42 Вызывает UE_LOGF(LogStateTreeCompile, Display, "Loading Asset Registry...")
43 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName);
44 Вызывает AssetRegistryModule.Get().SearchAllAssets(/*bSynchronousSearch =*/true)
45 Вызывает UE_LOGF(LogStateTreeCompile, Display, "Finished Loading Asset Registry.")
47 Вызывает UE_LOGF(LogStateTreeCompile, Display, "Gathering All StateTrees From Asset Registry...")
48 Объявляет — TArray<FAssetData> StateTreeAssetList;
49 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UStateTree::StaticClass()->GetClassPathName(), StateTreeAssetList, /*bSearchSubClasses*/false)
51 Объявляет — int32 Counter = 0;
52 Перебор — for (const FAssetData& Asset : StateTreeAssetList)
54   Объявляет — const FString ObjectPath = Asset.GetObjectPathString();
55   Вызывает UE_LOGF(LogStateTreeCompile, Display, "Loading and Compiling: '%ls' [%d/%d]...", *ObjectPath, Counter+1, StateTreeAssetList.Num())
57   Объявляет — UStateTree* StateTree = Cast<UStateTree>(StaticLoadObject(Asset.GetClass(), /*Outer*/nullptr, *ObjectPath, /*FileName*/nullptr, LOAD_NoWarn));
58   Если (StateTree == nullptr)
60     Вызывает UE_LOGF(LogStateTreeCompile, Error, "Failed to Load: '%ls'.", *ObjectPath)
62   Иначе
64     Вызывает CompileAndSaveStateTree(StateTree)
66   Операция — Counter++
69 Возвращает 0
```

<a id="sym-747521"></a>

## UStateTreeCompileAllCommandlet::CompileAndSaveStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.cpp, строка 72 · function

```
bool UStateTreeCompileAllCommandlet::CompileAndSaveStateTree(TNonNullPtr<UStateTree> StateTree) const
```

AST · строки 72–130

```
74 Объявляет — UPackage* Package = StateTree->GetPackage();
75 Объявляет — const FString PackageFileName = SourceControlHelpers::PackageFilename(Package);
78 Объявляет — FStateTreeCompilerLog Log;
79 Объявляет — const bool bSuccess = UStateTreeEditingSubsystem::CompileStateTree(StateTree, Log);
81 Если (!bSuccess)
83   Возвращает false
87 Если (SourceControlProvider != nullptr)
89   Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider->GetState(PackageFileName, EStateCacheUsage::ForceUpdate);
91   Если (SourceControlState.IsValid())
93     Объявляет — FString OtherCheckedOutUser;
94     Если (SourceControlState->IsCheckedOutOther(&OtherCheckedOutUser))
96       Вызывает UE_LOGF(LogStateTreeCompile, Error, "Overwriting package %ls already checked out by %ls, will not submit", *PackageFileName, *OtherCheckedOutUser)
97       Возвращает false
99     Иначе
99       Если (!SourceControlState->IsCurrent())
101         Вызывает UE_LOGF(LogStateTreeCompile, Error, "Overwriting package %ls (not at head revision), will not submit", *PackageFileName)
102         Возвращает false
104       Иначе
104         Если (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
106           Вызывает UE_LOGF(LogStateTreeCompile, Log, "Package %ls already checked out", *PackageFileName)
108         Иначе
108           Если (SourceControlState->IsSourceControlled())
110             Вызывает UE_LOGF(LogStateTreeCompile, Log, "Checking out package %ls from revision control", *PackageFileName)
111             Если (SourceControlProvider->Execute(ISourceControlOperation::Create<FCheckOut>(), PackageFileName) != ECommandResult::Succeeded)
113               Вызывает UE_LOGF(LogStateTreeCompile, Log, "Failed to check out package %ls from revision control", *PackageFileName)
114               Возвращает false
121 Если (!SavePackageHelper(Package, PackageFileName))
123   Вызывает UE_LOGF(LogStateTreeCompile, Error, "Failed to save %ls.", *PackageFileName)
124   Возвращает false
127 Вызывает UE_LOGF(LogStateTreeCompile, Log, "Compile and save %ls succeeded.", *PackageFileName)
129 Возвращает true
```

<a id="sym-747522"></a>

## UStateTreeCompileAllCommandlet::UStateTreeCompileAllCommandlet

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.h, строка 20 · prototype

```
UStateTreeCompileAllCommandlet::UStateTreeCompileAllCommandlet(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0748.md#sym-747519)

<a id="sym-747523"></a>

## UStateTreeCompileAllCommandlet::Main

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.h, строка 23 · prototype

```
int32 UStateTreeCompileAllCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0748.md#sym-747520)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-747524"></a>

## UStateTreeCompileAllCommandlet::CompileAndSaveStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Commandlets/StateTreeCompileAllCommandlet.h, строка 27 · prototype

```
bool UStateTreeCompileAllCommandlet::CompileAndSaveStateTree(TNonNullPtr<UStateTree> StateTree) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747521)

<a id="sym-747525"></a>

## FStateTreeAnyEnumDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeAnyEnumDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeAnyEnumDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FStateTreeAnyEnumDetails)
```

<a id="sym-747526"></a>

## FStateTreeAnyEnumDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.cpp, строка 18 · function

```
void FStateTreeAnyEnumDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–45

```
20 Записывает в StructProperty значение StructPropertyHandle
21 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
23 Записывает в ValueProperty значение StructProperty->GetChildHandle(TEXT("Value"))
24 Записывает в EnumProperty значение StructProperty->GetChildHandle(TEXT("Enum"))
26 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &FStateTreeAnyEnumDetails::OnGetComboContent) .ContentPadding(FMargin(2.0f, 0.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FStateTreeAnyEnumDetails::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
```

<a id="sym-747527"></a>

## FStateTreeAnyEnumDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.cpp, строка 47 · function

```
void FStateTreeAnyEnumDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-747528"></a>

## FStateTreeAnyEnumDetails::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.cpp, строка 51 · function

```
FText FStateTreeAnyEnumDetails::GetDescription() const
```

AST · строки 51–70

```
53 Вызывает check(StructProperty)
55 Объявляет — FStateTreeAnyEnum StateTreeEnum;
56 Объявляет — FPropertyAccess::Result Result = UE::StateTree::PropertyHelpers::GetStructValue<FStateTreeAnyEnum>(StructProperty, StateTreeEnum);
57 Если (Result == FPropertyAccess::Success)
59   Если (StateTreeEnum.Enum)
61     Возвращает StateTreeEnum.Enum->GetDisplayNameTextByValue(int64(StateTreeEnum.Value))
64 Иначе
64   Если (Result == FPropertyAccess::MultipleValues)
66     Возвращает LOCTEXT("MultipleSelected", "Multiple Selected")
69 Возвращает LOCTEXT("None", "None")
```

<a id="sym-747529"></a>

## FStateTreeAnyEnumDetails::OnGetComboContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.cpp, строка 72 · function

```
TSharedRef<SWidget> FStateTreeAnyEnumDetails::OnGetComboContent() const
```

AST · строки 72–107

```
74 Вызывает check(StructProperty)
76 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, /*InCommandList*/nullptr);
78 Объявляет — bool bSuccess = false;
79 Объявляет — FStateTreeAnyEnum StateTreeEnum;
80 Если (UE::StateTree::PropertyHelpers::GetStructValue<FStateTreeAnyEnum>(StructProperty, StateTreeEnum) == FPropertyAccess::Success)
82   Если (StateTreeEnum.Enum)
85     Цикл — for (int32 i = 0; i < StateTreeEnum.Enum->NumEnums() - 1; i++)
87       Объявляет — const int64 Value = StateTreeEnum.Enum->GetValueByIndex(i);
88       Вызывает MenuBuilder.AddMenuEntry(StateTreeEnum.Enum->GetDisplayNameTextByIndex(i), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Value]() { if (ValueProperty) { ValueProperty->SetValue(uint32(Value)); } })) )
97     Записывает в bSuccess значение true
101 Если (!bSuccess)
103   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("None", "None"), TAttribute<FText>(), FSlateIcon(), FUIAction())
106 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747530"></a>

## FStateTreeAnyEnumDetails::OnGetComboContent::__anonc7cf7c200102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.cpp, строка 89 · function

```
FStateTreeAnyEnumDetails::OnGetComboContent::__anonc7cf7c200102()
```

Лямбда AST · строки 89–94

```
89 Захват лямбды — [this, Value]
90 Если (ValueProperty)
92   Вызывает ValueProperty->SetValue(uint32(Value))
```

<a id="sym-747531"></a>

## FStateTreeAnyEnumDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeAnyEnumDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747525)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747532"></a>

## FStateTreeAnyEnumDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.h, строка 24 · prototype

```
void FStateTreeAnyEnumDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747526)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747533"></a>

## FStateTreeAnyEnumDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.h, строка 25 · prototype

```
void FStateTreeAnyEnumDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747527)

<a id="sym-747534"></a>

## FStateTreeAnyEnumDetails::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.h, строка 27 · prototype

```
FText FStateTreeAnyEnumDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747528)

<a id="sym-747535"></a>

## FStateTreeAnyEnumDetails::OnGetComboContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeAnyEnumDetails.h, строка 28 · prototype

```
TSharedRef<SWidget> FStateTreeAnyEnumDetails::OnGetComboContent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747529)

<a id="sym-747536"></a>

## UE::StateTree::PropertyBinding::MakeBindingChainFromBindingPathIndirections

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 50 · function

```
void UE::StateTree::PropertyBinding::MakeBindingChainFromBindingPathIndirections(int32 InAccessibleStructIndex,TConstArrayView<FPropertyBindingPathIndirection> InResolvedIndirections,TArray<FBindingChainElement> & OutBindingChain)
```

AST · строки 50–69

```
52 Вызывает OutBindingChain.Reset()
54 Вызывает OutBindingChain.Reserve(InResolvedIndirections.Num() + 1)
55 Вызывает OutBindingChain.Emplace(nullptr, InAccessibleStructIndex)
56 Цикл — for (int32 Idx = 0; Idx < InResolvedIndirections.Num(); ++Idx)
58   Объявляет — const FPropertyBindingPathIndirection& Indirection = InResolvedIndirections[Idx];
59   Объявляет — const int32 ArrayIndex = Indirection.GetArrayIndex();
61   Вызывает OutBindingChain.Emplace(const_cast<FProperty*>(Indirection.GetProperty()), ArrayIndex)
64   Если (ArrayIndex != INDEX_NONE && Indirection.GetAccessType() == EPropertyBindingPropertyAccessType::IndexArray)
66     Обновляет Idx операцией += с 1
```

<a id="sym-747537"></a>

## UE::StateTree::PropertyBinding::FindEditorBindingsOwner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 71 · function

```
UObject * UE::StateTree::PropertyBinding::FindEditorBindingsOwner(UObject * InObject)
```

AST · строки 71–85

```
73 Объявляет — UObject* Result = nullptr;
75 Цикл — for (UObject* Outer = InObject; Outer; Outer = Outer->GetOuter())
77   Объявляет — IStateTreeEditorPropertyBindingsOwner* BindingOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(Outer);
78   Если (BindingOwner)
80     Записывает в Result значение Outer
81     Выходит из ближайшего цикла или switch — break;
84 Возвращает Result
```

<a id="sym-747538"></a>

## UE::StateTree::PropertyBinding::FindStateOrEditorDataOwner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 87 · function

```
UObject * UE::StateTree::PropertyBinding::FindStateOrEditorDataOwner(UObject * InObject)
```

AST · строки 87–101

```
89 Объявляет — UObject* Result = nullptr;
91 Цикл — for (UObject* Outer = InObject; Outer; Outer = Outer->GetOuter())
93   Если (Outer->IsA<UStateTreeEditorData>() || Outer->IsA<UStateTreeState>())
95     Записывает в Result значение Outer
96     Выходит из ближайшего цикла или switch — break;
100 Возвращает Result
```

<a id="sym-747539"></a>

## UE::StateTree::PropertyBinding::IsDelegateDispatcherProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 103 · function

```
bool UE::StateTree::PropertyBinding::IsDelegateDispatcherProperty(const FProperty * InProperty)
```

AST · строки 103–111

```
105 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
107   Возвращает StructProperty->Struct == FStateTreeDelegateDispatcher::StaticStruct()
110 Возвращает false
```

<a id="sym-747540"></a>

## UE::StateTree::PropertyBinding::IsDelegateListenerProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 113 · function

```
bool UE::StateTree::PropertyBinding::IsDelegateListenerProperty(const FProperty * InProperty)
```

AST · строки 113–121

```
115 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
117   Возвращает StructProperty->Struct == FStateTreeDelegateListener::StaticStruct() || StructProperty->Struct == FStateTreeTransitionDelegateListener::StaticStruct()
120 Возвращает false
```

<a id="sym-747541"></a>

## UE::StateTree::PropertyBinding::CanTargetBindToTaskCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 123 · function

```
bool UE::StateTree::PropertyBinding::CanTargetBindToTaskCompletion(const FProperty * InProperty)
```

Возвращает результат IsDelegateListenerProperty с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает IsDelegateListenerProperty(InProperty)
```

<a id="sym-747542"></a>

## UE::StateTree::PropertyBinding::IsSourceTaskCompletionNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 128 · function

```
bool UE::StateTree::PropertyBinding::IsSourceTaskCompletionNode(const UStruct * SourceStruct)
```

AST · строки 128–133

```
132 Возвращает SourceStruct != nullptr && SourceStruct->IsChildOf(FStateTreeTaskBase::StaticStruct())
```

<a id="sym-747543"></a>

## UE::StateTree::PropertyBinding::GetParentPropertyWithNodeID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 135 · function

```
TSharedPtr<const IPropertyHandle> UE::StateTree::PropertyBinding::GetParentPropertyWithNodeID(TSharedPtr<const IPropertyHandle> InPropertyHandle,FGuid & OutStructID)
```

AST · строки 135–150

```
137 Объявляет — TSharedPtr<const IPropertyHandle> CurrentPropertyHandle = InPropertyHandle;
138 Цикл с условием — while (CurrentPropertyHandle.IsValid())
140   Если (const FString* IDString = CurrentPropertyHandle->GetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName))
142     Вызывает LexFromString(OutStructID, **IDString)
143     Возвращает CurrentPropertyHandle
146   Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
149 Возвращает nullptr
```

<a id="sym-747544"></a>

## UE::StateTree::PropertyBinding::IsNodeStructProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 152 · function

```
bool UE::StateTree::PropertyBinding::IsNodeStructProperty(const TSharedPtr<const IPropertyHandle> & InPropertyHandle)
```

AST · строки 152–184

```
154 Объявляет — void* Address = nullptr;
155 Если (InPropertyHandle && InPropertyHandle->GetValueData(Address) == FPropertyAccess::Success)
157   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty());
158   Если (Address && StructProperty)
160     Объявляет — const UScriptStruct* Struct = nullptr;
163     Если (StructProperty->Struct == TBaseStructure<FInstancedStruct>::Get())
165       Записывает в Struct значение (static_cast<FInstancedStruct*>(Address))->GetScriptStruct()
167     Иначе
167       Если (StructProperty->Struct == TBaseStructure<FSharedStruct>::Get())
169         Записывает в Struct значение (static_cast<FSharedStruct*>(Address))->GetScriptStruct()
171       Иначе
173         Записывает в Struct значение StructProperty->Struct
176     Если (Struct)
178       Возвращает Struct->IsChildOf<FStateTreeNodeBase>()
183 Возвращает false
```

<a id="sym-747545"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::FStateTreeCachedBindingData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 194 · function

```
UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::FStateTreeCachedBindingData(IPropertyBindingBindingCollectionOwner * InPropertyBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<const IPropertyHandle> & InPropertyHandle,const TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & InAccessibleStructs)
```

AST · строки 194–208

```
197 Инициализирует — : FCachedBindingData(InPropertyBindingsOwner, InTargetPath, InPropertyHandle, InAccessibleStructs)
199 Объявляет — FGuid StructID;
200 Объявляет — TSharedPtr<const IPropertyHandle> RootPropertyHandle = GetParentPropertyWithNodeID(InPropertyHandle, StructID);
203 Если (RootPropertyHandle.IsValid() && StructID == GetTargetPath().GetStructID())
205   Объявляет — const FProperty* RootProperty = RootPropertyHandle->GetProperty();
206   Записывает в HierarchicalPropertyUsage значение GetUsageFromMetaData(RootProperty)
```

<a id="sym-747546"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetEdGraphSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 210 · function

```
TNotNull<const UEdGraphSchema_K2 * > UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetEdGraphSchema() const
```

AST · строки 210–213

```
212 Возвращает GetDefault<UE::StateTree::Editor::UEdGraphSchema_StateTree>()
```

<a id="sym-747547"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::AddBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 215 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::AddBindingInternal(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingPath & InOutSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 215–281

```
219 Объявляет — const FStateTreeBindableStructDesc& SourceDesc = InDescriptor.Get<FStateTreeBindableStructDesc>();
220 Объявляет — IStateTreeEditorPropertyBindingsOwner* BindingsOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(GetOwner());
221 Объявляет — FStateTreeEditorPropertyBindings* EditorBindings = BindingsOwner->GetPropertyEditorBindings();
223 Если (SourceDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction)
225   Объявляет — const UScriptStruct* PropertyFunctionNodeStruct = nullptr;
227   Вызывает BindingsOwner->EnumerateBindablePropertyFunctionNodes([ID = SourceDesc.ID, &PropertyFunctionNodeStruct](const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FPropertyBindingDataView Value) { if (Desc.ID == ID) { PropertyFunctionNodeStruct = NodeStruct; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
238   Если (ensure(PropertyFunctionNodeStruct))
241     Если (InOutSourcePath.NumSegments() == 0)
243       Объявляет — const FProperty* SingleOutputProperty = UE::StateTree::GetStructSingleOutputProperty(*SourceDesc.Struct);
244       Вызывает check(SingleOutputProperty)
246       Объявляет — FPropertyBindingPathSegment SingleOutputPropertySegment = FPropertyBindingPathSegment(SingleOutputProperty->GetFName());
247       Записывает в InOutSourcePath значение EditorBindings->AddFunctionBinding(PropertyFunctionNodeStruct, { SingleOutputPropertySegment }, InTargetPath)
249     Иначе
251       Записывает в InOutSourcePath значение EditorBindings->AddFunctionBinding(PropertyFunctionNodeStruct, InOutSourcePath.GetSegments(), InTargetPath)
254     Возвращает true
257 Иначе
257   Если (IsOutputBinding())
259     Если (ensureMsgf(SourceDesc.DataSource == EStateTreeBindableStructSource::Parameter || SourceDesc.DataSource == EStateTreeBindableStructSource::StateParameter, TEXT("Output binding can only has Parameter as Source")))
263       Вызывает EditorBindings->AddOutputBinding(InOutSourcePath, InTargetPath)
266     Возвращает true
268   Иначе
268     Если (GetPropertyHandle() && CanTargetBindToTaskCompletion(GetPropertyHandle()->GetProperty()) && IsSourceTaskCompletionNode(SourceDesc.Struct) && InOutSourcePath.GetSegments().Num() == 0 && NextCompletionCondition.IsSet())
275       Вызывает EditorBindings->AddTaskCompletionBinding(SourceDesc.ID, InTargetPath, NextCompletionCondition.GetValue())
276       Вызывает NextCompletionCondition.Reset()
277       Возвращает true
280 Возвращает false
```

<a id="sym-747548"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::AddBindingInternal::__anon1bc1eb550102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 228 · function

```
UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::AddBindingInternal::__anon1bc1eb550102(const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FPropertyBindingDataView Value)
```

Лямбда AST · строки 228–236

```
227 Захват лямбды — [ID = SourceDesc.ID, &PropertyFunctionNodeStruct]
229 Если (Desc.ID == ID)
231   Записывает в PropertyFunctionNodeStruct значение NodeStruct
232   Возвращает EStateTreeVisitor::Break
235 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-747549"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::SetNextTaskCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 283 · function

```
void UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::SetNextTaskCompletionBinding(UE::StateTree::ETaskCompletionCondition Condition)
```

Выполняет присваивание NextCompletionCondition из Condition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–286

```
285 Записывает в NextCompletionCondition значение Condition
```

<a id="sym-747550"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::ResetTaskCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 288 · function

```
void UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::ResetTaskCompletionBinding()
```

Передаёт управление NextCompletionCondition.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает NextCompletionCondition.Reset()
```

<a id="sym-747551"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::UpdatePropertyReferenceTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 293 · function

```
void UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::UpdatePropertyReferenceTooltip(const FProperty & InProperty,FTextBuilder & InOutTextBuilder) const
```

AST · строки 293–309

```
295 Если (InProperty.HasMetaData(PropertyRefHelpers::IsRefToArrayName))
297   Вызывает InOutTextBuilder.AppendLineFormat(LOCTEXT("PropertyRefBindingTooltipArray", "Supported types are Array of {0}"), FText::FromString(InProperty.GetMetaData(PropertyRefHelpers::RefTypeName)))
300 Иначе
302   Вызывает InOutTextBuilder.AppendLineFormat(LOCTEXT("PropertyRefBindingTooltip", "Supported types are {0}"), FText::FromString(InProperty.GetMetaData(PropertyRefHelpers::RefTypeName)))
304   Если (InProperty.HasMetaData(PropertyRefHelpers::CanRefToArrayName))
306     Вызывает InOutTextBuilder.AppendLine(LOCTEXT("PropertyRefBindingTooltipCanSupportArray", "Supports Arrays"))
```

<a id="sym-747552"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::UpdateSourcePropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 311 · function

```
void UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::UpdateSourcePropertyPath(const TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,const FPropertyBindingPath & InSourcePath,FString & OutString)
```

AST · строки 311–333

```
313 Объявляет — const FStateTreeBindableStructDesc& SourceDesc = InDescriptor.Get<FStateTreeBindableStructDesc>();
315 Если (SourceDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction && GetStructSingleOutputProperty(*SourceDesc.Struct))
317   Записывает в OutString значение InSourcePath.ToString(/*HighlightedSegment*/ INDEX_NONE, /*HighlightPrefix*/ nullptr, /*HighlightPostfix*/ nullptr, /*bOutputInstances*/ false, 1)
319 Иначе
319   Если (GetPropertyHandle() && CanTargetBindToTaskCompletion(GetPropertyHandle()->GetProperty()) && InSourcePath.GetSegments().Num() == 0 && IsSourceTaskCompletionNode(SourceDesc.Struct))
324     Если (const FPropertyBindingBinding* FoundBinding = FindBinding(FPropertyBindingBindingCollection::ESearchMode::Exact))
326       Объявляет — const FStateTreePropertyPathBinding* Binding = static_cast<const FStateTreePropertyPathBinding*>(FoundBinding);
327       Если (Binding->GetCompletionBinding().IsSet())
329         Записывает в OutString значение FString::Printf(TEXT("(%s)"), *UEnum::GetDisplayValueAsText(Binding->GetCompletionBinding().GetValue()).ToString())
```

<a id="sym-747553"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetSourceDataViewForNewBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 335 · function

```
void UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetSourceDataViewForNewBinding(TNotNull<IPropertyBindingBindingCollectionOwner * > InBindingsOwner,TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingDataView & OutSourceDataView)
```

AST · строки 335–346

```
337 Объявляет — const FStateTreeBindableStructDesc& SourceDesc = InDescriptor.Get<FStateTreeBindableStructDesc>();
338 Если (SourceDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction)
340   Записывает в OutSourceDataView значение FPropertyBindingDataView(SourceDesc.Struct, nullptr)
342 Иначе
344   Вызывает Super::GetSourceDataViewForNewBinding(InBindingsOwner, InDescriptor, OutSourceDataView)
```

<a id="sym-747554"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPinInfoForProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 348 · function

```
FPinInfo UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPinInfoForProperty(TNotNull<const FProperty * > InProperty,FPropertyBindingDataView InTargetDataView) const
```

AST · строки 348–375

```
350 Объявляет — const bool bIsPropertyRef = PropertyRefHelpers::IsPropertyRef(*InProperty);
351 Если (bIsPropertyRef && InTargetDataView.IsValid())
353   Объявляет — FPinInfo Result = Super::GetPinInfoForProperty(InProperty, InTargetDataView);
355   Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
356   Если (ensure(GetTargetPath().ResolveIndirectionsWithValue(InTargetDataView, TargetIndirections)))
358     Объявляет — const void* PropertyRef = TargetIndirections.Last().GetPropertyAddress();
359     Записывает в Result.Type значение PropertyRefHelpers::GetPropertyRefInternalTypeAsPin(*InProperty, PropertyRef)
361   Возвращает Result
364 Если (IsDelegateListenerProperty(InProperty))
366   Объявляет — FPinInfo Result;
367   Записывает в Result.Type.PinCategory значение UEdGraphSchema_K2::PC_Struct
368   Записывает в Result.Type.PinSubCategoryObject значение FStateTreeDelegateListener::StaticStruct()
369   Записывает в Result.IconBrush значение FAppStyle::GetBrush("Icons.Event")
370   Записывает в Result.IconColor значение FLinearColor::White
371   Возвращает Result
374 Возвращает Super::GetPinInfoForProperty(InProperty, InTargetDataView)
```

<a id="sym-747555"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::IsPropertyReference

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 377 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::IsPropertyReference(const FProperty & InProperty)
```

Возвращает результат PropertyRefHelpers::IsPropertyRef с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает PropertyRefHelpers::IsPropertyRef(InProperty)
```

<a id="sym-747556"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::AddPropertyInfoOverride

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 382 · function

```
void UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::AddPropertyInfoOverride(const FProperty & Property,TArray<TSharedPtr<const UE::PropertyBinding::FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

AST · строки 382–437

```
385 Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(&Property);
386 Если (StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(FStateTreePropertyRef::StaticStruct()))
388   Объявляет — TArray<FEdGraphPinType, TInlineAllocator<1>> PinTypes;
389   Если (StructProperty->Struct->IsChildOf(FStateTreeBlueprintPropertyRef::StaticStruct()))
391     Объявляет — void* PropertyRefAddress = nullptr;
392     Если (GetPropertyHandle()->GetValueData(PropertyRefAddress) == FPropertyAccess::Result::Success)
394       Вызывает check(PropertyRefAddress)
395       Вызывает PinTypes.Add(PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin(*static_cast<const FStateTreeBlueprintPropertyRef*>(PropertyRefAddress)))
398   Иначе
400     Записывает в PinTypes значение PropertyRefHelpers::GetPropertyRefInternalTypesAsPins(Property)
404   Если (GetPropertyHandle()->HasMetaData(PropertyRefHelpers::CanRefToArrayName))
406     Объявляет — const int32 PinTypeNum = PinTypes.Num();
407     Цикл — for (int32 Index = 0; Index < PinTypeNum; ++Index)
409       Объявляет — const FEdGraphPinType& SourcePinType = PinTypes[Index];
410       Если (!SourcePinType.IsArray())
412         Объявляет — FEdGraphPinType& PinType = PinTypes.Emplace_GetRef(SourcePinType);
413         Записывает в PinType.ContainerType значение EPinContainerType::Array
418   Перебор — for (const FEdGraphPinType& PinType : PinTypes)
420     Объявляет — TSharedRef<FRefTypeInfo> RefTypeInfo = MakeShared<FRefTypeInfo>();
421     Записывает в RefTypeInfo->PinType значение PinType
423     Объявляет — FString TypeName;
424     Если (UObject* SubCategoryObject = PinType.PinSubCategoryObject.Get())
426       Записывает в TypeName значение SubCategoryObject->GetName()
428     Иначе
430       Записывает в TypeName значение PinType.PinCategory.ToString() + TEXT(" ") + PinType.PinSubCategory.ToString()
433     Записывает в RefTypeInfo->TypeNameText значение FText::FromString(TypeName)
434     Вызывает OutPropertyInfoOverrides.Emplace(MoveTemp(RefTypeInfo))
```

<a id="sym-747557"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::CanBindToContextStructInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 439 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::CanBindToContextStructInternal(const UStruct * InStruct,const int32 InStructIndex)
```

AST · строки 439–497

```
442 Если (IsOutputBinding())
444   Возвращает false
449 Если (InStruct != nullptr)
451   Объявляет — const bool bIsStateTreeNode = GetAccessibleStructs().ContainsByPredicate([InStruct](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& StructDesc) { const FStateTreeBindableStructDesc& AccessibleStruct = StructDesc.Get<FStateTreeBindableStructDesc>(); return AccessibleStruct.DataSource != EStateTreeBindableStructSource::Context && AccessibleStruct.DataSource != EStateTreeBindableStructSource::Parameter && AccessibleStruct.DataSource != EStateTreeBindableStructSource::TransitionEvent && AccessibleStruct.DataSource != EStateTreeBindableStructSource::StateEvent && AccessibleStruct.DataSource != EStateTreeBindableStructSource::PropertyFunction && AccessibleStruct.Struct == InStruct; });
462   Если (bIsStateTreeNode)
464     Возвращает false
468 Объявляет — const FStateTreeBindableStructDesc& StructDesc = GetBindableStructDescriptor(InStructIndex).Get<FStateTreeBindableStructDesc>();
470 Если (StructDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction)
472   Объявляет — const IStateTreeEditorPropertyBindingsOwner* BindingOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(GetOwner());
473   Объявляет — FStateTreeDataView DataView;
476   Если (BindingOwner == nullptr || BindingOwner->GetBindingDataViewByID(StructDesc.ID, DataView))
478     Возвращает false
481   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(GetPropertyHandle()->GetProperty()))
484     Если (StructProperty->Struct && StructProperty->Struct->IsChildOf<FStateTreePropertyRef>())
486       Возвращает false
490   Если (const FProperty* SingleOutputProperty = GetStructSingleOutputProperty(*StructDesc.Struct))
492     Возвращает CanBindToProperty(SingleOutputProperty, {FBindingChainElement(nullptr, InStructIndex), FBindingChainElement(const_cast<FProperty*>(SingleOutputProperty))})
496 Возвращает Super::CanBindToContextStructInternal(InStruct, InStructIndex)
```

<a id="sym-747558"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::CanBindToContextStructInternal::__anon1bc1eb550202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 452 · function

```
UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::CanBindToContextStructInternal::__anon1bc1eb550202(const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& StructDesc)
```

Лямбда AST · строки 452–460

```
451 Захват лямбды — [InStruct]
453 Объявляет — const FStateTreeBindableStructDesc& AccessibleStruct = StructDesc.Get<FStateTreeBindableStructDesc>();
454 Возвращает AccessibleStruct.DataSource != EStateTreeBindableStructSource::Context && AccessibleStruct.DataSource != EStateTreeBindableStructSource::Parameter && AccessibleStruct.DataSource != EStateTreeBindableStructSource::TransitionEvent && AccessibleStruct.DataSource != EStateTreeBindableStructSource::StateEvent && AccessibleStruct.DataSource != EStateTreeBindableStructSource::PropertyFunction && AccessibleStruct.Struct == InStruct
```

<a id="sym-747559"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::CanAcceptPropertyOrChildrenInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 499 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::CanAcceptPropertyOrChildrenInternal(const FProperty & SourceProperty,TConstArrayView<FBindingChainElement,int> InBindingChain)
```

AST · строки 499–543

```
501 Объявляет — const int32 SourceStructIndex = InBindingChain[0].ArrayIndex;
502 Объявляет — const FStateTreeBindableStructDesc& StructDesc = GetBindableStructDescriptor(SourceStructIndex).Get<FStateTreeBindableStructDesc>();
504 Объявляет — const FProperty* TargetProperty = GetPropertyHandle()->GetProperty();
506 Если (StructDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction)
508   Объявляет — IStateTreeEditorPropertyBindingsOwner* BindingOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(GetOwner());
509   Объявляет — FStateTreeDataView DataView;
511   Если (BindingOwner == nullptr || BindingOwner->GetBindingDataViewByID(StructDesc.ID, DataView))
513     Возвращает false
517   Если (const FProperty* SingleOutputProperty = GetStructSingleOutputProperty(*StructDesc.Struct))
519     Если (CanBindToProperty(SingleOutputProperty, {FBindingChainElement(nullptr, SourceStructIndex), FBindingChainElement(const_cast<FProperty*>(SingleOutputProperty))}))
521       Возвращает false
526   Если (InBindingChain.Num() == 1 && GetUsageFromMetaData(&SourceProperty) != EStateTreePropertyUsage::Output)
528     Возвращает false
532 Если (PropertyRefHelpers::IsPropertyRef(*TargetProperty) && !PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(SourceProperty, InBindingChain, StructDesc))
534   Возвращает false
537 Если (IsOutputBinding() && !IsPropertyAccessibleForOutputBinding(InBindingChain))
539   Возвращает false
542 Возвращает true
```

<a id="sym-747560"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::DeterminePropertiesCompatibilityInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 545 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::DeterminePropertiesCompatibilityInternal(const FProperty * InSourceProperty,const FProperty * InTargetProperty,const void * InSourcePropertyValue,const void * InTargetPropertyValue,bool & bOutAreCompatible) const
```

AST · строки 545–649

```
555 Если (IsOutputBinding())
557   Объявляет — auto CheckInvalidStructTypes = [&bOutAreCompatible]<typename ...T>(const FProperty* InProperty) { if (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty)) { if ((... || StructProperty->Struct->IsChildOf<T>())) { bOutAreCompatible = false; return true; } } return false; };
571   Вызывает Swap(InSourceProperty, InTargetProperty)
572   Вызывает Swap(InSourcePropertyValue, InTargetPropertyValue)
575   Если (CheckInvalidStructTypes.operator()<FStateTreeDelegateDispatcher, FStateTreeDelegateListener, FStateTreePropertyRef>(InSourceProperty) || CheckInvalidStructTypes.operator()<FStateTreeDelegateDispatcher, FStateTreeDelegateListener, FStateTreePropertyRef>(InTargetProperty))
578     Возвращает true
582   Записывает в bOutAreCompatible значение (UE::PropertyBinding::GetPropertyCompatibility(InSourceProperty, InTargetProperty) != UE::PropertyBinding::EPropertyCompatibility::Incompatible)
583   Возвращает true
586 Объявляет — const FStructProperty* TargetStructProperty = CastField<FStructProperty>(InTargetProperty);
592 Если (TargetStructProperty && TargetStructProperty->Struct == FStateTreeAnyEnum::StaticStruct())
595   Объявляет — const bool bAllowAnyBinding = InTargetProperty->HasMetaData(AllowAnyBindingName);
597   Вызывает check(InTargetPropertyValue)
598   Объявляет — const FStateTreeAnyEnum* TargetAnyEnum = static_cast<const FStateTreeAnyEnum*>(InTargetPropertyValue);
601   Если (const FByteProperty* SourceByteProperty = CastField<FByteProperty>(InSourceProperty))
603     Если (UEnum* Enum = SourceByteProperty->GetIntPropertyEnum())
605       Записывает в bOutAreCompatible значение bAllowAnyBinding || TargetAnyEnum->Enum == Enum
606       Возвращает true
609   Иначе
609     Если (const FEnumProperty* SourceEnumProperty = CastField<FEnumProperty>(InSourceProperty))
611       Записывает в bOutAreCompatible значение bAllowAnyBinding || TargetAnyEnum->Enum == SourceEnumProperty->GetEnum()
612       Возвращает true
615 Иначе
615   Если (TargetStructProperty && TargetStructProperty->Struct == FStateTreeStructRef::StaticStruct())
617     Объявляет — FString BaseStructName;
618     Объявляет — const UScriptStruct* TargetStructRefBaseStruct = Compiler::GetBaseStructFromMetaData(InTargetProperty, BaseStructName);
620     Если (const FStructProperty* SourceStructProperty = CastField<FStructProperty>(InSourceProperty))
622       Если (SourceStructProperty->Struct == TBaseStructure<FStateTreeStructRef>::Get())
624         Объявляет — FString SourceBaseStructName;
625         Объявляет — const UScriptStruct* SourceStructRefBaseStruct = Compiler::GetBaseStructFromMetaData(SourceStructProperty, SourceBaseStructName);
626         Записывает в bOutAreCompatible значение SourceStructRefBaseStruct && SourceStructRefBaseStruct->IsChildOf(TargetStructRefBaseStruct)
627         Возвращает true
629       Иначе
631         Записывает в bOutAreCompatible значение SourceStructProperty->Struct && SourceStructProperty->Struct->IsChildOf(TargetStructRefBaseStruct)
632         Возвращает true
636   Иначе
636     Если (TargetStructProperty && PropertyRefHelpers::IsPropertyRef(*TargetStructProperty))
638       Вызывает check(InTargetPropertyValue)
639       Записывает в bOutAreCompatible значение PropertyRefHelpers::IsPropertyRefCompatibleWithProperty(*TargetStructProperty, *InSourceProperty, InTargetPropertyValue, InSourcePropertyValue)
640       Возвращает true
642     Иначе
642       Если (TargetStructProperty && IsDelegateListenerProperty(TargetStructProperty))
644         Записывает в bOutAreCompatible значение IsDelegateDispatcherProperty(InSourceProperty)
645         Возвращает true
648 Возвращает false
```

<a id="sym-747561"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 651 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal(const UStruct * SourceStruct,const FProperty * TargetProperty) const
```

AST · строки 651–658

```
653 Если (CanTargetBindToTaskCompletion(TargetProperty) && IsSourceTaskCompletionNode(SourceStruct))
655   Возвращает true
657 Возвращает FCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal(SourceStruct, TargetProperty)
```

<a id="sym-747562"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 660 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

AST · строки 660–674

```
662 Объявляет — const FStateTreeEditorNode& EditorNode = InPropertyFunctionStructView.Get<const FStateTreeEditorNode>();
663 Если (const FStateTreeNodeBase* Node = EditorNode.GetNode().GetPtr<const FStateTreeNodeBase>())
665   Объявляет — IStateTreeEditorPropertyBindingsOwner* BindingOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(GetOwner());
666   Объявляет — const FText Description = Node->GetDescription(GetSourcePath().GetStructID(), EditorNode.GetInstance(), FStateTreeBindingLookup(BindingOwner), EStateTreeNodeFormatting::Text);
667   Если (!Description.IsEmpty())
669     Записывает в OutText значение FText::FormatNamed(GetFormatableText(), TEXT("SourceStruct"), Description)
670     Возвращает true
673 Возвращает false
```

<a id="sym-747563"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 676 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionTooltipText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

AST · строки 676–690

```
678 Объявляет — const FStateTreeEditorNode& EditorNode = InPropertyFunctionStructView.Get<const FStateTreeEditorNode>();
679 Если (const FStateTreeNodeBase* Node = EditorNode.GetNode().GetPtr<const FStateTreeNodeBase>())
681   Объявляет — IStateTreeEditorPropertyBindingsOwner* BindingOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(GetOwner());
682   Объявляет — const FText Description = Node->GetDescription(GetSourcePath().GetStructID(), EditorNode.GetInstance(), FStateTreeBindingLookup(BindingOwner), EStateTreeNodeFormatting::Text);
683   Если (!Description.IsEmpty())
685     Записывает в OutText значение FText::FormatNamed(GetFormatableTooltipText(), TEXT("SourceStruct"), Description)
686     Возвращает true
689 Возвращает false
```

<a id="sym-747564"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 692 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionIconColor(FConstStructView InPropertyFunctionStructView,FLinearColor & OutColor) const
```

AST · строки 692–704

```
694 Объявляет — const FStateTreeEditorNode& EditorNode = InPropertyFunctionStructView.Get<const FStateTreeEditorNode>();
695 Если (const FStateTreeNodeBase* Node = EditorNode.GetNode().GetPtr<const FStateTreeNodeBase>())
697   Если (GetStructSingleOutputProperty(*Node->GetInstanceDataType()))
699     Записывает в OutColor значение Node->GetIconColor()
700     Возвращает true
703 Возвращает false
```

<a id="sym-747565"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 706 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::GetPropertyFunctionImage(FConstStructView InPropertyFunctionStructView,const FSlateBrush * & OutImage) const
```

AST · строки 706–718

```
708 Объявляет — const FStateTreeEditorNode& EditorNode = InPropertyFunctionStructView.Get<const FStateTreeEditorNode>();
709 Если (const FStateTreeNodeBase* Node = EditorNode.GetNode().GetPtr<const FStateTreeNodeBase>())
711   Если (GetStructSingleOutputProperty(*Node->GetInstanceDataType()))
713     Записывает в OutImage значение UE::StateTreeEditor::EditorNodeUtils::ParseIcon(Node->GetIconName()).GetIcon()
714     Возвращает true
717 Возвращает false
```

<a id="sym-747566"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::IsOutputBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 721 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::IsOutputBinding() const
```

Результат определяет оператор == для левого операнда HierarchicalPropertyUsage и правого операнда EStateTreePropertyUsage::Output.

AST · строки 721–724

```
723 Возвращает HierarchicalPropertyUsage == EStateTreePropertyUsage::Output
```

<a id="sym-747567"></a>

## UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::IsPropertyAccessibleForOutputBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 726 · function

```
bool UE::StateTree::PropertyBinding::FStateTreeCachedBindingData::IsPropertyAccessibleForOutputBinding(TConstArrayView<FBindingChainElement> InSourceBindingChain) const
```

AST · строки 726–738

```
728 Объявляет — const FStateTreeBindableStructDesc& SourceStructDesc = GetAccessibleStructs()[InSourceBindingChain[0].ArrayIndex].Get<FStateTreeBindableStructDesc>();
730 Выбор ветви — switch (SourceStructDesc.DataSource)
732   Ветка EStateTreeBindableStructSource::Parameter
733   Ветка EStateTreeBindableStructSource::StateParameter
734     Возвращает true
735   Ветка default
736     Возвращает false
```

<a id="sym-747568"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::FStateTreePropertyFunctionNodeProvider

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 749 · function

```
UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::FStateTreePropertyFunctionNodeProvider(IStateTreeEditorPropertyBindingsOwner & InBindingsOwner,FPropertyBindingPath InTargetPath)
```

AST · строки 749–752

```
750 Инициализирует — : BindingsOwner(Cast<UObject>(&InBindingsOwner)) , TargetPath(MoveTemp(InTargetPath))
752 Пустое тело функции.
```

<a id="sym-747569"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::IsValid

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 754 · function

```
bool UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::IsValid() const
```

AST · строки 754–757

```
756 Возвращает GetPropertyFunctionEditorNodeView(BindingsOwner.Get(), TargetPath).IsValid()
```

<a id="sym-747570"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetBaseStructure

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 759 · function

```
const UStruct * UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetBaseStructure() const
```

Возвращает результат FStateTreeEditorNode::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает FStateTreeEditorNode::StaticStruct()
```

<a id="sym-747571"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetInstances

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 764 · function

```
void UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 764–775

```
766 Если (ExpectedBaseStructure)
768   Объявляет — const FStructView Node = GetPropertyFunctionEditorNodeView(BindingsOwner.Get(), TargetPath);
770   Если (Node.IsValid() && Node.GetScriptStruct()->IsChildOf(ExpectedBaseStructure))
772     Вызывает OutInstances.Add(MakeShared<FStructOnScope>(Node.GetScriptStruct(), Node.GetMemory()))
```

<a id="sym-747572"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::IsBoundToValidPropertyFunction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 777 · function

```
bool UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::IsBoundToValidPropertyFunction(UObject & InBindingsOwner,const FPropertyBindingPath & InTargetPath)
```

AST · строки 777–780

```
779 Возвращает GetPropertyFunctionEditorNodeView(&InBindingsOwner, InTargetPath).IsValid()
```

<a id="sym-747573"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetPropertyFunctionEditorNodeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 783 · function

```
FStructView UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetPropertyFunctionEditorNodeView(UObject * RawBindingsOwner,const FPropertyBindingPath & InTargetPath)
```

AST · строки 783–809

```
785 Если (IStateTreeEditorPropertyBindingsOwner* Owner = Cast<IStateTreeEditorPropertyBindingsOwner>(RawBindingsOwner))
787   Объявляет — FStateTreeEditorPropertyBindings* EditorBindings = Owner->GetPropertyEditorBindings();
788   Объявляет — FPropertyBindingBinding* FoundBinding = EditorBindings->GetMutableBindings().FindByPredicate([&InTargetPath](const FStateTreePropertyPathBinding& Binding) { return Binding.GetTargetPath() == InTargetPath; });
794   Если (FoundBinding)
796     Объявляет — const FStructView EditorNodeView = FoundBinding->GetMutablePropertyFunctionNode();
797     Если (EditorNodeView.IsValid())
799       Объявляет — const FStateTreeEditorNode& EditorNode = EditorNodeView.Get<FStateTreeEditorNode>();
800       Если (EditorNode.GetNode().IsValid() && EditorNode.GetInstance().IsValid())
802         Возвращает EditorNodeView
808 Возвращает FStructView()
```

<a id="sym-747574"></a>

## UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetPropertyFunctionEditorNodeView::__anon1bc1eb550302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 789 · function

```
UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider::GetPropertyFunctionEditorNodeView::__anon1bc1eb550302(const FStateTreePropertyPathBinding& Binding)
```

Лямбда AST · строки 789–791

```
788 Захват лямбды — [&InTargetPath]
790 Возвращает Binding.GetTargetPath() == InTargetPath
```

<a id="sym-747575"></a>

## FStateTreeBindingExtension::CreateCachedBindingData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 817 · function

```
TSharedPtr<UE::PropertyBinding::FCachedBindingData> FStateTreeBindingExtension::CreateCachedBindingData(IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs) const
```

AST · строки 817–820

```
819 Возвращает MakeShared<UE::StateTree::PropertyBinding::FStateTreeCachedBindingData>(InBindingsOwner, InTargetPath, InPropertyHandle, InAccessibleStructs)
```

<a id="sym-747576"></a>

## FStateTreeBindingExtension::CanBindToProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 822 · function

```
bool FStateTreeBindingExtension::CanBindToProperty(const FPropertyBindingPath & InTargetPath,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 822–856

```
824 Объявляет — const FProperty* PropertyToBind = InPropertyHandle.GetProperty();
825 Если (!PropertyToBind)
827   Возвращает false
830 Объявляет — const bool bIsPropertyRef = UE::StateTree::PropertyRefHelpers::IsPropertyRef(*PropertyToBind);
831 Объявляет — const bool bIsDelegateListener = UE::StateTree::PropertyBinding::IsDelegateListenerProperty(PropertyToBind);
834 Если (!bIsPropertyRef && !bIsDelegateListener)
836   Объявляет — TSharedPtr<const IPropertyHandle> CurrentPropertyHandle = InPropertyHandle.AsShared();
837   Цикл с условием — while (CurrentPropertyHandle)
839     Если (UE::StateTree::PropertyBinding::IsNodeStructProperty(CurrentPropertyHandle))
841       Возвращает false
844     Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
848 Объявляет — const EStateTreePropertyUsage Usage = UE::StateTree::GetUsageFromMetaData(InPropertyHandle.GetProperty());
849 Если (Usage == EStateTreePropertyUsage::Input || Usage == EStateTreePropertyUsage::Context)
852   Возвращает InTargetPath.GetSegments().Num() == 1
855 Возвращает Usage == EStateTreePropertyUsage::Parameter || Usage == EStateTreePropertyUsage::Output
```

<a id="sym-747577"></a>

## FStateTreeBindingExtension::UpdateContextStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 858 · function

```
void FStateTreeBindingExtension::UpdateContextStruct(TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,FBindingContextStruct & InOutContextStruct,TMap<FString,FText> & InOutSectionNames) const
```

AST · строки 858–888

```
860 Объявляет — using namespace UE::StateTree::Editor;
862 Объявляет — const FStateTreeBindableStructDesc& StructDesc = InStructDesc.Get<FStateTreeBindableStructDesc>();
864 Если (const FText* SectionText = InOutSectionNames.Find(StructDesc.StatePath))
866   Записывает в InOutContextStruct.Section значение *SectionText
868 Иначе
870   Записывает в InOutContextStruct.Section значение InOutSectionNames.Add(StructDesc.StatePath, FText::FromString(StructDesc.StatePath))
874 Если (StructDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction)
876   Если (const FProperty* OutputProperty = UE::StateTree::GetStructSingleOutputProperty(*StructDesc.Struct))
878     Объявляет — const UEdGraphSchema_StateTree* Schema = GetDefault<UEdGraphSchema_StateTree>();
879     Вызывает check(Schema)
881     Объявляет — FEdGraphPinType PinType;
882     Если (Schema->ConvertPropertyToPinType(OutputProperty, PinType))
884       Записывает в InOutContextStruct.Color значение Schema->GetPinTypeColor(PinType)
```

<a id="sym-747578"></a>

## FStateTreeBindingExtension::GetPromotionToParameterOverrideInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 890 · function

```
bool FStateTreeBindingExtension::GetPromotionToParameterOverrideInternal(const FProperty & InProperty,bool & bOutOverride) const
```

AST · строки 890–903

```
892 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&InProperty))
895   Если (StructProperty->Struct && StructProperty->Struct->IsChildOf(FStateTreePropertyRef::StaticStruct()))
897     Записывает в bOutOverride значение true
898     Возвращает true
902 Возвращает false
```

<a id="sym-747579"></a>

## FStateTreeBindingsChildrenCustomization::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 905 · function

```
void FStateTreeBindingsChildrenCustomization::CustomizeChildren(IDetailChildrenBuilder & ChildrenBuilder,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 905–925

```
907 Объявляет — TArray<UObject*> OuterObjects;
908 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
909 Если (OuterObjects.Num() == 1)
911   Объявляет — FPropertyBindingPath TargetPath;
912   Вызывает UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle(InPropertyHandle, TargetPath)
914   Операция — using FStateTreePropertyFunctionNodeProvider = UE::StateTree::PropertyBinding::FStateTreePropertyFunctionNodeProvider;
915   Объявляет — UObject* BindingsOwner = UE::StateTree::PropertyBinding::FindEditorBindingsOwner(OuterObjects[0]);
916   Если (BindingsOwner && FStateTreePropertyFunctionNodeProvider::IsBoundToValidPropertyFunction(*BindingsOwner, TargetPath))
919     Объявляет — const TSharedPtr<FStateTreePropertyFunctionNodeProvider> StructProvider = MakeShared<FStateTreePropertyFunctionNodeProvider>(*CastChecked<IStateTreeEditorPropertyBindingsOwner>(BindingsOwner), MoveTemp(TargetPath));
921     Объявляет — const FName UniqueName = FName(LexToString(TargetPath.GetStructID()) + TargetPath.ToString());
922     Вызывает ChildrenBuilder.AddChildStructure(InPropertyHandle.ToSharedRef(), StructProvider, UniqueName)
```

<a id="sym-747580"></a>

## FStateTreeBindingExtension::GetEdGraphSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 927 · function

```
TNotNull<const UEdGraphSchema_K2 * > FStateTreeBindingExtension::GetEdGraphSchema() const
```

AST · строки 927–930

```
929 Возвращает GetDefault<UE::StateTree::Editor::UEdGraphSchema_StateTree>()
```

<a id="sym-747581"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 932 · function

```
void FStateTreeBindingExtension::CustomizeDetailWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,IPropertyBindingBindingCollectionOwner * InBindingsOwner,TSharedPtr<IPropertyHandle> InPropertyHandle,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData) const
```

AST · строки 932–1272

```
936 Объявляет — auto IsClipboardSingleBinding = [](const UE::StateTreeEditor::FClipboardEditorData& InClipboard) { if (!(InClipboard.GetEditorNodesInBuffer().IsEmpty() && InClipboard.GetTransitionsInBuffer().IsEmpty())) { return false; } TConstArrayView<FStateTreePropertyPathBinding> Bindings = InClipboard.GetBindingsInBuffer(); if (Bindings.IsEmpty()) { return false; } // Every Binding target should either be a property function, or the target node. // @todo: detect cyclic reference of property function nodes const FGuid TargetNodeID = Bindings[0].GetTargetPath().GetStructID(); TArray<FGuid, TInlineAllocator<8>> PropertyFunctionIDs; for (const FStateTreePropertyPathBinding& Binding : Bindings) { if (Binding.GetPropertyFunctionNode().IsValid()) { PropertyFunctionIDs.Add(Binding.GetPropertyFunctionNode().Get<const FStateTreeEditorNode>().ID); } } for (const FStateTreePropertyPathBinding& Binding : Bindings) { const FGuid BindingTargetID = Binding.GetTargetPath().GetStructID(); if (BindingTargetID != TargetNodeID && !PropertyFunctionIDs.Contains(BindingTargetID)) { return false; } } return true; };
973 Объявляет — auto ImportTextAsSingleBindingClipboard = [IsClipboardSingleBinding, InBindingsOwner, InPropertyHandle](bool bInProcessBuffer, UE::StateTreeEditor::FClipboardEditorData& OutClipboard) { TArray<UObject*> OuterObjects; InPropertyHandle->GetOuterObjects(OuterObjects); if (OuterObjects.Num() != 1) { return false; } constexpr UScriptStruct* TargetType = nullptr; UE::StateTreeEditor::ImportTextAsClipboardEditorData(TargetType, Cast<UStateTreeEditorData>(InBindingsOwner), UE::StateTree::PropertyBinding::FindStateOrEditorDataOwner(OuterObjects[0]), OutClipboard, bInProcessBuffer); return (OutClipboard.IsValid() || !bInProcessBuffer) && IsClipboardSingleBinding(OutClipboard); };
988 Вызывает FPropertyBindingExtension::CustomizeDetailWidgetRow(InWidgetRow, InDetailBuilder, InBindingsOwner, InPropertyHandle, InTargetPath, InCachedBindingData)
991 Объявляет — constexpr FPropertyBindingBindingCollection::ESearchMode SearchMode = FPropertyBindingBindingCollection::ESearchMode::Exact;
992 Объявляет — const bool bHasBinding = InCachedBindingData->HasBinding(SearchMode);
994 Если (bHasBinding)
998   Объявляет — FUIAction EmptyUIAction = FUIAction( // create an empty ExecuteAction so that FDetailWidgetRow::IsCopyPasteBound returns true FExecuteAction::CreateLambda([](){}), FCanExecuteAction::CreateLambda([bHasBinding](){ return false; }) );
1004   Вызывает InWidgetRow.CopyAction(EmptyUIAction)
1005   Вызывает InWidgetRow.PasteAction(EmptyUIAction)
1009 Вызывает InWidgetRow.AddCustomContextMenuAction(FUIAction( FExecuteAction::CreateLambda([InCachedBindingData, SearchMode]() { using namespace UE::StateTree::PropertyBinding; if (const FStateTreeCachedBindingData* StateTreeCachedBindingData = static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get())) { if (const FPropertyBindingBinding* PropertyBinding = StateTreeCachedBindingData->FindBinding(SearchMode)) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTreeCachedBindingData->GetOwner())) { UE::StateTreeEditor::FClipboardEditorData Clipboard; Clipboard.Append(EditorData, {&PropertyBinding, 1 }); UE::StateTreeEditor::ExportTextAsClipboardEditorData(Clipboard); } } } }), FCanExecuteAction::CreateLambda([bHasBinding]() { return bHasBinding; })), LOCTEXT("CopyBinding", "Copy Binding"), LOCTEXT("CopyBindingTooltip", "Copy the binding of this property"), FSlateIcon())
1037 Вызывает InWidgetRow.AddCustomContextMenuAction(FUIAction( FExecuteAction::CreateLambda([ImportTextAsSingleBindingClipboard, InCachedBindingData, &InDetailBuilder, SearchMode]() { using namespace UE::StateTree::PropertyBinding; if (FStateTreeCachedBindingData* StateTreeCachedBindingData = static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get())) { UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTreeCachedBindingData->GetOwner()); if (!EditorData) { return; } UE::StateTreeEditor::FClipboardEditorData Clipboard; constexpr bool bProcessBuffer = true; if (ImportTextAsSingleBindingClipboard(bProcessBuffer, Clipboard)) { TArrayView<FStateTreePropertyPathBinding> Bindings = Clipboard.GetBindingsInBuffer(); check(Bindings.Num()); // This is the direct binding we copy pasted over. All the other bindings are associated with the direct binding(property functions) FStateTreePropertyPathBinding& PropertyBinding = Bindings[0]; FConstStructView BindingPropertyFunctionNodeView = PropertyBinding.GetPropertyFunctionNode(); TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs = StateTreeCachedBindingData->GetAccessibleStructs(); bool bBindToPropertyFunctionNode = false; int32 SourceStructIndex = INDEX_NONE; // if the binding source struct is accessible by the new property if (const FStateTreeEditorNode* PropertyFunctionNode = BindingPropertyFunctionNodeView.GetPtr<const FStateTreeEditorNode>()) { bBindToPropertyFunctionNode = true; // AccessibleStructDesc stores IDs of "template" property function nodes(ID is made of struct name), which is different from the actual property function nodes(their IDs are instantiated) const UScriptStruct* PropertyFunctionNodeStruct = PropertyFunctionNode->GetNode().GetScriptStruct(); FGuid TemplatePropertyFunctionID; EditorData->EnumerateBindablePropertyFunctionNodes( [PropertyFunctionNodeStruct, &TemplatePropertyFunctionID](const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (NodeStruct == PropertyFunctionNodeStruct) { TemplatePropertyFunctionID = Desc.ID; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; }); SourceStructIndex = AccessibleStructs.IndexOfByPredicate( [TemplatePropertyFunctionID](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& AccessibleStructDesc) { return AccessibleStructDesc.Get().ID == TemplatePropertyFunctionID; }); } else { SourceStructIndex = AccessibleStructs.IndexOfByPredicate( [&PropertyBinding](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& AccessibleStructDesc) { return AccessibleStructDesc.Get().ID == PropertyBinding.GetSourcePath().GetStructID(); }); } // Report an error if Source Struct is not accessible if (SourceStructIndex == INDEX_NONE) { FString InaccessibleSourceStructPathName; FString TargetStructPathName; // log the inaccessible source struct of the copied binding from editor data, unless its from a different tree EditorData->VisitAllNodes( [StateTreeCachedBindingData, &PropertyBinding, &InaccessibleSourceStructPathName, &TargetStructPathName](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { // property function nodes are always accessible, so we don't worry about PropertyFunction SourcePath ID being renewed.
									if (PropertyBinding.GetSourcePath().GetStructID() == Desc.ID)
									{
										InaccessibleSourceStructPathName = Desc.StatePath + TEXT("/") + Desc.Name.ToString();
									}

									if (StateTreeCachedBindingData->GetTargetPath().GetStructID() == Desc.ID)
									{
										TargetStructPathName = Desc.StatePath + TEXT("/") + Desc.Name.ToString();
									}

									if (!InaccessibleSourceStructPathName.IsEmpty() && !TargetStructPathName.IsEmpty())
									{
										return EStateTreeVisitor::Break;
									}

									return EStateTreeVisitor::Continue;
								});

							UE::StateTreeEditor::AddErrorNotification(
								FText::Format(LOCTEXT("InaccessibleBindingSource", "Source Struct {0} is not accessible from Target Struct {1}."), 
								FText::FromString(InaccessibleSourceStructPathName), 
								FText::FromString(TargetStructPathName)));

							return;
						}

						const FStateTreeBindableStructDesc& SourceStructDesc = static_cast<const FStateTreeBindableStructDesc&>(AccessibleStructs[SourceStructIndex].Get());

						TArray<FPropertyBindingPathIndirection> Indirections;
						constexpr FString* OutError = nullptr;
						constexpr bool bHandleRedirects = true;
						if (!PropertyBinding.GetSourcePath().ResolveIndirections(SourceStructDesc.Struct, Indirections, OutError, bHandleRedirects))
						{
							return;
						}

						const FProperty* SourceProperty = Indirections.Num() != 0 ? Indirections.Last().GetProperty() : nullptr;

						TArray<FBindingChainElement> BindingChain;
						MakeBindingChainFromBindingPathIndirections(SourceStructIndex, Indirections, BindingChain);

						const bool bBindToContextStruct = SourceStructDesc.DataSource == EStateTreeBindableStructSource::Context
							|| Indirections.Num() == 0;

						// there are essentially two code paths. One to check if the struct itself is bindable(CanBindToContextStruct).
						// The other to check if property is bindable(need to pass both CanBindToProperty and CanAcceptPropertyOrChildren)
						// The Source Property and Property Chain returned by both functions are different, so we only check CanBindToProperty here
						// All the extra checks we did in CanAcceptPropertyOrChild have already been passed by the original binding we copy from(i.e. they are all agnostic to the target property)
						// @todo: see if we could refactor out the common part of CanBindToProperty and CanAcceptPropertyOrChildren in FCachedBindingData so we don't have to convert back to BindingChain here bool bIsSourcePropertyCompatible = false; if (bBindToPropertyFunctionNode || bBindToContextStruct) { auto IsTaskCompletionBindingValid = [&](const UStruct* Struct) { if (!PropertyBinding.IsTaskCompletionBinding()) { return false; } if (Struct == nullptr) { return false; } // bound to a task return StateTreeCachedBindingData->GetAccessibleStructs().ContainsByPredicate( [Struct](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& StructDesc) { const FStateTreeBindableStructDesc& AccessibleStruct = StructDesc.Get<FStateTreeBindableStructDesc>(); const bool bTask = AccessibleStruct.DataSource == EStateTreeBindableStructSource::GlobalTask || AccessibleStruct.DataSource == EStateTreeBindableStructSource::Task; return Struct == AccessibleStruct.Struct || bTask; }); }; bIsSourcePropertyCompatible = StateTreeCachedBindingData->CanBindToContextStruct(SourceStructDesc.Struct, BindingChain[0].ArrayIndex) || IsTaskCompletionBindingValid(SourceStructDesc.Struct); } else { check(SourceProperty); bIsSourcePropertyCompatible = StateTreeCachedBindingData->CanBindToProperty(SourceProperty, BindingChain); } // Report an error if properties are not compatible if (!bIsSourcePropertyCompatible) { FText SourceText; if (bBindToPropertyFunctionNode) { FString SourceStructName; // We need the class name instead of display name for error reporting property function EditorData->EnumerateBindablePropertyFunctionNodes( [&SourceStructName, &SourceStructDesc](const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (SourceStructDesc.ID == Desc.ID) { SourceStructName = NodeStruct->GetName(); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; }); SourceText = FText::FromString(MoveTemp(SourceStructName)); } else if (bBindToContextStruct) { // For Context Struct, we use the context's name SourceText = FText::FromName(SourceStructDesc.Name); } else { SourceText = SourceProperty->GetDisplayNameText(); } UE::StateTreeEditor::AddErrorNotification(FText::Format( LOCTEXT("IncompatibleSourceProperty", "Source Property {0} is not compatible with Target Property {1}."), SourceText, StateTreeCachedBindingData->GetPropertyHandle()->GetPropertyDisplayName())); return; } // Add/Replace the binding to property FScopedTransaction Transaction(LOCTEXT("StateTreeBindingData_PasteBinding", "Paste Binding")); EditorData->Modify(); StateTreeCachedBindingData->RemoveBinding(SearchMode); // Update the target path to be the current property PropertyBinding.GetMutableTargetPath() = StateTreeCachedBindingData->GetTargetPath(); // auto fix the binding to be output binding for output property //~ todo: once we support output binding for parameter property, the flag needs to be carried over and validation PropertyBinding.SetIsOutputBinding(StateTreeCachedBindingData->HierarchicalPropertyUsage == EStateTreePropertyUsage::Output); for (int32 Idx = 0; Idx < Bindings.Num(); ++Idx) { FStateTreePropertyPathBinding& CurrentBinding = Bindings[Idx]; FPropertyBindingPath SourceBindingPath = CurrentBinding.GetSourcePath(); FPropertyBindingPath TargetBindingPath = CurrentBinding.GetTargetPath(); EditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Bindings[Idx])); EditorData->OnPropertyBindingChanged(SourceBindingPath, TargetBindingPath); } InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh(); } } }), FCanExecuteAction::CreateLambda([ImportTextAsSingleBindingClipboard]() { UE::StateTreeEditor::FClipboardEditorData Clipboard; constexpr bool bProcessBuffer = false; return ImportTextAsSingleBindingClipboard(bProcessBuffer, Clipboard); })), LOCTEXT("PasteBinding", "Paste Binding"), LOCTEXT("PasteBindingTooltip", "Paste the binding from clipboard into this property"), FSlateIcon())
```

<a id="sym-747582"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 937 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550402(const UE::StateTreeEditor::FClipboardEditorData& InClipboard)
```

Лямбда AST · строки 937–971

```
936 Захват лямбды — []
938 Если (!(InClipboard.GetEditorNodesInBuffer().IsEmpty() && InClipboard.GetTransitionsInBuffer().IsEmpty()))
940   Возвращает false
943 Объявляет — TConstArrayView<FStateTreePropertyPathBinding> Bindings = InClipboard.GetBindingsInBuffer();
944 Если (Bindings.IsEmpty())
946   Возвращает false
951 Объявляет — const FGuid TargetNodeID = Bindings[0].GetTargetPath().GetStructID();
952 Объявляет — TArray<FGuid, TInlineAllocator<8>> PropertyFunctionIDs;
953 Перебор — for (const FStateTreePropertyPathBinding& Binding : Bindings)
955   Если (Binding.GetPropertyFunctionNode().IsValid())
957     Вызывает PropertyFunctionIDs.Add(Binding.GetPropertyFunctionNode().Get<const FStateTreeEditorNode>().ID)
961 Перебор — for (const FStateTreePropertyPathBinding& Binding : Bindings)
963   Объявляет — const FGuid BindingTargetID = Binding.GetTargetPath().GetStructID();
964   Если (BindingTargetID != TargetNodeID && !PropertyFunctionIDs.Contains(BindingTargetID))
966     Возвращает false
970 Возвращает true
```

<a id="sym-747583"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 974 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550502(bool bInProcessBuffer, UE::StateTreeEditor::FClipboardEditorData& OutClipboard)
```

Лямбда AST · строки 974–986

```
973 Захват лямбды — [IsClipboardSingleBinding, InBindingsOwner, InPropertyHandle]
975 Объявляет — TArray<UObject*> OuterObjects;
976 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
977 Если (OuterObjects.Num() != 1)
979   Возвращает false
982 Объявляет — constexpr UScriptStruct* TargetType = nullptr;
983 Вызывает UE::StateTreeEditor::ImportTextAsClipboardEditorData(TargetType, Cast<UStateTreeEditorData>(InBindingsOwner), UE::StateTree::PropertyBinding::FindStateOrEditorDataOwner(OuterObjects[0]), OutClipboard, bInProcessBuffer)
985 Возвращает (OutClipboard.IsValid() || !bInProcessBuffer) && IsClipboardSingleBinding(OutClipboard)
```

<a id="sym-747584"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1000 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550602()
```

Лямбда AST · строки 1000–1000

```
1000 Захват лямбды — []
1000 Пустое тело функции.
```

<a id="sym-747585"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1001 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550702()
```

Лямбда AST · строки 1001–1001

```
1001 Захват лямбды — [bHasBinding]
1001 Возвращает false
```

<a id="sym-747586"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1011 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550802()
```

Лямбда AST · строки 1011–1026

```
1010 Захват лямбды — [InCachedBindingData, SearchMode]
1012 Объявляет — using namespace UE::StateTree::PropertyBinding;
1013 Если (const FStateTreeCachedBindingData* StateTreeCachedBindingData = static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get()))
1015   Если (const FPropertyBindingBinding* PropertyBinding = StateTreeCachedBindingData->FindBinding(SearchMode))
1017     Если (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTreeCachedBindingData->GetOwner()))
1019       Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
1020       Вызывает Clipboard.Append(EditorData, {&PropertyBinding, 1 })
1022       Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(Clipboard)
```

<a id="sym-747587"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1028 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550902()
```

Лямбда AST · строки 1028–1030

```
1027 Захват лямбды — [bHasBinding]
1029 Возвращает bHasBinding
```

<a id="sym-747588"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1039 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02()
```

Лямбда AST · строки 1039–1262

```
1038 Захват лямбды — [ImportTextAsSingleBindingClipboard, InCachedBindingData, &InDetailBuilder, SearchMode]
1040 Объявляет — using namespace UE::StateTree::PropertyBinding;
1042 Если (FStateTreeCachedBindingData* StateTreeCachedBindingData = static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get()))
1044   Объявляет — UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTreeCachedBindingData->GetOwner());
1045   Если (!EditorData)
1047     Завершает вызов без значения
1050   Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
1052   Объявляет — constexpr bool bProcessBuffer = true;
1053   Если (ImportTextAsSingleBindingClipboard(bProcessBuffer, Clipboard))
1055     Объявляет — TArrayView<FStateTreePropertyPathBinding> Bindings = Clipboard.GetBindingsInBuffer();
1056     Вызывает check(Bindings.Num())
1059     Объявляет — FStateTreePropertyPathBinding& PropertyBinding = Bindings[0];
1060     Объявляет — FConstStructView BindingPropertyFunctionNodeView = PropertyBinding.GetPropertyFunctionNode();
1061     Объявляет — TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs = StateTreeCachedBindingData->GetAccessibleStructs();
1063     Объявляет — bool bBindToPropertyFunctionNode = false;
1065     Объявляет — int32 SourceStructIndex = INDEX_NONE;
1068     Если (const FStateTreeEditorNode* PropertyFunctionNode = BindingPropertyFunctionNodeView.GetPtr<const FStateTreeEditorNode>())
1070       Записывает в bBindToPropertyFunctionNode значение true
1073       Объявляет — const UScriptStruct* PropertyFunctionNodeStruct = PropertyFunctionNode->GetNode().GetScriptStruct();
1074       Объявляет — FGuid TemplatePropertyFunctionID;
1075       Вызывает EditorData->EnumerateBindablePropertyFunctionNodes( [PropertyFunctionNodeStruct, &TemplatePropertyFunctionID](const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (NodeStruct == PropertyFunctionNodeStruct) { TemplatePropertyFunctionID = Desc.ID; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
1088       Записывает в SourceStructIndex значение AccessibleStructs.IndexOfByPredicate( [TemplatePropertyFunctionID](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& AccessibleStructDesc) { return AccessibleStructDesc.Get().ID == TemplatePropertyFunctionID; })
1094     Иначе
1096       Записывает в SourceStructIndex значение AccessibleStructs.IndexOfByPredicate( [&PropertyBinding](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& AccessibleStructDesc) { return AccessibleStructDesc.Get().ID == PropertyBinding.GetSourcePath().GetStructID(); })
1104     Если (SourceStructIndex == INDEX_NONE)
1106       Объявляет — FString InaccessibleSourceStructPathName;
1107       Объявляет — FString TargetStructPathName;
1109       Вызывает EditorData->VisitAllNodes( [StateTreeCachedBindingData, &PropertyBinding, &InaccessibleSourceStructPathName, &TargetStructPathName](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { // property function nodes are always accessible, so we don't worry about PropertyFunction SourcePath ID being renewed. if (PropertyBinding.GetSourcePath().GetStructID() == Desc.ID) { InaccessibleSourceStructPathName = Desc.StatePath + TEXT("/") + Desc.Name.ToString(); } if (StateTreeCachedBindingData->GetTargetPath().GetStructID() == Desc.ID) { TargetStructPathName = Desc.StatePath + TEXT("/") + Desc.Name.ToString(); } if (!InaccessibleSourceStructPathName.IsEmpty() && !TargetStructPathName.IsEmpty()) { return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
1131       Вызывает UE::StateTreeEditor::AddErrorNotification( FText::Format(LOCTEXT("InaccessibleBindingSource", "Source Struct {0} is not accessible from Target Struct {1}."), FText::FromString(InaccessibleSourceStructPathName), FText::FromString(TargetStructPathName)))
1136       Завершает вызов без значения
1139     Объявляет — const FStateTreeBindableStructDesc& SourceStructDesc = static_cast<const FStateTreeBindableStructDesc&>(AccessibleStructs[SourceStructIndex].Get());
1141     Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
1142     Объявляет — constexpr FString* OutError = nullptr;
1143     Объявляет — constexpr bool bHandleRedirects = true;
1144     Если (!PropertyBinding.GetSourcePath().ResolveIndirections(SourceStructDesc.Struct, Indirections, OutError, bHandleRedirects))
1146       Завершает вызов без значения
1149     Объявляет — const FProperty* SourceProperty = Indirections.Num() != 0 ? Indirections.Last().GetProperty() : nullptr;
1151     Объявляет — TArray<FBindingChainElement> BindingChain;
1152     Вызывает MakeBindingChainFromBindingPathIndirections(SourceStructIndex, Indirections, BindingChain)
1154     Объявляет — const bool bBindToContextStruct = SourceStructDesc.DataSource == EStateTreeBindableStructSource::Context || Indirections.Num() == 0;
1162     Объявляет — bool bIsSourcePropertyCompatible = false;
1163     Если (bBindToPropertyFunctionNode || bBindToContextStruct)
1165       Объявляет — auto IsTaskCompletionBindingValid = [&](const UStruct* Struct) { if (!PropertyBinding.IsTaskCompletionBinding()) { return false; } if (Struct == nullptr) { return false; } // bound to a task return StateTreeCachedBindingData->GetAccessibleStructs().ContainsByPredicate( [Struct](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& StructDesc) { const FStateTreeBindableStructDesc& AccessibleStruct = StructDesc.Get<FStateTreeBindableStructDesc>(); const bool bTask = AccessibleStruct.DataSource == EStateTreeBindableStructSource::GlobalTask || AccessibleStruct.DataSource == EStateTreeBindableStructSource::Task; return Struct == AccessibleStruct.Struct || bTask; }); };
1186       Записывает в bIsSourcePropertyCompatible значение StateTreeCachedBindingData->CanBindToContextStruct(SourceStructDesc.Struct, BindingChain[0].ArrayIndex) || IsTaskCompletionBindingValid(SourceStructDesc.Struct)
1189     Иначе
1191       Вызывает check(SourceProperty)
1192       Записывает в bIsSourcePropertyCompatible значение StateTreeCachedBindingData->CanBindToProperty(SourceProperty, BindingChain)
1196     Если (!bIsSourcePropertyCompatible)
1198       Объявляет — FText SourceText;
1199       Если (bBindToPropertyFunctionNode)
1201         Объявляет — FString SourceStructName;
1203         Вызывает EditorData->EnumerateBindablePropertyFunctionNodes( [&SourceStructName, &SourceStructDesc](const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (SourceStructDesc.ID == Desc.ID) { SourceStructName = NodeStruct->GetName(); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
1215         Записывает в SourceText значение FText::FromString(MoveTemp(SourceStructName))
1217       Иначе
1217         Если (bBindToContextStruct)
1220           Записывает в SourceText значение FText::FromName(SourceStructDesc.Name)
1222         Иначе
1224           Записывает в SourceText значение SourceProperty->GetDisplayNameText()
1227       Вызывает UE::StateTreeEditor::AddErrorNotification(FText::Format( LOCTEXT("IncompatibleSourceProperty", "Source Property {0} is not compatible with Target Property {1}."), SourceText, StateTreeCachedBindingData->GetPropertyHandle()->GetPropertyDisplayName()))
1232       Завершает вызов без значения
1236     Объявляет — FScopedTransaction Transaction(LOCTEXT("StateTreeBindingData_PasteBinding", "Paste Binding"));
1238     Вызывает EditorData->Modify()
1240     Вызывает StateTreeCachedBindingData->RemoveBinding(SearchMode)
1243     Записывает в PropertyBinding.GetMutableTargetPath() значение StateTreeCachedBindingData->GetTargetPath()
1247     Вызывает PropertyBinding.SetIsOutputBinding(StateTreeCachedBindingData->HierarchicalPropertyUsage == EStateTreePropertyUsage::Output)
1249     Цикл — for (int32 Idx = 0; Idx < Bindings.Num(); ++Idx)
1251       Объявляет — FStateTreePropertyPathBinding& CurrentBinding = Bindings[Idx];
1252       Объявляет — FPropertyBindingPath SourceBindingPath = CurrentBinding.GetSourcePath();
1253       Объявляет — FPropertyBindingPath TargetBindingPath = CurrentBinding.GetTargetPath();
1255       Вызывает EditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Bindings[Idx]))
1256       Вызывает EditorData->OnPropertyBindingChanged(SourceBindingPath, TargetBindingPath)
1259     Вызывает InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh()
```

<a id="sym-747589"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1077 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550b02(const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 1077–1086

```
1076 Захват лямбды — [PropertyFunctionNodeStruct, &TemplatePropertyFunctionID]
1078 Если (NodeStruct == PropertyFunctionNodeStruct)
1080   Записывает в TemplatePropertyFunctionID значение Desc.ID
1081   Возвращает EStateTreeVisitor::Break
1084 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-747590"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1090 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550c02(const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& AccessibleStructDesc)
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — [TemplatePropertyFunctionID]
1091 Возвращает AccessibleStructDesc.Get().ID == TemplatePropertyFunctionID
```

<a id="sym-747591"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1098 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550d02(const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& AccessibleStructDesc)
```

Лямбда AST · строки 1098–1100

```
1097 Захват лямбды — [&PropertyBinding]
1099 Возвращает AccessibleStructDesc.Get().ID == PropertyBinding.GetSourcePath().GetStructID()
```

<a id="sym-747592"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1111 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550e02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 1111–1129

```
1110 Захват лямбды — [StateTreeCachedBindingData, &PropertyBinding, &InaccessibleSourceStructPathName, &TargetStructPathName]
1113 Если (PropertyBinding.GetSourcePath().GetStructID() == Desc.ID)
1115   Записывает в InaccessibleSourceStructPathName значение Desc.StatePath + TEXT("/") + Desc.Name.ToString()
1118 Если (StateTreeCachedBindingData->GetTargetPath().GetStructID() == Desc.ID)
1120   Записывает в TargetStructPathName значение Desc.StatePath + TEXT("/") + Desc.Name.ToString()
1123 Если (!InaccessibleSourceStructPathName.IsEmpty() && !TargetStructPathName.IsEmpty())
1125   Возвращает EStateTreeVisitor::Break
1128 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-747593"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1166 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550f02(const UStruct* Struct)
```

Лямбда AST · строки 1166–1184

```
1165 Захват лямбды — [&]
1167 Если (!PropertyBinding.IsTaskCompletionBinding())
1169   Возвращает false
1171 Если (Struct == nullptr)
1173   Возвращает false
1176 Возвращает StateTreeCachedBindingData->GetAccessibleStructs().ContainsByPredicate( [Struct](const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& StructDesc) { const FStateTreeBindableStructDesc& AccessibleStruct = StructDesc.Get<FStateTreeBindableStructDesc>(); const bool bTask = AccessibleStruct.DataSource == EStateTreeBindableStructSource::GlobalTask || AccessibleStruct.DataSource == EStateTreeBindableStructSource::Task; return Struct == AccessibleStruct.Struct || bTask; })
```

<a id="sym-747594"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550f02::__anon1bc1eb551002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1178 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb550f02::__anon1bc1eb551002(const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& StructDesc)
```

Лямбда AST · строки 1178–1183

```
1177 Захват лямбды — [Struct]
1179 Объявляет — const FStateTreeBindableStructDesc& AccessibleStruct = StructDesc.Get<FStateTreeBindableStructDesc>();
1180 Объявляет — const bool bTask = AccessibleStruct.DataSource == EStateTreeBindableStructSource::GlobalTask || AccessibleStruct.DataSource == EStateTreeBindableStructSource::Task;
1182 Возвращает Struct == AccessibleStruct.Struct || bTask
```

<a id="sym-747595"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb551102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1205 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb550a02::__anon1bc1eb551102(const UScriptStruct* NodeStruct, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 1205–1213

```
1204 Захват лямбды — [&SourceStructName, &SourceStructDesc]
1206 Если (SourceStructDesc.ID == Desc.ID)
1208   Записывает в SourceStructName значение NodeStruct->GetName()
1209   Возвращает EStateTreeVisitor::Break
1212 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-747596"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb551202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1264 · function

```
FStateTreeBindingExtension::CustomizeDetailWidgetRow::__anon1bc1eb551202()
```

Лямбда AST · строки 1264–1268

```
1263 Захват лямбды — [ImportTextAsSingleBindingClipboard]
1265 Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
1266 Объявляет — constexpr bool bProcessBuffer = false;
1267 Возвращает ImportTextAsSingleBindingClipboard(bProcessBuffer, Clipboard)
```

<a id="sym-747597"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1274 · function

```
void FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs(FPropertyBindingWidgetArgs & Args,IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData)
```

AST · строки 1274–1387

```
1282 Объявляет — FOnAddBinding& OnAddBinding = Args.OnAddBinding;
1283 Если (OnAddBinding.IsBound() && InCachedBindingData && UE::StateTree::PropertyBinding::CanTargetBindToTaskCompletion(Args.Property))
1287   Объявляет — auto AddBinding = [OnAddBinding, InCachedBindingData](int32 StructIndex, UE::StateTree::ETaskCompletionCondition Condition) { using namespace UE::StateTree::PropertyBinding; const FScopedTransaction Transaction(LOCTEXT("BindTaskCompletionDelegate", "Set Task Completion Binding")); // Set the condition for AddBinding static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get())->SetNextTaskCompletionBinding(Condition); TArray<FBindingChainElement> BindingChain; FBindingChainElement Element = FBindingChainElement((FProperty*)nullptr, StructIndex); BindingChain.Add(Element); OnAddBinding.Execute(FName(), BindingChain); // Reset (in case the OnAddBinding fails and the binding could not be added). static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get())->ResetTaskCompletionBinding(); };
1305   Если (Args.MenuExtender == nullptr)
1307     Записывает в Args.MenuExtender значение MakeShared<FExtender>()
1309   Вызывает Args.MenuExtender->AddMenuExtension( TEXT("BindingActions"), EExtensionHook::After, /*CommandList*/ nullptr, FMenuExtensionDelegate::CreateLambda([InCachedBindingData, AddBinding](FMenuBuilder& ExtensionMenuBuilder) { ExtensionMenuBuilder.AddSubMenu( LOCTEXT("TaskCompletion", "Task Completion Dispatcher"), LOCTEXT("TaskCompletionTooltip", "Bind a delegate listener to a task completion. When the task completes, it will broadcast the hidden dispatcher and trigger the listener."), FNewMenuDelegate::CreateLambda([InCachedBindingData, AddBinding](FMenuBuilder& StructMenuBuilder) { TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs = InCachedBindingData->GetAccessibleStructs(); FString CurrentSection; bool bSectionOpenned = false; for (int32 StructIndex = 0; StructIndex < AccessibleStructs.Num(); ++StructIndex) { const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& InstancedContextStruct = AccessibleStructs[StructIndex]; const FStateTreeBindableStructDesc& SourceDesc = InstancedContextStruct.Get<FStateTreeBindableStructDesc>(); if (UE::StateTree::PropertyBinding::IsSourceTaskCompletionNode(SourceDesc.Struct)) { const FString Section = SourceDesc.GetSection(); if (!Section.IsEmpty()) { if (CurrentSection != Section) { if (bSectionOpenned) { StructMenuBuilder.EndSection(); } CurrentSection = Section; StructMenuBuilder.BeginSection(NAME_None, FText::FromString(Section)); bSectionOpenned = true; } } StructMenuBuilder.AddSubMenu( FText::FromName(SourceDesc.Name), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([StructIndex, AddBinding](FMenuBuilder& ConditionMenuBuilder) { ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionCompleted", "Completes"), LOCTEXT("ConditionCompletedTooltip", "Broadcast on either Succeeded or Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Completes); })); ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionSucceeded", "Succeeds"), LOCTEXT("ConditionSucceededTooltip", "Broadcast only when task Succeeded"), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Succeeds); })); ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionFailed", "Fails"), LOCTEXT("ConditionFailedTooltip", "Broadcast only when task Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Fails); })); }) ); } } if (bSectionOpenned) { StructMenuBuilder.EndSection(); } }) ); } ))
```

<a id="sym-747598"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1288 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551302(int32 StructIndex, UE::StateTree::ETaskCompletionCondition Condition)
```

Лямбда AST · строки 1288–1303

```
1287 Захват лямбды — [OnAddBinding, InCachedBindingData]
1289 Объявляет — using namespace UE::StateTree::PropertyBinding;
1291 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BindTaskCompletionDelegate", "Set Task Completion Binding"));
1294 Вызывает static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get())->SetNextTaskCompletionBinding(Condition)
1296 Объявляет — TArray<FBindingChainElement> BindingChain;
1297 Объявляет — FBindingChainElement Element = FBindingChainElement((FProperty*)nullptr, StructIndex);
1298 Вызывает BindingChain.Add(Element)
1299 Вызывает OnAddBinding.Execute(FName(), BindingChain)
1302 Вызывает static_cast<FStateTreeCachedBindingData*>(InCachedBindingData.Get())->ResetTaskCompletionBinding()
```

<a id="sym-747599"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1314 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402(FMenuBuilder& ExtensionMenuBuilder)
```

Лямбда AST · строки 1314–1384

```
1313 Захват лямбды — [InCachedBindingData, AddBinding]
1315 Вызывает ExtensionMenuBuilder.AddSubMenu( LOCTEXT("TaskCompletion", "Task Completion Dispatcher"), LOCTEXT("TaskCompletionTooltip", "Bind a delegate listener to a task completion. When the task completes, it will broadcast the hidden dispatcher and trigger the listener."), FNewMenuDelegate::CreateLambda([InCachedBindingData, AddBinding](FMenuBuilder& StructMenuBuilder) { TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs = InCachedBindingData->GetAccessibleStructs(); FString CurrentSection; bool bSectionOpenned = false; for (int32 StructIndex = 0; StructIndex < AccessibleStructs.Num(); ++StructIndex) { const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& InstancedContextStruct = AccessibleStructs[StructIndex]; const FStateTreeBindableStructDesc& SourceDesc = InstancedContextStruct.Get<FStateTreeBindableStructDesc>(); if (UE::StateTree::PropertyBinding::IsSourceTaskCompletionNode(SourceDesc.Struct)) { const FString Section = SourceDesc.GetSection(); if (!Section.IsEmpty()) { if (CurrentSection != Section) { if (bSectionOpenned) { StructMenuBuilder.EndSection(); } CurrentSection = Section; StructMenuBuilder.BeginSection(NAME_None, FText::FromString(Section)); bSectionOpenned = true; } } StructMenuBuilder.AddSubMenu( FText::FromName(SourceDesc.Name), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([StructIndex, AddBinding](FMenuBuilder& ConditionMenuBuilder) { ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionCompleted", "Completes"), LOCTEXT("ConditionCompletedTooltip", "Broadcast on either Succeeded or Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Completes); })); ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionSucceeded", "Succeeds"), LOCTEXT("ConditionSucceededTooltip", "Broadcast only when task Succeeded"), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Succeeds); })); ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionFailed", "Fails"), LOCTEXT("ConditionFailedTooltip", "Broadcast only when task Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Fails); })); }) ); } } if (bSectionOpenned) { StructMenuBuilder.EndSection(); } }) )
```

<a id="sym-747600"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1319 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502(FMenuBuilder& StructMenuBuilder)
```

Лямбда AST · строки 1319–1382

```
1318 Захват лямбды — [InCachedBindingData, AddBinding]
1320 Объявляет — TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs = InCachedBindingData->GetAccessibleStructs();
1321 Объявляет — FString CurrentSection;
1322 Объявляет — bool bSectionOpenned = false;
1323 Цикл — for (int32 StructIndex = 0; StructIndex < AccessibleStructs.Num(); ++StructIndex)
1325   Объявляет — const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& InstancedContextStruct = AccessibleStructs[StructIndex];
1326   Объявляет — const FStateTreeBindableStructDesc& SourceDesc = InstancedContextStruct.Get<FStateTreeBindableStructDesc>();
1327   Если (UE::StateTree::PropertyBinding::IsSourceTaskCompletionNode(SourceDesc.Struct))
1329     Объявляет — const FString Section = SourceDesc.GetSection();
1330     Если (!Section.IsEmpty())
1332       Если (CurrentSection != Section)
1334         Если (bSectionOpenned)
1336           Вызывает StructMenuBuilder.EndSection()
1338         Записывает в CurrentSection значение Section
1339         Вызывает StructMenuBuilder.BeginSection(NAME_None, FText::FromString(Section))
1340         Записывает в bSectionOpenned значение true
1344     Вызывает StructMenuBuilder.AddSubMenu( FText::FromName(SourceDesc.Name), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([StructIndex, AddBinding](FMenuBuilder& ConditionMenuBuilder) { ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionCompleted", "Completes"), LOCTEXT("ConditionCompletedTooltip", "Broadcast on either Succeeded or Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Completes); })); ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionSucceeded", "Succeeds"), LOCTEXT("ConditionSucceededTooltip", "Broadcast only when task Succeeded"), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Succeeds); })); ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionFailed", "Fails"), LOCTEXT("ConditionFailedTooltip", "Broadcast only when task Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Fails); })); }) )
1378 Если (bSectionOpenned)
1380   Вызывает StructMenuBuilder.EndSection()
```

<a id="sym-747601"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1348 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602(FMenuBuilder& ConditionMenuBuilder)
```

Лямбда AST · строки 1348–1373

```
1347 Захват лямбды — [StructIndex, AddBinding]
1349 Вызывает ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionCompleted", "Completes"), LOCTEXT("ConditionCompletedTooltip", "Broadcast on either Succeeded or Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Completes); }))
1357 Вызывает ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionSucceeded", "Succeeds"), LOCTEXT("ConditionSucceededTooltip", "Broadcast only when task Succeeded"), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Succeeds); }))
1365 Вызывает ConditionMenuBuilder.AddMenuEntry( LOCTEXT("ConditionFailed", "Fails"), LOCTEXT("ConditionFailedTooltip", "Broadcast only when task Failed (or Stopped for backward compatibility)."), FSlateIcon(), FExecuteAction::CreateLambda([StructIndex, AddBinding]() { AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Fails); }))
```

<a id="sym-747602"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602::__anon1bc1eb551702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1354 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602::__anon1bc1eb551702()
```

Лямбда AST · строки 1354–1356

```
1353 Захват лямбды — [StructIndex, AddBinding]
1355 Вызывает AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Completes)
```

<a id="sym-747603"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602::__anon1bc1eb551802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1362 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602::__anon1bc1eb551802()
```

Лямбда AST · строки 1362–1364

```
1361 Захват лямбды — [StructIndex, AddBinding]
1363 Вызывает AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Succeeds)
```

<a id="sym-747604"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602::__anon1bc1eb551902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1370 · function

```
FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs::__anon1bc1eb551402::__anon1bc1eb551502::__anon1bc1eb551602::__anon1bc1eb551902()
```

Лямбда AST · строки 1370–1372

```
1369 Захват лямбды — [StructIndex, AddBinding]
1371 Вызывает AddBinding(StructIndex, UE::StateTree::ETaskCompletionCondition::Fails)
```

<a id="sym-747605"></a>

## FStateTreeBindingsChildrenCustomization::ShouldCustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.cpp, строка 1389 · function

```
bool FStateTreeBindingsChildrenCustomization::ShouldCustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1389–1409

```
1391 Объявляет — TArray<UObject*> OuterObjects;
1392 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
1393 Если (OuterObjects.Num() == 1)
1396   Объявляет — FPropertyBindingPath TargetPath;
1397   Вызывает UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle(InPropertyHandle, TargetPath)
1398   Объявляет — IStateTreeEditorPropertyBindingsOwner* BindingOwner = Cast<IStateTreeEditorPropertyBindingsOwner>(UE::StateTree::PropertyBinding::FindEditorBindingsOwner(OuterObjects[0]));
1399   Если (!TargetPath.IsPathEmpty() && BindingOwner)
1401     Если (const FStateTreeEditorPropertyBindings* EditorBindings = BindingOwner->GetPropertyEditorBindings())
1403       Возвращает EditorBindings->HasBinding(TargetPath)
1408 Возвращает false
```

<a id="sym-747606"></a>

## UE::StateTree::PropertyBinding::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 19 · prototype

```
UE::StateTree::PropertyBinding::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStateTreePropertyBindingChanged,const FPropertyBindingPath &,const FPropertyBindingPath &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateTreePropertyBindingChanged,const FPropertyBindingPath &,const FPropertyBindingPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-747607"></a>

## FStateTreeBindingExtension::CreateCachedBindingData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 26 · prototype

```
TSharedPtr<UE::PropertyBinding::FCachedBindingData> FStateTreeBindingExtension::CreateCachedBindingData(IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<IPropertyHandle> & InPropertyHandle,TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747575)

<a id="sym-747608"></a>

## FStateTreeBindingExtension::CanBindToProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 27 · prototype

```
bool FStateTreeBindingExtension::CanBindToProperty(const FPropertyBindingPath & InTargetPath,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747576)

<a id="sym-747609"></a>

## FStateTreeBindingExtension::GetPromotionToParameterOverrideInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 28 · prototype

```
bool FStateTreeBindingExtension::GetPromotionToParameterOverrideInternal(const FProperty & InProperty,bool & bOutOverride) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747578)

<a id="sym-747610"></a>

## FStateTreeBindingExtension::UpdateContextStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 29 · prototype

```
void FStateTreeBindingExtension::UpdateContextStruct(TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,FBindingContextStruct & InOutContextStruct,TMap<FString,FText> & InOutSectionNames) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747577)

<a id="sym-747611"></a>

## FStateTreeBindingExtension::CanBindToArrayElements

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 30 · function

```
bool FStateTreeBindingExtension::CanBindToArrayElements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-747612"></a>

## FStateTreeBindingExtension::GetEdGraphSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 34 · prototype

```
TNotNull<const UEdGraphSchema_K2 * > FStateTreeBindingExtension::GetEdGraphSchema() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747580)

<a id="sym-747613"></a>

## FStateTreeBindingExtension::CustomizeDetailWidgetRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 35 · prototype

```
void FStateTreeBindingExtension::CustomizeDetailWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,IPropertyBindingBindingCollectionOwner * InBindingsOwner,TSharedPtr<IPropertyHandle> InPropertyHandle,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747581)

<a id="sym-747614"></a>

## FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 36 · prototype

```
void FStateTreeBindingExtension::CustomizePropertyBindingWidgetArgs(FPropertyBindingWidgetArgs & Args,IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData)
```

[Разбор связанной реализации](symbols-0748.md#sym-747597)

<a id="sym-747615"></a>

## FStateTreeBindingsChildrenCustomization::ShouldCustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 43 · prototype

```
bool FStateTreeBindingsChildrenCustomization::ShouldCustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747605)

<a id="sym-747616"></a>

## FStateTreeBindingsChildrenCustomization::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBindingExtension.h, строка 44 · prototype

```
void FStateTreeBindingsChildrenCustomization::CustomizeChildren(IDetailChildrenBuilder & ChildrenBuilder,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747579)

<a id="sym-747617"></a>

## UE::StateTree::BlueprintPropertyRef::IsInStateTreeNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 18 · function

```
bool UE::StateTree::BlueprintPropertyRef::IsInStateTreeNode(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 18–35

```
20 Объявляет — TSharedPtr<IPropertyHandle> TestPropertyHandle = PropertyHandle->GetParentHandle();
21 Цикл с условием — while (TestPropertyHandle)
23   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(TestPropertyHandle->GetProperty()))
25     Если (StructProperty->Struct == FStateTreeEditorNode::StaticStruct())
27       Возвращает true
31   Записывает в TestPropertyHandle значение TestPropertyHandle->GetParentHandle()
34 Возвращает false
```

<a id="sym-747618"></a>

## FStateTreeBlueprintPropertyRefDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 38 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeBlueprintPropertyRefDetails::MakeInstance()
```

AST · строки 38–41

```
40 Возвращает MakeShared<FStateTreeBlueprintPropertyRefDetails>()
```

<a id="sym-747619"></a>

## FStateTreeBlueprintPropertyRefDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 43 · function

```
void FStateTreeBlueprintPropertyRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 43–140

```
46 Если (UE::StateTree::BlueprintPropertyRef::IsInStateTreeNode(InPropertyHandle))
48   Операция — HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
53   Завершает вызов без значения
56 Объявляет — auto GetPinInfo = [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]() { FEdGraphPinType Result; if (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin()) { TSharedPtr<IPropertyHandle> RefTypePropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, RefType)); TSharedPtr<IPropertyHandle> IsRefToArrayPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, bIsRefToArray)); TSharedPtr<IPropertyHandle> TypeObjectPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, TypeObject)); if (RefTypePropertyHandle && IsRefToArrayPropertyHandle && TypeObjectPropertyHandle) { uint8 RefType = 0u; bool bIsRefToArray = false; UObject* TypeObject = nullptr; RefTypePropertyHandle->GetValue(RefType); IsRefToArrayPropertyHandle->GetValue(bIsRefToArray); TypeObjectPropertyHandle->GetValue(TypeObject); FStateTreeBlueprintPropertyRef PropertyRef; PropertyRef.RefType = static_cast<EStateTreePropertyRefType>(RefType); PropertyRef.bIsRefToArray = bIsRefToArray; PropertyRef.TypeObject = TypeObject; Result = UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin(PropertyRef); } } return Result; };
86 Объявляет — auto PinInfoChanged = [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)](const FEdGraphPinType& PinType) { if (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin()) { EStateTreePropertyRefType RefType; bool bIsRefToArray = false; UObject* TypeObject = nullptr; UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeFromPin(PinType, RefType, bIsRefToArray, TypeObject); TSharedPtr<IPropertyHandle> RefTypePropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, RefType)); TSharedPtr<IPropertyHandle> IsRefToArrayPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, bIsRefToArray)); TSharedPtr<IPropertyHandle> TypeObjectPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, TypeObject)); if (RefTypePropertyHandle && IsRefToArrayPropertyHandle && TypeObjectPropertyHandle) { RefTypePropertyHandle->SetValue(static_cast<uint8>(RefType)); IsRefToArrayPropertyHandle->SetValue(bIsRefToArray); TypeObjectPropertyHandle->SetValue(TypeObject); } } };
109 Операция — HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0, 0, 6, 0)) [ SNew(STextBlock) .Text(LOCTEXT("ReferenceTo", "Reference to")) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("ReferenceTo_Tooltip", "Specifies the type of the referenced property. The referenced property is bound using property binding in the State Tree.")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(GetDefault<UStateTreePropertyRefSchema>(), &UE::StateTree::Editor::UEdGraphSchema_StateTree::GetVariableTypeTree)) .OnPinTypeChanged_Lambda(PinInfoChanged) .TargetPinType_Lambda(GetPinInfo) .Schema(GetDefault<UStateTreePropertyRefSchema>()) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .bAllowArrays(true) ] ]
```

<a id="sym-747620"></a>

## FStateTreeBlueprintPropertyRefDetails::CustomizeHeader::__anon8fe3f29a0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 57 · function

```
FStateTreeBlueprintPropertyRefDetails::CustomizeHeader::__anon8fe3f29a0102()
```

Лямбда AST · строки 57–84

```
56 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
58 Объявляет — FEdGraphPinType Result;
59 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
61   Объявляет — TSharedPtr<IPropertyHandle> RefTypePropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, RefType));
62   Объявляет — TSharedPtr<IPropertyHandle> IsRefToArrayPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, bIsRefToArray));
63   Объявляет — TSharedPtr<IPropertyHandle> TypeObjectPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, TypeObject));
65   Если (RefTypePropertyHandle && IsRefToArrayPropertyHandle && TypeObjectPropertyHandle)
67     Объявляет — uint8 RefType = 0u;
68     Объявляет — bool bIsRefToArray = false;
69     Объявляет — UObject* TypeObject = nullptr;
71     Вызывает RefTypePropertyHandle->GetValue(RefType)
72     Вызывает IsRefToArrayPropertyHandle->GetValue(bIsRefToArray)
73     Вызывает TypeObjectPropertyHandle->GetValue(TypeObject)
75     Объявляет — FStateTreeBlueprintPropertyRef PropertyRef;
76     Записывает в PropertyRef.RefType значение static_cast<EStateTreePropertyRefType>(RefType)
77     Записывает в PropertyRef.bIsRefToArray значение bIsRefToArray
78     Записывает в PropertyRef.TypeObject значение TypeObject
79     Записывает в Result значение UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin(PropertyRef)
83 Возвращает Result
```

<a id="sym-747621"></a>

## FStateTreeBlueprintPropertyRefDetails::CustomizeHeader::__anon8fe3f29a0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 87 · function

```
FStateTreeBlueprintPropertyRefDetails::CustomizeHeader::__anon8fe3f29a0202(const FEdGraphPinType& PinType)
```

Лямбда AST · строки 87–107

```
86 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
88 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
90   Объявляет — EStateTreePropertyRefType RefType;
91   Объявляет — bool bIsRefToArray = false;
92   Объявляет — UObject* TypeObject = nullptr;
94   Вызывает UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeFromPin(PinType, RefType, bIsRefToArray, TypeObject)
96   Объявляет — TSharedPtr<IPropertyHandle> RefTypePropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, RefType));
97   Объявляет — TSharedPtr<IPropertyHandle> IsRefToArrayPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, bIsRefToArray));
98   Объявляет — TSharedPtr<IPropertyHandle> TypeObjectPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, TypeObject));
100   Если (RefTypePropertyHandle && IsRefToArrayPropertyHandle && TypeObjectPropertyHandle)
102     Вызывает RefTypePropertyHandle->SetValue(static_cast<uint8>(RefType))
103     Вызывает IsRefToArrayPropertyHandle->SetValue(bIsRefToArray)
104     Вызывает TypeObjectPropertyHandle->SetValue(TypeObject)
```

<a id="sym-747622"></a>

## FStateTreeBlueprintPropertyRefDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 142 · function

```
void FStateTreeBlueprintPropertyRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 142–149

```
144 Если (!UE::StateTree::BlueprintPropertyRef::IsInStateTreeNode(InPropertyHandle))
146   Объявляет — TSharedPtr<IPropertyHandle> IsOptionalPropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeBlueprintPropertyRef, bIsOptional));
147   Вызывает ChildBuilder.AddProperty(IsOptionalPropertyHandle.ToSharedRef())
```

<a id="sym-747623"></a>

## UStateTreePropertyRefSchema::SupportsPinTypeContainer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.cpp, строка 151 · function

```
bool UStateTreePropertyRefSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

AST · строки 151–154

```
153 Возвращает ContainerType == EPinContainerType::None || ContainerType == EPinContainerType::Array
```

<a id="sym-747624"></a>

## FStateTreeBlueprintPropertyRefDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeBlueprintPropertyRefDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747618)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747625"></a>

## FStateTreeBlueprintPropertyRefDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.h, строка 26 · prototype

```
void FStateTreeBlueprintPropertyRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747619)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747626"></a>

## FStateTreeBlueprintPropertyRefDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.h, строка 27 · prototype

```
void FStateTreeBlueprintPropertyRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747622)

<a id="sym-747627"></a>

## UStateTreePropertyRefSchema::SupportsPinTypeContainer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeBlueprintPropertyRefDetails.h, строка 38 · prototype

```
UE_API bool UStateTreePropertyRefSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747623)

<a id="sym-747628"></a>

## FStateTreeEditorColorRefDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEditorColorRefDetails::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FStateTreeEditorColorRefDetails>()
```

<a id="sym-747629"></a>

## FStateTreeEditorColorRefDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 26 · function

```
void FStateTreeEditorColorRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 26–44

```
28 Объявляет — UStateTreeEditorData* EditorData = GetEditorData(InStructPropertyHandle);
29 Если (!EditorData)
31   Завершает вызов без значения
34 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SStateTreeEditorColorComboBox, InStructPropertyHandle, EditorData) ]
```

<a id="sym-747630"></a>

## FStateTreeEditorColorRefDetails::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 46 · function

```
UStateTreeEditorData * FStateTreeEditorColorRefDetails::GetEditorData(const TSharedRef<IPropertyHandle> & PropertyHandle) const
```

AST · строки 46–65

```
48 Объявляет — TArray<UObject*> Objects;
49 Вызывает PropertyHandle->GetOuterObjects(Objects)
51 Перебор — for (UObject* Outer : Objects)
53   Если (UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(Outer))
55     Возвращает EditorData
58   Если (UStateTreeEditorData* EditorData = Outer->GetTypedOuter<UStateTreeEditorData>())
60     Возвращает EditorData
64 Возвращает nullptr
```

<a id="sym-747631"></a>

## FStateTreeEditorColorDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 71 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEditorColorDetails::MakeInstance()
```

AST · строки 71–74

```
73 Возвращает MakeShared<FStateTreeEditorColorDetails>()
```

<a id="sym-747632"></a>

## FStateTreeEditorColorDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 76 · function

```
void FStateTreeEditorColorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 76–118

```
78 Записывает в StructPropertyHandle значение InStructPropertyHandle
80 Записывает в ColorPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorColor, Color))
82 Объявляет — TSharedPtr<IPropertyHandle> NamePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorColor, DisplayName));
84 Операция — HeaderRow .WholeRowContent() .HAlign(HAlign_Fill) .MinDesiredWidth(200.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SAssignNew(ColorButtonWidget, SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorColorDetails::OnColorButtonClicked) .ContentPadding(2.f) [ SNew(SColorBlock) .Color(this, &FStateTreeEditorColorDetails::GetColor) .Size(FVector2D(16.0)) ] ] + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) [ NamePropertyHandle->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons*/false) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-747633"></a>

## FStateTreeEditorColorDetails::GetColorPtr

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 120 · function

```
FLinearColor * FStateTreeEditorColorDetails::GetColorPtr() const
```

AST · строки 120–128

```
122 Объявляет — void* ValueData = nullptr;
123 Если (ColorPropertyHandle->GetValueData(ValueData) == FPropertyAccess::Result::Success)
125   Возвращает static_cast<FLinearColor*>(ValueData)
127 Возвращает nullptr
```

<a id="sym-747634"></a>

## FStateTreeEditorColorDetails::GetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 130 · function

```
FLinearColor FStateTreeEditorColorDetails::GetColor() const
```

AST · строки 130–137

```
132 Если (FLinearColor* ColorPtr = GetColorPtr())
134   Возвращает *ColorPtr
136 Возвращает FLinearColor(ForceInitToZero)
```

<a id="sym-747635"></a>

## FStateTreeEditorColorDetails::SetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 139 · function

```
void FStateTreeEditorColorDetails::SetColor(FLinearColor Color)
```

AST · строки 139–147

```
141 Если (FLinearColor* ColorPtr = GetColorPtr())
143   Вызывает ColorPropertyHandle->NotifyPreChange()
144   Записывает в *ColorPtr значение Color
145   Вызывает ColorPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-747636"></a>

## FStateTreeEditorColorDetails::OnColorCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 149 · function

```
void FStateTreeEditorColorDetails::OnColorCommitted(FLinearColor Color)
```

AST · строки 149–155

```
151 Вызывает SetColor(Color)
154 Вызывает ColorPickerTransaction.Reset()
```

<a id="sym-747637"></a>

## FStateTreeEditorColorDetails::OnColorCancelled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 157 · function

```
void FStateTreeEditorColorDetails::OnColorCancelled(FLinearColor Color)
```

AST · строки 157–167

```
159 Вызывает SetColor(Color)
162 Если (ColorPickerTransaction.IsValid())
164   Вызывает ColorPickerTransaction->Cancel()
165   Вызывает ColorPickerTransaction.Reset()
```

<a id="sym-747638"></a>

## FStateTreeEditorColorDetails::OnColorButtonClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 169 · function

```
FReply FStateTreeEditorColorDetails::OnColorButtonClicked()
```

AST · строки 169–173

```
171 Вызывает CreateColorPickerWindow()
172 Возвращает FReply::Handled()
```

<a id="sym-747639"></a>

## FStateTreeEditorColorDetails::CreateColorPickerWindow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.cpp, строка 175 · function

```
void FStateTreeEditorColorDetails::CreateColorPickerWindow()
```

AST · строки 175–193

```
177 Объявляет — FColorPickerArgs PickerArgs;
180 Записывает в ColorPickerTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("SetStateTreeColorProperty", "Set Color Property"))
182 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
183 Записывает в PickerArgs.ParentWidget значение ColorButtonWidget
184 Записывает в PickerArgs.bUseAlpha значение false
185 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
186 Записывает в PickerArgs.bClampValue значение false
187 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
188 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FStateTreeEditorColorDetails::OnColorCommitted)
189 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FStateTreeEditorColorDetails::OnColorCancelled)
190 Записывает в PickerArgs.InitialColor значение GetColor()
192 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-747640"></a>

## FStateTreeEditorColorRefDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEditorColorRefDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747628)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747641"></a>

## FStateTreeEditorColorRefDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 21 · prototype

```
void FStateTreeEditorColorRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747629)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747642"></a>

## FStateTreeEditorColorRefDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 22 · function

```
void FStateTreeEditorColorRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-747643"></a>

## FStateTreeEditorColorRefDetails::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 25 · prototype

```
UStateTreeEditorData * FStateTreeEditorColorRefDetails::GetEditorData(const TSharedRef<IPropertyHandle> & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747630)

<a id="sym-747644"></a>

## FStateTreeEditorColorDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 33 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEditorColorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747631)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747645"></a>

## FStateTreeEditorColorDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 36 · prototype

```
void FStateTreeEditorColorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747632)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747646"></a>

## FStateTreeEditorColorDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 37 · function

```
void FStateTreeEditorColorDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-747647"></a>

## FStateTreeEditorColorDetails::GetColorPtr

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 40 · prototype

```
FLinearColor * FStateTreeEditorColorDetails::GetColorPtr() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747633)

<a id="sym-747648"></a>

## FStateTreeEditorColorDetails::GetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 42 · prototype

```
FLinearColor FStateTreeEditorColorDetails::GetColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747634)

<a id="sym-747649"></a>

## FStateTreeEditorColorDetails::SetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 43 · prototype

```
void FStateTreeEditorColorDetails::SetColor(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0748.md#sym-747635)

<a id="sym-747650"></a>

## FStateTreeEditorColorDetails::OnColorCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 45 · prototype

```
void FStateTreeEditorColorDetails::OnColorCommitted(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0748.md#sym-747636)

<a id="sym-747651"></a>

## FStateTreeEditorColorDetails::OnColorCancelled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 47 · prototype

```
void FStateTreeEditorColorDetails::OnColorCancelled(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0748.md#sym-747637)

<a id="sym-747652"></a>

## FStateTreeEditorColorDetails::OnColorButtonClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 49 · prototype

```
FReply FStateTreeEditorColorDetails::OnColorButtonClicked()
```

[Разбор связанной реализации](symbols-0748.md#sym-747638)

<a id="sym-747653"></a>

## FStateTreeEditorColorDetails::CreateColorPickerWindow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorColorDetails.h, строка 51 · prototype

```
void FStateTreeEditorColorDetails::CreateColorPickerWindow()
```

[Разбор связанной реализации](symbols-0748.md#sym-747639)

<a id="sym-747654"></a>

## FStateTreeEditorDataDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 26 · function

```
TSharedRef<IDetailCustomization> FStateTreeEditorDataDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeEditorDataDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MakeShareable(new FStateTreeEditorDataDetails)
```

<a id="sym-747655"></a>

## FStateTreeEditorDataDetails::CustomizeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 31 · function

```
void FStateTreeEditorDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–292

```
33 Объявляет — using namespace UE::StateTree::Editor;
35 Объявляет — const TSharedRef<IPropertyUtilities> PropUtils = DetailBuilder.GetPropertyUtilities();
36 Записывает в WeakPropertyUtilities значение PropUtils.ToWeakPtr()
39 Объявляет — const UStateTreeEditorData* EditorData = nullptr;
40 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
41 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
42 Перебор — for (TWeakObjectPtr<UObject>& WeakObject : Objects)
44   Если (UStateTreeEditorData* Object = Cast<UStateTreeEditorData>(WeakObject.Get()))
46     Записывает в EditorData значение Object
47     Выходит из ближайшего цикла или switch — break;
50 Объявляет — const UStateTreeSchema* Schema = EditorData ? EditorData->Schema.Get() : nullptr;
51 Объявляет — const UStateTreeEditorSchema* EditorSchema = EditorData ? EditorData->EditorSchema.Get() : nullptr;
54 Объявляет — IDetailCategoryBuilder& CommonCategory = DetailBuilder.EditCategory(TEXT("Common"), LOCTEXT("EditorDataDetailsCommon", "Common"));
55 Вызывает CommonCategory.SetSortOrder(0)
58 Объявляет — IDetailCategoryBuilder& ContextDataCategory = DetailBuilder.EditCategory(TEXT("Context"), LOCTEXT("EditorDataDetailsContext", "Context"));
59 Вызывает ContextDataCategory.SetSortOrder(1)
62 Объявляет — IDetailCategoryBuilder& ThemeCategory = DetailBuilder.EditCategory(TEXT("Theme"));
63 Вызывает ThemeCategory.InitiallyCollapsed(true)
65 Если (Schema != nullptr)
67   Перебор — for (const FStateTreeExternalDataDesc& ContextData : Schema->GetContextDataDescs())
69     Если (ContextData.Struct == nullptr)
71       Переходит к следующей итерации — continue;
74     Объявляет — FEdGraphPinType PinType;
75     Записывает в PinType.PinSubCategory значение NAME_None
76     Если (ContextData.Struct->IsA<UScriptStruct>())
78       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
80     Иначе
80       Если (ContextData.Struct->IsA<UClass>())
82         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
84       Иначе
86         Переходит к следующей итерации — continue;
88     Записывает в PinType.PinSubCategoryObject значение const_cast<UStruct*>(ContextData.Struct.Get())
90     Объявляет — const UEdGraphSchema_StateTree* EdGraphSchema = GetDefault<UEdGraphSchema_StateTree>();
91     Объявляет — const FSlateBrush* Icon = FBlueprintEditorUtils::GetIconFromPin(PinType, true);
92     Объявляет — const FLinearColor Color = EdGraphSchema->GetPinTypeColor(PinType);
94     Объявляет — const FText DataName = FText::FromName(ContextData.Name);
95     Объявляет — const FText DataType = ContextData.Struct != nullptr ? ContextData.Struct->GetDisplayNameText() : FText::GetEmpty();
97     Операция — ContextDataCategory.AddCustomRow(DataName) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(DataName) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 1)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Param.Background")) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelContext", "CONTEXT")) .ToolTipText(LOCTEXT("ContextSourceTooltip", "This is Context Object, it passed in from where the StateTree is being used.")) ] ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(Color) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(DataType) ] ]
151 Если (Schema && Schema->AllowGlobalParameters())
153   Объявляет — uint32 GlobalNumParameters = EditorData ? EditorData->GetRootParametersPropertyBag().GetNumPropertiesInBag() : 0;
156   Объявляет — const FText ParametersDisplayName = EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Parameter) ? FText::Format(LOCTEXT("EditorDataDetailsParametersCounted", "Parameters ({0})"), GlobalNumParameters) : LOCTEXT("EditorDataDetailsParameters", "Parameters");
159   Объявляет — IDetailCategoryBuilder& ParametersCategory = DetailBuilder.EditCategory(TEXT("Parameters"), ParametersDisplayName);
160   Вызывает ParametersCategory.SetSortOrder(2)
161   Вызывает ParametersCategory.SetColor(UE::StateTree::Colors::Blue)
164   Объявляет — TSharedPtr<IPropertyHandle> PropertyBagParametersProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, RootParameterPropertyBag));
165   Вызывает PropertyBagParametersProperty->MarkHiddenByCustomization()
167   Если (EditorSchema)
169     Объявляет — TOptional<FString> SchemaMetaData = EditorSchema->GetParametersSchemaClass();
170     Если (SchemaMetaData.IsSet())
172       Вызывает PropertyBagParametersProperty->SetInstanceMetaData(UE::StructUtils::Metadata::PropertyBagSchemaClassName, SchemaMetaData.GetValue())
176   Объявляет — const TSharedRef<SHorizontalBox> HeaderContentWidget = SNew(SHorizontalBox) .IsEnabled(PropUtils, &IPropertyUtilities::IsPropertyEditingEnabled) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SImage) .ColorAndOpacity(UE::StateTree::Colors::Blue) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Parameters")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Category") .Text(ParametersDisplayName) ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ FPropertyBagDetails::MakeAddPropertyWidget(PropertyBagParametersProperty, PropUtils, EPropertyBagPropertyType::Bool, FLinearColor(UE::StateTree::Colors::Blue)).ToSharedRef() ];
203   Вызывает ParametersCategory.HeaderContent(HeaderContentWidget, /*FullRowContent*/true)
205   Объявляет — TSharedRef<FPropertyBagInstanceDataDetails> InstanceDetails = MakeShareable(new FPropertyBagInstanceDataDetails(PropertyBagParametersProperty, PropUtils, false));
206   Вызывает ParametersCategory.AddCustomBuilder(InstanceDetails)
209 Иначе
211   Объявляет — TSharedPtr<IPropertyHandle> PropertyBagParametersProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, RootParameterPropertyBag));
212   Вызывает PropertyBagParametersProperty->MarkHiddenByCustomization()
216 Объявляет — int32 GlobalNumEvaluators = EditorData ? EditorData->Evaluators.Num() : 0;
218 Объявляет — TSharedPtr<IPropertyHandle> EvaluatorsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Evaluators));
219 Вызывает check(EvaluatorsProperty.IsValid())
220 Объявляет — const FName EvalCategoryName(TEXT("Evaluators"));
221 Если (Schema && Schema->AllowEvaluators())
223   Вызывает UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory( DetailBuilder, EvaluatorsProperty, EvalCategoryName, EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Evaluator) ? FText::Format(LOCTEXT("EditorDataDetailsEvaluatorsCounted", "Evaluators ({0})"), GlobalNumEvaluators) : LOCTEXT("EditorDataDetailsEvaluators", "Evaluators"), FName("StateTreeEditor.Evaluators"), UE::StateTree::Colors::Bronze, UE::StateTree::Colors::Bronze.WithAlpha(192), LOCTEXT("EditorDataDetailsEvaluatorsAddTooltip", "Add new Evaluator"), /*SortOrder*/3)
236 Иначе
238   Вызывает DetailBuilder.EditCategory(EvalCategoryName).SetCategoryVisibility(false)
242 Объявляет — int32 GlobalNumTasks = EditorData ? EditorData->GlobalTasks.Num() : 0;
244 Объявляет — TSharedPtr<IPropertyHandle> GlobalTasksProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasks));
245 Вызывает check(GlobalTasksProperty.IsValid())
246 Объявляет — const FName GlobalTasksCategoryName(TEXT("Global Tasks"));
248 Объявляет — const bool bAllowTasksCompletion = Schema && Schema->AllowTasksCompletion();
249 Объявляет — TSharedPtr<IPropertyHandle> GlobalTasksCompletionProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasksCompletion));
250 Вызывает GlobalTasksCompletionProperty->MarkHiddenByCustomization()
252 Объявляет — IDetailCategoryBuilder& GlobalTasksCategory = UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader( DetailBuilder, GlobalTasksProperty, GlobalTasksCategoryName, EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Task) ? FText::Format(LOCTEXT("EditorDataDetailsGlobalTasksCounted", "Global Tasks ({0})"), GlobalNumTasks) : LOCTEXT("EditorDataDetailsGlobalTasks", "Global Tasks"), FName("StateTreeEditor.Tasks"), UE::StateTree::Colors::Cyan, bAllowTasksCompletion ? GlobalTasksCompletionProperty->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons*/false) : TSharedPtr<SWidget>(), UE::StateTree::Colors::Cyan.WithAlpha(192), LOCTEXT("EditorDataDetailsGlobalTasksAddTooltip", "Add new Global Task"), /*SortOrder*/4);
265 Вызывает UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems(GlobalTasksCategory, GlobalTasksProperty)
268 Если (EditorSchema && !EditorSchema->AllowExtensions())
270   Объявляет — TSharedPtr<IPropertyHandle> ExtensionsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Extensions));
271   Вызывает check(ExtensionsProperty.IsValid())
272   Вызывает DetailBuilder.EditCategory(ExtensionsProperty->GetDefaultCategoryName()).SetCategoryVisibility(false)
276 Объявляет — TSharedPtr<IPropertyHandle> SchemaProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Schema));
277 Вызывает check(SchemaProperty.IsValid())
278 Вызывает SchemaProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([WeakPropertyUtilities = WeakPropertyUtilities] () { if (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin()) { PropertyUtilities->ForceRefresh(); } }))
285 Вызывает SchemaProperty->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([WeakPropertyUtilities = WeakPropertyUtilities] () { if (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin()) { PropertyUtilities->ForceRefresh(); } }))
```

<a id="sym-747656"></a>

## FStateTreeEditorDataDetails::CustomizeDetails::__anond17d84640102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 279 · function

```
FStateTreeEditorDataDetails::CustomizeDetails::__anond17d84640102()
```

Лямбда AST · строки 279–284

```
278 Захват лямбды — [WeakPropertyUtilities = WeakPropertyUtilities]
280 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
282   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747657"></a>

## FStateTreeEditorDataDetails::CustomizeDetails::__anond17d84640202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 286 · function

```
FStateTreeEditorDataDetails::CustomizeDetails::__anond17d84640202()
```

Лямбда AST · строки 286–291

```
285 Захват лямбды — [WeakPropertyUtilities = WeakPropertyUtilities]
287 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
289   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747658"></a>

## FStateTreeEditorDataDetails::PendingDelete

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 294 · function

```
void FStateTreeEditorDataDetails::PendingDelete()
```

AST · строки 294–298

```
296 Вызывает Super::PendingDelete()
297 Записывает в bPendingDelete значение true
```

<a id="sym-747659"></a>

## FStateTreeEditorDataDetails::MakeArrayCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 300 · function

```
void FStateTreeEditorDataDetails::MakeArrayCategory(IDetailLayoutBuilder & DetailBuilder,FName CategoryName,const FText & DisplayName,int32 SortOrder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 300–323

```
302 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName, DisplayName);
303 Вызывает Category.SetSortOrder(SortOrder)
305 Объявляет — TSharedRef<SHorizontalBox> HeaderContentWidget = SNew(SHorizontalBox) .IsEnabled(DetailBuilder.GetPropertyUtilities(), &IPropertyUtilities::IsPropertyEditingEnabled);
308 Операция — HeaderContentWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ PropertyHandle->CreateDefaultPropertyButtonWidgets() ]
314 Вызывает Category.HeaderContent(HeaderContentWidget)
317 Объявляет — TSharedRef<FDetailArrayBuilder> Builder = MakeShareable(new FDetailArrayBuilder(PropertyHandle.ToSharedRef(), /*InGenerateHeader*/ false, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ false));
318 Вызывает Builder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda([](TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder) { ChildrenBuilder.AddProperty(PropertyHandle); }))
322 Вызывает Category.AddCustomBuilder(Builder, /*bForAdvanced*/ false)
```

<a id="sym-747660"></a>

## FStateTreeEditorDataDetails::MakeArrayCategory::__anond17d84640302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 319 · function

```
FStateTreeEditorDataDetails::MakeArrayCategory::__anond17d84640302(TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — []
320 Вызывает ChildrenBuilder.AddProperty(PropertyHandle)
```

<a id="sym-747661"></a>

## FStateTreeEditorDataDetails::PostUndo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 325 · function

```
void FStateTreeEditorDataDetails::PostUndo(bool bSuccess)
```

AST · строки 325–337

```
327 Если (bPendingDelete)
329   Завершает вызов без значения
333 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
335   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747662"></a>

## FStateTreeEditorDataDetails::PostRedo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.cpp, строка 339 · function

```
void FStateTreeEditorDataDetails::PostRedo(bool bSuccess)
```

AST · строки 339–351

```
341 Если (bPendingDelete)
343   Завершает вызов без значения
347 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
349   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747663"></a>

## FStateTreeEditorDataDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FStateTreeEditorDataDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747654)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747664"></a>

## FStateTreeEditorDataDetails::CustomizeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.h, строка 23 · prototype

```
void FStateTreeEditorDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747655)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-747665"></a>

## FStateTreeEditorDataDetails::PendingDelete

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.h, строка 24 · prototype

```
void FStateTreeEditorDataDetails::PendingDelete()
```

[Разбор связанной реализации](symbols-0748.md#sym-747658)

<a id="sym-747666"></a>

## FStateTreeEditorDataDetails::MakeArrayCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.h, строка 27 · prototype

```
void FStateTreeEditorDataDetails::MakeArrayCategory(IDetailLayoutBuilder & DetailBuilder,FName CategoryName,const FText & DisplayName,int32 SortOrder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747659)

<a id="sym-747667"></a>

## FStateTreeEditorDataDetails::PostUndo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.h, строка 30 · prototype

```
void FStateTreeEditorDataDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0748.md#sym-747661)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-747668"></a>

## FStateTreeEditorDataDetails::PostRedo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorDataDetails.h, строка 31 · prototype

```
void FStateTreeEditorDataDetails::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0748.md#sym-747662)

<a id="sym-747669"></a>

## UE::StateTreeEditor::Internal::IsOwnedByPropertyFunctionNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 54 · function

```
bool UE::StateTreeEditor::Internal::IsOwnedByPropertyFunctionNode(TSharedPtr<IPropertyHandle> Property)
```

AST · строки 54–76

```
56 Цикл с условием — while (Property)
58   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property->GetProperty()))
60     Если (StructProperty->Struct == FStateTreeEditorNode::StaticStruct())
62       Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(Property))
64         Если (const UScriptStruct* ScriptStruct = Node->GetNode().GetScriptStruct())
66           Возвращает ScriptStruct->IsChildOf<FStateTreePropertyFunctionBase>()
72   Записывает в Property значение Property->GetParentHandle()
75 Возвращает false
```

<a id="sym-747670"></a>

## UE::StateTreeEditor::Internal::GetPinTypeText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 79 · function

```
FText UE::StateTreeEditor::Internal::GetPinTypeText(const FEdGraphPinType & PinType)
```

AST · строки 79–95

```
81 Объявляет — using namespace UE::StateTree::Editor;
83 Объявляет — const FName PinSubCategory = PinType.PinSubCategory;
84 Объявляет — const UObject* PinSubCategoryObject = PinType.PinSubCategoryObject.Get();
85 Если (PinSubCategory != UEdGraphSchema_K2::PSC_Bitmask && PinSubCategoryObject)
87   Если (const UField* Field = Cast<const UField>(PinSubCategoryObject))
89     Возвращает Field->GetDisplayNameText()
91   Возвращает FText::FromString(PinSubCategoryObject->GetName())
94 Возвращает UEdGraphSchema_StateTree::GetCategoryText(PinType.PinCategory, NAME_None, true)
```

<a id="sym-747671"></a>

## UE::StateTreeEditor::Internal::IsDelegateDispatcherProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 98 · function

```
bool UE::StateTreeEditor::Internal::IsDelegateDispatcherProperty(const FProperty & Property)
```

AST · строки 98–106

```
100 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
102   Возвращает StructProperty->Struct == FStateTreeDelegateDispatcher::StaticStruct()
105 Возвращает false
```

<a id="sym-747672"></a>

## UE::StateTreeEditor::Internal::GetPropertyStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 109 · function

```
UStruct * UE::StateTreeEditor::Internal::GetPropertyStruct(TSharedPtr<IPropertyHandle> PropHandle)
```

AST · строки 109–127

```
111 Если (!PropHandle.IsValid())
113   Возвращает nullptr
116 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(PropHandle->GetProperty()))
118   Возвращает StructProperty->Struct
121 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropHandle->GetProperty()))
123   Возвращает ObjectProperty->PropertyClass
126 Возвращает nullptr
```

<a id="sym-747673"></a>

## UE::StateTreeEditor::Internal::ModifyRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 129 · function

```
void UE::StateTreeEditor::Internal::ModifyRow(IDetailPropertyRow & ChildRow,const FGuid & ID,UStateTreeEditorData * EditorData)
```

AST · строки 129–322

```
131 Объявляет — using namespace UE::StateTree::Editor;
133 Объявляет — FStateTreeEditorPropertyBindings* EditorPropBindings = EditorData ? EditorData->GetPropertyEditorBindings() : nullptr;
134 Если (!EditorPropBindings)
136   Завершает вызов без значения
139 Объявляет — TSharedPtr<IPropertyHandle> ChildPropHandle = ChildRow.GetPropertyHandle();
140 Вызывает check(ChildPropHandle.IsValid())
142 Объявляет — const EStateTreePropertyUsage Usage = UE::StateTree::GetUsageFromMetaData(ChildPropHandle->GetProperty());
143 Объявляет — const FProperty* Property = ChildPropHandle->GetProperty();
146 Если (Usage == EStateTreePropertyUsage::Output && UE::StateTreeEditor::Internal::IsOwnedByPropertyFunctionNode(ChildPropHandle))
148   Вызывает ChildRow.Visibility(EVisibility::Hidden)
149   Завершает вызов без значения
153 Если (Usage != EStateTreePropertyUsage::Invalid && ID.IsValid())
156   Вызывает ChildPropHandle->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(ID))
158   Объявляет — FPropertyBindingPath Path(ID, *Property->GetFName().ToString());
159   Объявляет — TSharedPtr<SWidget> NameWidget;
160   Объявляет — TSharedPtr<SWidget> ValueWidget;
161   Объявляет — FDetailWidgetRow Row;
162   Вызывает ChildRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
164   Объявляет — const bool bValidUsage = Usage == EStateTreePropertyUsage::Input || Usage == EStateTreePropertyUsage::Output || Usage == EStateTreePropertyUsage::Context;
165   Объявляет — const bool bIsDelegateDispatcher = UE::StateTreeEditor::Internal::IsDelegateDispatcherProperty(*Property);
167   Если (bValidUsage || bIsDelegateDispatcher)
169     Объявляет — FEdGraphPinType PinType;
170     Объявляет — const UEdGraphSchema_StateTree* Schema = GetDefault<UEdGraphSchema_StateTree>();
173     Если (UE::StateTree::PropertyRefHelpers::IsPropertyRef(*Property))
176       Объявляет — FStateTreeDataView TargetDataView;
177       Если (ensure(EditorData->GetBindingDataViewByID(ID, TargetDataView)))
179         Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
180         Если (ensure(Path.ResolveIndirectionsWithValue(TargetDataView, TargetIndirections)) && TargetIndirections.Num() > 0)
182           Объявляет — const void* PropertyRef = TargetIndirections.Last().GetPropertyAddress();
183           Записывает в PinType значение UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypeAsPin(*Property, PropertyRef)
187     Иначе
189       Вызывает Schema->ConvertPropertyToPinType(Property, PinType)
192     Объявляет — auto IsValueVisible = TAttribute<EVisibility>::Create([Path, EditorPropBindings]() -> EVisibility { return EditorPropBindings->HasBinding(Path, FPropertyBindingBindingCollection::ESearchMode::Exact) ? EVisibility::Collapsed : EVisibility::Visible; });
197     Объявляет — const FSlateBrush* Icon = FBlueprintEditorUtils::GetIconFromPin(PinType, true);
198     Объявляет — FText Text = GetPinTypeText(PinType);
200     Объявляет — FText ToolTip;
201     Объявляет — FLinearColor IconColor = Schema->GetPinTypeColor(PinType);
202     Объявляет — FText Label;
203     Объявляет — FText LabelToolTip;
204     Объявляет — FSlateColor TextColor = FSlateColor::UseForeground();
206     Если (bIsDelegateDispatcher)
208       Записывает в Label значение LOCTEXT("LabelDelegate", "DELEGATE")
209       Записывает в LabelToolTip значение LOCTEXT("DelegateToolTip", "This is Delegate Dispatcher. You can bind to it from listeners.")
211       Объявляет — FEdGraphPinType DelegatePinType;
212       Записывает в DelegatePinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
213       Записывает в DelegatePinType.PinSubCategoryObject значение FStateTreeDelegateDispatcher::StaticStruct()
214       Записывает в IconColor значение Schema->GetPinTypeColor(DelegatePinType)
216     Иначе
216       Если (Usage == EStateTreePropertyUsage::Input)
218         Записывает в Label значение LOCTEXT("LabelInput", "IN")
219         Записывает в LabelToolTip значение LOCTEXT("InputToolTip", "This is Input property. It is always expected to be bound to some other property.")
221       Иначе
221         Если (Usage == EStateTreePropertyUsage::Output)
223           Записывает в Label значение LOCTEXT("LabelOutput", "OUT")
224           Записывает в LabelToolTip значение LOCTEXT("OutputToolTip", "This is Output property. The node will always set it's value. It can bind to another property to push the value. Other nodes can also bind to it to fetch the value.")
226         Иначе
226           Если (Usage == EStateTreePropertyUsage::Context)
228             Записывает в Label значение LOCTEXT("LabelContext", "CONTEXT")
229             Записывает в LabelToolTip значение LOCTEXT("ContextObjectToolTip", "This is Context property. It is automatically connected to one of the Contex objects, or can be overridden with property binding.")
231             Если (UStruct* Struct = GetPropertyStruct(ChildPropHandle))
233               Объявляет — const FStateTreeBindableStructDesc Desc = EditorData->FindContextData(Struct, ChildPropHandle->GetProperty()->GetName());
234               Если (Desc.IsValid())
237                 Записывает в Icon значение FCoreStyle::Get().GetBrush("Icons.Link")
238                 Записывает в Text значение FText::FromName(Desc.Name)
240                 Записывает в ToolTip значение FText::Format( LOCTEXT("ToolTipConnected", "Connected to Context {0}."), FText::FromName(Desc.Name))
244               Иначе
247                 Записывает в Icon значение FCoreStyle::Get().GetBrush("Icons.Warning")
248                 Записывает в ToolTip значение LOCTEXT("ToolTipNotConnected", "Could not connect Context property automatically.")
251             Иначе
254               Записывает в Text значение LOCTEXT("ContextObjectInvalidType", "Invalid type")
255               Записывает в ToolTip значение LOCTEXT("ContextObjectInvalidTypeTooltip", "Context properties must be Object references or Structs.")
256               Записывает в Icon значение FCoreStyle::Get().GetBrush("Icons.ErrorWithColor")
257               Записывает в IconColor значение FLinearColor::White
261     Операция — ChildRow .CustomWidget(true) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ NameWidget.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6.0f, 1.0f)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Param.Background")) .Visibility(Label.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(Label) .ToolTipText(LabelToolTip) ] ] ] .ValueContent() [ SNew(SHorizontalBox) .Visibility(IsValueVisible) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(IconColor) .ToolTipText(ToolTip) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(TextColor) .Text(Text) .ToolTipText(ToolTip) ] ]
```

<a id="sym-747674"></a>

## UE::StateTreeEditor::Internal::ModifyRow::__anon3da7d2300102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 193 · function

```
EVisibility UE::StateTreeEditor::Internal::ModifyRow::__anon3da7d2300102()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [Path, EditorPropBindings]
194 Возвращает EditorPropBindings->HasBinding(Path, FPropertyBindingBindingCollection::ESearchMode::Exact) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-747675"></a>

## FBindableNodeInstanceDetails::FBindableNodeInstanceDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 331 · function

```
FBindableNodeInstanceDetails::FBindableNodeInstanceDetails(TSharedPtr<IPropertyHandle> InStructProperty,const FGuid & InID,UStateTreeEditorData * InEditorData)
```

AST · строки 331–336

```
332 Инициализирует — : FInstancedStructDataDetails(InStructProperty) , ID(InID) , EditorData(InEditorData)
335 Пустое тело функции.
```

<a id="sym-747676"></a>

## FBindableNodeInstanceDetails::OnChildRowAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 338 · function

```
void FBindableNodeInstanceDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 338–341

```
340 Вызывает UE::StateTreeEditor::Internal::ModifyRow(ChildRow, ID, EditorData.Get())
```

<a id="sym-747677"></a>

## FStateTreeEditorNodeDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 349 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEditorNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeEditorNodeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает MakeShareable(new FStateTreeEditorNodeDetails)
```

<a id="sym-747678"></a>

## FStateTreeEditorNodeDetails::~FStateTreeEditorNodeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 354 · function

```
FStateTreeEditorNodeDetails::~FStateTreeEditorNodeDetails()
```

AST · строки 354–361

```
356 Вызывает UE::StateTree::PropertyBinding::OnStateTreePropertyBindingChanged.Remove(OnBindingChangedHandle)
357 Если (StateTreeViewModel)
359   Вызывает StateTreeViewModel->GetOnAssetChanged().Remove(OnChangedAssetHandle)
```

<a id="sym-747679"></a>

## FStateTreeEditorNodeDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 363 · function

```
void FStateTreeEditorNodeDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 363–750

```
365 Записывает в StructProperty значение StructPropertyHandle
366 Записывает в ParentProperty значение StructProperty->GetParentHandle()
367 Записывает в ParentArrayProperty значение ParentProperty->AsArray()
369 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities()
371 Записывает в NodeProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Node))
372 Записывает в InstanceProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Instance))
373 Записывает в InstanceObjectProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, InstanceObject))
374 Записывает в ExecutionRuntimeDataProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExecutionRuntimeData))
375 Записывает в ExecutionRuntimeDataObjectProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExecutionRuntimeDataObject))
376 Записывает в IDProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ID))
378 Записывает в IndentProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExpressionIndent))
379 Записывает в OperandProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExpressionOperand))
381 Вызывает check(NodeProperty.IsValid())
382 Вызывает check(InstanceProperty.IsValid())
383 Вызывает check(InstanceObjectProperty.IsValid())
384 Вызывает check(ExecutionRuntimeDataProperty.IsValid())
385 Вызывает check(ExecutionRuntimeDataObjectProperty.IsValid())
386 Вызывает check(IDProperty.IsValid())
387 Вызывает check(IndentProperty.IsValid())
388 Вызывает check(OperandProperty.IsValid())
391 Объявляет — UScriptStruct* BaseScriptStructPtr = nullptr;
392 Объявляет — UClass* BaseClassPtr = nullptr;
393 Вызывает UE::StateTreeEditor::EditorNodeUtils::GetNodeBaseScriptStructAndClass(StructProperty, BaseScriptStructPtr, BaseClassPtr)
394 Записывает в BaseScriptStruct значение BaseScriptStructPtr
395 Записывает в BaseClass значение BaseClassPtr
398 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.AddSP(this, &FStateTreeEditorNodeDetails::OnIdentifierChanged)
399 Записывает в OnBindingChangedHandle значение UE::StateTree::PropertyBinding::OnStateTreePropertyBindingChanged.AddRaw(this, &FStateTreeEditorNodeDetails::OnBindingChanged)
400 Вызывает FindOuterObjects()
401 Если (StateTreeViewModel)
403   Записывает в OnChangedAssetHandle значение StateTreeViewModel->GetOnAssetChanged().AddSP(this, &FStateTreeEditorNodeDetails::HandleAssetChanged)
407 Если (UE::StateTreeEditor::Internal::IsOwnedByPropertyFunctionNode(StructProperty))
409   Завершает вызов без значения
412 Объявляет — const FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FStateTreeEditorNodeDetails::ShouldResetToDefault);
413 Объявляет — const FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FStateTreeEditorNodeDetails::ResetToDefault);
414 Объявляет — const FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
416 Объявляет — auto IndentColor = [this]() -> FSlateColor { return (RowBorder && RowBorder->IsHovered()) ? FSlateColor::UseForeground() : FSlateColor(FLinearColor::Transparent); };
421 Объявляет — TSharedPtr<SBorder> FlagBorder;
422 Объявляет — TSharedPtr<SHorizontalBox> DescriptionBox;
424 Вызывает HeaderRow .WholeRowContent() .VAlign(VAlign_Center) [ // Border to capture mouse clicks on the row (used for right click menu). SAssignNew(RowBorder, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .Padding(0.0f) .ForegroundColor(this, &FStateTreeEditorNodeDetails::GetContentRowColor) .OnMouseButtonDown(this, &FStateTreeEditorNodeDetails::OnRowMouseDown) .OnMouseButtonUp(this, &FStateTreeEditorNodeDetails::OnRowMouseUp) [ SNew(SHorizontalBox) // Indent + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(30.0f) .Visibility(this, &FStateTreeEditorNodeDetails::AreIndentButtonsVisible) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorNodeDetails::HandleIndentPlus) .HAlign(HAlign_Center) .ContentPadding(FMargin(4.f, 4.f)) .ToolTipText(LOCTEXT("IncreaseIdentTooltip", "Increment the depth of the expression row controlling parentheses and expression order")) [ SNew(SImage) .DesiredSizeOverride(FVector2D(8.f, 8.f)) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity_Lambda(IndentColor) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(this, &FStateTreeEditorNodeDetails::GetIndentSize) .Visibility(this, &FStateTreeEditorNodeDetails::AreIndentButtonsVisible) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorNodeDetails::HandleIndentMinus) .HAlign(HAlign_Center) .ContentPadding(FMargin(4.f, 4.f)) .ToolTipText(LOCTEXT("DecreaseIndentTooltip", "Decrement the depth of the expression row controlling parentheses and expression order")) [ SNew(SImage) .DesiredSizeOverride(FVector2D(8.f, 8.f)) .Image(FAppStyle::GetBrush("Icons.Minus")) .ColorAndOpacity_Lambda(IndentColor) ] ] ] // Operand + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(30.0f) .Padding(FMargin(2.0f, 4.0f, 2.0f, 3.0f)) .VAlign(VAlign_Center) .Visibility(this, &FStateTreeEditorNodeDetails::IsOperandVisible) [ SNew(SComboButton) .IsEnabled(TAttribute<bool>(this, &FStateTreeEditorNodeDetails::IsOperandEnabled)) .ComboButtonStyle(FStateTreeEditorStyle::Get(), "StateTree.Node.Operand.ComboBox") .ButtonColorAndOpacity(this, &FStateTreeEditorNodeDetails::GetOperandColor) .HasDownArrow(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FStateTreeEditorNodeDetails::OnGetOperandContent) .ButtonContent() [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Node.Operand") .Text(this, &FStateTreeEditorNodeDetails::GetOperandText) ] ] ] // Open parens + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(FMargin(0.0f, 0.0f, 4.0f, 0.0f))) .Visibility(this, &FStateTreeEditorNodeDetails::AreParensVisible) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Node.Parens") .Text(this, &FStateTreeEditorNodeDetails::GetOpenParens) ] ] // Description + SHorizontalBox::Slot() .FillContentWidth(0.0f, 1.0f) // no growing, allow shrink .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 4.0f)) [ SAssignNew(DescriptionBox, SHorizontalBox) .Clipping(EWidgetClipping::ClipToBoundsAlways) // Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(this, &FStateTreeEditorNodeDetails::GetIcon) .ColorAndOpacity(this, &FStateTreeEditorNodeDetails::GetIconColor) .Visibility(this, &FStateTreeEditorNodeDetails::IsIconVisible) ] // Rich text description and name edit + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(NameSwitcher, SWidgetSwitcher) .WidgetIndex(0) + SWidgetSwitcher::Slot() [ SNew(SBox) .Padding(FMargin(1.0f,0.0f, 1.0f, 1.0f)) [ SNew(SRichTextBlock) .Text(this, &FStateTreeEditorNodeDetails::GetNodeDescription) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Node.Normal")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Visibility(this, &FStateTreeEditorNodeDetails::IsNodeDescriptionVisible) .ToolTipText(this, &FStateTreeEditorNodeDetails::GetNodeTooltip) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Node.Normal"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Node.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Node.Subdued"))) ] ] + SWidgetSwitcher::Slot() [ SAssignNew(NameEdit, SInlineEditableTextBlock) .Style(FStateTreeEditorStyle::Get(), "StateTree.Node.TitleInlineEditableText") .Text(this, &FStateTreeEditorNodeDetails::GetName) .OnTextCommitted(this, &FStateTreeEditorNodeDetails::HandleNameCommitted) .OnVerifyTextChanged(this, &FStateTreeEditorNodeDetails::HandleVerifyNameChanged) .Visibility(this, &FStateTreeEditorNodeDetails::IsNodeDescriptionVisible) ] ] // Flags icons + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SAssignNew(FlagsContainer, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .Visibility(this, &FStateTreeEditorNodeDetails::AreFlagsVisible) ] // Close parens + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Node.Parens") .Text(this, &FStateTreeEditorNodeDetails::GetCloseParens) .Visibility(this, &FStateTreeEditorNodeDetails::AreParensVisible) ] ] // Debug and property widgets + SHorizontalBox::Slot() .FillContentWidth(1.0f, 0.0f) // grow, no shrinking .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(8.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SHorizontalBox) // Debugger labels + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget(StructPropertyHandle, StateTreeViewModel) ] // Browse To source Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &FStateTreeEditorNodeDetails::IsBrowseToSourceVisible) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorNodeDetails::OnBrowseToSource) .ToolTipText(FText::Format(LOCTEXT("GoToCode_ToolTip", "Click to open the node source file in {0}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE())) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.OpenSourceLocation")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] // Browse To BP Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &FStateTreeEditorNodeDetails::IsBrowseToNodeBlueprintVisible) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorNodeDetails::OnBrowseToNodeBlueprint) .ToolTipText(LOCTEXT("BrowseToCurrentNodeBP", "Browse to the current node blueprint in Content Browser")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.BrowseContent")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] // Edit BP Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &FStateTreeEditorNodeDetails::IsEditNodeBlueprintVisible) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorNodeDetails::OnEditNodeBlueprint) .ToolTipText(LOCTEXT("EditCurrentNodeBP", "Edit the current node blueprint in Editor")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] // Options + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(this, &FStateTreeEditorNodeDetails::GenerateOptionsMenu) .ToolTipText(LOCTEXT("ItemActions", "Item actions")) .HasDownArrow(false) .ContentPadding(FMargin(4.0f, 2.0f)) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] .OverrideResetToDefault(ResetOverride) .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnCopyNode))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnPasteNodes)))
716 Объявляет — bool bShowCompletion = true;
717 Если (const UStateTreeEditorData* EditorDataPtr = EditorData.Get())
719   Записывает в bShowCompletion значение EditorDataPtr->Schema ? EditorDataPtr->Schema->AllowTasksCompletion() : true
721 Если (bShowCompletion)
723   Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
725     Если (const FStateTreeTaskBase* TaskBase = Node->GetNode().GetPtr<FStateTreeTaskBase>())
727       Операция — DescriptionBox->InsertSlot(0) .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ // Create the toggle favorites button SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked) .ToolTipText(this, &FStateTreeEditorNodeDetails::GetToggleCompletionTaskTooltip) [ SNew(SImage) .ColorAndOpacity(this, &FStateTreeEditorNodeDetails::GetToggleCompletionTaskColor) .Image(this, &FStateTreeEditorNodeDetails::GetToggleCompletionTaskIcon) ] .IsEnabled(UE::StateTreeEditor::EditorNodeUtils::CanEditTaskConsideredForCompletion(*Node)) .Visibility(this, &FStateTreeEditorNodeDetails::GetToggleCompletionTaskVisibility) ]
749 Вызывает MakeFlagsWidget()
```

<a id="sym-747680"></a>

## FStateTreeEditorNodeDetails::CustomizeHeader::__anon3da7d2300202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 417 · function

```
FSlateColor FStateTreeEditorNodeDetails::CustomizeHeader::__anon3da7d2300202()
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [this]
418 Возвращает (RowBorder && RowBorder->IsHovered()) ? FSlateColor::UseForeground() : FSlateColor(FLinearColor::Transparent)
```

<a id="sym-747681"></a>

## FStateTreeEditorNodeDetails::MakeFlagsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 752 · function

```
void FStateTreeEditorNodeDetails::MakeFlagsWidget()
```

AST · строки 752–837

```
754 Если (!FlagsContainer.IsValid())
756   Завершает вызов без значения
759 Вызывает FlagsContainer->SetPadding(FMargin(4.0f))
760 Вызывает FlagsContainer->SetContent(SNullWidget::NullWidget)
762 Объявляет — const UStateTree* StateTreePtr = StateTree.Get();
764 Объявляет — TArray<void*> RawNodeDatas;
765 Вызывает StructProperty->AccessRawData(RawNodeDatas)
766 Объявляет — bool bShowCallTick = false;
767 Объявляет — bool bShouldCallTickOnlyOnEvents = false;
768 Объявляет — bool bHasTransitionTick = false;
769 Перебор — for (void* RawNodeData : RawNodeDatas)
771   Если (const FStateTreeEditorNode* EditorNode = reinterpret_cast<const FStateTreeEditorNode*>(RawNodeData))
773     Объявляет — bool bUseEditorData = true;
775     Если (StateTreePtr)
777       Если (const FStateTreeTaskBase* CompiledTask = StateTreePtr->GetNode(StateTreePtr->GetNodeIndexFromId(EditorNode->ID).AsInt32()).GetPtr<const FStateTreeTaskBase>())
779         Если (CompiledTask->bConsideredForScheduling)
781           Записывает в bShowCallTick значение bShowCallTick || CompiledTask->bShouldCallTick
782           Записывает в bShouldCallTickOnlyOnEvents значение bShouldCallTickOnlyOnEvents || CompiledTask->bShouldCallTickOnlyOnEvents
783           Записывает в bHasTransitionTick значение bHasTransitionTick || CompiledTask->bShouldAffectTransitions
785         Записывает в bUseEditorData значение false
789     Если (bUseEditorData)
791       Если (const FStateTreeTaskBase* TreeTaskNodePtr = EditorNode->GetNode().GetPtr<FStateTreeTaskBase>())
793         Если (TreeTaskNodePtr->bConsideredForScheduling)
795           Записывает в bShowCallTick значение bShowCallTick || TreeTaskNodePtr->bShouldCallTick
796           Записывает в bShouldCallTickOnlyOnEvents значение bShouldCallTickOnlyOnEvents || TreeTaskNodePtr->bShouldCallTickOnlyOnEvents
797           Записывает в bHasTransitionTick значение bHasTransitionTick || TreeTaskNodePtr->bShouldAffectTransitions
804 Если (bShowCallTick || bShouldCallTickOnlyOnEvents || bHasTransitionTick)
806   Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
807   Объявляет — const bool bShowTickIcon = bShowCallTick || bHasTransitionTick;
808   Если (bShowTickIcon)
810     Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.Tick")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("TaskTick", "The task ticks at runtime.")) ]
821   Если (!bShowTickIcon && bShouldCallTickOnlyOnEvents)
823     Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.TickOnEvent")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("TaskTickEvent", "The task ticks on event at runtime.")) ]
834   Вызывает FlagsContainer->SetPadding(FMargin(4.0f))
835   Вызывает FlagsContainer->SetContent(Box)
```

<a id="sym-747682"></a>

## FStateTreeEditorNodeDetails::OnRowMouseDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 839 · function

```
FReply FStateTreeEditorNodeDetails::OnRowMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 839–846

```
841 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
843   Возвращает FReply::Handled()
845 Возвращает FReply::Unhandled()
```

<a id="sym-747683"></a>

## FStateTreeEditorNodeDetails::OnRowMouseUp

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 848 · function

```
FReply FStateTreeEditorNodeDetails::OnRowMouseUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 848–864

```
850 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
852   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
853   Вызывает FSlateApplication::Get().PushMenu( NameSwitcher.ToSharedRef(), WidgetPath, GenerateOptionsMenu(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
860   Возвращает FReply::Handled()
863 Возвращает FReply::Unhandled()
```

<a id="sym-747684"></a>

## FStateTreeEditorNodeDetails::OnCopyNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 866 · function

```
void FStateTreeEditorNodeDetails::OnCopyNode()
```

AST · строки 866–881

```
868 Объявляет — UStateTreeEditorData* EditorDataPtr = EditorData.Get();
869 Если (!EditorDataPtr)
871   Завершает вызов без значения
874 Объявляет — void* EditorNodeAddress = nullptr;
875 Если (StructProperty->GetValueData(EditorNodeAddress) == FPropertyAccess::Success)
877   Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
878   Вызывает Clipboard.Append(EditorDataPtr, TConstArrayView<FStateTreeEditorNode>(static_cast<FStateTreeEditorNode*>(EditorNodeAddress), 1))
879   Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(Clipboard)
```

<a id="sym-747685"></a>

## FStateTreeEditorNodeDetails::OnCopyAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 883 · function

```
void FStateTreeEditorNodeDetails::OnCopyAllNodes()
```

AST · строки 883–905

```
885 Объявляет — UStateTreeEditorData* EditorDataPtr = EditorData.Get();
886 Если (!EditorDataPtr)
888   Завершает вызов без значения
891 Если (ParentArrayProperty)
893   Объявляет — void* EditorNodeArrayAddress = nullptr;
894   Если (ParentProperty->GetValueData(EditorNodeArrayAddress) == FPropertyAccess::Success)
896     Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
897     Вызывает Clipboard.Append(EditorDataPtr, *static_cast<TArray<FStateTreeEditorNode>*>(EditorNodeArrayAddress))
898     Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(Clipboard)
901 Иначе
903   Вызывает OnCopyNode()
```

<a id="sym-747686"></a>

## FStateTreeEditorNodeDetails::OnPasteNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 907 · function

```
void FStateTreeEditorNodeDetails::OnPasteNodes()
```

AST · строки 907–1068

```
909 Объявляет — using namespace UE::StateTreeEditor;
911 Объявляет — TArray<UObject*> OuterObjects;
912 Вызывает StructProperty->GetOuterObjects(OuterObjects)
913 Если (OuterObjects.IsEmpty())
915   Завершает вызов без значения
918 Объявляет — UStateTreeEditorData* EditorDataPtr = EditorData.Get();
919 Если (!EditorDataPtr)
921   Завершает вызов без значения
925 Объявляет — TArray<FClipboardEditorData, TInlineAllocator<2>> ClipboardEditorDatas;
926 Вызывает ClipboardEditorDatas.AddDefaulted(OuterObjects.Num())
928 Цикл — for (int32 Idx = 0; Idx < OuterObjects.Num(); ++Idx)
930   Объявляет — const bool bSuccess = ImportTextAsClipboardEditorData (BaseScriptStruct.Get(), EditorData.Get(), OuterObjects[Idx], ClipboardEditorDatas[Idx]);
936   Если (!bSuccess)
938     Завершает вызов без значения
943 Цикл — for (int32 Idx = 0; Idx < ClipboardEditorDatas.Num() - 1; ++Idx)
945   Вызывает check(ClipboardEditorDatas[Idx].GetEditorNodesInBuffer().Num() == ClipboardEditorDatas[Idx + 1].GetEditorNodesInBuffer().Num())
948 Объявляет — int32 NumEditorNodesInBuffer = ClipboardEditorDatas[0].GetEditorNodesInBuffer().Num();
950 Если (NumEditorNodesInBuffer == 0)
952   Завершает вызов без значения
955 Если (!ParentArrayProperty.IsValid() && NumEditorNodesInBuffer != 1)
958   Завершает вызов без значения
961 Если (OuterObjects.Num() != 1 && NumEditorNodesInBuffer != 1)
965   Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
966   Записывает в NotificationInfo.Text значение LOCTEXT("NotSupportedByMultipleObjects", "Operation is not supported for multi-selected objects")
967   Записывает в NotificationInfo.ExpireDuration значение 5.0f
968   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
970   Завершает вызов без значения
974 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteNode", "Paste Node"));
976 Вызывает EditorDataPtr->Modify()
977 Вызывает StructProperty->NotifyPreChange()
979 Если (ParentArrayProperty)
982   Объявляет — const int32 StructIndex = StructProperty->GetIndexInArray();
983   Вызывает check(StructIndex != INDEX_NONE)
985   Объявляет — uint32 NumArrayElements = 0;
986   Вызывает ParentArrayProperty->GetNumElements(NumArrayElements)
987   Вызывает check(NumArrayElements > 0)
991   Объявляет — const int32 IndexToInsert = StructIndex + 1;
992   Объявляет — const int32 NumElementsToAddOrInsert = ClipboardEditorDatas[0].GetEditorNodesInBuffer().Num() - 1;
994   Объявляет — int32 Cnt = 0;
995   Если (IndexToInsert == NumArrayElements)
997     Цикл с условием — while (Cnt++ < NumElementsToAddOrInsert)
999       Объявляет — FPropertyHandleItemAddResult Result = ParentArrayProperty->AddItem();
1000       Если (Result.GetAccessResult() != FPropertyAccess::Success)
1002         Завершает вызов без значения
1006   Иначе
1008     Цикл с условием — while (Cnt++ < NumElementsToAddOrInsert)
1010       Объявляет — FPropertyAccess::Result Result = ParentArrayProperty->Insert(IndexToInsert);
1011       Если (Result != FPropertyAccess::Success)
1013         Завершает вызов без значения
1018   Объявляет — TArray<void*> RawDatasArray;
1019   Вызывает ParentProperty->AccessRawData(RawDatasArray)
1020   Вызывает check(RawDatasArray.Num() == OuterObjects.Num())
1021   Цикл — for (int32 ObjIdx = 0; ObjIdx < OuterObjects.Num(); ++ObjIdx)
1023     Если (TArray<FStateTreeEditorNode>* EditorNodesPtr = static_cast<TArray<FStateTreeEditorNode>*>(RawDatasArray[ObjIdx]))
1025       Объявляет — TArrayView<FStateTreeEditorNode> EditorNodesClipboardBuffer = ClipboardEditorDatas[ObjIdx].GetEditorNodesInBuffer();
1026       Объявляет — TArray<FStateTreeEditorNode>& EditorNodesToPasteInto = *EditorNodesPtr;
1028       Цикл — for (int32 Idx = 0; Idx < EditorNodesClipboardBuffer.Num(); ++Idx)
1030         Записывает в EditorNodesToPasteInto[StructIndex + Idx] значение MoveTemp(EditorNodesClipboardBuffer[Idx])
1033       Перебор — for (FStateTreePropertyPathBinding& Binding : ClipboardEditorDatas[ObjIdx].GetBindingsInBuffer())
1035         Вызывает EditorDataPtr->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
1040 Иначе
1043   Объявляет — TArray<void*> RawDatas;
1044   Вызывает StructProperty->AccessRawData(RawDatas)
1045   Вызывает check(RawDatas.Num() == OuterObjects.Num())
1046   Цикл — for (int32 Idx = 0; Idx < RawDatas.Num(); ++Idx)
1048     Если (FStateTreeEditorNode* CurrentEditorNode = static_cast<FStateTreeEditorNode*>(RawDatas[Idx]))
1050       Записывает в *CurrentEditorNode значение MoveTemp(ClipboardEditorDatas[Idx].GetEditorNodesInBuffer()[0])
1052       Перебор — for (FStateTreePropertyPathBinding& Binding : ClipboardEditorDatas[Idx].GetBindingsInBuffer())
1054         Вызывает EditorDataPtr->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
1060 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
1061 Вызывает StructProperty->NotifyFinishedChangingProperties()
1064 Если (PropUtils)
1066   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-747687"></a>

## FStateTreeEditorNodeDetails::ShouldResetToDefault

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1070 · function

```
bool FStateTreeEditorNodeDetails::ShouldResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 1070–1092

```
1072 Вызывает check(StructProperty)
1074 Объявляет — bool bAnyValid = false;
1076 Объявляет — TArray<const void*> RawNodeData;
1077 Вызывает StructProperty->AccessRawData(RawNodeData)
1078 Перебор — for (const void* Data : RawNodeData)
1080   Если (const FStateTreeEditorNode* Node = static_cast<const FStateTreeEditorNode*>(Data))
1082     Если (Node->GetNode().IsValid())
1084       Записывает в bAnyValid значение true
1085       Выходит из ближайшего цикла или switch — break;
1091 Возвращает bAnyValid
```

<a id="sym-747688"></a>

## FStateTreeEditorNodeDetails::ResetToDefault

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1095 · function

```
void FStateTreeEditorNodeDetails::ResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 1095–1116

```
1097 Вызывает UE::StateTreeEditor::EditorNodeUtils::ModifyNodeInTransaction(LOCTEXT("OnTaskEnableToggled", "Toggled Task Enabled"), StructProperty, [](const TSharedPtr<IPropertyHandle>& StructPropertyHandle) { TArray<void*> RawNodeData; StructPropertyHandle->AccessRawData(RawNodeData); for (void* Data : RawNodeData) { if (FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(Data)) { Node->Reset(); } } })
1112 Если (PropUtils)
1114   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-747689"></a>

## FStateTreeEditorNodeDetails::ResetToDefault::__anon3da7d2300302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1100 · function

```
FStateTreeEditorNodeDetails::ResetToDefault::__anon3da7d2300302(const TSharedPtr<IPropertyHandle>& StructPropertyHandle)
```

Лямбда AST · строки 1100–1110

```
1099 Захват лямбды — []
1101 Объявляет — TArray<void*> RawNodeData;
1102 Вызывает StructPropertyHandle->AccessRawData(RawNodeData)
1103 Перебор — for (void* Data : RawNodeData)
1105   Если (FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(Data))
1107     Вызывает Node->Reset()
```

<a id="sym-747690"></a>

## FStateTreeEditorNodeDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1118 · function

```
void FStateTreeEditorNodeDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1118–1202

```
1120 Объявляет — const FStateTreeEditorNode* EditorNodePtr = UE::StateTree::PropertyHelpers::GetStructPtr<FStateTreeEditorNode>(StructProperty);
1121 Если (EditorNodePtr == nullptr)
1124   Завершает вызов без значения
1128 Если (UE::StateTree::Editor::GbDisplayItemIds)
1131   Вызывает StructBuilder.AddProperty(IDProperty.ToSharedRef())
1134 Объявляет — UStateTreeEditorData* EditorDataPtr = EditorData.Get();
1135 Объявляет — auto AddObjectInstance = [this, &StructBuilder, EditorNodePtr, EditorDataPtr](TSharedPtr<IPropertyHandle> ValueProperty) { if (ValueProperty.IsValid()) { uint32 NumChildren = 0; ValueProperty->GetNumChildren(NumChildren); // Find visible child properties and sort them so in order: Context, Input, Param, Output. struct FSortedChild { TSharedPtr<IPropertyHandle> PropertyHandle; EStateTreePropertyUsage Usage = EStateTreePropertyUsage::Invalid; }; TArray<FSortedChild> SortedChildren; for (uint32 Index = 0; Index < NumChildren; Index++) { if (TSharedPtr<IPropertyHandle> ChildHandle = ValueProperty->GetChildHandle(Index); ChildHandle.IsValid()) { FSortedChild Child; Child.PropertyHandle = ChildHandle; Child.Usage = UE::StateTree::GetUsageFromMetaData(Child.PropertyHandle->GetProperty()); // If the property is set to one of these usages, display it even if it is not edit on instance. // It is a common mistake to forget to set the "eye" on these properties it and wonder why it does not show up. const bool bShouldShowByUsage = Child.Usage == EStateTreePropertyUsage::Input || Child.Usage == EStateTreePropertyUsage::Output || Child.Usage == EStateTreePropertyUsage::Context; const bool bIsEditable = !Child.PropertyHandle->GetProperty()->HasAllPropertyFlags(CPF_DisableEditOnInstance); if (bShouldShowByUsage || bIsEditable) { SortedChildren.Add(Child); } } } SortedChildren.StableSort([](const FSortedChild& LHS, const FSortedChild& RHS) { return LHS.Usage < RHS.Usage; }); for (FSortedChild& Child : SortedChildren) { IDetailPropertyRow& ChildRow = StructBuilder.AddProperty(Child.PropertyHandle.ToSharedRef()); UE::StateTreeEditor::Internal::ModifyRow(ChildRow, EditorNodePtr->ID, EditorDataPtr); } } };
1181 Объявляет — TSharedRef<FBindableNodeInstanceDetails> NodeDetails = MakeShareable(new FBindableNodeInstanceDetails(NodeProperty, EditorNodePtr->GetNodeID(), EditorDataPtr));
1182 Вызывает StructBuilder.AddCustomBuilder(NodeDetails)
1185 Объявляет — TSharedRef<FBindableNodeInstanceDetails> InstanceDetails = MakeShareable(new FBindableNodeInstanceDetails(InstanceProperty, EditorNodePtr->ID, EditorDataPtr));
1186 Вызывает StructBuilder.AddCustomBuilder(InstanceDetails)
1190 Объявляет — TSharedPtr<IPropertyHandle> InstanceObjectValueProperty = GetInstancedObjectValueHandle(InstanceObjectProperty);
1191 Вызывает AddObjectInstance(InstanceObjectValueProperty)
1194 Объявляет — TSharedRef<FBindableNodeInstanceDetails> ExecutionRuntimeDataDetails = MakeShareable(new FBindableNodeInstanceDetails(ExecutionRuntimeDataProperty, EditorNodePtr->ID, EditorDataPtr));
1195 Вызывает ExecutionRuntimeDataProperty->SetInstanceMetaData(UE::PropertyBinding::MetaDataNoBindingName, TEXT("true"))
1196 Вызывает StructBuilder.AddCustomBuilder(ExecutionRuntimeDataDetails)
1199 Объявляет — TSharedPtr<IPropertyHandle> ExecutionRuntimeDataObjectValueProperty = GetInstancedObjectValueHandle(ExecutionRuntimeDataObjectProperty);
1200 Вызывает ExecutionRuntimeDataObjectProperty->SetInstanceMetaData(UE::PropertyBinding::MetaDataNoBindingName, TEXT("true"))
1201 Вызывает AddObjectInstance(ExecutionRuntimeDataObjectValueProperty)
```

<a id="sym-747691"></a>

## FStateTreeEditorNodeDetails::CustomizeChildren::__anon3da7d2300402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1136 · function

```
FStateTreeEditorNodeDetails::CustomizeChildren::__anon3da7d2300402(TSharedPtr<IPropertyHandle> ValueProperty)
```

Лямбда AST · строки 1136–1178

```
1135 Захват лямбды — [this, &StructBuilder, EditorNodePtr, EditorDataPtr]
1137 Если (ValueProperty.IsValid())
1139   Объявляет — uint32 NumChildren = 0;
1140   Вызывает ValueProperty->GetNumChildren(NumChildren)
1143   Операция — struct FSortedChild { TSharedPtr<IPropertyHandle> PropertyHandle; EStateTreePropertyUsage Usage = EStateTreePropertyUsage::Invalid; }
1149   Объявляет — TArray<FSortedChild> SortedChildren;
1150   Цикл — for (uint32 Index = 0; Index < NumChildren; Index++)
1152     Если (TSharedPtr<IPropertyHandle> ChildHandle = ValueProperty->GetChildHandle(Index); ChildHandle.IsValid())
1154       Объявляет — FSortedChild Child;
1155       Записывает в Child.PropertyHandle значение ChildHandle
1156       Записывает в Child.Usage значение UE::StateTree::GetUsageFromMetaData(Child.PropertyHandle->GetProperty())
1160       Объявляет — const bool bShouldShowByUsage = Child.Usage == EStateTreePropertyUsage::Input || Child.Usage == EStateTreePropertyUsage::Output || Child.Usage == EStateTreePropertyUsage::Context;
1161       Объявляет — const bool bIsEditable = !Child.PropertyHandle->GetProperty()->HasAllPropertyFlags(CPF_DisableEditOnInstance);
1163       Если (bShouldShowByUsage || bIsEditable)
1165         Вызывает SortedChildren.Add(Child)
1170   Вызывает SortedChildren.StableSort([](const FSortedChild& LHS, const FSortedChild& RHS) { return LHS.Usage < RHS.Usage; })
1172   Перебор — for (FSortedChild& Child : SortedChildren)
1174     Объявляет — IDetailPropertyRow& ChildRow = StructBuilder.AddProperty(Child.PropertyHandle.ToSharedRef());
1175     Вызывает UE::StateTreeEditor::Internal::ModifyRow(ChildRow, EditorNodePtr->ID, EditorDataPtr)
```

<a id="sym-747692"></a>

## FStateTreeEditorNodeDetails::CustomizeChildren::__anon3da7d2300402::__anon3da7d2300502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1170 · function

```
FStateTreeEditorNodeDetails::CustomizeChildren::__anon3da7d2300402::__anon3da7d2300502(const FSortedChild& LHS, const FSortedChild& RHS)
```

Лямбда AST · строки 1170–1170

```
1170 Захват лямбды — []
1170 Возвращает LHS.Usage < RHS.Usage
```

<a id="sym-747693"></a>

## FStateTreeEditorNodeDetails::GetInstancedObjectValueHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1204 · function

```
TSharedPtr<IPropertyHandle> FStateTreeEditorNodeDetails::GetInstancedObjectValueHandle(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 1204–1220

```
1206 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle;
1208 Объявляет — uint32 NumChildren;
1209 Вызывает PropertyHandle->GetNumChildren(NumChildren)
1211 Если (NumChildren > 0)
1215   Вызывает ensure(NumChildren == 1)
1216   Записывает в ChildHandle значение PropertyHandle->GetChildHandle(0)
1219 Возвращает ChildHandle
```

<a id="sym-747694"></a>

## FStateTreeEditorNodeDetails::OnIdentifierChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1222 · function

```
void FStateTreeEditorNodeDetails::OnIdentifierChanged(const UStateTree & InStateTree)
```

AST · строки 1222–1228

```
1224 Если (PropUtils && StateTree == &InStateTree)
1226   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-747695"></a>

## FStateTreeEditorNodeDetails::OnBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1230 · function

```
void FStateTreeEditorNodeDetails::OnBindingChanged(const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath)
```

AST · строки 1230–1269

```
1232 Вызывает check(StructProperty)
1234 Объявляет — UStateTreeEditorData* EditorDataPtr = EditorData.Get();
1235 Если (!EditorDataPtr)
1237   Завершает вызов без значения
1240 Объявляет — TArray<UObject*> OuterObjects;
1241 Вызывает StructProperty->GetOuterObjects(OuterObjects)
1243 Объявляет — TArray<void*> RawNodeData;
1244 Вызывает StructProperty->AccessRawData(RawNodeData)
1246 Если (OuterObjects.Num() != RawNodeData.Num())
1248   Завершает вызов без значения
1251 Объявляет — const FStateTreeBindingLookup BindingLookup(EditorDataPtr);
1253 Цикл — for (int32 i = 0; i < OuterObjects.Num(); i++)
1255   Объявляет — FStateTreeEditorNode* EditorNode = static_cast<FStateTreeEditorNode*>(RawNodeData[i]);
1256   Объявляет — UObject* OuterObject = OuterObjects[i];
1257   Если (EditorNode && OuterObject && EditorNode->ID == TargetPath.GetStructID())
1259     Объявляет — FStateTreeNodeBase* Node = EditorNode->GetNode().GetPtr<FStateTreeNodeBase>();
1260     Объявляет — FStateTreeDataView InstanceView = EditorNode->GetInstance();
1262     Если (Node && InstanceView.IsValid())
1264       Вызывает OuterObject->Modify()
1265       Вызывает Node->OnBindingChanged(EditorNode->ID, InstanceView, SourcePath, TargetPath, BindingLookup)
```

<a id="sym-747696"></a>

## FStateTreeEditorNodeDetails::FindOuterObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1271 · function

```
void FStateTreeEditorNodeDetails::FindOuterObjects()
```

AST · строки 1271–1301

```
1273 Вызывает check(StructProperty)
1275 Вызывает EditorData.Reset()
1276 Вызывает StateTree.Reset()
1277 Вызывает StateTreeViewModel.Reset()
1279 Объявляет — TArray<UObject*> OuterObjects;
1280 Вызывает StructProperty->GetOuterObjects(OuterObjects)
1281 Перебор — for (UObject* Outer : OuterObjects)
1283   Объявляет — UStateTreeEditorData* OuterEditorData = Cast<UStateTreeEditorData>(Outer);
1284   Если (OuterEditorData == nullptr)
1286     Записывает в OuterEditorData значение Outer->GetTypedOuter<UStateTreeEditorData>()
1289   Объявляет — UStateTree* OuterStateTree = OuterEditorData ? OuterEditorData->GetTypedOuter<UStateTree>() : nullptr;
1290   Если (OuterEditorData && OuterStateTree)
1292     Записывает в StateTree значение OuterStateTree
1293     Записывает в EditorData значение OuterEditorData
1294     Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor ? GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>() : nullptr)
1296       Записывает в StateTreeViewModel значение StateTreeEditingSubsystem->FindOrAddViewModel(OuterStateTree)
1298     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-747697"></a>

## FStateTreeEditorNodeDetails::GetIndentSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1303 · function

```
FOptionalSize FStateTreeEditorNodeDetails::GetIndentSize() const
```

AST · строки 1303–1306

```
1305 Возвращает FOptionalSize(static_cast<float>(GetIndent()) * 30.0f)
```

<a id="sym-747698"></a>

## FStateTreeEditorNodeDetails::HandleIndentPlus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1308 · function

```
FReply FStateTreeEditorNodeDetails::HandleIndentPlus()
```

AST · строки 1308–1312

```
1310 Вызывает SetIndent(GetIndent() + 1)
1311 Возвращает FReply::Handled()
```

<a id="sym-747699"></a>

## FStateTreeEditorNodeDetails::HandleIndentMinus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1314 · function

```
FReply FStateTreeEditorNodeDetails::HandleIndentMinus()
```

AST · строки 1314–1318

```
1316 Вызывает SetIndent(GetIndent() - 1)
1317 Возвращает FReply::Handled()
```

<a id="sym-747700"></a>

## FStateTreeEditorNodeDetails::GetIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1320 · function

```
int32 FStateTreeEditorNodeDetails::GetIndent() const
```

AST · строки 1320–1328

```
1322 Вызывает check(IndentProperty)
1324 Объявляет — uint8 Indent = 0;
1325 Вызывает IndentProperty->GetValue(Indent)
1327 Возвращает Indent
```

<a id="sym-747701"></a>

## FStateTreeEditorNodeDetails::SetIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1330 · function

```
void FStateTreeEditorNodeDetails::SetIndent(const int32 Indent) const
```

AST · строки 1330–1335

```
1332 Вызывает check(IndentProperty)
1334 Вызывает IndentProperty->SetValue((uint8)FMath::Clamp(Indent, 0, UE::StateTree::MaxExpressionIndent - 1))
```

<a id="sym-747702"></a>

## FStateTreeEditorNodeDetails::IsIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1337 · function

```
bool FStateTreeEditorNodeDetails::IsIndent(const int32 Indent) const
```

AST · строки 1337–1340

```
1339 Возвращает Indent == GetIndent()
```

<a id="sym-747703"></a>

## FStateTreeEditorNodeDetails::IsFirstItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1342 · function

```
bool FStateTreeEditorNodeDetails::IsFirstItem() const
```

AST · строки 1342–1346

```
1344 Вызывает check(StructProperty)
1345 Возвращает StructProperty->GetIndexInArray() == 0
```

<a id="sym-747704"></a>

## FStateTreeEditorNodeDetails::GetCurrIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1348 · function

```
int32 FStateTreeEditorNodeDetails::GetCurrIndent() const
```

AST · строки 1348–1352

```
1351 Возвращает IsFirstItem() ? 0 : (GetIndent() + 1)
```

<a id="sym-747705"></a>

## FStateTreeEditorNodeDetails::GetNextIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1354 · function

```
int32 FStateTreeEditorNodeDetails::GetNextIndent() const
```

AST · строки 1354–1397

```
1357 Вызывает check(StructProperty)
1358 Объявляет — TSharedPtr<IPropertyHandle> ParentProp = StructProperty->GetParentHandle();
1359 Если (!ParentProp.IsValid())
1361   Возвращает 0
1363 Объявляет — TSharedPtr<IPropertyHandleArray> ParentArray = ParentProp->AsArray();
1364 Если (!ParentArray.IsValid())
1366   Возвращает 0
1369 Объявляет — uint32 NumElements = 0;
1370 Если (ParentArray->GetNumElements(NumElements) != FPropertyAccess::Success)
1372   Возвращает 0
1375 Объявляет — const int32 NextIndex = StructProperty->GetIndexInArray() + 1;
1376 Если (NextIndex >= (int32)NumElements)
1378   Возвращает 0
1381 Объявляет — TSharedPtr<IPropertyHandle> NextStructProperty = ParentArray->GetElement(NextIndex);
1382 Если (!NextStructProperty.IsValid())
1384   Возвращает 0
1387 Объявляет — TSharedPtr<IPropertyHandle> NextIndentProperty = NextStructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExpressionIndent));
1388 Если (!NextIndentProperty.IsValid())
1390   Возвращает 0
1393 Объявляет — uint8 Indent = 0;
1394 Вызывает NextIndentProperty->GetValue(Indent)
1396 Возвращает Indent + 1
```

<a id="sym-747706"></a>

## FStateTreeEditorNodeDetails::GetOpenParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1399 · function

```
FText FStateTreeEditorNodeDetails::GetOpenParens() const
```

AST · строки 1399–1417

```
1401 Вызывает check(IndentProperty)
1403 Объявляет — const int32 CurrIndent = GetCurrIndent();
1404 Объявляет — const int32 NextIndent = GetNextIndent();
1405 Объявляет — const int32 DeltaIndent = NextIndent - CurrIndent;
1406 Объявляет — const int32 OpenParens = FMath::Max(0, DeltaIndent);
1408 Операция — static_assert(UE::StateTree::MaxExpressionIndent == 4);
1409 Выбор ветви — switch (OpenParens)
1411   Ветка 1
1411     Возвращает FText::FromString(TEXT("("))
1412   Ветка 2
1412     Возвращает FText::FromString(TEXT("(("))
1413   Ветка 3
1413     Возвращает FText::FromString(TEXT("((("))
1414   Ветка 4
1414     Возвращает FText::FromString(TEXT("(((("))
1416 Возвращает FText::GetEmpty()
```

<a id="sym-747707"></a>

## FStateTreeEditorNodeDetails::GetCloseParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1419 · function

```
FText FStateTreeEditorNodeDetails::GetCloseParens() const
```

AST · строки 1419–1437

```
1421 Вызывает check(IndentProperty)
1423 Объявляет — const int32 CurrIndent = GetCurrIndent();
1424 Объявляет — const int32 NextIndent = GetNextIndent();
1425 Объявляет — const int32 DeltaIndent = NextIndent - CurrIndent;
1426 Объявляет — const int32 CloseParens = FMath::Max(0, -DeltaIndent);
1428 Операция — static_assert(UE::StateTree::MaxExpressionIndent == 4);
1429 Выбор ветви — switch (CloseParens)
1431   Ветка 1
1431     Возвращает FText::FromString(TEXT(")"))
1432   Ветка 2
1432     Возвращает FText::FromString(TEXT("))"))
1433   Ветка 3
1433     Возвращает FText::FromString(TEXT(")))"))
1434   Ветка 4
1434     Возвращает FText::FromString(TEXT("))))"))
1436 Возвращает FText::GetEmpty()
```

<a id="sym-747708"></a>

## FStateTreeEditorNodeDetails::GetContentRowColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1439 · function

```
FSlateColor FStateTreeEditorNodeDetails::GetContentRowColor() const
```

AST · строки 1439–1444

```
1441 Возвращает UE::StateTreeEditor::DebuggerExtensions::IsEditorNodeEnabled(StructProperty) ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-747709"></a>

## FStateTreeEditorNodeDetails::GetOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1446 · function

```
FText FStateTreeEditorNodeDetails::GetOperandText() const
```

AST · строки 1446–1460

```
1448 Вызывает check(OperandProperty)
1450 Если (IsConditionVisible() == EVisibility::Visible)
1452   Возвращает GetConditionOperandText()
1454 Иначе
1454   Если (IsConsiderationVisible() == EVisibility::Visible)
1456     Возвращает GetConsiderationOperandText()
1459 Возвращает FText::GetEmpty()
```

<a id="sym-747710"></a>

## FStateTreeEditorNodeDetails::GetConditionOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1462 · function

```
FText FStateTreeEditorNodeDetails::GetConditionOperandText() const
```

AST · строки 1462–1487

```
1464 Вызывает check(OperandProperty)
1468 Если (IsFirstItem())
1470   Возвращает LOCTEXT("IfOperand", "IF")
1473 Объявляет — uint8 Value = 0;
1474 Вызывает OperandProperty->GetValue(Value)
1476 Выбор ветви — switch (EStateTreeExpressionOperand Operand = static_cast<EStateTreeExpressionOperand>(Value))
1478   Ветка EStateTreeExpressionOperand::And
1479     Возвращает LOCTEXT("AndOperand", "AND")
1480   Ветка EStateTreeExpressionOperand::Or
1481     Возвращает LOCTEXT("OrOperand", "OR")
1482   Ветка EStateTreeExpressionOperand::Multiply
1483   Ветка default
1484     Вызывает ensureMsgf(false, TEXT("Unhandled operand %s"), *UEnum::GetValueAsString(Operand))
1485     Возвращает FText::GetEmpty()
1486 Операция — ;
```

<a id="sym-747711"></a>

## FStateTreeEditorNodeDetails::GetConsiderationOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1489 · function

```
FText FStateTreeEditorNodeDetails::GetConsiderationOperandText() const
```

AST · строки 1489–1515

```
1491 Вызывает check(OperandProperty)
1495 Если (IsFirstItem())
1497   Возвращает LOCTEXT("IsOperand", "IS")
1500 Объявляет — uint8 Value = 0;
1501 Вызывает OperandProperty->GetValue(Value)
1503 Выбор ветви — switch (EStateTreeExpressionOperand Operand = static_cast<EStateTreeExpressionOperand>(Value))
1505   Ветка EStateTreeExpressionOperand::And
1506     Возвращает LOCTEXT("AndOperand", "AND")
1507   Ветка EStateTreeExpressionOperand::Or
1508     Возвращает LOCTEXT("OrOperand", "OR")
1509   Ветка EStateTreeExpressionOperand::Multiply
1510     Возвращает LOCTEXT("MultiplyOperand", "MULTIPLY")
1511   Ветка default
1512     Вызывает ensureMsgf(false, TEXT("Unhandled operand %s"), *UEnum::GetValueAsString(Operand))
1513     Возвращает FText::GetEmpty()
1514 Операция — ;
```

<a id="sym-747712"></a>

## FStateTreeEditorNodeDetails::GetOperandColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1517 · function

```
FSlateColor FStateTreeEditorNodeDetails::GetOperandColor() const
```

AST · строки 1517–1541

```
1519 Вызывает check(OperandProperty)
1521 Если (IsFirstItem())
1523   Возвращает FStyleColors::Transparent
1526 Объявляет — uint8 Value = 0;
1527 Вызывает OperandProperty->GetValue(Value)
1529 Выбор ветви — switch (EStateTreeExpressionOperand Operand = static_cast<EStateTreeExpressionOperand>(Value))
1531   Ветка EStateTreeExpressionOperand::And
1532     Возвращает FStyleColors::AccentPink
1533   Ветка EStateTreeExpressionOperand::Or
1534     Возвращает FStyleColors::AccentBlue
1535   Ветка EStateTreeExpressionOperand::Multiply
1536     Возвращает FStyleColors::AccentGreen
1537   Ветка default
1538     Вызывает ensureMsgf(false, TEXT("Unhandled operand %s"), *UEnum::GetValueAsString(Operand))
1539     Возвращает FStyleColors::Transparent
1540 Операция — ;
```

<a id="sym-747713"></a>

## FStateTreeEditorNodeDetails::OnGetOperandContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1543 · function

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::OnGetOperandContent() const
```

AST · строки 1543–1553

```
1545 Если (IsConditionVisible() == EVisibility::Visible)
1547   Возвращает GetConditionOperandContent()
1549 Иначе
1551   Возвращает GetConsiderationOperandContent()
```

<a id="sym-747714"></a>

## FStateTreeEditorNodeDetails::GetConditionOperandContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1555 · function

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::GetConditionOperandContent() const
```

AST · строки 1555–1571

```
1557 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1559 Объявляет — FUIAction AndAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::SetOperand, EStateTreeExpressionOperand::And), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStateTreeEditorNodeDetails::IsOperand, EStateTreeExpressionOperand::And));
1563 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AndOperand", "AND"), TAttribute<FText>(), FSlateIcon(), AndAction, FName(), EUserInterfaceActionType::Check)
1565 Объявляет — FUIAction OrAction(FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::SetOperand, EStateTreeExpressionOperand::Or), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStateTreeEditorNodeDetails::IsOperand, EStateTreeExpressionOperand::Or));
1568 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OrOperand", "OR"), TAttribute<FText>(), FSlateIcon(), OrAction, FName(), EUserInterfaceActionType::Check)
1570 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747715"></a>

## FStateTreeEditorNodeDetails::GetConsiderationOperandContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1573 · function

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::GetConsiderationOperandContent() const
```

AST · строки 1573–1595

```
1575 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1577 Объявляет — FUIAction AndAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::SetOperand, EStateTreeExpressionOperand::And), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStateTreeEditorNodeDetails::IsOperand, EStateTreeExpressionOperand::And));
1581 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AndOperand", "AND"), TAttribute<FText>(), FSlateIcon(), AndAction, FName(), EUserInterfaceActionType::Check)
1583 Объявляет — FUIAction OrAction(FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::SetOperand, EStateTreeExpressionOperand::Or), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStateTreeEditorNodeDetails::IsOperand, EStateTreeExpressionOperand::Or));
1586 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OrOperand", "OR"), TAttribute<FText>(), FSlateIcon(), OrAction, FName(), EUserInterfaceActionType::Check)
1588 Объявляет — FUIAction MultiplyAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::SetOperand, EStateTreeExpressionOperand::Multiply), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStateTreeEditorNodeDetails::IsOperand, EStateTreeExpressionOperand::Multiply));
1592 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MultiplyOperand", "MULTIPLY"), TAttribute<FText>(), FSlateIcon(), MultiplyAction, FName(), EUserInterfaceActionType::Check)
1594 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747716"></a>

## FStateTreeEditorNodeDetails::IsOperandEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1597 · function

```
bool FStateTreeEditorNodeDetails::IsOperandEnabled() const
```

AST · строки 1597–1600

```
1599 Возвращает !IsFirstItem()
```

<a id="sym-747717"></a>

## FStateTreeEditorNodeDetails::IsOperand

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1602 · function

```
bool FStateTreeEditorNodeDetails::IsOperand(const EStateTreeExpressionOperand Operand) const
```

AST · строки 1602–1611

```
1604 Вызывает check(OperandProperty)
1606 Объявляет — uint8 Value = 0;
1607 Вызывает OperandProperty->GetValue(Value)
1608 Объявляет — const EStateTreeExpressionOperand CurrOperand = static_cast<EStateTreeExpressionOperand>(Value);
1610 Возвращает CurrOperand == Operand
```

<a id="sym-747718"></a>

## FStateTreeEditorNodeDetails::SetOperand

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1613 · function

```
void FStateTreeEditorNodeDetails::SetOperand(const EStateTreeExpressionOperand Operand) const
```

AST · строки 1613–1618

```
1615 Вызывает check(OperandProperty)
1617 Вызывает OperandProperty->SetValue(static_cast<uint8>(Operand))
```

<a id="sym-747719"></a>

## FStateTreeEditorNodeDetails::IsConditionVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1620 · function

```
EVisibility FStateTreeEditorNodeDetails::IsConditionVisible() const
```

Возвращает результат UE::StateTreeEditor::EditorNodeUtils::IsConditionVisible с аргументами StructProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1620–1623

```
1622 Возвращает UE::StateTreeEditor::EditorNodeUtils::IsConditionVisible(StructProperty)
```

<a id="sym-747720"></a>

## FStateTreeEditorNodeDetails::IsConsiderationVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1625 · function

```
EVisibility FStateTreeEditorNodeDetails::IsConsiderationVisible() const
```

Возвращает результат UE::StateTreeEditor::EditorNodeUtils::IsConsiderationVisible с аргументами StructProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1625–1628

```
1627 Возвращает UE::StateTreeEditor::EditorNodeUtils::IsConsiderationVisible(StructProperty)
```

<a id="sym-747721"></a>

## FStateTreeEditorNodeDetails::IsOperandVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1630 · function

```
EVisibility FStateTreeEditorNodeDetails::IsOperandVisible() const
```

AST · строки 1630–1639

```
1633 Если (IsConditionVisible() == EVisibility::Visible || IsConsiderationVisible() == EVisibility::Visible)
1635   Возвращает EVisibility::Visible
1638 Возвращает EVisibility::Collapsed
```

<a id="sym-747722"></a>

## FStateTreeEditorNodeDetails::AreIndentButtonsVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1641 · function

```
EVisibility FStateTreeEditorNodeDetails::AreIndentButtonsVisible() const
```

AST · строки 1641–1655

```
1643 Если (IsFirstItem())
1645   Возвращает EVisibility::Collapsed
1649 Если (IsConditionVisible() == EVisibility::Visible || IsConsiderationVisible() == EVisibility::Visible)
1651   Возвращает EVisibility::Visible
1654 Возвращает EVisibility::Collapsed
```

<a id="sym-747723"></a>

## FStateTreeEditorNodeDetails::AreParensVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1657 · function

```
EVisibility FStateTreeEditorNodeDetails::AreParensVisible() const
```

AST · строки 1657–1666

```
1660 Если (EVisibility::Visible.Value & (IsConditionVisible().Value | IsConsiderationVisible().Value))
1662   Возвращает EVisibility::Visible
1665 Возвращает EVisibility::Collapsed
```

<a id="sym-747724"></a>

## FStateTreeEditorNodeDetails::AreFlagsVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1668 · function

```
EVisibility FStateTreeEditorNodeDetails::AreFlagsVisible() const
```

AST · строки 1668–1672

```
1670 Объявляет — bool bVisible = EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(), EStateTreeEditorUserSettingsNodeType::Flag);
1671 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-747725"></a>

## FStateTreeEditorNodeDetails::IsIconVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1674 · function

```
EVisibility FStateTreeEditorNodeDetails::IsIconVisible() const
```

Возвращает результат UE::StateTreeEditor::EditorNodeUtils::IsIconVisible с аргументами StructProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1674–1677

```
1676 Возвращает UE::StateTreeEditor::EditorNodeUtils::IsIconVisible(StructProperty)
```

<a id="sym-747726"></a>

## FStateTreeEditorNodeDetails::GetIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1679 · function

```
const FSlateBrush * FStateTreeEditorNodeDetails::GetIcon() const
```

AST · строки 1679–1682

```
1681 Возвращает UE::StateTreeEditor::EditorNodeUtils::GetIcon(StructProperty).GetIcon()
```

<a id="sym-747727"></a>

## FStateTreeEditorNodeDetails::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1684 · function

```
FSlateColor FStateTreeEditorNodeDetails::GetIconColor() const
```

Возвращает результат UE::StateTreeEditor::EditorNodeUtils::GetIconColor с аргументами StructProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1687

```
1686 Возвращает UE::StateTreeEditor::EditorNodeUtils::GetIconColor(StructProperty)
```

<a id="sym-747728"></a>

## FStateTreeEditorNodeDetails::OnDescriptionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1689 · function

```
FReply FStateTreeEditorNodeDetails::OnDescriptionClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 1689–1707

```
1691 Если (NameSwitcher && NameEdit)
1693   Если (NameSwitcher->GetActiveWidgetIndex() == 0)
1696     Вызывает NameSwitcher->SetActiveWidgetIndex(1)
1699     Объявляет — FReply Reply = FReply::Handled();
1700     Вызывает Reply.SetUserFocus(NameEdit.ToSharedRef())
1701     Вызывает NameEdit->EnterEditingMode()
1702     Возвращает Reply
1706 Возвращает FReply::Unhandled()
```

<a id="sym-747729"></a>

## FStateTreeEditorNodeDetails::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1709 · function

```
FText FStateTreeEditorNodeDetails::GetNodeDescription() const
```

AST · строки 1709–1732

```
1711 Вызывает check(StructProperty)
1712 Объявляет — const UStateTreeEditorData* EditorDataPtr = EditorData.Get();
1713 Если (!EditorDataPtr)
1715   Возвращает FText::GetEmpty()
1719 Объявляет — TArray<void*> RawNodeData;
1720 Вызывает StructProperty->AccessRawData(RawNodeData)
1721 Если (RawNodeData.Num() == 1)
1723   Объявляет — FText Description = LOCTEXT("EmptyNodeRich", "<s>None</>");
1724   Если (const FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(RawNodeData[0]))
1726     Возвращает EditorDataPtr->GetNodeDescription(*Node, EStateTreeNodeFormatting::RichText)
1728   Возвращает Description
1731 Возвращает LOCTEXT("MultipleSelectedRich", "<s>Multiple Selected</>")
```

<a id="sym-747730"></a>

## FStateTreeEditorNodeDetails::IsNodeDescriptionVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1734 · function

```
EVisibility FStateTreeEditorNodeDetails::IsNodeDescriptionVisible() const
```

AST · строки 1734–1754

```
1736 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
1737 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
1739   Записывает в ScriptStruct значение Node->GetNode().GetScriptStruct()
1742 Если (ScriptStruct != nullptr && ScriptStruct->IsChildOf(FStateTreeTaskBase::StaticStruct()))
1744   Объявляет — const UStateTreeEditorData* EditorDataPtr = EditorData.Get();
1745   Объявляет — const UStateTreeSchema* Schema = EditorDataPtr ? EditorDataPtr->Schema.Get() : nullptr;
1746   Если (Schema && Schema->AllowMultipleTasks() == false)
1749     Возвращает EVisibility::Collapsed
1753 Возвращает EVisibility::Visible
```

<a id="sym-747731"></a>

## FStateTreeEditorNodeDetails::GetNodeTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1756 · function

```
FText FStateTreeEditorNodeDetails::GetNodeTooltip() const
```

AST · строки 1756–1801

```
1758 Вызывает check(StructProperty)
1760 Объявляет — const UStateTreeEditorData* EditorDataPtr = EditorData.Get();
1761 Если (!EditorDataPtr)
1763   Возвращает FText::GetEmpty()
1766 Объявляет — TArray<void*> RawNodeData;
1767 Вызывает StructProperty->AccessRawData(RawNodeData)
1768 Если (RawNodeData.Num() == 1)
1770   Объявляет — FText NameText;
1771   Объявляет — FText PathText;
1772   Объявляет — FText DescText;
1774   Если (const FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(RawNodeData[0]))
1776     Объявляет — const UStruct* Struct = Node->GetInstance().GetStruct();
1777     Если (Struct == nullptr || !Struct->IsChildOf<UStateTreeNodeBlueprintBase>())
1779       Записывает в Struct значение Node->GetNode().GetScriptStruct()
1782     Если (Struct)
1784       Объявляет — static const FName NAME_Tooltip(TEXT("Tooltip"));
1785       Объявляет — const FText StructToolTipText = Struct->HasMetaData(NAME_Tooltip) ? Struct->GetToolTipText() : FText::GetEmpty();
1787       Объявляет — FTextBuilder TooltipBuilder;
1788       Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("NodeTooltip", "{0} ({1})"), Struct->GetDisplayNameText(), FText::FromString(Struct->GetPathName()))
1790       Если (!StructToolTipText.IsEmpty())
1792         Вызывает TooltipBuilder.AppendLine()
1793         Вызывает TooltipBuilder.AppendLine(StructToolTipText)
1795       Возвращает TooltipBuilder.ToText()
1800 Возвращает FText::GetEmpty()
```

<a id="sym-747732"></a>

## FStateTreeEditorNodeDetails::GetName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1803 · function

```
FText FStateTreeEditorNodeDetails::GetName() const
```

AST · строки 1803–1837

```
1805 Вызывает check(StructProperty)
1807 Если (!EditorData.IsValid())
1809   Возвращает FText::GetEmpty()
1813 Объявляет — TArray<void*> RawNodeData;
1814 Вызывает StructProperty->AccessRawData(RawNodeData)
1815 Если (RawNodeData.Num() == 1)
1817   Если (const FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(RawNodeData[0]))
1819     Если (const FStateTreeNodeBase* BaseNode = Node->GetNode().GetPtr<FStateTreeNodeBase>())
1821       Если (!BaseNode->Name.IsNone())
1823         Возвращает FText::FromName(BaseNode->Name)
1825       Объявляет — const FText Desc = EditorData->GetNodeDescription(*Node, EStateTreeNodeFormatting::Text);
1826       Если (!Desc.IsEmpty())
1828         Возвращает Desc
1833   Возвращает FText::GetEmpty()
1836 Возвращает LOCTEXT("MultipleSelected", "Multiple Selected")
```

<a id="sym-747733"></a>

## FStateTreeEditorNodeDetails::HandleVerifyNameChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1839 · function

```
bool FStateTreeEditorNodeDetails::HandleVerifyNameChanged(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 1839–1848

```
1841 Объявляет — const FString NewName = FText::TrimPrecedingAndTrailing(InText).ToString();
1842 Если (NewName.Len() >= NAME_SIZE)
1844   Записывает в OutErrorMessage значение LOCTEXT("VerifyNodeLabelFailed_MaxLength", "Max length exceeded")
1845   Возвращает false
1847 Возвращает NewName.Len() > 0
```

<a id="sym-747734"></a>

## FStateTreeEditorNodeDetails::HandleNameCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1850 · function

```
void FStateTreeEditorNodeDetails::HandleNameCommitted(const FText & NewText,ETextCommit::Type InTextCommit) const
```

AST · строки 1850–1896

```
1852 Вызывает check(StructProperty)
1854 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
1857   Объявляет — const FString NewName = FText::TrimPrecedingAndTrailing(NewText).ToString();
1858   Если (NewName.Len() > 0 && NewName.Len() < NAME_SIZE)
1860     Если (GEditor)
1862       Вызывает GEditor->BeginTransaction(LOCTEXT("SetName", "Set Name"))
1864     Вызывает StructProperty->NotifyPreChange()
1866     Объявляет — TArray<void*> RawNodeData;
1867     Вызывает StructProperty->AccessRawData(RawNodeData)
1869     Перебор — for (void* Data : RawNodeData)
1872       Если (FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(Data))
1874         Вызывает Node->SetNodeName(FName(NewName))
1878     Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
1880     Если (const UStateTree* StateTreePtr = StateTree.Get())
1882       Вызывает UE::StateTree::Delegates::OnIdentifierChanged.Broadcast(*StateTreePtr)
1885     Если (GEditor)
1887       Вызывает GEditor->EndTransaction()
1890     Вызывает StructProperty->NotifyFinishedChangingProperties()
1895 Вызывает NameSwitcher->SetActiveWidgetIndex(0)
```

<a id="sym-747735"></a>

## FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1898 · function

```
FReply FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked()
```

AST · строки 1898–1915

```
1900 Вызывает UE::StateTreeEditor::EditorNodeUtils::ModifyNodeInTransaction(LOCTEXT("OnCompletionTaskToggled", "Toggled Completion Task"), StructProperty, [](const TSharedPtr<IPropertyHandle>& StructProperty) { if (FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetMutableCommonNode(StructProperty)) { if (UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled(*Node)) { const bool bCurrentValue = UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(*Node); UE::StateTreeEditor::EditorNodeUtils::SetTaskConsideredForCompletion(*Node, !bCurrentValue); } } })
1914 Возвращает FReply::Handled()
```

<a id="sym-747736"></a>

## FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked::__anon3da7d2300602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1903 · function

```
FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked::__anon3da7d2300602(const TSharedPtr<IPropertyHandle>& StructProperty)
```

Лямбда AST · строки 1903–1912

```
1902 Захват лямбды — []
1904 Если (FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetMutableCommonNode(StructProperty))
1906   Если (UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled(*Node))
1908     Объявляет — const bool bCurrentValue = UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(*Node);
1909     Вызывает UE::StateTreeEditor::EditorNodeUtils::SetTaskConsideredForCompletion(*Node, !bCurrentValue)
```

<a id="sym-747737"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1917 · function

```
FText FStateTreeEditorNodeDetails::GetToggleCompletionTaskTooltip() const
```

AST · строки 1917–1935

```
1919 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
1921   Если (UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(*Node))
1923     Возвращает LOCTEXT("ToggleTaskCompletionEnabled", "Toggle Completion.\n" "The task is considered for state completion.\n" "When the task completes, it will stop ticking, and the state can be considered for transition.")
1927   Иначе
1929     Возвращает LOCTEXT("ToggleTaskCompletionDisabled", "Toggle Completion.\n" "The task doesn't affect the state completion.\n" "When the task completes, it will stop ticking.")
1934 Возвращает FText::GetEmpty()
```

<a id="sym-747738"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1937 · function

```
FSlateColor FStateTreeEditorNodeDetails::GetToggleCompletionTaskColor() const
```

AST · строки 1937–1947

```
1939 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
1941   Если (UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(*Node))
1943     Возвращает UE::StateTree::Colors::Cyan
1946 Возвращает FSlateColor(EStyleColor::Foreground)
```

<a id="sym-747739"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1949 · function

```
const FSlateBrush * FStateTreeEditorNodeDetails::GetToggleCompletionTaskIcon() const
```

AST · строки 1949–1963

```
1951 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
1953   Если (UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(*Node))
1955     Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TasksCompletion.Enabled")
1957   Иначе
1959     Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TasksCompletion.Disabled")
1962 Возвращает nullptr
```

<a id="sym-747740"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1965 · function

```
EVisibility FStateTreeEditorNodeDetails::GetToggleCompletionTaskVisibility() const
```

AST · строки 1965–1972

```
1967 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
1969   Возвращает UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled(*Node) ? EVisibility::Visible : EVisibility::Hidden
1971 Возвращает EVisibility::Collapsed
```

<a id="sym-747741"></a>

## FStateTreeEditorNodeDetails::GetNodePickerTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 1974 · function

```
FText FStateTreeEditorNodeDetails::GetNodePickerTooltip() const
```

AST · строки 1974–2027

```
1976 Вызывает check(StructProperty)
1978 Объявляет — const UStateTreeEditorData* EditorDataPtr = EditorData.Get();
1979 Если (!EditorDataPtr)
1981   Возвращает FText::GetEmpty()
1984 Объявляет — FTextBuilder TextBuilder;
1987 Объявляет — TArray<void*> RawNodeData;
1988 Вызывает StructProperty->AccessRawData(RawNodeData)
1989 Если (RawNodeData.Num() == 1)
1991   Объявляет — FText Description = LOCTEXT("EmptyNodeStyled", "<s>None</>");
1992   Если (const FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(RawNodeData[0]))
1994     Вызывает TextBuilder.AppendLine(EditorDataPtr->GetNodeDescription(*Node))
1998 Если (TextBuilder.GetNumLines() > 0)
2000   Вызывает TextBuilder.AppendLine(FText::GetEmpty())
2004 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
2006   Если (const UScriptStruct* ScriptStruct = Node->GetNode().GetScriptStruct())
2008     Если (ScriptStruct->IsChildOf(FStateTreeBlueprintEvaluatorWrapper::StaticStruct()) || ScriptStruct->IsChildOf(FStateTreeBlueprintTaskWrapper::StaticStruct()) || ScriptStruct->IsChildOf(FStateTreeBlueprintConditionWrapper::StaticStruct()) || ScriptStruct->IsChildOf(FStateTreeBlueprintConsiderationWrapper::StaticStruct()))
2013       Объявляет — FStateTreeDataView InstanceView = Node->GetInstance();
2014       Если (InstanceView.GetStruct())
2016         Вызывает TextBuilder.AppendLine(InstanceView.GetStruct()->GetDisplayNameText())
2019     Иначе
2021       Вызывает TextBuilder.AppendLine(ScriptStruct->GetDisplayNameText())
2026 Возвращает TextBuilder.ToText()
```

<a id="sym-747742"></a>

## UE::StateTree::Editor::Private::GetNodeStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2031 · function

```
const UScriptStruct * UE::StateTree::Editor::Private::GetNodeStruct(const TSharedPtr<IPropertyHandle> & NodeProperty)
```

AST · строки 2031–2041

```
2033 Объявляет — void* Address = nullptr;
2034 Объявляет — const FPropertyAccess::Result AccessResult = NodeProperty->GetValueData(Address);
2035 Если (AccessResult == FPropertyAccess::Success && Address)
2037   Объявляет — FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(Address);
2038   Возвращает InstancedStruct->GetScriptStruct()
2040 Возвращает nullptr
```

<a id="sym-747743"></a>

## UE::StateTree::Editor::Private::GetInstanceObjectClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2043 · function

```
const UClass * UE::StateTree::Editor::Private::GetInstanceObjectClass(const TSharedPtr<IPropertyHandle> & InstanceObjectProperty)
```

AST · строки 2043–2052

```
2045 Объявляет — const UObject* InstanceObject = nullptr;
2046 Объявляет — const FPropertyAccess::Result AccessResult = InstanceObjectProperty->GetValue(InstanceObject);
2047 Если (AccessResult == FPropertyAccess::Success && InstanceObject)
2049   Возвращает InstanceObject->GetClass()
2051 Возвращает nullptr
```

<a id="sym-747744"></a>

## FStateTreeEditorNodeDetails::OnBrowseToSource

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2055 · function

```
FReply FStateTreeEditorNodeDetails::OnBrowseToSource() const
```

AST · строки 2055–2064

```
2057 Объявляет — using namespace UE::StateTree::Editor::Private;
2058 Если (const UScriptStruct* Node = GetNodeStruct(NodeProperty))
2060   Вызывает FSourceCodeNavigation::NavigateToStruct(Node)
2063 Возвращает FReply::Handled()
```

<a id="sym-747745"></a>

## FStateTreeEditorNodeDetails::OnBrowseToNodeBlueprint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2066 · function

```
FReply FStateTreeEditorNodeDetails::OnBrowseToNodeBlueprint() const
```

AST · строки 2066–2076

```
2068 Объявляет — using namespace UE::StateTree::Editor::Private;
2069 Если (const UBlueprintGeneratedClass* BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetInstanceObjectClass(InstanceObjectProperty)))
2072   Вызывает GEditor->SyncBrowserToObject(BlueprintGeneratedClass->ClassGeneratedBy ? BlueprintGeneratedClass->ClassGeneratedBy.Get() : BlueprintGeneratedClass)
2075 Возвращает FReply::Handled()
```

<a id="sym-747746"></a>

## FStateTreeEditorNodeDetails::OnEditNodeBlueprint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2078 · function

```
FReply FStateTreeEditorNodeDetails::OnEditNodeBlueprint() const
```

AST · строки 2078–2089

```
2081 Объявляет — using namespace UE::StateTree::Editor::Private;
2082 Объявляет — const UBlueprintGeneratedClass* BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetInstanceObjectClass(InstanceObjectProperty));
2083 Если (BlueprintGeneratedClass && BlueprintGeneratedClass->ClassGeneratedBy)
2085   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BlueprintGeneratedClass->ClassGeneratedBy)
2088 Возвращает FReply::Handled()
```

<a id="sym-747747"></a>

## FStateTreeEditorNodeDetails::IsBrowseToSourceVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2091 · function

```
EVisibility FStateTreeEditorNodeDetails::IsBrowseToSourceVisible() const
```

AST · строки 2091–2105

```
2093 Объявляет — using namespace UE::StateTree::Editor::Private;
2094 Если (!Cast<const UBlueprintGeneratedClass>(GetInstanceObjectClass(InstanceObjectProperty)))
2096   Если (const UScriptStruct* Node = GetNodeStruct(NodeProperty))
2098     Если (FSourceCodeNavigation::CanNavigateToStruct(Node))
2100       Возвращает EVisibility::Visible
2104 Возвращает EVisibility::Collapsed
```

<a id="sym-747748"></a>

## FStateTreeEditorNodeDetails::IsBrowseToNodeBlueprintVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2107 · function

```
EVisibility FStateTreeEditorNodeDetails::IsBrowseToNodeBlueprintVisible() const
```

AST · строки 2107–2112

```
2109 Объявляет — using namespace UE::StateTree::Editor::Private;
2110 Объявляет — const UBlueprintGeneratedClass* BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetInstanceObjectClass(InstanceObjectProperty));
2111 Возвращает BlueprintGeneratedClass != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-747749"></a>

## FStateTreeEditorNodeDetails::IsEditNodeBlueprintVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2114 · function

```
EVisibility FStateTreeEditorNodeDetails::IsEditNodeBlueprintVisible() const
```

AST · строки 2114–2120

```
2117 Объявляет — using namespace UE::StateTree::Editor::Private;
2118 Объявляет — const UBlueprintGeneratedClass* BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(GetInstanceObjectClass(InstanceObjectProperty));
2119 Возвращает BlueprintGeneratedClass != nullptr && BlueprintGeneratedClass->ClassGeneratedBy ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-747750"></a>

## FStateTreeEditorNodeDetails::GeneratePickerMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2122 · function

```
void FStateTreeEditorNodeDetails::GeneratePickerMenu(class FMenuBuilder & InMenuBuilder)
```

AST · строки 2122–2163

```
2125 Объявляет — const UStruct* CommonStruct = nullptr;
2126 Если (const FStateTreeEditorNode* Node = UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(StructProperty))
2128   Если (const UScriptStruct* ScriptStruct = Node->GetNode().GetScriptStruct())
2130     Если (ScriptStruct->IsChildOf(FStateTreeBlueprintEvaluatorWrapper::StaticStruct()) || ScriptStruct->IsChildOf(FStateTreeBlueprintTaskWrapper::StaticStruct()) || ScriptStruct->IsChildOf(FStateTreeBlueprintConditionWrapper::StaticStruct()) || ScriptStruct->IsChildOf(FStateTreeBlueprintConsiderationWrapper::StaticStruct()))
2135       Если (Node->GetInstance().IsValid())
2137         Записывает в CommonStruct значение Node->GetInstance().GetStruct()
2140     Иначе
2142       Записывает в CommonStruct значение ScriptStruct
2147 Объявляет — TSharedRef<SStateTreeNodeTypePicker> Picker = SNew(SStateTreeNodeTypePicker) .Schema(EditorData->Schema) .BaseScriptStruct(BaseScriptStruct.Get()) .BaseClass(BaseClass.Get()) .CurrentStruct(CommonStruct) .OnNodeTypePicked(SStateTreeNodeTypePicker::FOnNodeStructPicked::CreateSP(this, &FStateTreeEditorNodeDetails::OnNodePicked));
2154 Вызывает InMenuBuilder.AddWidget(SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(300.f) .MaxDesiredHeight(300.f) .Padding(2) [ Picker ], FText::GetEmpty(), /*bNoIdent*/true)
```

<a id="sym-747751"></a>

## FStateTreeEditorNodeDetails::GenerateOptionsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2165 · function

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::GenerateOptionsMenu()
```

AST · строки 2165–2257

```
2167 Объявляет — FMenuBuilder MenuBuilder(/*ShouldCloseWindowAfterMenuSelection*/true, /*CommandList*/nullptr);
2169 Вызывает MenuBuilder.BeginSection(FName("Type"), LOCTEXT("Type", "Type"))
2172 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ReplaceWith", "Replace With"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &FStateTreeEditorNodeDetails::GeneratePickerMenu))
2177 Вызывает MenuBuilder.EndSection()
2179 Вызывает MenuBuilder.BeginSection(FName("Edit"), LOCTEXT("Edit", "Edit"))
2182 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyItem", "Copy"), LOCTEXT("CopyItemTooltip", "Copy this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnCopyNode), FCanExecuteAction() ))
2192 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAllItems", "Copy all"), LOCTEXT("CopyAllItemsTooltip", "Copy all items"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnCopyAllNodes), FCanExecuteAction() ))
2202 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteItem", "Paste"), LOCTEXT("PasteItemTooltip", "Paste into this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnPasteNodes), FCanExecuteAction() ))
2212 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateItem", "Duplicate"), LOCTEXT("DuplicateItemTooltip", "Duplicate this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnDuplicateNode), FCanExecuteAction() ))
2222 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteItem", "Delete"), LOCTEXT("DeleteItemTooltip", "Delete this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnDeleteNode), FCanExecuteAction() ))
2232 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAllItems", "Delete all"), LOCTEXT("DeleteAllItemsTooltip", "Delete all items"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnDeleteAllNodes), FCanExecuteAction() ))
2242 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameNode", "Rename"), LOCTEXT("RenameNodeTooltip", "Rename this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeEditorNodeDetails::OnRenameNode), FCanExecuteAction() ))
2251 Вызывает MenuBuilder.EndSection()
2254 Вызывает UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems(MenuBuilder, StructProperty, StateTreeViewModel)
2256 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747752"></a>

## FStateTreeEditorNodeDetails::OnDeleteNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2259 · function

```
void FStateTreeEditorNodeDetails::OnDeleteNode() const
```

AST · строки 2259–2275

```
2261 Объявляет — const int32 Index = StructProperty->GetArrayIndex();
2262 Если (ParentArrayProperty)
2264   Если (UStateTreeEditorData* EditorDataPtr = EditorData.Get())
2266     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteNode", "Delete Node"));
2268     Вызывает EditorDataPtr->Modify()
2270     Вызывает ParentArrayProperty->DeleteItem(Index)
2272     Вызывает EditorDataPtr->RemoveInvalidBindings()
```

<a id="sym-747753"></a>

## FStateTreeEditorNodeDetails::OnDeleteAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2277 · function

```
void FStateTreeEditorNodeDetails::OnDeleteAllNodes() const
```

AST · строки 2277–2295

```
2279 Если (const TSharedPtr<IPropertyHandle> ParentHandle = StructProperty->GetParentHandle())
2281   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ParentHandle->AsArray())
2283     Если (UStateTreeEditorData* EditorDataPtr = EditorData.Get())
2285       Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteAllNodes", "Delete All Nodes"));
2287       Вызывает EditorDataPtr->Modify()
2289       Вызывает ArrayHandle->EmptyArray()
2291       Вызывает EditorDataPtr->RemoveInvalidBindings()
```

<a id="sym-747754"></a>

## FStateTreeEditorNodeDetails::OnDuplicateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2297 · function

```
void FStateTreeEditorNodeDetails::OnDuplicateNode() const
```

AST · строки 2297–2364

```
2299 Объявляет — TArray<UObject*> OuterObjects;
2300 Вызывает StructProperty->GetOuterObjects(OuterObjects)
2301 Если (OuterObjects.IsEmpty())
2303   Завершает вызов без значения
2306 Если (OuterObjects.Num() != 1)
2309   Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
2310   Записывает в NotificationInfo.Text значение LOCTEXT("NotSupportedByMultipleObjects", "Operation is not supported for multi-selected objects")
2311   Записывает в NotificationInfo.ExpireDuration значение 5.0f
2312   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
2314   Завершает вызов без значения
2317 Если (ParentArrayProperty)
2319   Если (UStateTreeEditorData* EditorDataPtr = EditorData.Get())
2321     Объявляет — void* NodePtr = nullptr;
2322     Если (StructProperty->GetValueData(NodePtr) == FPropertyAccess::Success)
2324       Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
2325       Вызывает Clipboard.Append(EditorDataPtr, TConstArrayView<FStateTreeEditorNode>(static_cast<FStateTreeEditorNode*>(NodePtr), 1))
2327       Вызывает Clipboard.ProcessBuffer(nullptr, EditorDataPtr, OuterObjects[0])
2329       Если (!Clipboard.IsValid())
2331         Завершает вызов без значения
2334       Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateNode", "Duplicate Node"));
2337       Вызывает EditorDataPtr->Modify()
2339       Объявляет — const int32 Index = StructProperty->GetArrayIndex();
2340       Вызывает ParentArrayProperty->Insert(Index)
2342       Объявляет — TSharedPtr<IPropertyHandle> InsertedElementHandle = ParentArrayProperty->GetElement(Index);
2343       Объявляет — void* InsertedNodePtr = nullptr;
2344       Если (InsertedElementHandle->GetValueData(InsertedNodePtr) == FPropertyAccess::Success)
2346         Записывает в *static_cast<FStateTreeEditorNode*>(InsertedNodePtr) значение MoveTemp(Clipboard.GetEditorNodesInBuffer()[0])
2348         Перебор — for (FStateTreePropertyPathBinding& Binding : Clipboard.GetBindingsInBuffer())
2350           Вызывает EditorDataPtr->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
2355       Если (PropUtils)
2357         Вызывает PropUtils->ForceRefresh()
```

<a id="sym-747755"></a>

## FStateTreeEditorNodeDetails::OnRenameNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2366 · function

```
void FStateTreeEditorNodeDetails::OnRenameNode() const
```

AST · строки 2366–2380

```
2368 Если (NameSwitcher && NameEdit)
2370   Если (NameSwitcher->GetActiveWidgetIndex() == 0)
2373     Вызывает NameSwitcher->SetActiveWidgetIndex(1)
2375     Вызывает FSlateApplication::Get().SetKeyboardFocus(NameEdit)
2376     Вызывает FSlateApplication::Get().SetUserFocus(0, NameEdit)
2377     Вызывает NameEdit->EnterEditingMode()
```

<a id="sym-747756"></a>

## FStateTreeEditorNodeDetails::OnNodePicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2383 · function

```
void FStateTreeEditorNodeDetails::OnNodePicked(const UStruct * InStruct) const
```

AST · строки 2383–2402

```
2385 Вызывает GEditor->BeginTransaction(LOCTEXT("SelectNode", "Select Node"))
2387 Вызывает StructProperty->NotifyPreChange()
2389 Вызывает UE::StateTreeEditor::EditorNodeUtils::SetNodeType(StructProperty, InStruct)
2391 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
2392 Вызывает StructProperty->NotifyFinishedChangingProperties()
2394 Вызывает GEditor->EndTransaction()
2396 Вызывает FSlateApplication::Get().DismissAllMenus()
2398 Если (PropUtils)
2400   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-747757"></a>

## FStateTreeEditorNodeDetails::HandleAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.cpp, строка 2404 · function

```
void FStateTreeEditorNodeDetails::HandleAssetChanged()
```

Передаёт управление MakeFlagsWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2404–2407

```
2406 Вызывает MakeFlagsWidget()
```

<a id="sym-747758"></a>

## FStateTreeEditorNodeDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 41 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEditorNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747677)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747759"></a>

## FStateTreeEditorNodeDetails::~FStateTreeEditorNodeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 43 · prototype

```
FStateTreeEditorNodeDetails::~FStateTreeEditorNodeDetails()
```

[Разбор связанной реализации](symbols-0748.md#sym-747678)

<a id="sym-747760"></a>

## FStateTreeEditorNodeDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 46 · prototype

```
void FStateTreeEditorNodeDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747679)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747761"></a>

## FStateTreeEditorNodeDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 47 · prototype

```
void FStateTreeEditorNodeDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747690)

<a id="sym-747762"></a>

## FStateTreeEditorNodeDetails::MakeFlagsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 50 · prototype

```
void FStateTreeEditorNodeDetails::MakeFlagsWidget()
```

[Разбор связанной реализации](symbols-0748.md#sym-747681)

<a id="sym-747763"></a>

## FStateTreeEditorNodeDetails::ShouldResetToDefault

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 52 · prototype

```
bool FStateTreeEditorNodeDetails::ShouldResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747687)

<a id="sym-747764"></a>

## FStateTreeEditorNodeDetails::ResetToDefault

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 53 · prototype

```
void FStateTreeEditorNodeDetails::ResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747688)

<a id="sym-747765"></a>

## FStateTreeEditorNodeDetails::OnCopyNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 54 · prototype

```
void FStateTreeEditorNodeDetails::OnCopyNode()
```

[Разбор связанной реализации](symbols-0748.md#sym-747684)

<a id="sym-747766"></a>

## FStateTreeEditorNodeDetails::OnCopyAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 55 · prototype

```
void FStateTreeEditorNodeDetails::OnCopyAllNodes()
```

[Разбор связанной реализации](symbols-0748.md#sym-747685)

<a id="sym-747767"></a>

## FStateTreeEditorNodeDetails::OnPasteNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 56 · prototype

```
void FStateTreeEditorNodeDetails::OnPasteNodes()
```

[Разбор связанной реализации](symbols-0748.md#sym-747686)

<a id="sym-747768"></a>

## FStateTreeEditorNodeDetails::GetInstancedObjectValueHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 57 · prototype

```
TSharedPtr<IPropertyHandle> FStateTreeEditorNodeDetails::GetInstancedObjectValueHandle(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747693)

<a id="sym-747769"></a>

## FStateTreeEditorNodeDetails::GetIndentSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 59 · prototype

```
FOptionalSize FStateTreeEditorNodeDetails::GetIndentSize() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747697)

<a id="sym-747770"></a>

## FStateTreeEditorNodeDetails::HandleIndentPlus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 60 · prototype

```
FReply FStateTreeEditorNodeDetails::HandleIndentPlus()
```

[Разбор связанной реализации](symbols-0748.md#sym-747698)

<a id="sym-747771"></a>

## FStateTreeEditorNodeDetails::HandleIndentMinus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 61 · prototype

```
FReply FStateTreeEditorNodeDetails::HandleIndentMinus()
```

[Разбор связанной реализации](symbols-0748.md#sym-747699)

<a id="sym-747772"></a>

## FStateTreeEditorNodeDetails::GetIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 63 · prototype

```
int32 FStateTreeEditorNodeDetails::GetIndent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747700)

<a id="sym-747773"></a>

## FStateTreeEditorNodeDetails::SetIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 64 · prototype

```
void FStateTreeEditorNodeDetails::SetIndent(const int32 Indent) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747701)

<a id="sym-747774"></a>

## FStateTreeEditorNodeDetails::IsIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 65 · prototype

```
bool FStateTreeEditorNodeDetails::IsIndent(const int32 Indent) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747702)

<a id="sym-747775"></a>

## FStateTreeEditorNodeDetails::GetContentRowColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 67 · prototype

```
FSlateColor FStateTreeEditorNodeDetails::GetContentRowColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747708)

<a id="sym-747776"></a>

## FStateTreeEditorNodeDetails::GetOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 69 · prototype

```
FText FStateTreeEditorNodeDetails::GetOperandText() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747709)

<a id="sym-747777"></a>

## FStateTreeEditorNodeDetails::GetConditionOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 70 · prototype

```
FText FStateTreeEditorNodeDetails::GetConditionOperandText() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747710)

<a id="sym-747778"></a>

## FStateTreeEditorNodeDetails::GetConsiderationOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 71 · prototype

```
FText FStateTreeEditorNodeDetails::GetConsiderationOperandText() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747711)

<a id="sym-747779"></a>

## FStateTreeEditorNodeDetails::GetOperandColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 72 · prototype

```
FSlateColor FStateTreeEditorNodeDetails::GetOperandColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747712)

<a id="sym-747780"></a>

## FStateTreeEditorNodeDetails::OnGetOperandContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 73 · prototype

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::OnGetOperandContent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747713)

<a id="sym-747781"></a>

## FStateTreeEditorNodeDetails::GetConditionOperandContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 74 · prototype

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::GetConditionOperandContent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747714)

<a id="sym-747782"></a>

## FStateTreeEditorNodeDetails::GetConsiderationOperandContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 75 · prototype

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::GetConsiderationOperandContent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747715)

<a id="sym-747783"></a>

## FStateTreeEditorNodeDetails::IsOperandEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 76 · prototype

```
bool FStateTreeEditorNodeDetails::IsOperandEnabled() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747716)

<a id="sym-747784"></a>

## FStateTreeEditorNodeDetails::SetOperand

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 78 · prototype

```
void FStateTreeEditorNodeDetails::SetOperand(const EStateTreeExpressionOperand Operand) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747718)

<a id="sym-747785"></a>

## FStateTreeEditorNodeDetails::IsOperand

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 79 · prototype

```
bool FStateTreeEditorNodeDetails::IsOperand(const EStateTreeExpressionOperand Operand) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747717)

<a id="sym-747786"></a>

## FStateTreeEditorNodeDetails::IsFirstItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 81 · prototype

```
bool FStateTreeEditorNodeDetails::IsFirstItem() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747703)

<a id="sym-747787"></a>

## FStateTreeEditorNodeDetails::GetCurrIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 82 · prototype

```
int32 FStateTreeEditorNodeDetails::GetCurrIndent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747704)

<a id="sym-747788"></a>

## FStateTreeEditorNodeDetails::GetNextIndent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 83 · prototype

```
int32 FStateTreeEditorNodeDetails::GetNextIndent() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747705)

<a id="sym-747789"></a>

## FStateTreeEditorNodeDetails::GetOpenParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 85 · prototype

```
FText FStateTreeEditorNodeDetails::GetOpenParens() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747706)

<a id="sym-747790"></a>

## FStateTreeEditorNodeDetails::GetCloseParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 86 · prototype

```
FText FStateTreeEditorNodeDetails::GetCloseParens() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747707)

<a id="sym-747791"></a>

## FStateTreeEditorNodeDetails::IsConditionVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 88 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsConditionVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747719)

<a id="sym-747792"></a>

## FStateTreeEditorNodeDetails::IsConsiderationVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 89 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsConsiderationVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747720)

<a id="sym-747793"></a>

## FStateTreeEditorNodeDetails::IsOperandVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 90 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsOperandVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747721)

<a id="sym-747794"></a>

## FStateTreeEditorNodeDetails::AreIndentButtonsVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 91 · prototype

```
EVisibility FStateTreeEditorNodeDetails::AreIndentButtonsVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747722)

<a id="sym-747795"></a>

## FStateTreeEditorNodeDetails::AreParensVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 92 · prototype

```
EVisibility FStateTreeEditorNodeDetails::AreParensVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747723)

<a id="sym-747796"></a>

## FStateTreeEditorNodeDetails::AreFlagsVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 93 · prototype

```
EVisibility FStateTreeEditorNodeDetails::AreFlagsVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747724)

<a id="sym-747797"></a>

## FStateTreeEditorNodeDetails::IsIconVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 95 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsIconVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747725)

<a id="sym-747798"></a>

## FStateTreeEditorNodeDetails::GetIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 96 · prototype

```
const FSlateBrush * FStateTreeEditorNodeDetails::GetIcon() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747726)

<a id="sym-747799"></a>

## FStateTreeEditorNodeDetails::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 97 · prototype

```
FSlateColor FStateTreeEditorNodeDetails::GetIconColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747727)

<a id="sym-747800"></a>

## FStateTreeEditorNodeDetails::OnDescriptionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 99 · prototype

```
FReply FStateTreeEditorNodeDetails::OnDescriptionClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747728)

<a id="sym-747801"></a>

## FStateTreeEditorNodeDetails::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 100 · prototype

```
FText FStateTreeEditorNodeDetails::GetNodeDescription() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747729)

<a id="sym-747802"></a>

## FStateTreeEditorNodeDetails::IsNodeDescriptionVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 101 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsNodeDescriptionVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747730)

<a id="sym-747803"></a>

## FStateTreeEditorNodeDetails::GetNodeTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 103 · prototype

```
FText FStateTreeEditorNodeDetails::GetNodeTooltip() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747731)

<a id="sym-747804"></a>

## FStateTreeEditorNodeDetails::OnRowMouseDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 105 · prototype

```
FReply FStateTreeEditorNodeDetails::OnRowMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0748.md#sym-747682)

<a id="sym-747805"></a>

## FStateTreeEditorNodeDetails::OnRowMouseUp

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 106 · prototype

```
FReply FStateTreeEditorNodeDetails::OnRowMouseUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0748.md#sym-747683)

<a id="sym-747806"></a>

## FStateTreeEditorNodeDetails::GetName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 108 · prototype

```
FText FStateTreeEditorNodeDetails::GetName() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747732)

<a id="sym-747807"></a>

## FStateTreeEditorNodeDetails::HandleVerifyNameChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 109 · prototype

```
bool FStateTreeEditorNodeDetails::HandleVerifyNameChanged(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747733)

<a id="sym-747808"></a>

## FStateTreeEditorNodeDetails::HandleNameCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 110 · prototype

```
void FStateTreeEditorNodeDetails::HandleNameCommitted(const FText & NewLabel,ETextCommit::Type CommitType) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747734)

<a id="sym-747809"></a>

## FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 112 · prototype

```
FReply FStateTreeEditorNodeDetails::HandleToggleCompletionTaskClicked()
```

[Разбор связанной реализации](symbols-0748.md#sym-747735)

<a id="sym-747810"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 113 · prototype

```
FText FStateTreeEditorNodeDetails::GetToggleCompletionTaskTooltip() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747737)

<a id="sym-747811"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 114 · prototype

```
FSlateColor FStateTreeEditorNodeDetails::GetToggleCompletionTaskColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747738)

<a id="sym-747812"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 115 · prototype

```
const FSlateBrush * FStateTreeEditorNodeDetails::GetToggleCompletionTaskIcon() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747739)

<a id="sym-747813"></a>

## FStateTreeEditorNodeDetails::GetToggleCompletionTaskVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 116 · prototype

```
EVisibility FStateTreeEditorNodeDetails::GetToggleCompletionTaskVisibility() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747740)

<a id="sym-747814"></a>

## FStateTreeEditorNodeDetails::GetNodePickerTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 118 · prototype

```
FText FStateTreeEditorNodeDetails::GetNodePickerTooltip() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747741)

<a id="sym-747815"></a>

## FStateTreeEditorNodeDetails::OnNodePicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 119 · prototype

```
void FStateTreeEditorNodeDetails::OnNodePicked(const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747756)

<a id="sym-747816"></a>

## FStateTreeEditorNodeDetails::OnIdentifierChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 121 · prototype

```
void FStateTreeEditorNodeDetails::OnIdentifierChanged(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0748.md#sym-747694)

<a id="sym-747817"></a>

## FStateTreeEditorNodeDetails::OnBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 122 · prototype

```
void FStateTreeEditorNodeDetails::OnBindingChanged(const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath)
```

[Разбор связанной реализации](symbols-0748.md#sym-747695)

<a id="sym-747818"></a>

## FStateTreeEditorNodeDetails::FindOuterObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 123 · prototype

```
void FStateTreeEditorNodeDetails::FindOuterObjects()
```

[Разбор связанной реализации](symbols-0748.md#sym-747696)

<a id="sym-747819"></a>

## FStateTreeEditorNodeDetails::OnBrowseToSource

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 125 · prototype

```
FReply FStateTreeEditorNodeDetails::OnBrowseToSource() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747744)

<a id="sym-747820"></a>

## FStateTreeEditorNodeDetails::OnBrowseToNodeBlueprint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 126 · prototype

```
FReply FStateTreeEditorNodeDetails::OnBrowseToNodeBlueprint() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747745)

<a id="sym-747821"></a>

## FStateTreeEditorNodeDetails::OnEditNodeBlueprint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 127 · prototype

```
FReply FStateTreeEditorNodeDetails::OnEditNodeBlueprint() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747746)

<a id="sym-747822"></a>

## FStateTreeEditorNodeDetails::IsBrowseToSourceVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 128 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsBrowseToSourceVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747747)

<a id="sym-747823"></a>

## FStateTreeEditorNodeDetails::IsBrowseToNodeBlueprintVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 129 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsBrowseToNodeBlueprintVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747748)

<a id="sym-747824"></a>

## FStateTreeEditorNodeDetails::IsEditNodeBlueprintVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 130 · prototype

```
EVisibility FStateTreeEditorNodeDetails::IsEditNodeBlueprintVisible() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747749)

<a id="sym-747825"></a>

## FStateTreeEditorNodeDetails::GenerateOptionsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 132 · prototype

```
TSharedRef<SWidget> FStateTreeEditorNodeDetails::GenerateOptionsMenu()
```

[Разбор связанной реализации](symbols-0748.md#sym-747751)

<a id="sym-747826"></a>

## FStateTreeEditorNodeDetails::GeneratePickerMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 133 · prototype

```
void FStateTreeEditorNodeDetails::GeneratePickerMenu(class FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747750)

<a id="sym-747827"></a>

## FStateTreeEditorNodeDetails::OnDeleteNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 134 · prototype

```
void FStateTreeEditorNodeDetails::OnDeleteNode() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747752)

<a id="sym-747828"></a>

## FStateTreeEditorNodeDetails::OnDeleteAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 135 · prototype

```
void FStateTreeEditorNodeDetails::OnDeleteAllNodes() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747753)

<a id="sym-747829"></a>

## FStateTreeEditorNodeDetails::OnDuplicateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 136 · prototype

```
void FStateTreeEditorNodeDetails::OnDuplicateNode() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747754)

<a id="sym-747830"></a>

## FStateTreeEditorNodeDetails::OnRenameNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 137 · prototype

```
void FStateTreeEditorNodeDetails::OnRenameNode() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747755)

<a id="sym-747831"></a>

## FStateTreeEditorNodeDetails::HandleAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeDetails.h, строка 138 · prototype

```
void FStateTreeEditorNodeDetails::HandleAssetChanged()
```

[Разбор связанной реализации](symbols-0748.md#sym-747757)

<a id="sym-747832"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetConditionEvaluationMode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 32 · function

```
EStateTreeConditionEvaluationMode UE::StateTreeEditor::EditorNodeUtils::GetConditionEvaluationMode(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 32–43

```
34 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructProperty))
36   Если (const FStateTreeConditionBase* ConditionBase = Node->GetNode().GetPtr<FStateTreeConditionBase>())
38     Возвращает ConditionBase->EvaluationMode
42 Возвращает EStateTreeConditionEvaluationMode::Evaluated
```

<a id="sym-747833"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsTaskDisabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 45 · function

```
bool UE::StateTreeEditor::EditorNodeUtils::IsTaskDisabled(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 45–53

```
47 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructProperty))
49   Возвращает !IsTaskEnabled(*Node)
52 Возвращает false
```

<a id="sym-747834"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 55 · function

```
bool UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled(const FStateTreeEditorNode & EditorNode)
```

AST · строки 55–62

```
57 Если (const FStateTreeTaskBase* TaskBase = EditorNode.GetNode().GetPtr<FStateTreeTaskBase>())
59   Возвращает TaskBase->bTaskEnabled
61 Возвращает false
```

<a id="sym-747835"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 64 · function

```
bool UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(const FStateTreeEditorNode & EditorNode)
```

AST · строки 64–79

```
67 Если (const FStateTreeBlueprintTaskWrapper* TaskWrapper = EditorNode.GetNode().GetPtr<FStateTreeBlueprintTaskWrapper>())
69   Если (const UStateTreeTaskBlueprintBase* BPTaskBase = EditorNode.GetInstance().GetPtr<const UStateTreeTaskBlueprintBase>())
71     Возвращает BPTaskBase->bConsideredForCompletion
74 Иначе
74   Если (const FStateTreeTaskBase* TaskBase = EditorNode.GetNode().GetPtr<FStateTreeTaskBase>())
76     Возвращает TaskBase->bConsideredForCompletion
78 Возвращает false
```

<a id="sym-747836"></a>

## UE::StateTreeEditor::EditorNodeUtils::SetTaskConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 81 · function

```
void UE::StateTreeEditor::EditorNodeUtils::SetTaskConsideredForCompletion(FStateTreeEditorNode & EditorNode,bool bIsConsidered)
```

AST · строки 81–94

```
83 Если (const FStateTreeBlueprintTaskWrapper* TaskWrapper = EditorNode.GetNode().GetPtr<FStateTreeBlueprintTaskWrapper>())
85   Если (UStateTreeTaskBlueprintBase* BPTaskBase = EditorNode.GetInstance().GetMutablePtr<UStateTreeTaskBlueprintBase>())
87     Записывает в BPTaskBase->bConsideredForCompletion значение bIsConsidered
90 Иначе
90   Если (FStateTreeTaskBase* TaskBase = EditorNode.GetNode().GetPtr<FStateTreeTaskBase>())
92     Записывает в TaskBase->bConsideredForCompletion значение bIsConsidered
```

<a id="sym-747837"></a>

## UE::StateTreeEditor::EditorNodeUtils::CanEditTaskConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 96 · function

```
bool UE::StateTreeEditor::EditorNodeUtils::CanEditTaskConsideredForCompletion(const FStateTreeEditorNode & EditorNode)
```

AST · строки 96–110

```
98 Если (const FStateTreeBlueprintTaskWrapper* TaskWrapper = EditorNode.GetNode().GetPtr<FStateTreeBlueprintTaskWrapper>())
100   Если (const UStateTreeTaskBlueprintBase* BPTaskBase = EditorNode.GetInstance().GetPtr<UStateTreeTaskBlueprintBase>())
102     Возвращает BPTaskBase->bCanEditConsideredForCompletion
105 Иначе
105   Если (const FStateTreeTaskBase* TaskBase = EditorNode.GetNode().GetPtr<FStateTreeTaskBase>())
107     Возвращает TaskBase->bCanEditConsideredForCompletion
109 Возвращает false
```

<a id="sym-747838"></a>

## UE::StateTreeEditor::EditorNodeUtils::ModifyNodeInTransaction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 112 · function

```
void UE::StateTreeEditor::EditorNodeUtils::ModifyNodeInTransaction(const FText & Description,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (const TSharedPtr<IPropertyHandle> &)> Func)
```

AST · строки 112–124

```
114 Вызывает check(StructProperty)
116 Объявляет — FScopedTransaction ScopedTransaction(Description);
118 Вызывает StructProperty->NotifyPreChange()
120 Вызывает Func(StructProperty)
122 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
123 Вызывает StructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-747839"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsConditionVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 126 · function

```
EVisibility UE::StateTreeEditor::EditorNodeUtils::IsConditionVisible(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 126–135

```
128 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
129 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructProperty))
131   Записывает в ScriptStruct значение Node->GetNode().GetScriptStruct()
134 Возвращает ScriptStruct != nullptr && ScriptStruct->IsChildOf(FStateTreeConditionBase::StaticStruct()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-747840"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsConsiderationVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 137 · function

```
EVisibility UE::StateTreeEditor::EditorNodeUtils::IsConsiderationVisible(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 137–146

```
139 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
140 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructProperty))
142   Записывает в ScriptStruct значение Node->GetNode().GetScriptStruct()
145 Возвращает ScriptStruct != nullptr && ScriptStruct->IsChildOf(FStateTreeConsiderationBase::StaticStruct()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-747841"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetNodeIconName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 148 · function

```
FName UE::StateTreeEditor::EditorNodeUtils::GetNodeIconName(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 148–159

```
150 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructProperty))
152   Если (const FStateTreeNodeBase* BaseNode = Node->GetNode().GetPtr<const FStateTreeNodeBase>())
154     Возвращает BaseNode->GetIconName()
158 Возвращает FName()
```

<a id="sym-747842"></a>

## UE::StateTreeEditor::EditorNodeUtils::ParseIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 161 · function

```
FSlateIcon UE::StateTreeEditor::EditorNodeUtils::ParseIcon(const FName IconName)
```

AST · строки 161–191

```
163 Объявляет — FString IconPath = IconName.ToString();
164 Объявляет — constexpr int32 NumOfIconPathNames = 4;
166 Объявляет — FName IconPathNames[NumOfIconPathNames] = { NAME_None, // StyleSetName NAME_None, // StyleName NAME_None, // SmallStyleName NAME_None // StatusOverlayStyleName };
173 Объявляет — int32 NameIndex = 0;
174 Цикл с условием — while (!IconPath.IsEmpty() && NameIndex < NumOfIconPathNames)
176   Объявляет — FString Left;
177   Объявляет — FString Right;
179   Если (!IconPath.Split(TEXT("|"), &Left, &Right))
181     Записывает в Left значение IconPath
184   Записывает в IconPathNames[NameIndex] значение FName(*Left)
186   Операция — NameIndex++
187   Записывает в IconPath значение Right
190 Возвращает FSlateIcon(IconPathNames[0], IconPathNames[1], IconPathNames[2], IconPathNames[3])
```

<a id="sym-747843"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 193 · function

```
FSlateIcon UE::StateTreeEditor::EditorNodeUtils::GetIcon(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 193–201

```
195 Объявляет — const FName IconName = GetNodeIconName(StructProperty);
196 Если (!IconName.IsNone())
198   Возвращает ParseIcon(IconName)
200 Возвращает {}
```

<a id="sym-747844"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 203 · function

```
FSlateColor UE::StateTreeEditor::EditorNodeUtils::GetIconColor(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 203–214

```
205 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructProperty))
207   Если (const FStateTreeNodeBase* BaseNode = Node->GetNode().GetPtr<const FStateTreeNodeBase>())
209     Возвращает FLinearColor(BaseNode->GetIconColor())
213 Возвращает FSlateColor::UseForeground()
```

<a id="sym-747845"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsIconVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 216 · function

```
EVisibility UE::StateTreeEditor::EditorNodeUtils::IsIconVisible(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 216–220

```
218 Объявляет — const FName IconName = GetNodeIconName(StructProperty);
219 Возвращает IconName.IsNone() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-747846"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetCommonNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 222 · function

```
const FStateTreeEditorNode * UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 222–251

```
224 Если (!StructProperty || !StructProperty->IsValidHandle())
226   Возвращает nullptr
229 Объявляет — TArray<const void*> RawNodeData;
230 Вызывает StructProperty->AccessRawData(RawNodeData)
232 Объявляет — const FStateTreeEditorNode* CommonNode = nullptr;
234 Перебор — for (const void* Data : RawNodeData)
236   Если (const FStateTreeEditorNode* Node = static_cast<const FStateTreeEditorNode*>(Data))
238     Если (CommonNode == nullptr)
240       Записывает в CommonNode значение Node
242     Иначе
242       Если (CommonNode != Node)
244         Записывает в CommonNode значение nullptr
245         Выходит из ближайшего цикла или switch — break;
250 Возвращает CommonNode
```

<a id="sym-747847"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetMutableCommonNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 253 · function

```
FStateTreeEditorNode * UE::StateTreeEditor::EditorNodeUtils::GetMutableCommonNode(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 253–282

```
255 Если (!StructProperty || !StructProperty->IsValidHandle())
257   Возвращает nullptr
260 Объявляет — TArray<void*> RawNodeData;
261 Вызывает StructProperty->AccessRawData(RawNodeData)
263 Объявляет — FStateTreeEditorNode* CommonNode = nullptr;
265 Перебор — for (void* Data : RawNodeData)
267   Если (FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(Data))
269     Если (CommonNode == nullptr)
271       Записывает в CommonNode значение Node
273     Иначе
273       Если (CommonNode != Node)
275         Записывает в CommonNode значение nullptr
276         Выходит из ближайшего цикла или switch — break;
281 Возвращает CommonNode
```

<a id="sym-747848"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetNodeBaseScriptStructAndClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 284 · function

```
void UE::StateTreeEditor::EditorNodeUtils::GetNodeBaseScriptStructAndClass(const TSharedPtr<IPropertyHandle> & StructProperty,UScriptStruct * & OutBaseScriptStruct,UClass * & OutBaseClass)
```

AST · строки 284–296

```
286 Вызывает check(StructProperty)
288 Объявляет — static const FName BaseStructMetaName(TEXT("BaseStruct"));
289 Объявляет — static const FName BaseClassMetaName(TEXT("BaseClass"));
291 Объявляет — const FString BaseStructName = StructProperty->GetMetaData(BaseStructMetaName);
292 Записывает в OutBaseScriptStruct значение UClass::TryFindTypeSlow<UScriptStruct>(BaseStructName)
294 Объявляет — const FString BaseClassName = StructProperty->GetMetaData(BaseClassMetaName);
295 Записывает в OutBaseClass значение UClass::TryFindTypeSlow<UClass>(BaseClassName)
```

<a id="sym-747849"></a>

## UE::StateTreeEditor::EditorNodeUtils::FNodeStructView::operator bool

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 302 · function

```
UE::StateTreeEditor::EditorNodeUtils::FNodeStructView::operator bool() const
```

Границы Ctags · строки 302–305

```
304 Возвращает Struct != nullptr && Memory != nullptr
```

<a id="sym-747850"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetNodeData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 315 · function

```
FNodeRetainPropertyData UE::StateTreeEditor::EditorNodeUtils::GetNodeData(FStateTreeEditorNode & EditorNode)
```

AST · строки 315–336

```
317 Объявляет — FNodeRetainPropertyData Data;
318 Если (FStateTreeNodeBase* NodeBase = EditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
320   Записывает в Data.Node.Struct значение EditorNode.GetNode().GetScriptStruct()
321   Записывает в Data.Node.Memory значение NodeBase
323   Если (const UStruct* InstanceDataType = NodeBase->GetInstanceDataType())
325     Записывает в Data.InstanceData.Struct значение EditorNode.GetInstance().GetStruct()
326     Записывает в Data.InstanceData.Memory значение EditorNode.GetInstance().GetMutableMemory()
328   Если (const UStruct* ExecutionRuntimeInstanceDataType = NodeBase->GetExecutionRuntimeDataType())
330     Записывает в Data.ExecutionRuntimeData.Struct значение EditorNode.GetExecutionRuntimeData().GetStruct()
331     Записывает в Data.ExecutionRuntimeData.Memory значение EditorNode.GetExecutionRuntimeData().GetMutableMemory()
335 Возвращает Data
```

<a id="sym-747851"></a>

## UE::StateTreeEditor::EditorNodeUtils::CopyPropertyValues

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 338 · function

```
void UE::StateTreeEditor::EditorNodeUtils::CopyPropertyValues(const UStruct * OldStruct,const void * OldData,const UStruct * NewStruct,void * NewData)
```

AST · строки 338–386

```
340 Перебор — for (FProperty* OldProperty : TFieldRange<FProperty>(OldStruct, EFieldIteratorFlags::IncludeSuper))
342   Объявляет — const FProperty* NewProperty = NewStruct->FindPropertyByName(OldProperty->GetFName());
343   Если (!NewProperty)
346     Объявляет — const FBoolProperty* BoolProperty = ExactCastField<const FBoolProperty>(OldProperty);
347     Если (!BoolProperty)
349       Переходит к следующей итерации — continue;
352     Объявляет — FString String = OldProperty->GetName();
353     Если (String.IsEmpty())
355       Переходит к следующей итерации — continue;
358     Если (String[0] == TEXT('b'))
360       Вызывает String.RightChopInline(1, EAllowShrinking::No)
362     Иначе
364       Вызывает String.InsertAt(0, TEXT('b'))
367     Записывает в NewProperty значение NewStruct->FindPropertyByName(FName(String))
370   Объявляет — constexpr uint64 WantedFlags = CPF_Edit;
371   Объявляет — constexpr uint64 UnwantedFlags = CPF_DisableEditOnInstance | CPF_EditConst;
373   Если (NewProperty && OldProperty->HasAllPropertyFlags(WantedFlags) && NewProperty->HasAllPropertyFlags(WantedFlags) && !OldProperty->HasAnyPropertyFlags(UnwantedFlags) && !NewProperty->HasAnyPropertyFlags(UnwantedFlags) && NewProperty->SameType(OldProperty))
380     Вызывает OldProperty->CopyCompleteValue( NewProperty->ContainerPtrToValuePtr<void>(NewData), OldProperty->ContainerPtrToValuePtr<void>(OldData) )
```

<a id="sym-747852"></a>

## UE::StateTreeEditor::EditorNodeUtils::CopyPropertyValues

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 388 · function

```
void UE::StateTreeEditor::EditorNodeUtils::CopyPropertyValues(const FNodeStructView Old,const FNodeStructView New)
```

Передаёт управление CopyPropertyValues с аргументами Old.Struct, Old.Memory, New.Struct, New.Memory. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает CopyPropertyValues(Old.Struct, Old.Memory, New.Struct, New.Memory)
```

<a id="sym-747853"></a>

## UE::StateTreeEditor::EditorNodeUtils::RetainProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 394 · function

```
void UE::StateTreeEditor::EditorNodeUtils::RetainProperties(FStateTreeEditorNode & OldNode,FStateTreeEditorNode & NewNode)
```

AST · строки 394–450

```
396 Объявляет — const FNodeRetainPropertyData OldNodeData = GetNodeData(OldNode);
397 Объявляет — const FNodeRetainPropertyData NewNodeData = GetNodeData(NewNode);
400 Если (OldNodeData.Node)
402   Если (NewNodeData.Node)
404     Вызывает CopyPropertyValues(OldNodeData.Node, NewNodeData.Node)
406   Если (NewNodeData.InstanceData)
408     Вызывает CopyPropertyValues(OldNodeData.Node, NewNodeData.InstanceData)
410   Если (NewNodeData.ExecutionRuntimeData)
412     Вызывает CopyPropertyValues(OldNodeData.Node, NewNodeData.ExecutionRuntimeData)
417 Если (OldNodeData.InstanceData)
419   Если (NewNodeData.Node)
421     Вызывает CopyPropertyValues(OldNodeData.InstanceData, NewNodeData.Node)
423   Если (NewNodeData.InstanceData)
425     Вызывает CopyPropertyValues(OldNodeData.InstanceData, NewNodeData.InstanceData)
427   Если (NewNodeData.ExecutionRuntimeData)
429     Вызывает CopyPropertyValues(OldNodeData.InstanceData, NewNodeData.ExecutionRuntimeData)
435 Если (OldNodeData.ExecutionRuntimeData)
437   Если (NewNodeData.Node)
439     Вызывает CopyPropertyValues(OldNodeData.ExecutionRuntimeData, NewNodeData.Node)
441   Если (NewNodeData.InstanceData)
443     Вызывает CopyPropertyValues(OldNodeData.ExecutionRuntimeData, NewNodeData.InstanceData)
445   Если (NewNodeData.ExecutionRuntimeData)
447     Вызывает CopyPropertyValues(OldNodeData.ExecutionRuntimeData, NewNodeData.ExecutionRuntimeData)
```

<a id="sym-747854"></a>

## UE::StateTreeEditor::EditorNodeUtils::SetNodeTypeStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 452 · function

```
void UE::StateTreeEditor::EditorNodeUtils::SetNodeTypeStruct(const TSharedPtr<IPropertyHandle> & StructProperty,const UScriptStruct * InStruct)
```

AST · строки 452–489

```
454 Объявляет — TArray<UObject*> OuterObjects;
455 Объявляет — TArray<void*> RawNodeData;
456 Вызывает StructProperty->GetOuterObjects(OuterObjects)
457 Вызывает StructProperty->AccessRawData(RawNodeData)
459 Если (OuterObjects.Num() != RawNodeData.Num())
461   Завершает вызов без значения
464 Цикл — for (int32 Index = 0; Index < RawNodeData.Num(); Index++)
466   Если (UObject* Outer = OuterObjects[Index])
468     Если (FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(RawNodeData[Index]))
470       Объявляет — const bool bRetainProperties = InStruct && UStateTreeEditorSettings::Get().bRetainNodePropertyValues;
471       Объявляет — FStateTreeEditorNode OldNode = bRetainProperties ? *Node : FStateTreeEditorNode();
473       Если (InStruct)
475         Вызывает Node->InitializeAs(Outer, InStruct)
477         Если (bRetainProperties)
479           Вызывает RetainProperties(OldNode, *Node)
482       Иначе
484         Вызывает Node->Reset()
```

<a id="sym-747855"></a>

## UE::StateTreeEditor::EditorNodeUtils::SetNodeTypeClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 491 · function

```
void UE::StateTreeEditor::EditorNodeUtils::SetNodeTypeClass(const TSharedPtr<IPropertyHandle> & StructProperty,const UClass * InClass)
```

AST · строки 491–559

```
493 Объявляет — TArray<UObject*> OuterObjects;
494 Объявляет — TArray<void*> RawNodeData;
495 Вызывает StructProperty->GetOuterObjects(OuterObjects)
496 Вызывает StructProperty->AccessRawData(RawNodeData)
498 Если (OuterObjects.Num() != RawNodeData.Num())
500   Завершает вызов без значения
503 Цикл — for (int32 Index = 0; Index < RawNodeData.Num(); Index++)
505   Если (UObject* Outer = OuterObjects[Index])
507     Если (FStateTreeEditorNode* Node = static_cast<FStateTreeEditorNode*>(RawNodeData[Index]))
509       Объявляет — bool bRetainProperties = InClass && UStateTreeEditorSettings::Get().bRetainNodePropertyValues;
510       Объявляет — FStateTreeEditorNode OldNode = bRetainProperties ? *Node : FStateTreeEditorNode();
512       Если (InClass)
514         Если (InClass->IsChildOf(UStateTreeTaskBlueprintBase::StaticClass()))
516           Объявляет — FStateTreeBlueprintTaskWrapper TaskWrapper;
517           Записывает в TaskWrapper.TaskClass значение const_cast<UClass*>(InClass)
518           Вызывает Node->InitializeAs<FStateTreeBlueprintTaskWrapper>(Outer, MoveTemp(TaskWrapper))
520         Иначе
520           Если (InClass->IsChildOf(UStateTreeEvaluatorBlueprintBase::StaticClass()))
522             Объявляет — FStateTreeBlueprintEvaluatorWrapper EvaluatorWrapper;
523             Записывает в EvaluatorWrapper.EvaluatorClass значение const_cast<UClass*>(InClass)
524             Вызывает Node->InitializeAs<FStateTreeBlueprintEvaluatorWrapper>(Outer, MoveTemp(EvaluatorWrapper))
526           Иначе
526             Если (InClass->IsChildOf(UStateTreeConditionBlueprintBase::StaticClass()))
528               Объявляет — FStateTreeBlueprintConditionWrapper ConditionWrapper;
529               Записывает в ConditionWrapper.ConditionClass значение const_cast<UClass*>(InClass)
530               Вызывает Node->InitializeAs<FStateTreeBlueprintConditionWrapper>(Outer, MoveTemp(ConditionWrapper))
532             Иначе
532               Если (InClass->IsChildOf(UStateTreeConsiderationBlueprintBase::StaticClass()))
534                 Объявляет — FStateTreeBlueprintConsiderationWrapper ConsiderationWrapper;
535                 Записывает в ConsiderationWrapper.ConsiderationClass значение const_cast<UClass*>(InClass)
536                 Вызывает Node->InitializeAs<FStateTreeBlueprintConsiderationWrapper>(Outer, MoveTemp(ConsiderationWrapper))
538               Иначе
541                 Записывает в bRetainProperties значение false
542                 Вызывает Node->Reset()
545       Иначе
547         Записывает в bRetainProperties значение false
548         Вызывает Node->Reset()
551       Если (bRetainProperties)
553         Вызывает RetainProperties(OldNode, *Node)
```

<a id="sym-747856"></a>

## UE::StateTreeEditor::EditorNodeUtils::SetNodeType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 561 · function

```
void UE::StateTreeEditor::EditorNodeUtils::SetNodeType(const TSharedPtr<IPropertyHandle> & StructProperty,const UStruct * NewType)
```

AST · строки 561–576

```
563 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(NewType))
565   Вызывает SetNodeTypeStruct(StructProperty, ScriptStruct)
567 Иначе
567   Если (const UClass* Class = Cast<UClass>(NewType))
569     Вызывает SetNodeTypeClass(StructProperty, Class)
571   Иначе
574     Вызывает SetNodeTypeStruct(StructProperty, nullptr)
```

<a id="sym-747857"></a>

## UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 578 · function

```
void UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects(UObject & OuterObject,FStructView Struct)
```

AST · строки 578–610

```
581 Если (!Struct.IsValid())
583   Завершает вызов без значения
586 Цикл — for (TPropertyValueIterator<FProperty> It(Struct.GetScriptStruct(), Struct.GetMemory()); It; ++It)
588   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(It->Key))
591     Если (ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference | CPF_PersistentInstance))
593       Если (UObject* Object = ObjectProperty->GetObjectPropertyValue(It->Value))
595         Объявляет — UObject* DuplicatedObject = DuplicateObject(Object, &OuterObject);
596         Вызывает ObjectProperty->SetObjectPropertyValue(const_cast<void*>(It->Value), DuplicatedObject)
600   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(It->Key))
603     Если (StructProperty->Struct == TBaseStructure<FInstancedStruct>::Get())
605       Объявляет — FInstancedStruct& InstancedStruct = *static_cast<FInstancedStruct*>(const_cast<void*>(It->Value));
606       Вызывает InstantiateStructSubobjects(OuterObject, InstancedStruct)
```

<a id="sym-747858"></a>

## UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 612 · function

```
void UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(FStateTreeEditorNode & EditorNode,UObject & InstanceOuter)
```

AST · строки 612–655

```
614 Объявляет — const FStateTreeNodeBase* Node = EditorNode.GetNode().GetPtr<FStateTreeNodeBase>();
615 Если (!Node)
617   Завершает вызов без значения
620 Объявляет — const UStruct* CurrentType = EditorNode.GetInstance().GetStruct();
621 Объявляет — const UStruct* ExecutionRuntimeCurrentType = EditorNode.GetExecutionRuntimeData().GetStruct();
622 Объявляет — const UStruct* DesiredType = Node->GetInstanceDataType();
623 Объявляет — const UStruct* ExecutionRuntimeDesiredType = Node->GetExecutionRuntimeDataType();
626 Если (CurrentType == DesiredType && ExecutionRuntimeCurrentType == ExecutionRuntimeDesiredType)
628   Завершает вызов без значения
631 Объявляет — FStateTreeEditorNode OldEditorNode = EditorNode;
633 Вызывает EditorNode.ReallocInstanceData(&InstanceOuter)
635 Вызывает RetainProperties(OldEditorNode, EditorNode)
638 Вызывает UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects(InstanceOuter, EditorNode.Node)
639 Если (EditorNode.InstanceObject)
641   Записывает в EditorNode.InstanceObject значение DuplicateObject(EditorNode.InstanceObject, &InstanceOuter)
643 Иначе
645   Вызывает UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects(InstanceOuter, EditorNode.Instance)
647 Если (EditorNode.ExecutionRuntimeDataObject)
649   Записывает в EditorNode.ExecutionRuntimeDataObject значение DuplicateObject(EditorNode.ExecutionRuntimeDataObject, &InstanceOuter)
651 Иначе
653   Вызывает UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects(InstanceOuter, EditorNode.ExecutionRuntimeData)
```

<a id="sym-747859"></a>

## UE::StateTreeEditor::EditorNodeUtils::OnArrayNodePicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 657 · function

```
void UE::StateTreeEditor::EditorNodeUtils::OnArrayNodePicked(const UStruct * InStruct,TSharedPtr<SComboButton> PickerCombo,TSharedPtr<IPropertyHandle> ArrayPropertyHandle,TSharedRef<IPropertyUtilities> PropUtils)
```

AST · строки 657–686

```
659 Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ArrayPropertyHandle->AsArray())
661   Вызывает GEditor->BeginTransaction(LOCTEXT("AddNode", "Add Node"))
662   Вызывает ArrayPropertyHandle->NotifyPreChange()
665   Если (ArrayHandle->AddItem() == FPropertyAccess::Success)
667     Объявляет — uint32 NumItems = 0;
668     Если (ArrayHandle->GetNumElements(NumItems) == FPropertyAccess::Success && NumItems > 0)
671       Объявляет — TSharedRef<IPropertyHandle> NewNodeHandle = ArrayHandle->GetElement(NumItems - 1);
672       Вызывает UE::StateTreeEditor::EditorNodeUtils::SetNodeType(NewNodeHandle, InStruct)
673       Вызывает NewNodeHandle->SetExpanded(true)
678   Вызывает ArrayPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
679   Вызывает ArrayPropertyHandle->NotifyFinishedChangingProperties()
680   Вызывает GEditor->EndTransaction()
682   Вызывает PropUtils->ForceRefresh()
685 Вызывает PickerCombo->SetIsOpen(false)
```

<a id="sym-747860"></a>

## UE::StateTreeEditor::EditorNodeUtils::GenerateArrayNodePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 688 · function

```
TSharedRef<SWidget> UE::StateTreeEditor::EditorNodeUtils::GenerateArrayNodePicker(TSharedPtr<SComboButton> PickerCombo,TSharedPtr<IPropertyHandle> ArrayPropertyHandle,TSharedRef<IPropertyUtilities> PropUtils)
```

AST · строки 688–733

```
690 Вызывает check(ArrayPropertyHandle)
692 Объявляет — UStateTreeEditorData* EditorData = nullptr;
693 Объявляет — TArray<UObject*> Objects;
694 Вызывает ArrayPropertyHandle->GetOuterObjects(Objects)
695 Перебор — for (UObject* Object : Objects)
697   Если (UStateTreeEditorData* OwnerEditorData = Cast<UStateTreeEditorData>(Object))
699     Записывает в EditorData значение OwnerEditorData
700     Выходит из ближайшего цикла или switch — break;
702   Если (UStateTreeEditorData* OwnerEditorData = Object->GetTypedOuter<UStateTreeEditorData>())
704     Записывает в EditorData значение OwnerEditorData
705     Выходит из ближайшего цикла или switch — break;
708 Если (!EditorData)
710   Возвращает SNullWidget::NullWidget
713 Объявляет — UScriptStruct* BaseScriptStruct = nullptr;
714 Объявляет — UClass* BaseClass = nullptr;
715 Вызывает UE::StateTreeEditor::EditorNodeUtils::GetNodeBaseScriptStructAndClass(ArrayPropertyHandle, BaseScriptStruct, BaseClass)
717 Объявляет — TSharedRef<SStateTreeNodeTypePicker> Picker = SNew(SStateTreeNodeTypePicker) .Schema(EditorData->Schema) .BaseScriptStruct(BaseScriptStruct) .BaseClass(BaseClass) .OnNodeTypePicked(SStateTreeNodeTypePicker::FOnNodeStructPicked::CreateStatic(OnArrayNodePicked, PickerCombo, ArrayPropertyHandle, PropUtils));
723 Вызывает PickerCombo->SetMenuContentWidgetToFocus(Picker->GetWidgetToFocusOnOpen())
725 Возвращает SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(300.f) .MaxDesiredHeight(300.f) .Padding(2.f) [ Picker ]
```

<a id="sym-747861"></a>

## UE::StateTreeEditor::EditorNodeUtils::CreateAddNodePickerComboButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 735 · function

```
TSharedRef<SComboButton> UE::StateTreeEditor::EditorNodeUtils::CreateAddNodePickerComboButton(const FText & TooltipText,FLinearColor Color,TSharedPtr<IPropertyHandle> ArrayPropertyHandle,TSharedRef<IPropertyUtilities> PropUtils)
```

AST · строки 735–753

```
737 Объявляет — const TSharedRef<SComboButton> PickerCombo = SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HasDownArrow(false) .ToolTipText(TooltipText) .ContentPadding(FMargin(4.f, 2.f)) .IsEnabled(PropUtils, &IPropertyUtilities::IsPropertyEditingEnabled) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(Color) ];
750 Вызывает PickerCombo->SetOnGetMenuContent(FOnGetContent::CreateStatic(GenerateArrayNodePicker, PickerCombo.ToSharedPtr(), ArrayPropertyHandle, PropUtils))
752 Возвращает PickerCombo
```

<a id="sym-747862"></a>

## UE::StateTreeEditor::EditorNodeUtils::CreateAddItemButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 755 · function

```
TSharedRef<SButton> UE::StateTreeEditor::EditorNodeUtils::CreateAddItemButton(const FText & TooltipText,FLinearColor Color,TSharedPtr<IPropertyHandle> ArrayPropertyHandle,TSharedRef<IPropertyUtilities> PropUtils)
```

AST · строки 755–787

```
757 Объявляет — const TSharedRef<SButton> Button = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(TooltipText) .OnClicked_Lambda([ArrayPropertyHandle]() { if (ArrayPropertyHandle && ArrayPropertyHandle->IsValidHandle()) { if (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ArrayPropertyHandle->AsArray()) { if (ArrayHandle->AddItem() == FPropertyAccess::Success) { uint32 NumElements = 0; if (ArrayHandle->GetNumElements(NumElements) == FPropertyAccess::Success && NumElements > 0) { TSharedRef<IPropertyHandle> NewPropertyHandle = ArrayHandle->GetElement(NumElements-1); NewPropertyHandle->SetExpanded(true); } } } } return FReply::Handled(); }) .IsEnabled(PropUtils, &IPropertyUtilities::IsPropertyEditingEnabled) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(Color) ];
786 Возвращает Button
```

<a id="sym-747863"></a>

## UE::StateTreeEditor::EditorNodeUtils::CreateAddItemButton::__anond2d8863b0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 761 · function

```
UE::StateTreeEditor::EditorNodeUtils::CreateAddItemButton::__anond2d8863b0102()
```

Лямбда AST · строки 761–778

```
760 Захват лямбды — [ArrayPropertyHandle]
762 Если (ArrayPropertyHandle && ArrayPropertyHandle->IsValidHandle())
764   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ArrayPropertyHandle->AsArray())
766     Если (ArrayHandle->AddItem() == FPropertyAccess::Success)
768       Объявляет — uint32 NumElements = 0;
769       Если (ArrayHandle->GetNumElements(NumElements) == FPropertyAccess::Success && NumElements > 0)
771         Объявляет — TSharedRef<IPropertyHandle> NewPropertyHandle = ArrayHandle->GetElement(NumElements-1);
772         Вызывает NewPropertyHandle->SetExpanded(true)
777 Возвращает FReply::Handled()
```

<a id="sym-747864"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 789 · function

```
IDetailCategoryBuilder & UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<IPropertyHandle> & ArrayPropertyHandle,const FName CategoryName,const FText & CategoryDisplayName,const FName IconName,const FLinearColor IconColor,const FLinearColor AddIconColor,const FText & AddButtonTooltipText,const int32 SortOrder)
```

Границы Ctags · строки 789–814

```
800 Объявляет — IDetailCategoryBuilder& Category = MakeArrayCategoryHeader( DetailBuilder, ArrayPropertyHandle, CategoryName, CategoryDisplayName, IconName, IconColor, TSharedPtr<SWidget>(), AddIconColor, AddButtonTooltipText, SortOrder );
812 Вызывает MakeArrayItems(Category, ArrayPropertyHandle)
813 Возвращает Category
```

<a id="sym-747865"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 816 · function

```
IDetailCategoryBuilder & UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<IPropertyHandle> & ArrayPropertyHandle,const FName CategoryName,const FText & CategoryDisplayName,const FName IconName,const FLinearColor IconColor,const TSharedPtr<SWidget> Extension,const FLinearColor AddIconColor,const FText & AddButtonTooltipText,const int32 SortOrder)
```

Границы Ctags · строки 816–928

```
828 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName, CategoryDisplayName);
829 Вызывает Category.SetSortOrder(SortOrder)
830 Вызывает Category.SetColor(IconColor)
832 Объявляет — bool bIsNodeArray = false;
833 Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(ArrayPropertyHandle->GetProperty()))
835   Если (const FStructProperty* InnerStruct = CastField<const FStructProperty>(ArrayProperty->Inner))
837     Записывает в bIsNodeArray значение InnerStruct->Struct->IsChildOf(TBaseStructure<FStateTreeEditorNode>::Get())
841 Объявляет — TSharedPtr<SWidget> AddWidget;
842 Если (bIsNodeArray)
845   Записывает в AddWidget значение CreateAddNodePickerComboButton(AddButtonTooltipText, AddIconColor, ArrayPropertyHandle, DetailBuilder.GetPropertyUtilities())
847 Иначе
850   Записывает в AddWidget значение CreateAddItemButton(AddButtonTooltipText, AddIconColor, ArrayPropertyHandle, DetailBuilder.GetPropertyUtilities())
853 Объявляет — TSharedRef<SWidget> RemoveAllWidget = PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateLambda([ArrayPropertyHandle]() { if (ArrayPropertyHandle && ArrayPropertyHandle->IsValidHandle()) { if (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ArrayPropertyHandle->AsArray()) { ArrayHandle->EmptyArray(); } } }) );
866 Объявляет — const TSharedRef<SHorizontalBox> HeaderContent = SNew(SHorizontalBox);
868 Если (!IconName.IsNone())
870   Операция — HeaderContent->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4, 0, 0, 0)) [ SNew(SImage) .ColorAndOpacity(IconColor) .Image(FStateTreeEditorStyle::Get().GetBrush(IconName)) ]
881 Операция — HeaderContent->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Category") .Text(CategoryDisplayName) ]
892 Если (Extension)
894   Операция — HeaderContent->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ Extension.ToSharedRef() ]
904 Операция — HeaderContent->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ AddWidget.ToSharedRef() ]
912 Операция — HeaderContent->AddSlot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ RemoveAllWidget ]
921 Вызывает Category.HeaderContent(SNew(SBox) .MinDesiredHeight(30.f) [ HeaderContent ], /*bWholeRowContent*/true)
927 Возвращает Category
```

<a id="sym-747866"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader::__anond2d8863b0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 855 · function

```
UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader::__anond2d8863b0202()
```

Лямбда AST · строки 855–863

```
854 Захват лямбды — [ArrayPropertyHandle]
856 Если (ArrayPropertyHandle && ArrayPropertyHandle->IsValidHandle())
858   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ArrayPropertyHandle->AsArray())
860     Вызывает ArrayHandle->EmptyArray()
```

<a id="sym-747867"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 930 · function

```
void UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems(IDetailCategoryBuilder & Category,const TSharedPtr<IPropertyHandle> & ArrayPropertyHandle)
```

AST · строки 930–939

```
933 Объявляет — const TSharedRef<FDetailArrayBuilder> Builder = MakeShareable(new FDetailArrayBuilder(ArrayPropertyHandle.ToSharedRef(), /*InGenerateHeader*/ false, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ false));
934 Вызывает Builder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda([](TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder) { ChildrenBuilder.AddProperty(PropertyHandle); }))
938 Вызывает Category.AddCustomBuilder(Builder, /*bForAdvanced*/ false)
```

<a id="sym-747868"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems::__anond2d8863b0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.cpp, строка 935 · function

```
UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems::__anond2d8863b0302(TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 935–937

```
934 Захват лямбды — []
936 Вызывает ChildrenBuilder.AddProperty(PropertyHandle)
```

<a id="sym-747869"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetCommonNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 29 · prototype

```
const FStateTreeEditorNode * UE::StateTreeEditor::EditorNodeUtils::GetCommonNode(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747846)

Комментарий исходника

```
@param StructProperty property pointing to a FStateTreeEditorNode.
@return StateTree editor node that is common for all edited instances.
```

<a id="sym-747870"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetMutableCommonNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 35 · prototype

```
FStateTreeEditorNode * UE::StateTreeEditor::EditorNodeUtils::GetMutableCommonNode(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747847)

Комментарий исходника

```
@param StructProperty Property handle pointing to a FStateTreeEditorNode.
@return mutable StateTree editor node that is common for all edited instances.
```

<a id="sym-747871"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetNodeBaseScriptStructAndClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 43 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::GetNodeBaseScriptStructAndClass(const TSharedPtr<IPropertyHandle> & StructProperty,UScriptStruct * & OutBaseScriptStruct,UClass * & OutBaseClass)
```

[Разбор связанной реализации](symbols-0748.md#sym-747848)

Комментарий исходника

```
Returns class and/or struct defined in property's "BaseClass" and "BaseStruct" metadata.
@param StructProperty Property handle where the meta data is looked at.
@param OutBaseScriptStruct ScriptStruct pointer or null if not found or set.
@param OutBaseClass Class pointer or null if not found or set.
```

<a id="sym-747872"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsConditionVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 50 · prototype

```
EVisibility UE::StateTreeEditor::EditorNodeUtils::IsConditionVisible(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747839)

Комментарий исходника

```
Returns visibility status depending if the node is a Condition.
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@return visibility status.
```

<a id="sym-747873"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsConsiderationVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 57 · prototype

```
EVisibility UE::StateTreeEditor::EditorNodeUtils::IsConsiderationVisible(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747840)

Комментарий исходника

```
Returns visibility status depending if the node is a Consideration.
@param StructProperty Property handle pointing to a FStateTreeEditorNode.
@return visibility status.
```

<a id="sym-747874"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetConditionEvaluationMode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 64 · prototype

```
EStateTreeConditionEvaluationMode UE::StateTreeEditor::EditorNodeUtils::GetConditionEvaluationMode(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747832)

Комментарий исходника

```
Returns condition evaluation method of a node.
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@return condition evaluation method or Evaluated if not valid node.
```

<a id="sym-747875"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsTaskDisabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 70 · prototype

```
bool UE::StateTreeEditor::EditorNodeUtils::IsTaskDisabled(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747833)

Комментарий исходника

```
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@return Whether specified task node is marked as disable. Will return false if node is not a valid task.
```

<a id="sym-747876"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 76 · prototype

```
bool UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled(const FStateTreeEditorNode & EditorNode)
```

[Разбор связанной реализации](symbols-0748.md#sym-747834)

Комментарий исходника

```
@param StructProperty Property handle pointing to a FStateTreeEditorNode.
@return Whether the specified task node is marked as enabled. Will return false if node is not a valid task.
```

<a id="sym-747877"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 79 · prototype

```
bool UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(const FStateTreeEditorNode & EditorNode)
```

[Разбор связанной реализации](symbols-0748.md#sym-747835)

Комментарий исходника

```
@return Whether the specified task is marked as ConsideredForCompletion.  Will return false if node is not a valid task.
```

<a id="sym-747878"></a>

## UE::StateTreeEditor::EditorNodeUtils::SetTaskConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 82 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::SetTaskConsideredForCompletion(FStateTreeEditorNode & EditorNode,bool bIsConsidered)
```

[Разбор связанной реализации](symbols-0748.md#sym-747836)

Комментарий исходника

```
Set the ConsideredForCompletion flag on the specified task.
```

<a id="sym-747879"></a>

## UE::StateTreeEditor::EditorNodeUtils::CanEditTaskConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 85 · prototype

```
bool UE::StateTreeEditor::EditorNodeUtils::CanEditTaskConsideredForCompletion(const FStateTreeEditorNode & EditorNode)
```

[Разбор связанной реализации](symbols-0748.md#sym-747837)

Комментарий исходника

```
@return Whether the ConsideredForCompletion flag can be edited on the specified task.
```

<a id="sym-747880"></a>

## UE::StateTreeEditor::EditorNodeUtils::ModifyNodeInTransaction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 93 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::ModifyNodeInTransaction(const FText & Description,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (const TSharedPtr<IPropertyHandle> &)> Func)
```

[Разбор связанной реализации](symbols-0748.md#sym-747838)

Комментарий исходника

```
Execute the provided function within a Transaction 
@param Description Description to associate to the transaction
@param StructProperty Property handle of the StateTreeEditorNode(s) 
@param Func Function that will be execute in the transaction on a valid Editor node property
```

<a id="sym-747881"></a>

## UE::StateTreeEditor::EditorNodeUtils::ParseIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 100 · prototype

```
FSlateIcon UE::StateTreeEditor::EditorNodeUtils::ParseIcon(const FName IconName)
```

[Разбор связанной реализации](symbols-0748.md#sym-747842)

Комментарий исходника

```
Parses Slate Icon from a name.
@param IconName In format StyleSetName | StyleName | [SmallStyleName | StatusOverlayStyleName] 
@return Slate icon from parsed name.
```

<a id="sym-747882"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 107 · prototype

```
FSlateIcon UE::StateTreeEditor::EditorNodeUtils::GetIcon(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747843)

Комментарий исходника

```
Returns slate icon associated with specified node. 
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@return Slate icon from parsed from node's icon name.
```

<a id="sym-747883"></a>

## UE::StateTreeEditor::EditorNodeUtils::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 114 · prototype

```
FSlateColor UE::StateTreeEditor::EditorNodeUtils::GetIconColor(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747844)

Комментарий исходника

```
Returns color of icon associated with specified node. 
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@return Icon color, or foreground if not set.
```

<a id="sym-747884"></a>

## UE::StateTreeEditor::EditorNodeUtils::IsIconVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 121 · prototype

```
EVisibility UE::StateTreeEditor::EditorNodeUtils::IsIconVisible(const TSharedPtr<IPropertyHandle> & StructProperty)
```

[Разбор связанной реализации](symbols-0748.md#sym-747845)

Комментарий исходника

```
Return visibility status depending on if the specified node has an icon.   
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@return Visible, if the node has icon.
```

<a id="sym-747885"></a>

## UE::StateTreeEditor::EditorNodeUtils::SetNodeType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 128 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::SetNodeType(const TSharedPtr<IPropertyHandle> & StructProperty,const UStruct * NewType)
```

[Разбор связанной реализации](symbols-0748.md#sym-747856)

Комментарий исходника

```
Sets the type of a node. Creates a transaction.
@param StructProperty Property handle pointing to a FStateTreeEditorNode. 
@param NewType New node type to set.
```

<a id="sym-747886"></a>

## UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 136 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::InstantiateStructSubobjects(UObject & OuterObject,FStructView Struct)
```

[Разбор связанной реализации](symbols-0748.md#sym-747857)

Комментарий исходника

```
Recursively instantiates instanced objects of a given struct.
It is needed to fixup nodes pasted from clipboard, which seem to give shallow copy.
@param OuterObject the object the instanced objects should be outered to
@param Struct the struct with the instanced objects
```

<a id="sym-747887"></a>

## UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 143 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(FStateTreeEditorNode & EditorNode,UObject & InstanceOuter)
```

[Разбор связанной реализации](symbols-0748.md#sym-747858)

Комментарий исходника

```
Handles updating the Node Instance Data if there is a type mismatch
@param EditorNode the node to check
@param InstanceOuter the outer to use if the instance data is a uobject, or there are instanced uobjects within the instance data
```

<a id="sym-747888"></a>

## UE::StateTreeEditor::EditorNodeUtils::CreateAddNodePickerComboButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 153 · prototype

```
TSharedRef<SComboButton> UE::StateTreeEditor::EditorNodeUtils::CreateAddNodePickerComboButton(const FText & TooltipText,FLinearColor Color,TSharedPtr<IPropertyHandle> ArrayPropertyHandle,TSharedRef<IPropertyUtilities> PropUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747861)

Комментарий исходника

```
Creates widget combon button with plus icon (+), which summons node picker and adds the selected node to specified array. 
@param TooltipText Tool tip to show on he button.
@param Color Color of the icon on the button.
@param ArrayPropertyHandle Property handle pointing to a TArray<FStateTreeEditorNode>.
@param PropUtils Property utils, used to check edit status and to refresh the array after add.
@return shared ref to the created combo button.
```

<a id="sym-747889"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 168 · prototype

```
IDetailCategoryBuilder & UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<IPropertyHandle> & ArrayPropertyHandle,FName CategoryName,const FText & CategoryDisplayName,FName IconName,FLinearColor IconColor,FLinearColor AddIconColor,const FText & AddButtonTooltipText,int32 SortOrder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747864)

Комментарий исходника

```
Creates a category and sets the contents of the row to: [Icon] [DisplayName]  [+].
@param DetailBuilder Detail builder where the category is added.
@param ArrayPropertyHandle Property handle pointing to a TArray<FStateTreeEditorNode>.
@param CategoryName Name of the category to create.
@param CategoryDisplayName Display name of the category.
@param IconName Name to the icon resource to show in front of the category display name.
@param IconColor Color of icon resource.
@param AddIconColor Color of the add icon.
@param AddButtonTooltipText Tooltip text to show on the add buttons.
@param SortOrder Category sort order (categories with smaller sort order appear earlier in details panel).
@return Reference to the category builder of the category just created.
```

<a id="sym-747890"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 192 · prototype

```
IDetailCategoryBuilder & UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<IPropertyHandle> & ArrayPropertyHandle,FName CategoryName,const FText & CategoryDisplayName,FName IconName,FLinearColor IconColor,const TSharedPtr<SWidget> Extension,FLinearColor AddIconColor,const FText & AddButtonTooltipText,int32 SortOrder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747865)

Комментарий исходника

```
Creates a category and sets the contents of the row to: [Icon] [DisplayName]  [+].
@param DetailBuilder Detail builder where the category is added.
@param ArrayPropertyHandle Property handle pointing to a TArray<FStateTreeEditorNode>.
@param CategoryName Name of the category to create.
@param CategoryDisplayName Display name of the category.
@param IconName Name to the icon resource to show in front of the category display name.
@param IconColor Color of icon resource.
@param AddIconColor Color of the add icon.
@param AddButtonTooltipText Tooltip text to show on the add buttons.
@param SortOrder Category sort order (categories with smaller sort order appear earlier in details panel).
@return Reference to the category builder of the category just created.
```

<a id="sym-747891"></a>

## UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEditorNodeUtils.h, строка 209 · prototype

```
void UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems(IDetailCategoryBuilder & Category,const TSharedPtr<IPropertyHandle> & ArrayPropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747867)

Комментарий исходника

```
Creates the items of a category.
@param Category Builder created by the header.
@param ArrayPropertyHandle Property handle pointing to a TArray<FStateTreeEditorNode>.
```

<a id="sym-747892"></a>

## FStateTreeEnumValueScorePairArrayBuilder::FStateTreeEnumValueScorePairArrayBuilder

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.cpp, строка 13 · function

```
FStateTreeEnumValueScorePairArrayBuilder::FStateTreeEnumValueScorePairArrayBuilder(TSharedRef<IPropertyHandle> InBasePropertyHandle,const UEnum * InEnumType,bool InGenerateHeader,bool InDisplayResetToDefault,bool InDisplayElementNum)
```

AST · строки 13–18

```
14 Инициализирует — : FDetailArrayBuilder(InBasePropertyHandle, InGenerateHeader, InDisplayResetToDefault, InDisplayElementNum) , EnumType(InEnumType) , PairArrayProperty(InBasePropertyHandle->AsArray())
17 Пустое тело функции.
```

<a id="sym-747893"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GenerateChildContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.cpp, строка 20 · function

```
void FStateTreeEnumValueScorePairArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 20–31

```
22 Объявляет — uint32 NumChildren = 0;
23 Вызывает PairArrayProperty->GetNumElements(NumChildren)
25 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
27   Объявляет — TSharedRef<IPropertyHandle> PairPropertyHandle = PairArrayProperty->GetElement(ChildIndex);
29   Вызывает CustomizePairRowWidget(PairPropertyHandle, ChildrenBuilder)
```

<a id="sym-747894"></a>

## FStateTreeEnumValueScorePairArrayBuilder::CustomizePairRowWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.cpp, строка 33 · function

```
void FStateTreeEnumValueScorePairArrayBuilder::CustomizePairRowWidget(TSharedRef<IPropertyHandle> PairPropertyHandle,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 33–60

```
35 Объявляет — TSharedPtr<IPropertyHandle> EnumValuePropertyHandle = PairPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEnumValueScorePair, EnumValue));
36 Объявляет — TSharedPtr<IPropertyHandle> EnumNamePropertyHandle = PairPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEnumValueScorePair, EnumName));
37 Объявляет — TSharedPtr<IPropertyHandle> ScorePropertyHandle = PairPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEnumValueScorePair, Score));
39 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(PairPropertyHandle);
41 Операция — PropertyRow.CustomWidget(false) .NameContent() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SComboButton) .OnGetMenuContent(this, &FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent, EnumValuePropertyHandle, EnumNamePropertyHandle) .ContentPadding(.0f) .ButtonContent() [ SNew(STextBlock) .Text(this, &FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryDescription, PairPropertyHandle) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] .ValueContent() [ ScorePropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-747895"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.cpp, строка 62 · function

```
FText FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryDescription(TSharedRef<IPropertyHandle> PairPropertyHandle) const
```

AST · строки 62–79

```
64 Объявляет — FStateTreeEnumValueScorePair EnumValueScorePair;
65 Объявляет — FPropertyAccess::Result Result = UE::StateTree::PropertyHelpers::GetStructValue<FStateTreeEnumValueScorePair>(PairPropertyHandle, EnumValueScorePair);
66 Если (Result == FPropertyAccess::Success)
68   Если (EnumType)
70     Возвращает EnumType->GetDisplayNameTextByValue(int64(EnumValueScorePair.EnumValue))
73 Иначе
73   Если (Result == FPropertyAccess::MultipleValues)
75     Возвращает LOCTEXT("MultipleSelected", "Multiple Selected")
78 Возвращает LOCTEXT("None", "None")
```

<a id="sym-747896"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.cpp, строка 81 · function

```
TSharedRef<SWidget> FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent(TSharedPtr<IPropertyHandle> EnumValuePropertyHandle,TSharedPtr<IPropertyHandle> EnumNamePropertyHandle) const
```

AST · строки 81–119

```
83 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, /*InCommandList*/nullptr);
85 Если (EnumType)
87   Объявляет — const bool bHasMaxValue = EnumType->ContainsExistingMax();
88   Объявляет — const int32 NumEnums = bHasMaxValue ? EnumType->NumEnums() - 1 : EnumType->NumEnums();
90   Цикл — for (int32 Index = 0; Index < NumEnums; Index++)
93     Ветка препроцессора — #if WITH_METADATA
94       Если (EnumType->HasMetaData(TEXT("Hidden"), Index))
96         Переходит к следующей итерации — continue;
100     Объявляет — const int64 Value = EnumType->GetValueByIndex(Index);
101     Вызывает MenuBuilder.AddMenuEntry(EnumType->GetDisplayNameTextByIndex(Index), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [=, this]() { if (EnumValuePropertyHandle) { EnumValuePropertyHandle->SetValue(Value); EnumNamePropertyHandle->SetValue(EnumType->GetNameByIndex(Index)); } }) ))
113 Иначе
115   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("None", "None"), TAttribute<FText>(), FSlateIcon(), FUIAction())
118 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747897"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent::__anona66980fd0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.cpp, строка 103 · function

```
FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent::__anona66980fd0102()
```

Лямбда AST · строки 103–109

```
103 Захват лямбды — [=, this]
104 Если (EnumValuePropertyHandle)
106   Вызывает EnumValuePropertyHandle->SetValue(Value)
107   Вызывает EnumNamePropertyHandle->SetValue(EnumType->GetNameByIndex(Index))
```

<a id="sym-747898"></a>

## FStateTreeEnumValueScorePairArrayBuilder::FStateTreeEnumValueScorePairArrayBuilder

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.h, строка 17 · prototype

```
FStateTreeEnumValueScorePairArrayBuilder::FStateTreeEnumValueScorePairArrayBuilder(TSharedRef<IPropertyHandle> InBasePropertyHandle,const UEnum * InEnumType,bool InGenerateHeader=true,bool InDisplayResetToDefault=true,bool InDisplayElementNum=true)
```

[Разбор связанной реализации](symbols-0748.md#sym-747892)

<a id="sym-747899"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GenerateChildContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.h, строка 19 · prototype

```
void FStateTreeEnumValueScorePairArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747893)

<a id="sym-747900"></a>

## FStateTreeEnumValueScorePairArrayBuilder::CustomizePairRowWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.h, строка 21 · prototype

```
void FStateTreeEnumValueScorePairArrayBuilder::CustomizePairRowWidget(TSharedRef<IPropertyHandle> PairPropertyHandle,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747894)

<a id="sym-747901"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.h, строка 22 · prototype

```
FText FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryDescription(TSharedRef<IPropertyHandle> PairPropertyHandle) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747895)

<a id="sym-747902"></a>

## FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairArrayBuilder.h, строка 23 · prototype

```
TSharedRef<SWidget> FStateTreeEnumValueScorePairArrayBuilder::GetEnumEntryComboContent(TSharedPtr<IPropertyHandle> EnumValuePropertyHandle,TSharedPtr<IPropertyHandle> EnumNamePropertyHandle) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747896)

<a id="sym-747903"></a>

## FStateTreeEnumValueScorePairsDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEnumValueScorePairsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeEnumValueScorePairsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FStateTreeEnumValueScorePairsDetails)
```

<a id="sym-747904"></a>

## FStateTreeEnumValueScorePairsDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.cpp, строка 17 · function

```
void FStateTreeEnumValueScorePairsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-747905"></a>

## FStateTreeEnumValueScorePairsDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.cpp, строка 21 · function

```
void FStateTreeEnumValueScorePairsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–36

```
23 Записывает в EnumProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEnumValueScorePairs, Enum))
24 Записывает в PairsProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEnumValueScorePairs, Data))
26 Объявляет — UObject* Object = nullptr;
27 Если (EnumProperty->GetValue(Object) == FPropertyAccess::Success)
29   Объявляет — const UEnum* EnumType = static_cast<UEnum*>(Object);
30   Объявляет — TSharedRef<FStateTreeEnumValueScorePairArrayBuilder> Builder = MakeShareable( new FStateTreeEnumValueScorePairArrayBuilder( PairsProperty.ToSharedRef(), EnumType, /*InGenerateHeader*/ true, /*InDisplayResetToDefault*/ false, /*InDisplayElementNum*/ true));
34   Вызывает StructBuilder.AddCustomBuilder(Builder)
```

<a id="sym-747906"></a>

## FStateTreeEnumValueScorePairsDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEnumValueScorePairsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747903)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747907"></a>

## FStateTreeEnumValueScorePairsDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.h, строка 24 · prototype

```
void FStateTreeEnumValueScorePairsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747904)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747908"></a>

## FStateTreeEnumValueScorePairsDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.h, строка 25 · prototype

```
void FStateTreeEnumValueScorePairsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747905)

<a id="sym-747909"></a>

## FStateTreeEnumValueScorePairsDetails::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.h, строка 27 · prototype

```
FText FStateTreeEnumValueScorePairsDetails::GetDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-747910"></a>

## FStateTreeEnumValueScorePairsDetails::OnGetComboContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEnumValueScorePairsDetails.h, строка 28 · prototype

```
TSharedRef<SWidget> FStateTreeEnumValueScorePairsDetails::OnGetComboContent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-747911"></a>

## FStateTreeEventPayloadDetails::FStateTreeEventPayloadDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 29 · function

```
FStateTreeEventPayloadDetails::FStateTreeEventPayloadDetails(const FProperty & Property,const FVisitedStructs & InVisitedStructs)
```

AST · строки 29–56

```
30 Инициализирует — : Name(Property.GetName()) , VisitedStructs(InVisitedStructs)
33 Записывает в NameWidget значение GenerateNameWidget(Property)
34 Записывает в ValueWidget значение GenerateValueWidget(Property)
36 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
38   Записывает в Struct значение StructProperty->Struct
40 Иначе
40   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(&Property))
42     Записывает в Struct значение ObjectProperty->PropertyClass
45 Если (Struct)
47   Если (VisitedStructs.Contains(Struct))
49     Записывает в Struct значение nullptr
51   Иначе
53     Вызывает VisitedStructs.Add(Struct)
```

<a id="sym-747912"></a>

## FStateTreeEventPayloadDetails::FStateTreeEventPayloadDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 58 · function

```
FStateTreeEventPayloadDetails::FStateTreeEventPayloadDetails(FName InName,TSharedRef<SWidget> InNameWidget,TSharedRef<SWidget> InValueWidget,UStruct * InStruct,const FVisitedStructs & InVisitedStructs)
```

AST · строки 58–73

```
59 Инициализирует — : Name(InName) , NameWidget(InNameWidget) , ValueWidget(InValueWidget) , VisitedStructs(InVisitedStructs) , Struct(InStruct)
65 Если (VisitedStructs.Contains(Struct))
67   Записывает в Struct значение nullptr
69 Иначе
71   Вызывает VisitedStructs.Add(Struct)
```

<a id="sym-747913"></a>

## FStateTreeEventPayloadDetails::InitiallyCollapsed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 75 · function

```
bool FStateTreeEventPayloadDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-747914"></a>

## FStateTreeEventPayloadDetails::GenerateHeaderRowContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 80 · function

```
void FStateTreeEventPayloadDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 80–92

```
82 Вызывает NodeRow.ShouldAutoExpand(false)
83 Операция — NodeRow.NameContent() [ NameWidget.ToSharedRef() ]
88 Операция — NodeRow.ValueContent() [ ValueWidget.ToSharedRef() ]
```

<a id="sym-747915"></a>

## FStateTreeEventPayloadDetails::GenerateChildContent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 94 · function

```
void FStateTreeEventPayloadDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 94–104

```
96 Цикл — for (TFieldIterator<const FProperty> PropIt(Struct); PropIt; ++PropIt)
98   Объявляет — const FProperty& Property = **PropIt;
99   Если (UE::PropertyBinding::IsPropertyBindable(Property))
101     Вызывает ChildrenBuilder.AddCustomBuilder(MakeShared<FStateTreeEventPayloadDetails>(Property, VisitedStructs))
```

<a id="sym-747916"></a>

## FStateTreeEventPayloadDetails::GetName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 106 · function

```
FName FStateTreeEventPayloadDetails::GetName() const
```

AST · строки 106–109

```
108 Возвращает Name
```

<a id="sym-747917"></a>

## FStateTreeEventPayloadDetails::GenerateNameWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 112 · function

```
TSharedRef<SWidget> FStateTreeEventPayloadDetails::GenerateNameWidget(const FProperty & Property) const
```

AST · строки 112–140

```
114 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Property.GetDisplayNameText()) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(Property.GetToolTipText()) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 1)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Param.Background")) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelOutput", "OUT")) ] ]
```

<a id="sym-747918"></a>

## FStateTreeEventPayloadDetails::GenerateValueWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 142 · function

```
TSharedRef<SWidget> FStateTreeEventPayloadDetails::GenerateValueWidget(const FProperty & Property) const
```

AST · строки 142–173

```
144 Объявляет — using namespace UE::StateTree::Editor;
146 Объявляет — const UEdGraphSchema_StateTree* Schema = GetDefault<UEdGraphSchema_StateTree>();
147 Объявляет — FEdGraphPinType PinType;
148 Вызывает Schema->ConvertPropertyToPinType(&Property, PinType)
150 Объявляет — const FSlateBrush* Icon = FBlueprintEditorUtils::GetIconFromPin(PinType, true);
151 Объявляет — const FText Text = GetPinTypeText(PinType);
152 Объявляет — const FLinearColor IconColor = Schema->GetPinTypeColor(PinType);
154 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(IconColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Text) ]
```

<a id="sym-747919"></a>

## FStateTreeEventPayloadDetails::GetPinTypeText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 175 · function

```
FText FStateTreeEventPayloadDetails::GetPinTypeText(const FEdGraphPinType & PinType)
```

AST · строки 175–191

```
177 Объявляет — using namespace UE::StateTree::Editor;
179 Объявляет — const FName PinSubCategory = PinType.PinSubCategory;
180 Объявляет — const UObject* PinSubCategoryObject = PinType.PinSubCategoryObject.Get();
181 Если (PinSubCategory != UEdGraphSchema_K2::PSC_Bitmask && PinSubCategoryObject)
183   Если (const UField* Field = Cast<const UField>(PinSubCategoryObject))
185     Возвращает Field->GetDisplayNameText()
187   Возвращает FText::FromString(PinSubCategoryObject->GetName())
190 Возвращает UEdGraphSchema_StateTree::GetCategoryText(PinType.PinCategory, NAME_None, true)
```

<a id="sym-747920"></a>

## FStateTreeEventDescDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 200 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEventDescDetails::MakeInstance()
```

AST · строки 200–203

```
202 Возвращает MakeShared<FStateTreeEventDescDetails>()
```

<a id="sym-747921"></a>

## FStateTreeEventDescDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 205 · function

```
void FStateTreeEventDescDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 205–216

```
207 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-747922"></a>

## FStateTreeEventDescDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 218 · function

```
void FStateTreeEventDescDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 218–242

```
220 Объявляет — TSharedPtr<IPropertyHandle> TagProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEventDesc, Tag));
221 Вызывает check(TagProperty)
222 Вызывает ChildBuilder.AddProperty(TagProperty.ToSharedRef())
224 Объявляет — TSharedPtr<IPropertyHandle> PayloadProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEventDesc, PayloadStruct));
225 Вызывает check(PayloadProperty)
227 Объявляет — UObject* PayloadType = nullptr;
228 Если (PayloadProperty->GetValue(PayloadType))
230   Объявляет — UStruct* PayloadStruct = Cast<UStruct>(PayloadType);
231   Вызывает ChildBuilder.AddCustomBuilder(MakeShared<FStateTreeEventPayloadDetails>(TEXT("EventPayload"), PayloadProperty->CreatePropertyNameWidget(), PayloadProperty->CreatePropertyValueWidget(), PayloadStruct, FStateTreeEventPayloadDetails::FVisitedStructs()))
234 Вызывает PayloadProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropUtils = CustomizationUtils.GetPropertyUtilities()]() { PropUtils->RequestForceRefresh(); }))
239 Объявляет — TSharedPtr<IPropertyHandle> ConsumeEventOnSelectProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEventDesc, bConsumeEventOnSelect));
240 Вызывает check(ConsumeEventOnSelectProperty)
241 Вызывает ChildBuilder.AddProperty(ConsumeEventOnSelectProperty.ToSharedRef())
```

<a id="sym-747923"></a>

## FStateTreeEventDescDetails::CustomizeChildren::__anon747a33440102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.cpp, строка 235 · function

```
FStateTreeEventDescDetails::CustomizeChildren::__anon747a33440102()
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [PropUtils = CustomizationUtils.GetPropertyUtilities()]
236 Вызывает PropUtils->RequestForceRefresh()
```

<a id="sym-747924"></a>

## FStateTreeEventDescDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeEventDescDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747920)

<a id="sym-747925"></a>

## FStateTreeEventDescDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.h, строка 20 · prototype

```
void FStateTreeEventDescDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747921)

<a id="sym-747926"></a>

## FStateTreeEventDescDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeEventDescDetails.h, строка 21 · prototype

```
void FStateTreeEventDescDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747922)

<a id="sym-747927"></a>

## FStateTreeRefParametersDetails::FStateTreeRefParametersDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 21 · function

```
FStateTreeRefParametersDetails::FStateTreeRefParametersDetails(const TSharedPtr<IPropertyHandle> InStateTreeRefStructProperty,const TSharedPtr<IPropertyHandle> InParametersStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils)
```

AST · строки 21–26

```
22 Инициализирует — : FPropertyBagInstanceDataDetails(InParametersStructProperty, InPropUtils, /*bInFixedLayout*/true) , StateTreeRefStructProperty(InStateTreeRefStructProperty)
25 Вызывает check(UE::StateTree::PropertyHelpers::IsScriptStruct<FStateTreeReference>(StateTreeRefStructProperty))
```

<a id="sym-747928"></a>

## FStateTreeRefParametersDetails::FStateTreeReferenceOverrideProvider::FStateTreeReferenceOverrideProvider

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 31 · function

```
FStateTreeRefParametersDetails::FStateTreeReferenceOverrideProvider::FStateTreeReferenceOverrideProvider(FStateTreeReference & InStateTreeRef)
```

AST · строки 31–34

```
32 Инициализирует — : StateTreeRef(InStateTreeRef)
33 Пустое тело функции.
```

<a id="sym-747929"></a>

## FStateTreeRefParametersDetails::FStateTreeReferenceOverrideProvider::IsPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 36 · function

```
bool FStateTreeRefParametersDetails::FStateTreeReferenceOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат StateTreeRef.IsPropertyOverridden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает StateTreeRef.IsPropertyOverridden(PropertyID)
```

<a id="sym-747930"></a>

## FStateTreeRefParametersDetails::FStateTreeReferenceOverrideProvider::SetPropertyOverride

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 41 · function

```
void FStateTreeRefParametersDetails::FStateTreeReferenceOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Передаёт управление StateTreeRef.SetPropertyOverridden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает StateTreeRef.SetPropertyOverridden(PropertyID, bIsOverridden)
```

<a id="sym-747931"></a>

## FStateTreeRefParametersDetails::HasPropertyOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 50 · function

```
bool FStateTreeRefParametersDetails::HasPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-747932"></a>

## FStateTreeRefParametersDetails::PreChangeOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 55 · function

```
void FStateTreeRefParametersDetails::PreChangeOverrides()
```

AST · строки 55–59

```
57 Вызывает check(StateTreeRefStructProperty)
58 Вызывает StateTreeRefStructProperty->NotifyPreChange()
```

<a id="sym-747933"></a>

## FStateTreeRefParametersDetails::PostChangeOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 61 · function

```
void FStateTreeRefParametersDetails::PostChangeOverrides()
```

AST · строки 61–66

```
63 Вызывает check(StateTreeRefStructProperty)
64 Вызывает StateTreeRefStructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
65 Вызывает StateTreeRefStructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-747934"></a>

## FStateTreeRefParametersDetails::EnumeratePropertyBags

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 68 · function

```
void FStateTreeRefParametersDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 68–88

```
70 Вызывает check(StateTreeRefStructProperty)
71 Вызывает StateTreeRefStructProperty->EnumerateRawData([Func](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FStateTreeReference* StateTreeRef = static_cast<FStateTreeReference*>(RawData)) { if (const UStateTree* StateTree = StateTreeRef->GetStateTree()) { const FInstancedPropertyBag& DefaultParameters = StateTree->GetDefaultParameters(); FInstancedPropertyBag& Parameters = StateTreeRef->GetMutableParameters(); FStateTreeReferenceOverrideProvider OverrideProvider(*StateTreeRef); if (!Func(DefaultParameters, Parameters, OverrideProvider)) { return false; } } } return true; })
```

<a id="sym-747935"></a>

## FStateTreeRefParametersDetails::EnumeratePropertyBags::__anon4d66f7720102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 72 · function

```
FStateTreeRefParametersDetails::EnumeratePropertyBags::__anon4d66f7720102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 72–87

```
71 Захват лямбды — [Func]
73 Если (FStateTreeReference* StateTreeRef = static_cast<FStateTreeReference*>(RawData))
75   Если (const UStateTree* StateTree = StateTreeRef->GetStateTree())
77     Объявляет — const FInstancedPropertyBag& DefaultParameters = StateTree->GetDefaultParameters();
78     Объявляет — FInstancedPropertyBag& Parameters = StateTreeRef->GetMutableParameters();
79     Объявляет — FStateTreeReferenceOverrideProvider OverrideProvider(*StateTreeRef);
80     Если (!Func(DefaultParameters, Parameters, OverrideProvider))
82       Возвращает false
86 Возвращает true
```

<a id="sym-747936"></a>

## FStateTreeReferenceDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 96 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeReferenceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeReferenceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает MakeShareable(new FStateTreeReferenceDetails)
```

<a id="sym-747937"></a>

## FStateTreeReferenceDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 101 · function

```
void FStateTreeReferenceDetails::CustomizeHeader(const TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 101–148

```
103 Записывает в StructPropertyHandle значение InStructPropertyHandle
104 Записывает в PropUtils значение InCustomizationUtils.GetPropertyUtilities()
106 Записывает в ParametersHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReference, Parameters))
107 Вызывает check(ParametersHandle)
112 Если (!GIsTransacting)
114   Вызывает SyncParameters()
117 Объявляет — const TSharedPtr<IPropertyHandle> StateTreeProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReference, StateTree));
118 Вызывает check(StateTreeProperty.IsValid())
120 Объявляет — const FString SchemaMetaDataValue = GetSchemaPath(*StructPropertyHandle);
122 Вызывает InHeaderRow .NameContent() [ StateTreeProperty->CreatePropertyNameWidget(StructPropertyHandle->GetPropertyDisplayName()) ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(StateTreeProperty) .AllowedClass(UStateTree::StaticClass()) .ThumbnailPool(InCustomizationUtils.GetThumbnailPool()) .OnShouldFilterAsset_Lambda([SchemaMetaDataValue](const FAssetData& InAssetData) { return !SchemaMetaDataValue.IsEmpty() && !InAssetData.TagsAndValues.ContainsKeyValue(UE::StateTree::SchemaTag, SchemaMetaDataValue); }) ] .ShouldAutoExpand(true)
140 Вызывает StateTreeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSPLambda(AsShared(), [this]() { SyncParameters(); }))
147 Вызывает UE::StateTree::Delegates::OnPostCompile.AddSP(this, &FStateTreeReferenceDetails::OnTreeCompiled)
```

<a id="sym-747938"></a>

## FStateTreeReferenceDetails::CustomizeHeader::__anon4d66f7720202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 134 · function

```
FStateTreeReferenceDetails::CustomizeHeader::__anon4d66f7720202(const FAssetData& InAssetData)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [SchemaMetaDataValue]
135 Возвращает !SchemaMetaDataValue.IsEmpty() && !InAssetData.TagsAndValues.ContainsKeyValue(UE::StateTree::SchemaTag, SchemaMetaDataValue)
```

<a id="sym-747939"></a>

## FStateTreeReferenceDetails::CustomizeHeader::__anon4d66f7720302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 141 · function

```
FStateTreeReferenceDetails::CustomizeHeader::__anon4d66f7720302()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [this]
142 Вызывает SyncParameters()
```

<a id="sym-747940"></a>

## FStateTreeReferenceDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 150 · function

```
void FStateTreeReferenceDetails::CustomizeChildren(const TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 150–155

```
153 Объявляет — const TSharedRef<FStateTreeRefParametersDetails> ParameterInstanceDetails = MakeShareable(new FStateTreeRefParametersDetails(StructPropertyHandle, ParametersHandle, PropUtils));
154 Вызывает InChildrenBuilder.AddCustomBuilder(ParameterInstanceDetails)
```

<a id="sym-747941"></a>

## FStateTreeReferenceDetails::OnTreeCompiled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 157 · function

```
void FStateTreeReferenceDetails::OnTreeCompiled(const UStateTree & StateTree) const
```

Передаёт управление SyncParameters с аргументами &StateTree. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает SyncParameters(&StateTree)
```

<a id="sym-747942"></a>

## FStateTreeReferenceDetails::SyncParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 162 · function

```
void FStateTreeReferenceDetails::SyncParameters(const UStateTree * StateTreeToSync) const
```

AST · строки 162–201

```
164 Вызывает check(StructPropertyHandle.IsValid())
171 Объявляет — TArray<UObject*> OuterObjects;
172 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
174 Объявляет — TArray<void*> RawData;
175 Вызывает StructPropertyHandle->AccessRawData(RawData)
177 Объявляет — bool bDidSync = false;
179 Цикл — for (int32 i = 0; i < RawData.Num(); i++)
181   Если (FStateTreeReference* StateTreeReference = static_cast<FStateTreeReference*>(RawData[i]))
183     Объявляет — const UStateTree* StateTreeAsset = StateTreeReference->GetStateTree();
185     Если ((StateTreeToSync == nullptr || StateTreeAsset == StateTreeToSync) && StateTreeReference->RequiresParametersSync())
191       Вызывает StateTreeReference->SyncParameters()
192       Записывает в bDidSync значение true
197 Если (bDidSync && PropUtils)
199   Вызывает PropUtils->RequestRefresh()
```

<a id="sym-747943"></a>

## FStateTreeReferenceDetails::GetSchemaPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.cpp, строка 203 · function

```
FString FStateTreeReferenceDetails::GetSchemaPath(IPropertyHandle & StructPropertyHandle)
```

AST · строки 203–223

```
205 Если (StructPropertyHandle.HasMetaData(UE::StateTree::SchemaCanBeOverridenTag))
207   Объявляет — TArray<UObject*> OuterObjects;
208   Вызывает StructPropertyHandle.GetOuterObjects(OuterObjects)
210   Перебор — for (const UObject* OuterObject : OuterObjects)
212     Если (const IStateTreeSchemaProvider* SchemaProvider = Cast<IStateTreeSchemaProvider>(OuterObject))
214       Если (const UClass* SchemaClass = SchemaProvider->GetSchema().Get())
216         Возвращает SchemaClass->GetPathName()
222 Возвращает StructPropertyHandle.GetMetaData(UE::StateTree::SchemaTag)
```

<a id="sym-747944"></a>

## FStateTreeReferenceDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeReferenceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747936)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747945"></a>

## FStateTreeReferenceDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.h, строка 21 · prototype

```
void FStateTreeReferenceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747937)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747946"></a>

## FStateTreeReferenceDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.h, строка 22 · prototype

```
void FStateTreeReferenceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747940)

<a id="sym-747947"></a>

## FStateTreeReferenceDetails::OnTreeCompiled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.h, строка 29 · prototype

```
void FStateTreeReferenceDetails::OnTreeCompiled(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747941)

Комментарий исходника

```
Callback registered to StateTree post compilation delegate used to synchronize parameters.
@param StateTree The StateTree asset that got compiled.
```

<a id="sym-747948"></a>

## FStateTreeReferenceDetails::SyncParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.h, строка 35 · prototype

```
void FStateTreeReferenceDetails::SyncParameters(const UStateTree * StateTreeToSync=nullptr) const
```

[Разбор связанной реализации](symbols-0748.md#sym-747942)

Комментарий исходника

```
Synchronizes parameters with StateTree asset parameters if needed.
@param StateTreeToSync Optional StateTree asset used to filter which parameters should be synced. A null value indicates that all parameters should be synced.
```

<a id="sym-747949"></a>

## FStateTreeReferenceDetails::GetSchemaPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceDetails.h, строка 37 · prototype

```
FString FStateTreeReferenceDetails::GetSchemaPath(IPropertyHandle & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0748.md#sym-747943)

<a id="sym-747950"></a>

## FStateTreeReferenceOverridesDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeReferenceOverridesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeReferenceOverridesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает MakeShareable(new FStateTreeReferenceOverridesDetails)
```

<a id="sym-747951"></a>

## FStateTreeReferenceOverridesDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.cpp, строка 16 · function

```
void FStateTreeReferenceOverridesDetails::CustomizeHeader(const TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 16–34

```
18 Записывает в StructPropertyHandle значение InStructPropertyHandle
19 Записывает в PropUtils значение InCustomizationUtils.GetPropertyUtilities()
21 Записывает в OverrideItemsHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReferenceOverrides, OverrideItems))
22 Вызывает check(OverrideItemsHandle)
24 Вызывает InHeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ OverrideItemsHandle->CreatePropertyValueWidget() ] .ShouldAutoExpand(true)
```

<a id="sym-747952"></a>

## FStateTreeReferenceOverridesDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.cpp, строка 36 · function

```
void FStateTreeReferenceOverridesDetails::CustomizeChildren(const TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 36–66

```
38 Вызывает check(OverrideItemsHandle)
40 Объявляет — const TSharedRef<FDetailArrayBuilder> NestedTreeOverridesBuilder = MakeShareable(new FDetailArrayBuilder(OverrideItemsHandle.ToSharedRef(), /*InGenerateHeader*/false, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ false));
41 Вызывает NestedTreeOverridesBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [](TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder) { TSharedPtr<IPropertyHandle> StateTagHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReferenceOverrideItem, StateTag)); check(StateTagHandle); TSharedPtr<IPropertyHandle> StateTreeReferenceHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReferenceOverrideItem, StateTreeReference)); check(StateTreeReferenceHandle); IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(StateTreeReferenceHandle.ToSharedRef()); TSharedPtr<SWidget> NameWidget; TSharedPtr<SWidget> ValueWidget; PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, /*bAddWidgetDecoration*/true); PropertyRow.CustomWidget(/*bShowChildren*/true) .NameContent() [ StateTagHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ] .ValueContent() [ ValueWidget.ToSharedRef() ]; }))
66 Вызывает InChildrenBuilder.AddCustomBuilder(NestedTreeOverridesBuilder)
```

<a id="sym-747953"></a>

## FStateTreeReferenceOverridesDetails::CustomizeChildren::__anon03e046e50102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.cpp, строка 43 · function

```
FStateTreeReferenceOverridesDetails::CustomizeChildren::__anon03e046e50102(TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 43–65

```
42 Захват лямбды — []
45 Объявляет — TSharedPtr<IPropertyHandle> StateTagHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReferenceOverrideItem, StateTag));
46 Вызывает check(StateTagHandle)
47 Объявляет — TSharedPtr<IPropertyHandle> StateTreeReferenceHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeReferenceOverrideItem, StateTreeReference));
48 Вызывает check(StateTreeReferenceHandle)
50 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(StateTreeReferenceHandle.ToSharedRef());
52 Объявляет — TSharedPtr<SWidget> NameWidget;
53 Объявляет — TSharedPtr<SWidget> ValueWidget;
54 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, /*bAddWidgetDecoration*/true)
56 Операция — PropertyRow.CustomWidget(/*bShowChildren*/true) .NameContent() [ StateTagHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ] .ValueContent() [ ValueWidget.ToSharedRef() ]
```

<a id="sym-747954"></a>

## FStateTreeReferenceOverridesDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeReferenceOverridesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747950)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747955"></a>

## FStateTreeReferenceOverridesDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.h, строка 20 · prototype

```
void FStateTreeReferenceOverridesDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747951)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747956"></a>

## FStateTreeReferenceOverridesDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeReferenceOverridesDetails.h, строка 21 · prototype

```
void FStateTreeReferenceOverridesDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747952)

<a id="sym-747957"></a>

## FStateTreeStateDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 32 · function

```
TSharedRef<IDetailCustomization> FStateTreeStateDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeStateDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MakeShareable(new FStateTreeStateDetails)
```

<a id="sym-747958"></a>

## FStateTreeStateDetails::PendingDelete

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 37 · function

```
void FStateTreeStateDetails::PendingDelete()
```

AST · строки 37–41

```
39 Вызывает Super::PendingDelete()
40 Записывает в bIsPendingDelete значение true
```

<a id="sym-747959"></a>

## FStateTreeStateDetails::CustomizeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 43 · function

```
void FStateTreeStateDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 43–511

```
45 Объявляет — const TSharedRef<IPropertyUtilities> PropUtils = DetailBuilder.GetPropertyUtilities();
46 Записывает в WeakPropertyUtilities значение PropUtils.ToWeakPtr()
48 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
49 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
52 Объявляет — UStateTreeEditorData* EditorData = nullptr;
53 Перебор — for (TWeakObjectPtr<UObject>& WeakObject : Objects)
55   Если (UObject* Object = WeakObject.Get())
57     Если (UStateTreeEditorData* OuterEditorData = Object->GetTypedOuter<UStateTreeEditorData>())
59       Записывает в EditorData значение OuterEditorData
60       Выходит из ближайшего цикла или switch — break;
66 Объявляет — UStateTreeState* State = nullptr;
67 Перебор — for (TWeakObjectPtr<UObject>& WeakObject : Objects)
69   Если (UObject* Object = WeakObject.Get())
71     Если (UStateTreeState* StateTreeState = Cast<UStateTreeState>(Object))
73       Записывает в State значение StateTreeState
74       Выходит из ближайшего цикла или switch — break;
78 Записывает в WeakState значение State
80 Объявляет — const UStateTreeSchema* Schema = EditorData ? EditorData->Schema.Get() : nullptr;
81 Объявляет — const UStateTreeEditorSchema* EditorSchema = EditorData ? EditorData->EditorSchema.Get() : nullptr;
82 Объявляет — const FString SchemaPath = Schema ? Schema->GetClass()->GetPathName() : FString();
83 Записывает в WeakEditorData значение EditorData
85 Объявляет — TSharedPtr<FStateTreeViewModel> ViewModel;
86 Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = EditorData != nullptr ? GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>() : nullptr)
88   Записывает в ViewModel значение StateTreeEditingSubsystem->FindOrAddViewModel(EditorData->GetOuterUStateTree())
91 Объявляет — const TSharedPtr<IPropertyHandle> IDProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, ID));
92 Объявляет — const TSharedPtr<IPropertyHandle> NameProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Name));
93 Объявляет — const TSharedPtr<IPropertyHandle> TagProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Tag));
94 Объявляет — const TSharedPtr<IPropertyHandle> ColorRefProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, ColorRef));
95 Объявляет — const TSharedPtr<IPropertyHandle> DescriptionProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Description));
96 Объявляет — const TSharedPtr<IPropertyHandle> EnabledProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, bEnabled));
97 Объявляет — const TSharedPtr<IPropertyHandle> TasksProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Tasks));
98 Объявляет — const TSharedPtr<IPropertyHandle> SingleTaskProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, SingleTask));
99 Объявляет — const TSharedPtr<IPropertyHandle> EnterConditionsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, EnterConditions));
100 Объявляет — const TSharedPtr<IPropertyHandle> ConsiderationsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Considerations));
101 Объявляет — const TSharedPtr<IPropertyHandle> TransitionsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions));
102 Объявляет — const TSharedPtr<IPropertyHandle> TypeProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Type));
103 Объявляет — const TSharedPtr<IPropertyHandle> LinkedSubtreeProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, LinkedSubtree));
104 Объявляет — const TSharedPtr<IPropertyHandle> LinkedAssetProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, LinkedAsset));
105 Объявляет — const TSharedPtr<IPropertyHandle> CustomTickRateProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, CustomTickRate));
106 Объявляет — const TSharedPtr<IPropertyHandle> ParametersProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Parameters));
107 Объявляет — const TSharedPtr<IPropertyHandle> SelectionBehaviorProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, SelectionBehavior));
108 Объявляет — const TSharedPtr<IPropertyHandle> TasksCompletionProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, TasksCompletion));
109 Объявляет — const TSharedPtr<IPropertyHandle> RequiredEventToEnterProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter));
110 Объявляет — const TSharedPtr<IPropertyHandle> CheckPrerequisitesProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, bCheckPrerequisitesWhenActivatingChildDirectly));
111 Объявляет — const TSharedPtr<IPropertyHandle> WeightProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, Weight));
112 Объявляет — const TSharedPtr<IPropertyHandle> CopyParameterBindingsOnTickProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStateTreeState, bCopyParameterBindingsOnTick));
115 Вызывает EnabledProperty->MarkHiddenByCustomization()
118 Если (UE::StateTree::Editor::GbDisplayItemIds == false)
120   Вызывает IDProperty->MarkHiddenByCustomization()
123 Объявляет — uint8 StateTypeValue = 0;
124 Вызывает TypeProperty->GetValue(StateTypeValue)
125 Объявляет — const EStateTreeStateType StateType = (EStateTreeStateType)StateTypeValue;
127 Объявляет — IDetailCategoryBuilder& StateCategory = DetailBuilder.EditCategory(TEXT("State"), LOCTEXT("StateDetailsState", "State"));
128 Вызывает StateCategory.SetSortOrder(0)
130 Объявляет — TSharedRef<SHorizontalBox> HeaderContent = SNew(SHorizontalBox) .IsEnabled(PropUtils, &IPropertyUtilities::IsPropertyEditingEnabled) + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // Debugger labels + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget(EnabledProperty, ViewModel) ] // Options + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent_Lambda([EnabledProperty, ViewModel]() { FMenuBuilder MenuBuilder(/*ShouldCloseWindowAfterMenuSelection*/true, /*CommandList*/nullptr); // Append debugger items. UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems(MenuBuilder, EnabledProperty, ViewModel); return MenuBuilder.MakeWidget(); }) .ToolTipText(LOCTEXT("ItemActions", "Item actions")) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
171 Вызывает StateCategory.HeaderContent(HeaderContent)
175 Вызывает NameProperty->MarkHiddenByCustomization()
176 Вызывает StateCategory.AddProperty(NameProperty)
179 Вызывает TagProperty->MarkHiddenByCustomization()
180 Вызывает StateCategory.AddProperty(TagProperty)
183 Вызывает ColorRefProperty->MarkHiddenByCustomization()
184 Вызывает StateCategory.AddProperty(ColorRefProperty)
187 Вызывает CustomTickRateProperty->MarkHiddenByCustomization()
188 Если (Schema && Schema->IsScheduledTickAllowed())
190   Вызывает StateCategory.AddProperty(CustomTickRateProperty)
194 Вызывает DescriptionProperty->MarkHiddenByCustomization()
195 Вызывает StateCategory.AddProperty(DescriptionProperty)
198 Вызывает TypeProperty->MarkHiddenByCustomization()
199 Если (Schema)
202   Объявляет — TSharedRef<FPropertyRestriction> SchemaSupported = MakeShared<FPropertyRestriction>(LOCTEXT("StateTypeAllowedRestriction", "The schema restricts the state type."));
203   Объявляет — const UEnum* EnumPtr = StaticEnum<EStateTreeStateType>();
204   Цикл — for (int32 Index = 0; Index < EnumPtr->NumEnums(); ++Index)
206     Объявляет — const EStateTreeStateType EnumValue = static_cast<EStateTreeStateType>(EnumPtr->GetValueByIndex(Index));
207     Если (!Schema->IsStateTypeAllowed(EnumValue))
209       Вызывает SchemaSupported->AddHiddenValue(EnumPtr->GetNameStringByIndex(Index))
212   Вызывает TypeProperty->AddRestriction(SchemaSupported)
214 Вызывает StateCategory.AddProperty(TypeProperty)
217 Вызывает SelectionBehaviorProperty->MarkHiddenByCustomization()
218 Вызывает TasksCompletionProperty->MarkHiddenByCustomization()
219 Вызывает LinkedSubtreeProperty->MarkHiddenByCustomization()
220 Вызывает LinkedAssetProperty->MarkHiddenByCustomization()
222 Если (StateType == EStateTreeStateType::State || StateType == EStateTreeStateType::Subtree)
225   Если (Schema)
227     Объявляет — TSharedRef<FPropertyRestriction> SchemaSupported = MakeShared<FPropertyRestriction>(LOCTEXT("StateSelectionAllowedRestriction", "The schema restricts the selection behavior."));
228     Объявляет — const UEnum* EnumPtr = StaticEnum<EStateTreeStateSelectionBehavior>();
229     Цикл — for (int32 Index = 0; Index < EnumPtr->NumEnums(); ++Index)
231       Объявляет — const EStateTreeStateSelectionBehavior EnumValue = static_cast<EStateTreeStateSelectionBehavior>(EnumPtr->GetValueByIndex(Index));
232       Если (!Schema->IsStateSelectionAllowed(EnumValue))
234         Вызывает SchemaSupported->AddHiddenValue(EnumPtr->GetNameStringByIndex(Index))
237     Вызывает SelectionBehaviorProperty->AddRestriction(SchemaSupported)
239   Вызывает StateCategory.AddProperty(SelectionBehaviorProperty)
241 Иначе
241   Если (StateType == EStateTreeStateType::Linked)
243     Вызывает StateCategory.AddProperty(LinkedSubtreeProperty)
245   Иначе
245     Если (StateType == EStateTreeStateType::LinkedAsset)
247       Если (!OverrideFactoryForLinkedAsset)
249         Записывает в OverrideFactoryForLinkedAsset значение TStrongObjectPtr<UStateTreeFactory>(NewObject<UStateTreeFactory>())
250         Вызывает OverrideFactoryForLinkedAsset->SetSchemaClass(Schema->GetClass())
254       Объявляет — IDetailPropertyRow& Row = StateCategory.AddProperty(LinkedAssetProperty);
255       Операция — Row.CustomWidget() .NameContent() [ LinkedAssetProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(LinkedAssetProperty) .AllowedClass(UStateTree::StaticClass()) .AllowCreate(true) .NewAssetFactories(TArray<UFactory*>({ OverrideFactoryForLinkedAsset.Get() })) .ThumbnailPool(DetailBuilder.GetPropertyUtilities()->GetThumbnailPool()) .OnShouldFilterAsset_Lambda([SchemaPath](const FAssetData& InAssetData) { return !SchemaPath.IsEmpty() && !InAssetData.TagsAndValues.ContainsKeyValue(UE::StateTree::SchemaTag, SchemaPath); }) ]
274       Объявляет — const FButtonStyle* const CloseButtonStyle = &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab").CloseButtonStyle;
275       Операция — StateCategory.AddCustomRow(LOCTEXT("WarningBindingWithLinkedAsset", "WarningBindingWithLinkedAsset")) .Visibility(MakeAttributeSP(this, &FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility)) .WholeRowContent() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .IconSize(FVector2D(16.0f, 16.0f)) .Padding(FMargin(0.0f)) .Message(LOCTEXT("WarningBindingWithLinkedAssetMess", "Override will be disabled because of the binding(s).")) ]
288 Объявляет — int32 NumParameters = WeakState.IsValid() ? WeakState->Parameters.Parameters.GetNumPropertiesInBag() : 0;
289 Объявляет — const FText ParametersDisplayName = EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Parameter) ? FText::Format(LOCTEXT("EditorStateDetailsParametersCounted", "Parameters ({0})"), NumParameters) : LOCTEXT("EditorStateDetailsParameters", "Parameters");
292 Объявляет — IDetailCategoryBuilder& ParametersCategory = DetailBuilder.EditCategory(TEXT("Parameters"), ParametersDisplayName);
293 Вызывает ParametersCategory.SetSortOrder(1)
294 Вызывает ParametersCategory.SetColor(UE::StateTree::Colors::Blue)
297 Вызывает ParametersProperty->MarkHiddenByCustomization()
299 Объявляет — TSharedPtr<IPropertyHandle> ParametersParametersProperty = ParametersProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeStateParameters, Parameters));
300 Вызывает check(ParametersParametersProperty)
301 Объявляет — TSharedPtr<IPropertyHandle> ParametersFixedLayoutProperty = ParametersProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeStateParameters, bFixedLayout));
302 Вызывает check(ParametersFixedLayoutProperty)
303 Объявляет — TSharedPtr<IPropertyHandle> ParametersIDProperty = ParametersProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeStateParameters, ID));
304 Вызывает check(ParametersIDProperty)
306 Объявляет — bool bFixedLayout = false;
307 Вызывает ParametersFixedLayoutProperty->GetValue(bFixedLayout)
309 Объявляет — const TSharedRef<SHorizontalBox> HeaderContentWidget = SNew(SHorizontalBox) .IsEnabled(PropUtils, &IPropertyUtilities::IsPropertyEditingEnabled);
312 Операция — HeaderContentWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SImage) .ColorAndOpacity(UE::StateTree::Colors::Blue) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Parameters")) ]
321 Операция — HeaderContentWidget->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Category") .Text(ParametersDisplayName) ]
331 Если (!bFixedLayout)
333   Если (EditorSchema)
335     Объявляет — TOptional<FString> SchemaMetaData = EditorSchema->GetParametersSchemaClass();
336     Если (SchemaMetaData.IsSet())
338       Объявляет — using namespace UE::StructUtils::Metadata;
339       Вызывает ParametersProperty->SetInstanceMetaData(PropertyBagSchemaClassName, SchemaMetaData.GetValue())
343   Операция — HeaderContentWidget->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ FPropertyBagDetails::MakeAddPropertyWidget( ParametersParametersProperty, PropUtils, EPropertyBagPropertyType::Bool, FLinearColor(UE::StateTree::Colors::Blue)).ToSharedRef() ]
356 Вызывает ParametersCategory.HeaderContent(HeaderContentWidget, /*FullRowContent*/true)
358 Объявляет — FGuid ID;
359 Вызывает UE::StateTree::PropertyHelpers::GetStructValue<FGuid>(ParametersIDProperty, ID)
362 Объявляет — TSharedRef<FStateTreeStateParametersInstanceDataDetails> InstanceDetails = MakeShareable(new FStateTreeStateParametersInstanceDataDetails(ParametersProperty, ParametersProperty, PropUtils, bFixedLayout, ID, WeakEditorData, WeakState));
364 Вызывает ParametersCategory.AddCustomBuilder(InstanceDetails)
367 Вызывает CopyParameterBindingsOnTickProperty->MarkHiddenByCustomization()
368 Вызывает ParametersCategory.AddProperty(CopyParameterBindingsOnTickProperty)
372 Объявляет — const FName EnterConditionsCategoryName(TEXT("Enter Conditions"));
373 Если (Schema && Schema->AllowEnterConditions())
375   Объявляет — int32 NumEnterConditions = WeakState.IsValid() ? WeakState->EnterConditions.Num() : 0;
376   Объявляет — IDetailCategoryBuilder& EnterConditionsCategory = UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory( DetailBuilder, EnterConditionsProperty, EnterConditionsCategoryName, EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Condition) ? FText::Format(LOCTEXT("StateDetailsEnterConditionsCounted", "Enter Conditions ({0})"), NumEnterConditions) : LOCTEXT("StateDetailsEnterConditions", "Enter Conditions"), FName("StateTreeEditor.Conditions"), UE::StateTree::Colors::Yellow, UE::StateTree::Colors::Yellow.WithAlpha(192), LOCTEXT("EnterConditionsAddTooltip", "Add new Enter Condition"), /*SortOrder*/2);
388   Вызывает EnterConditionsProperty->MarkHiddenByCustomization()
391   Вызывает RequiredEventToEnterProperty->MarkHiddenByCustomization()
392   Вызывает EnterConditionsCategory.AddProperty(RequiredEventToEnterProperty)
395   Вызывает CheckPrerequisitesProperty->MarkHiddenByCustomization()
396   Вызывает EnterConditionsCategory.AddProperty(CheckPrerequisitesProperty)
398 Иначе
400   Вызывает DetailBuilder.EditCategory(EnterConditionsCategoryName).SetCategoryVisibility(false)
404 Вызывает WeightProperty->MarkHiddenByCustomization()
405 Вызывает ConsiderationsProperty->MarkHiddenByCustomization()
406 Если (Schema && Schema->AllowUtilityConsiderations())
408   Объявляет — const bool bDisplayUtilityConsideration = State && State->Parent && UE::StateTree::IsSelectionBehaviorUsingUtility(State->Parent->SelectionBehavior);
411   Если (bDisplayUtilityConsideration)
413     Объявляет — const FName UtilityCategoryName(TEXT("Selection Utility"));
414     Объявляет — int32 NumConsiderations = WeakState.IsValid() ? WeakState->Considerations.Num() : 0;
415     Объявляет — FText UtilityCategoryText = EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Utility) ? FText::Format(LOCTEXT("StateDetailsSelectionUtilityCounted", "Selection Utility ({0})"), NumConsiderations) : LOCTEXT("StateDetailsSelectionUtility", "Selection Utility");
419     Объявляет — IDetailCategoryBuilder& UtilityConsiderationsCategory = UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory( DetailBuilder, ConsiderationsProperty, UtilityCategoryName, UtilityCategoryText, FName("StateTreeEditor.Utility"), UE::StateTree::Colors::Orange, UE::StateTree::Colors::Orange.WithAlpha(192), LOCTEXT("UtilityAddTooltip", "Add new Utility Consideration"), /*SortOrder*/3);
431     Вызывает UtilityConsiderationsCategory.AddProperty(WeightProperty)
436 Если ((StateType == EStateTreeStateType::State || StateType == EStateTreeStateType::Subtree))
438   Если (Schema && Schema->AllowMultipleTasks())
440     Объявляет — int32 NumTasks = WeakState.IsValid() ? WeakState->Tasks.Num() : 0;
441     Объявляет — const bool bAllowTasksCompletion = Schema->AllowTasksCompletion();
442     Объявляет — const FName TasksCategoryName(TEXT("Tasks"));
443     Объявляет — IDetailCategoryBuilder& TasksCategory = UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategoryHeader( DetailBuilder, TasksProperty, TasksCategoryName, EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Task) ? FText::Format(LOCTEXT("StateDetailsTasksCounted", "Tasks ({0})"), NumTasks) : LOCTEXT("StateDetailsTasks", "Tasks"), FName("StateTreeEditor.Tasks"), UE::StateTree::Colors::Cyan, bAllowTasksCompletion ? TasksCompletionProperty->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons*/false) : TSharedPtr<SWidget>(), UE::StateTree::Colors::Cyan.WithAlpha(192), LOCTEXT("StateDetailsTasksAddTooltip", "Add new Task"), /*SortOrder*/4);
456     Вызывает SingleTaskProperty->MarkHiddenByCustomization()
457     Вызывает UE::StateTreeEditor::EditorNodeUtils::MakeArrayItems(TasksCategory, TasksProperty)
459   Иначе
461     Объявляет — const FName TaskCategoryName(TEXT("Task"));
462     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TaskCategoryName);
463     Вызывает Category.SetSortOrder(4)
465     Объявляет — IDetailPropertyRow& Row = Category.AddProperty(SingleTaskProperty);
466     Вызывает Row.ShouldAutoExpand(true)
468     Вызывает TasksProperty->MarkHiddenByCustomization()
471 Иначе
473   Вызывает SingleTaskProperty->MarkHiddenByCustomization()
474   Вызывает TasksProperty->MarkHiddenByCustomization()
478 Объявляет — int32 NumTransitions = WeakState.IsValid() ? WeakState->Transitions.Num() : 0;
479 Вызывает UE::StateTreeEditor::EditorNodeUtils::MakeArrayCategory( DetailBuilder, TransitionsProperty, "Transitions", EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(), EStateTreeEditorUserSettingsNodeType::Transition) ? FText::Format(LOCTEXT("StateDetailsTransitionsCounted", "Transitions ({0})"), NumTransitions) : LOCTEXT("StateDetailsTransitions", "Transitions"), FName("StateTreeEditor.Transitions"), UE::StateTree::Colors::Magenta, UE::StateTree::Colors::Magenta.WithAlpha(192), LOCTEXT("StateDetailsTransitionsAddTooltip", "Add new Transition"), /*SortOrder*/5)
493 Вызывает TypeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([WeakPropertyUtilities = WeakPropertyUtilities] { if (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin()) { PropertyUtilities->ForceRefresh(); } }))
501 Если (EditorData)
503   Перебор — for (UStateTreeEditorDataExtension* Extension : EditorData->Extensions)
505     Если (Extension)
507       Вызывает Extension->CustomizeDetails(WeakState.Get(), DetailBuilder)
```

<a id="sym-747960"></a>

## FStateTreeStateDetails::CustomizeDetails::__anon1c90e7a40102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 154 · function

```
FStateTreeStateDetails::CustomizeDetails::__anon1c90e7a40102()
```

Лямбда AST · строки 154–159

```
153 Захват лямбды — [EnabledProperty, ViewModel]
155 Объявляет — FMenuBuilder MenuBuilder(/*ShouldCloseWindowAfterMenuSelection*/true, /*CommandList*/nullptr);
157 Вызывает UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems(MenuBuilder, EnabledProperty, ViewModel)
158 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747961"></a>

## FStateTreeStateDetails::CustomizeDetails::__anon1c90e7a40202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 269 · function

```
FStateTreeStateDetails::CustomizeDetails::__anon1c90e7a40202(const FAssetData& InAssetData)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [SchemaPath]
270 Возвращает !SchemaPath.IsEmpty() && !InAssetData.TagsAndValues.ContainsKeyValue(UE::StateTree::SchemaTag, SchemaPath)
```

<a id="sym-747962"></a>

## FStateTreeStateDetails::CustomizeDetails::__anon1c90e7a40302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 494 · function

```
FStateTreeStateDetails::CustomizeDetails::__anon1c90e7a40302
```

Лямбда AST · строки 494–499

```
493 Захват лямбды — [WeakPropertyUtilities = WeakPropertyUtilities]
495 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
497   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747963"></a>

## FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 513 · function

```
EVisibility FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility() const
```

AST · строки 513–537

```
515 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
516 Объявляет — const UStateTreeState* State = WeakState.Get();
518 Если (EditorData && State && State->Type == EStateTreeStateType::LinkedAsset && State->Tag.IsValid())
523   Объявляет — const EStateTreeVisitor VisitResult = EditorData->VisitStateBindings(State, [](TNotNull<const UStateTreeState*> State, const FStateTreePropertyPathBinding& Binding, const FStateTreeBindableStructDesc& BindingTargetNodeDesc, const FStateTreeDataView BindingTargetNodeValue) { if (Binding.GetTargetPath().GetStructID() == State->Parameters.ID || Binding.GetSourcePath().GetStructID() == State->Parameters.ID) { return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; });
533   Возвращает VisitResult == EStateTreeVisitor::Break ? EVisibility::Visible : EVisibility::Collapsed
536 Возвращает EVisibility::Collapsed
```

<a id="sym-747964"></a>

## FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility::__anon1c90e7a40402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 524 · function

```
FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility::__anon1c90e7a40402(TNotNull<const UStateTreeState*> State, const FStateTreePropertyPathBinding& Binding, const FStateTreeBindableStructDesc& BindingTargetNodeDesc, const FStateTreeDataView BindingTargetNodeValue)
```

Лямбда AST · строки 524–531

```
523 Захват лямбды — []
525 Если (Binding.GetTargetPath().GetStructID() == State->Parameters.ID || Binding.GetSourcePath().GetStructID() == State->Parameters.ID)
527   Возвращает EStateTreeVisitor::Break
530 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-747965"></a>

## FStateTreeStateDetails::PostUndo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 539 · function

```
void FStateTreeStateDetails::PostUndo(bool bSuccess)
```

AST · строки 539–552

```
542 Если (bIsPendingDelete)
544   Завершает вызов без значения
548 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
550   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747966"></a>

## FStateTreeStateDetails::PostRedo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.cpp, строка 554 · function

```
void FStateTreeStateDetails::PostRedo(bool bSuccess)
```

AST · строки 554–567

```
557 Если (bIsPendingDelete)
559   Завершает вызов без значения
563 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = WeakPropertyUtilities.Pin())
565   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-747967"></a>

## FStateTreeStateDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FStateTreeStateDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747957)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747968"></a>

## FStateTreeStateDetails::PendingDelete

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.h, строка 30 · prototype

```
void FStateTreeStateDetails::PendingDelete()
```

[Разбор связанной реализации](symbols-0748.md#sym-747958)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-747969"></a>

## FStateTreeStateDetails::CustomizeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.h, строка 31 · prototype

```
void FStateTreeStateDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0748.md#sym-747959)

<a id="sym-747970"></a>

## FStateTreeStateDetails::PostUndo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.h, строка 35 · prototype

```
void FStateTreeStateDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0748.md#sym-747965)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-747971"></a>

## FStateTreeStateDetails::PostRedo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.h, строка 36 · prototype

```
void FStateTreeStateDetails::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0748.md#sym-747966)

<a id="sym-747972"></a>

## FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateDetails.h, строка 39 · prototype

```
EVisibility FStateTreeStateDetails::HandleDisableLinkedAssetOverrideVisibility() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747963)

<a id="sym-747973"></a>

## FStateTreeStateLinkDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeStateLinkDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeStateLinkDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FStateTreeStateLinkDetails)
```

<a id="sym-747974"></a>

## FStateTreeStateLinkDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 26 · function

```
void FStateTreeStateLinkDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 26–117

```
28 Записывает в StructProperty значение StructPropertyHandle
29 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
31 Записывает в NameProperty значение StructProperty->GetChildHandle(TEXT("Name"))
32 Записывает в IDProperty значение StructProperty->GetChildHandle(TEXT("ID"))
33 Записывает в LinkTypeProperty значение StructProperty->GetChildHandle(TEXT("LinkType"))
35 Если (const FProperty* MetaDataProperty = StructProperty->GetMetaDataProperty())
37   Объявляет — static const FName NAME_DirectStatesOnly = "DirectStatesOnly";
38   Объявляет — static const FName NAME_SubtreesOnly = "SubtreesOnly";
40   Записывает в bDirectStatesOnly значение MetaDataProperty->HasMetaData(NAME_DirectStatesOnly)
41   Записывает в bSubtreesOnly значение MetaDataProperty->HasMetaData(NAME_SubtreesOnly)
45 Объявляет — TArray<UObject*> OuterObjects;
46 Вызывает StructProperty->GetOuterObjects(OuterObjects)
47 Перебор — for (const UObject* Object : OuterObjects)
49   Если (Object)
51     Если (const UStateTree* OuterStateTree = Object->GetTypedOuter<UStateTree>())
53       Записывает в WeakEditorData значение Cast<UStateTreeEditorData>(OuterStateTree->EditorData)
54       Если (WeakEditorData.IsValid())
56         Выходит из ближайшего цикла или switch — break;
62 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &FStateTreeStateLinkDetails::GenerateStatePicker) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0,0,4,0) [ SNew(SImage) .ToolTipText(LOCTEXT("MissingState", "The specified state cannot be found.")) .Visibility_Lambda([this]() { return IsValidLink() ? EVisibility::Collapsed : EVisibility::Visible; }) .Image(FAppStyle::GetBrush("Icons.ErrorWithColor")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 2.0f, 4.0f, 2.0f) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(this, &FStateTreeStateLinkDetails::GetCurrentStateIcon) .ColorAndOpacity(this, &FStateTreeStateLinkDetails::GetCurrentStateColor) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(this, &FStateTreeStateLinkDetails::GetCurrentStateDesc) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Normal")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Normal"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("i"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Italic"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Subdued"))) ] ] ]
```

<a id="sym-747975"></a>

## FStateTreeStateLinkDetails::CustomizeHeader::__anon408b8b720102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 84 · function

```
FStateTreeStateLinkDetails::CustomizeHeader::__anon408b8b720102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Возвращает IsValidLink() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-747976"></a>

## FStateTreeStateLinkDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 119 · function

```
void FStateTreeStateLinkDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-747977"></a>

## FStateTreeStateLinkDetails::GenerateStatePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 123 · function

```
TSharedRef<SWidget> FStateTreeStateLinkDetails::GenerateStatePicker()
```

AST · строки 123–226

```
125 Вызывает check(ComboButton)
127 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
128 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
130 Если (!bDirectStatesOnly)
132   Объявляет — auto MakeMetaStateWidget = [WeakEditorData = WeakEditorData](EStateTreeTransitionType Type) { const FStateTreeStateLink Link(Type); return SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 2.0f, 4.0f, 2.0f) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(UE::StateTree::Editor::GetStateLinkIcon(WeakEditorData.Get(), Link)) .ColorAndOpacity(UE::StateTree::Editor::GetStateLinkColor(WeakEditorData.Get(), Link)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), Link, EStateTreeNodeFormatting::RichText)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("i"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Italic"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Subdued"))) ]; };
164   Объявляет — auto AddMenuEntry = [this, &MakeMetaStateWidget, &MenuBuilder](EStateTreeTransitionType Type, FText Tooltip) { MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &FStateTreeStateLinkDetails::SetTransitionByType, Type), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, Type] { return GetTransitionType() == Type; })), MakeMetaStateWidget(Type), FName(), Tooltip, EUserInterfaceActionType::Check); };
180   Вызывает AddMenuEntry(EStateTreeTransitionType::None, LOCTEXT("TransitionNoneTooltip", "No transition."))
181   Вызывает AddMenuEntry(EStateTreeTransitionType::Parent, LOCTEXT("TransitionParentTooltip", "Goto the parent state."))
182   Вызывает AddMenuEntry(EStateTreeTransitionType::NextState, LOCTEXT("TransitionNextTooltip", "Goto next sibling State."))
183   Вызывает AddMenuEntry(EStateTreeTransitionType::NextSelectableState, LOCTEXT("TransitionNextSelectableTooltip", "Goto next sibling state, whose enter conditions pass."))
184   Вызывает AddMenuEntry(EStateTreeTransitionType::NextParent, LOCTEXT("TransitionNextParentTooltip", "Goto next sibling of the parent State."))
185   Вызывает AddMenuEntry(EStateTreeTransitionType::NextSelectableParent, LOCTEXT("TransitionNextParentSelectableTooltip", "Goto next sibling of the parent state, whose enter conditions pass."))
186   Вызывает AddMenuEntry(EStateTreeTransitionType::Succeeded, LOCTEXT("TransitionTreeSuccessTooltip", "Complete tree with success."))
187   Вызывает AddMenuEntry(EStateTreeTransitionType::Failed, LOCTEXT("TransitionTreeFailedTooltip", "Complete tree with failure."))
190 Вызывает MenuBuilder.BeginSection("States", LOCTEXT("States", "States"))
192 Объявляет — TSharedPtr<UE::StateTree::Editor::SCompactTreeEditorView> StateView;
194 Объявляет — TSharedRef<SWidget> MenuWidget = SNew(SBox) .MinDesiredWidth(300.f) .MaxDesiredHeight(400.f) .Padding(2) [ SAssignNew(StateView, UE::StateTree::Editor::SCompactTreeEditorView) .StateTreeEditorData(WeakEditorData.Get()) .SelectionMode(ESelectionMode::Single) .SelectableStatesOnly(true) .SubtreesOnly(bSubtreesOnly) .OnSelectionChanged(this, &FStateTreeStateLinkDetails::OnStateSelected) ];
208 Вызывает check(StateView)
210 Объявляет — const EStateTreeTransitionType TransitionType = GetTransitionType().Get(EStateTreeTransitionType::Failed);
211 Если (TransitionType == EStateTreeTransitionType::GotoState)
213   Если (const UStateTreeState* State = GetState())
215     Вызывает StateView->SetSelection({ State->ID })
219 Вызывает ComboButton->SetMenuContentWidgetToFocus(StateView->GetWidgetToFocusOnOpen())
221 Вызывает MenuBuilder.AddWidget(MenuWidget, FText::GetEmpty(), /*bInNoIndent*/true)
223 Вызывает MenuBuilder.EndSection()
225 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-747978"></a>

## FStateTreeStateLinkDetails::GenerateStatePicker::__anon408b8b720202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 133 · function

```
FStateTreeStateLinkDetails::GenerateStatePicker::__anon408b8b720202(EStateTreeTransitionType Type)
```

Лямбда AST · строки 133–162

```
132 Захват лямбды — [WeakEditorData = WeakEditorData]
134 Объявляет — const FStateTreeStateLink Link(Type);
136 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 2.0f, 4.0f, 2.0f) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(UE::StateTree::Editor::GetStateLinkIcon(WeakEditorData.Get(), Link)) .ColorAndOpacity(UE::StateTree::Editor::GetStateLinkColor(WeakEditorData.Get(), Link)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), Link, EStateTreeNodeFormatting::RichText)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("i"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Italic"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Subdued"))) ]
```

<a id="sym-747979"></a>

## FStateTreeStateLinkDetails::GenerateStatePicker::__anon408b8b720302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 165 · function

```
FStateTreeStateLinkDetails::GenerateStatePicker::__anon408b8b720302(EStateTreeTransitionType Type, FText Tooltip)
```

Лямбда AST · строки 165–178

```
164 Захват лямбды — [this, &MakeMetaStateWidget, &MenuBuilder]
166 Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &FStateTreeStateLinkDetails::SetTransitionByType, Type), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, Type] { return GetTransitionType() == Type; })), MakeMetaStateWidget(Type), FName(), Tooltip, EUserInterfaceActionType::Check)
```

<a id="sym-747980"></a>

## FStateTreeStateLinkDetails::GenerateStatePicker::__anon408b8b720302::__anon408b8b720402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 171 · function

```
FStateTreeStateLinkDetails::GenerateStatePicker::__anon408b8b720302::__anon408b8b720402
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this, Type]
172 Возвращает GetTransitionType() == Type
```

<a id="sym-747981"></a>

## FStateTreeStateLinkDetails::OnStateSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 228 · function

```
void FStateTreeStateLinkDetails::OnStateSelected(TConstArrayView<FGuid> SelectedStateIDs)
```

AST · строки 228–253

```
230 Объявляет — const UStateTreeState* State = nullptr;
231 Если (!SelectedStateIDs.IsEmpty())
233   Если (const UStateTreeEditorData* EditorData = WeakEditorData.Get())
235     Записывает в State значение EditorData->GetStateByID(SelectedStateIDs[0])
239 Если (State && NameProperty && IDProperty)
243   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), StructProperty->GetPropertyDisplayName()));
245   Вызывает LinkTypeProperty->SetValue((uint8)EStateTreeTransitionType::GotoState)
247   Вызывает NameProperty->SetValue(State->Name, EPropertyValueSetFlags::NotTransactable)
248   Вызывает UE::StateTree::PropertyHelpers::SetStructValue<FGuid>(IDProperty, State->ID, EPropertyValueSetFlags::NotTransactable)
251 Вызывает check(ComboButton)
252 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-747982"></a>

## FStateTreeStateLinkDetails::SetTransitionByType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 255 · function

```
void FStateTreeStateLinkDetails::SetTransitionByType(const EStateTreeTransitionType TransitionType)
```

AST · строки 255–271

```
257 Если (NameProperty && IDProperty)
260   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), StructProperty->GetPropertyDisplayName()));
262   Вызывает LinkTypeProperty->SetValue((uint8)TransitionType)
265   Вызывает NameProperty->SetValue(FName(), EPropertyValueSetFlags::NotTransactable)
266   Вызывает UE::StateTree::PropertyHelpers::SetStructValue<FGuid>(IDProperty, FGuid(), EPropertyValueSetFlags::NotTransactable)
269 Вызывает check(ComboButton)
270 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-747983"></a>

## FStateTreeStateLinkDetails::GetState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 273 · function

```
const UStateTreeState * FStateTreeStateLinkDetails::GetState() const
```

AST · строки 273–284

```
275 Если (const UStateTreeEditorData* EditorData = WeakEditorData.Get())
277   Объявляет — FGuid StateID;
278   Если (UE::StateTree::PropertyHelpers::GetStructValue<FGuid>(IDProperty, StateID) == FPropertyAccess::Success)
280     Возвращает EditorData->GetStateByID(StateID)
283 Возвращает nullptr
```

<a id="sym-747984"></a>

## FStateTreeStateLinkDetails::GetCurrentStateDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 286 · function

```
FText FStateTreeStateLinkDetails::GetCurrentStateDesc() const
```

AST · строки 286–293

```
288 Если (const FStateTreeStateLink* Link = UE::StateTree::PropertyHelpers::GetStructPtr<FStateTreeStateLink>(StructProperty))
290   Возвращает UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), *Link, EStateTreeNodeFormatting::RichText)
292 Возвращает LOCTEXT("MultipleSelected", "Multiple Selected")
```

<a id="sym-747985"></a>

## FStateTreeStateLinkDetails::GetCurrentStateIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 295 · function

```
const FSlateBrush * FStateTreeStateLinkDetails::GetCurrentStateIcon() const
```

AST · строки 295–302

```
297 Если (const FStateTreeStateLink* Link = UE::StateTree::PropertyHelpers::GetStructPtr<FStateTreeStateLink>(StructProperty))
299   Возвращает UE::StateTree::Editor::GetStateLinkIcon(WeakEditorData.Get(), *Link)
301 Возвращает nullptr
```

<a id="sym-747986"></a>

## FStateTreeStateLinkDetails::GetCurrentStateColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 304 · function

```
FSlateColor FStateTreeStateLinkDetails::GetCurrentStateColor() const
```

AST · строки 304–311

```
306 Если (const FStateTreeStateLink* Link = UE::StateTree::PropertyHelpers::GetStructPtr<FStateTreeStateLink>(StructProperty))
308   Возвращает UE::StateTree::Editor::GetStateLinkColor(WeakEditorData.Get(), *Link)
310 Возвращает FSlateColor::UseForeground()
```

<a id="sym-747987"></a>

## FStateTreeStateLinkDetails::IsValidLink

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 313 · function

```
bool FStateTreeStateLinkDetails::IsValidLink() const
```

AST · строки 313–323

```
315 Объявляет — const EStateTreeTransitionType TransitionType = GetTransitionType().Get(EStateTreeTransitionType::Failed);
317 Если (TransitionType == EStateTreeTransitionType::GotoState)
319   Возвращает GetState() != nullptr
322 Возвращает true
```

<a id="sym-747988"></a>

## FStateTreeStateLinkDetails::GetTransitionType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.cpp, строка 325 · function

```
TOptional<EStateTreeTransitionType> FStateTreeStateLinkDetails::GetTransitionType() const
```

AST · строки 325–336

```
327 Если (LinkTypeProperty)
329   Объявляет — uint8 Value;
330   Если (LinkTypeProperty->GetValue(Value) == FPropertyAccess::Success)
332     Возвращает EStateTreeTransitionType(Value)
335 Возвращает TOptional<EStateTreeTransitionType>()
```

<a id="sym-747989"></a>

## FStateTreeStateLinkDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 28 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeStateLinkDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0748.md#sym-747973)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-747990"></a>

## FStateTreeStateLinkDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 31 · prototype

```
void FStateTreeStateLinkDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747974)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-747991"></a>

## FStateTreeStateLinkDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 32 · prototype

```
void FStateTreeStateLinkDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0748.md#sym-747976)

<a id="sym-747992"></a>

## FStateTreeStateLinkDetails::GenerateStatePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 35 · prototype

```
TSharedRef<SWidget> FStateTreeStateLinkDetails::GenerateStatePicker()
```

[Разбор связанной реализации](symbols-0748.md#sym-747977)

<a id="sym-747993"></a>

## FStateTreeStateLinkDetails::GetCurrentStateDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 36 · prototype

```
FText FStateTreeStateLinkDetails::GetCurrentStateDesc() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747984)

<a id="sym-747994"></a>

## FStateTreeStateLinkDetails::GetCurrentStateIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 37 · prototype

```
const FSlateBrush * FStateTreeStateLinkDetails::GetCurrentStateIcon() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747985)

<a id="sym-747995"></a>

## FStateTreeStateLinkDetails::GetCurrentStateColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 38 · prototype

```
FSlateColor FStateTreeStateLinkDetails::GetCurrentStateColor() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747986)

<a id="sym-747996"></a>

## FStateTreeStateLinkDetails::IsValidLink

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 39 · prototype

```
bool FStateTreeStateLinkDetails::IsValidLink() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747987)

<a id="sym-747997"></a>

## FStateTreeStateLinkDetails::GetTransitionType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 40 · prototype

```
TOptional<EStateTreeTransitionType> FStateTreeStateLinkDetails::GetTransitionType() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747988)

<a id="sym-747998"></a>

## FStateTreeStateLinkDetails::OnStateSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 41 · prototype

```
void FStateTreeStateLinkDetails::OnStateSelected(TConstArrayView<FGuid> SelectedStateIDs)
```

[Разбор связанной реализации](symbols-0748.md#sym-747981)

<a id="sym-747999"></a>

## FStateTreeStateLinkDetails::SetTransitionByType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 42 · prototype

```
void FStateTreeStateLinkDetails::SetTransitionByType(const EStateTreeTransitionType TransitionType)
```

[Разбор связанной реализации](symbols-0748.md#sym-747982)

<a id="sym-748000"></a>

## FStateTreeStateLinkDetails::GetState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateLinkDetails.h, строка 43 · prototype

```
const UStateTreeState * FStateTreeStateLinkDetails::GetState() const
```

[Разбор связанной реализации](symbols-0748.md#sym-747983)

