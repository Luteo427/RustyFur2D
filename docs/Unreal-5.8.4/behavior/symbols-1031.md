# Записи 1030001–1031000

[По модулям](README.md) · [Предыдущий том](symbols-1030.md) · [Следующий том](symbols-1032.md)

<a id="sym-1030001"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDeviceProfilePinned,const TWeakObjectPtr<UDeviceProfile> &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeviceProfilePinned,const TWeakObjectPtr<UDeviceProfile> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1030002"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDeviceProfileUnpinned,const TWeakObjectPtr<UDeviceProfile> &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeviceProfileUnpinned,const TWeakObjectPtr<UDeviceProfile> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1030003"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDeviceProfileViewAlone,const TWeakObjectPtr<UDeviceProfile> &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeviceProfileViewAlone,const TWeakObjectPtr<UDeviceProfile> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1030004"></a>

## SDeviceProfileSelectionPanel::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 41 · function

```
SDeviceProfileSelectionPanel::SLATE_BEGIN_ARGS(SDeviceProfileSelectionPanel)
```

AST · строки 41–45

```
42 Инициализирует — : _OnDeviceProfilePinned() , _OnDeviceProfileUnpinned() , _OnDeviceProfileViewAlone()
45 Пустое тело функции.
```

<a id="sym-1030005"></a>

## SDeviceProfileSelectionPanel::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 46 · prototype

```
SDeviceProfileSelectionPanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1030006"></a>

## SDeviceProfileSelectionPanel::~SDeviceProfileSelectionPanel

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 58 · prototype

```
SDeviceProfileSelectionPanel::~SDeviceProfileSelectionPanel()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029998)

Комментарий исходника

```
Destructor.
```

<a id="sym-1030007"></a>

## SDeviceProfileSelectionPanel::OnGenerateWidgetForDeviceProfile

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 67 · prototype

```
TSharedRef<ITableRow> SDeviceProfileSelectionPanel::OnGenerateWidgetForDeviceProfile(TWeakObjectPtr<UDeviceProfile> InDeviceProfile,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029999)

Комментарий исходника

```
Handle generating the device profile widget.

@param InDeviceProfile The selected device profile.
@param OwnerTable The Owner table.
@return The generated widget.
```

<a id="sym-1030008"></a>

## SDeviceProfileSelectionPanel::RegenerateProfileList

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.h, строка 72 · prototype

```
void SDeviceProfileSelectionPanel::RegenerateProfileList()
```

[Разбор связанной реализации](symbols-1030.md#sym-1030000)

Комментарий исходника

```
Regenerate the list view widget when the device profiles are recreated
```

<a id="sym-1030009"></a>

## FDeviceProfileEditorModule::StartupModule

Source/Editor/DeviceProfileEditor/Public/DeviceProfileEditorModule.h, строка 21 · prototype

```
void FDeviceProfileEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029895)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-1030010"></a>

## FDeviceProfileEditorModule::ShutdownModule

Source/Editor/DeviceProfileEditor/Public/DeviceProfileEditorModule.h, строка 23 · prototype

```
void FDeviceProfileEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029896)

<a id="sym-1030011"></a>

## FDeviceProfileEditorModule::SpawnDeviceProfileEditorTab

Source/Editor/DeviceProfileEditor/Public/DeviceProfileEditorModule.h, строка 30 · prototype

```
TSharedRef<SDockTab> FDeviceProfileEditorModule::SpawnDeviceProfileEditorTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029897)

Комментарий исходника

```
Create the slate UI for the Device Profile Editor
```

<a id="sym-1030012"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/DeviceProfileServices/Private/CheckAndroidDeviceProfileCommandlet.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCheckAndroidDeviceProfile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1030013"></a>

## DetermineDeviceMemorySizeBucket

Source/Editor/DeviceProfileServices/Private/CheckAndroidDeviceProfileCommandlet.cpp, строка 37 · function

```
EPlatformMemorySizeBucket DetermineDeviceMemorySizeBucket(int32 TotalPhysicalMemoryGB)
```

AST · строки 37–87

```
39 Объявляет — EPlatformMemorySizeBucket Bucket = EPlatformMemorySizeBucket::Default;
40 Объявляет — static int32 LargestMemoryGB = 0, LargerMemoryGB = 0, DefaultMemoryGB = 0, SmallerMemoryGB = 0, SmallestMemoryGB = 0, TiniestMemoryGB = 0;
41 Объявляет — static bool bTriedPlatformBuckets = false;
42 Если (!bTriedPlatformBuckets)
44   Записывает в bTriedPlatformBuckets значение true
45   Объявляет — FConfigFile EngineConfigFile;
46   Если (FConfigCacheIni::LoadLocalIniFile(EngineConfigFile, TEXT("Engine"), true, TEXT("Android")))
49     Вызывает EngineConfigFile.GetInt(TEXT("PlatformMemoryBuckets"), TEXT("LargestMemoryBucket_MinGB"), LargestMemoryGB)
50     Вызывает EngineConfigFile.GetInt(TEXT("PlatformMemoryBuckets"), TEXT("LargerMemoryBucket_MinGB"), LargerMemoryGB)
51     Вызывает EngineConfigFile.GetInt(TEXT("PlatformMemoryBuckets"), TEXT("DefaultMemoryBucket_MinGB"), DefaultMemoryGB)
52     Вызывает EngineConfigFile.GetInt(TEXT("PlatformMemoryBuckets"), TEXT("SmallerMemoryBucket_MinGB"), SmallerMemoryGB)
53     Вызывает EngineConfigFile.GetInt(TEXT("PlatformMemoryBuckets"), TEXT("SmallestMemoryBucket_MinGB"), SmallestMemoryGB)
54     Вызывает EngineConfigFile.GetInt(TEXT("PlatformMemoryBuckets"), TEXT("TiniestMemoryBucket_MinGB"), TiniestMemoryGB)
59 Если (SmallerMemoryGB > 0)
61   Если (TotalPhysicalMemoryGB >= SmallerMemoryGB)
63     Записывает в Bucket значение EPlatformMemorySizeBucket::Smaller
65   Иначе
65     Если (TotalPhysicalMemoryGB >= SmallestMemoryGB)
67       Записывает в Bucket значение EPlatformMemorySizeBucket::Smallest
69     Иначе
71       Записывает в Bucket значение EPlatformMemorySizeBucket::Tiniest
74 Если (DefaultMemoryGB > 0 && TotalPhysicalMemoryGB >= DefaultMemoryGB)
76   Записывает в Bucket значение EPlatformMemorySizeBucket::Default
78 Если (LargerMemoryGB > 0 && TotalPhysicalMemoryGB >= LargerMemoryGB)
80   Записывает в Bucket значение EPlatformMemorySizeBucket::Larger
82 Если (LargestMemoryGB > 0 && TotalPhysicalMemoryGB >= LargestMemoryGB)
84   Записывает в Bucket значение EPlatformMemorySizeBucket::Largest
86 Возвращает Bucket
```

<a id="sym-1030014"></a>

## UCheckAndroidDeviceProfileCommandlet::Main

Source/Editor/DeviceProfileServices/Private/CheckAndroidDeviceProfileCommandlet.cpp, строка 89 · function

```
int32 UCheckAndroidDeviceProfileCommandlet::Main(const FString & RawCommandLine)
```

AST · строки 89–254

```
91 Объявляет — TArray<FString> Tokens;
92 Объявляет — TArray<FString> Switches;
93 Объявляет — TMap<FString, FString> Params;
94 Вызывает ParseCommandLine(*RawCommandLine, Tokens, Switches, Params)
96 Объявляет — FString ParamDeviceSpecsFolder = Params.FindRef(TEXT("DeviceSpecsFolder"));
97 Объявляет — FString ParamDeviceSpecsFile = Params.FindRef(TEXT("DeviceSpecsFile"));
98 Объявляет — FString ForcedDeviceProfileName = Params.FindRef(TEXT("OverrideDP"));
99 Объявляет — FString OutputFolder = Params.FindRef(TEXT("OutDir"));
101 Объявляет — TArray<FString> DeviceSpecificationFileNames;
102 Если (!ParamDeviceSpecsFolder.IsEmpty())
104   Вызывает IFileManager::Get().FindFiles(DeviceSpecificationFileNames, *(ParamDeviceSpecsFolder / TEXT("*.json")), true, false)
106 Иначе
106   Если (!ParamDeviceSpecsFile.IsEmpty())
108     Вызывает DeviceSpecificationFileNames.Add(ParamDeviceSpecsFile)
111 Объявляет — FName DeviceProfileSelectorModule("AndroidDeviceProfileSelector");
112 Объявляет — IDeviceProfileSelectorModule* AndroidDeviceProfileSelector = FModuleManager::LoadModulePtr<IDeviceProfileSelectorModule>(DeviceProfileSelectorModule);
113 Если (ensure(AndroidDeviceProfileSelector != nullptr))
115   Тело цикла — do
117     Объявляет — TMap<FString, FString> DeviceParameters;
118     Объявляет — FString DeviceName;
119     Объявляет — FString OutputFilename;
120     Если (DeviceSpecificationFileNames.Num())
122       Объявляет — FString DeviceSpecsFile = DeviceSpecificationFileNames.Pop();
123       Объявляет — int32 ExtensionPos;
124       Если (DeviceSpecsFile.FindLastChar(TEXT('.'), ExtensionPos))
126         Записывает в DeviceName значение DeviceSpecsFile.Left(ExtensionPos)
127         Записывает в OutputFilename значение DeviceName
130       Объявляет — FString JsonLocation = ParamDeviceSpecsFolder / DeviceSpecsFile;
131       Вызывает AndroidDeviceProfileSelector->GetDeviceParametersFromJson(JsonLocation, DeviceParameters)
133     Иначе
135       Записывает в DeviceName значение TEXT("[no name]")
136       Вызывает DeviceParameters.Add(TEXT("SRC_GPUFamily"), Params.FindRef(TEXT("GPUFamily")))
137       Вызывает DeviceParameters.Add(TEXT("SRC_GLVersion"), Params.FindRef(TEXT("GLVersion")))
138       Вызывает DeviceParameters.Add(TEXT("SRC_VulkanAvailable"), Params.FindRef(TEXT("VulkanAvailable")))
139       Вызывает DeviceParameters.Add(TEXT("SRC_VulkanVersion"), Params.FindRef(TEXT("VulkanVersion")))
140       Вызывает DeviceParameters.Add(TEXT("SRC_AndroidVersion"), Params.FindRef(TEXT("AndroidVersion")))
141       Вызывает DeviceParameters.Add(TEXT("SRC_DeviceMake"), Tokens.Num() == 2 ? Tokens[0] : Params.FindRef(TEXT("DeviceMake")))
144       Вызывает DeviceParameters.Add(TEXT("SRC_DeviceModel"), Tokens.Num() == 1 ? Tokens[0] : Tokens.Num() == 2 ? Tokens[1] : Params.FindRef(TEXT("DeviceModel")))
148       Вызывает DeviceParameters.Add(TEXT("SRC_DeviceBuildNumber"), Params.FindRef(TEXT("DeviceBuildNumber")))
149       Вызывает DeviceParameters.Add(TEXT("SRC_UsingHoudini"), Params.FindRef(TEXT("UsingHoudini")))
150       Вызывает DeviceParameters.Add(TEXT("SRC_Hardware"), Params.FindRef(TEXT("Hardware")))
151       Вызывает DeviceParameters.Add(TEXT("SRC_Chipset"), Params.FindRef(TEXT("Chipset")))
152       Вызывает DeviceParameters.Add(TEXT("SRC_TotalPhysicalGB"), Params.FindRef(TEXT("TotalPhysicalGB")))
153       Вызывает DeviceParameters.Add(TEXT("SRC_HMDSystemName"), TEXT(""))
154       Вызывает DeviceParameters.Add(TEXT("SRC_SM5Available"), Params.FindRef(TEXT("SM5Available")))
155       Вызывает DeviceParameters.Add(TEXT("SRC_ResolutionX"), Params.FindRef(TEXT("ResolutionX")))
156       Вызывает DeviceParameters.Add(TEXT("SRC_ResolutionY"), Params.FindRef(TEXT("ResolutionY")))
157       Вызывает DeviceParameters.Add(TEXT("SRC_InsetsLeft"), Params.FindRef(TEXT("InsetsLeft")))
158       Вызывает DeviceParameters.Add(TEXT("SRC_InsetsTop"), Params.FindRef(TEXT("InsetsTop")))
159       Вызывает DeviceParameters.Add(TEXT("SRC_InsetsRight"), Params.FindRef(TEXT("InsetsRight")))
160       Вызывает DeviceParameters.Add(TEXT("SRC_InsetsBottom"), Params.FindRef(TEXT("InsetsBottom")))
161       Вызывает DeviceParameters.Add(TEXT("SRC_VKQuality"), Params.FindRef(TEXT("VKQuality")))
163     Вызывает AndroidDeviceProfileSelector->SetSelectorProperties(DeviceParameters)
164     Объявляет — FString ProfileName = ForcedDeviceProfileName.IsEmpty() ? AndroidDeviceProfileSelector->GetDeviceProfileName() : ForcedDeviceProfileName;
165     Объявляет — TArray<FSelectedFragmentProperties> SelectedFragments;
167     Вызывает UE_LOGF(LogCheckAndroidDeviceProfile, Display, "%ls Selected Device Profile: %ls", *DeviceName, *ProfileName)
168     Объявляет — int32 TotalPhysGB = FCString::Atoi(*DeviceParameters.FindChecked(TEXT("SRC_TotalPhysicalGB")));
169     Объявляет — EPlatformMemorySizeBucket MemorySizeBucket = DetermineDeviceMemorySizeBucket(TotalPhysGB);
170     Объявляет — FString PlatformOverride(TEXT("Android"));
171     Объявляет — FString ProfileDescription;
172     Объявляет — UDeviceProfile* Profile = UDeviceProfileManager::Get().FindProfile(ProfileName, false);
173     Объявляет — TArray<FString> CVars;
174     Если (!Profile)
176       Вызывает UE_LOGF(LogCheckAndroidDeviceProfile, Error, "Failed to find requested device profile. %ls requested Device Profile: %ls But could not be found!", *DeviceName, *ProfileName)
178     Иначе
181       Вызывает Profile->SetPreviewMemorySizeBucket(MemorySizeBucket)
183       Вызывает Profile->ClearAllExpandedCVars()
185       Объявляет — TMap<FString, FString> CVarMap = Profile->GetAllExpandedCVars();
187       Перебор — for (auto CVarIt : CVarMap)
189         Вызывает CVars.Add(FString::Printf(TEXT("%s=%s"), *CVarIt.Key, *CVarIt.Value))
191       Записывает в SelectedFragments значение Profile->SelectedFragments
194     Если (!OutputFilename.IsEmpty())
196       Объявляет — TStringBuilder<0> Output;
198       Если (!DeviceName.IsEmpty())
200         Вызывает Output.Appendf(TEXT("Device name : %s\n\n"), *DeviceName)
202       Если (!Profile)
204         Вызывает Output.Appendf(TEXT("Failed to find device profile : %s\n\n"), *ProfileName)
207       Записывает в OutputFilename значение DeviceName + TEXT("_") + DeviceParameters.FindChecked(TEXT("SRC_GPUFamily")) + TEXT("_") + DeviceParameters.FindChecked(TEXT("SRC_TotalPhysicalGB")) + TEXT("GB.txt")
208       Вызывает Output.Appendf(TEXT("AndroidDeviceProfileSelector Params:\n"))
209       Объявляет — TArray<FString> SortedKeys;
210       Вызывает DeviceParameters.GenerateKeyArray(SortedKeys)
212       Перебор — for (const FString& ParamKey : SortedKeys)
214         Вызывает Output.Appendf(TEXT("[%s]=%s\n"), *ParamKey, *DeviceParameters.FindChecked(ParamKey))
216       Вызывает Output.Appendf(TEXT("\nDevice Mem Bucket: %s\n"), LexToString(MemorySizeBucket))
218       Вызывает Output.Appendf(TEXT("\nSelected fragments :\n%s"), SelectedFragments.Num() == 0 ? TEXT("-none-\n") : TEXT(""))
219       Перебор — for (FSelectedFragmentProperties& Fragment : SelectedFragments)
221         Объявляет — FString FragTag;
222         Если (Fragment.Tag != NAME_None)
224           Записывает в FragTag значение TEXT("[") + Fragment.Tag.ToString() + TEXT("]")
226         Вызывает Output.Appendf(TEXT("%s%s : Enabled=%s\n"), *FragTag, *Fragment.Fragment, Fragment.bEnabled ? TEXT("true") : TEXT("false"))
229       Вызывает Output.Appendf(TEXT("\n\nSelected device Profile: %s\nSelected device profile description: %s\n"), *ProfileName, *ProfileDescription)
232       Объявляет — const bool bSortCVars = true;
233       Если (bSortCVars)
235         Вызывает Output.Appendf(TEXT("Sorted "))
236         Вызывает CVars.Sort()
238       Объявляет — FString CVarsOnly = FString::Printf(TEXT("CVars:\n"));
240       Перебор — for (FString& CVar : CVars)
242         Обновляет CVarsOnly операцией += с FString::Printf(TEXT("%s\n"), *CVar)
244       Вызывает Output.Append(CVarsOnly)
245       Вызывает FFileHelper::SaveStringToFile(Output, *(OutputFolder / OutputFilename))
247       Вызывает FFileHelper::SaveStringToFile(CVarsOnly, *(OutputFolder / TEXT("CVarsOnly") / OutputFilename))
115   Условие продолжения — (DeviceSpecificationFileNames.Num())
253 Возвращает 0
```

<a id="sym-1030015"></a>

## FDeviceProfileServicesModule::GetProfileServicesManager

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesModule.cpp, строка 21 · function

```
IDeviceProfileServicesUIManagerRef FDeviceProfileServicesModule::GetProfileServicesManager()
```

AST · строки 21–29

```
23 Если (!DeviceProfileServicesUIManagerSingleton.IsValid())
25   Записывает в DeviceProfileServicesUIManagerSingleton значение MakeShareable(new FDeviceProfileServicesUIManager())
28 Возвращает DeviceProfileServicesUIManagerSingleton.ToSharedRef()
```

<a id="sym-1030016"></a>

## IMPLEMENT_MODULE

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FDeviceProfileServicesModule,DeviceProfileServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1030017"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDeviceProfileServices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1030018"></a>

## FDeviceProfileServicesUIManager::FDeviceProfileServicesUIManager

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 24 · function

```
FDeviceProfileServicesUIManager::FDeviceProfileServicesUIManager()
```

AST · строки 24–29

```
26 Вызывает UDeviceProfileManager::Get().OnManagerUpdated().AddRaw(this, &FDeviceProfileServicesUIManager::HandleRefreshUIData)
27 Вызывает HandleRefreshUIData()
28 Вызывает CreatePlatformMap()
```

<a id="sym-1030019"></a>

## FDeviceProfileServicesUIManager::GetDeviceIconName

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 32 · function

```
const FName FDeviceProfileServicesUIManager::GetDeviceIconName(const FString & DeviceName) const
```

AST · строки 32–43

```
34 Объявляет — FName IconName = NAME_None;
36 Объявляет — const FString* PlatformName = DeviceToPlatformMap.Find( DeviceName );
37 Если ( PlatformName )
39   Записывает в IconName значение GetPlatformIconName( *PlatformName )
42 Возвращает IconName
```

<a id="sym-1030020"></a>

## FDeviceProfileServicesUIManager::GetPlatformList

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 46 · function

```
const TArray<TSharedPtr<FString>> FDeviceProfileServicesUIManager::GetPlatformList()
```

AST · строки 46–49

```
48 Возвращает PlatformList
```

<a id="sym-1030021"></a>

## FDeviceProfileServicesUIManager::GetProfilesByType

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 52 · function

```
void FDeviceProfileServicesUIManager::GetProfilesByType(TArray<UDeviceProfile * > & OutDeviceProfiles,const FString & InType)
```

AST · строки 52–62

```
54 Цикл — for( int32 Idx = 0; Idx < UDeviceProfileManager::Get().Profiles.Num(); Idx++ )
56   Объявляет — UDeviceProfile* CurrentDevice = CastChecked<UDeviceProfile>( UDeviceProfileManager::Get().Profiles[Idx] );
57   Если ( CurrentDevice->DeviceType == InType )
59     Вызывает OutDeviceProfiles.Add( CurrentDevice )
```

<a id="sym-1030022"></a>

## FDeviceProfileServicesUIManager::GetPlatformIconName

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 65 · function

```
const FName FDeviceProfileServicesUIManager::GetPlatformIconName(const FString & PlatformName) const
```

AST · строки 65–73

```
67 Объявляет — const FName* PlatformNameTemp = DeviceTypeToIconMap.Find( PlatformName );
68 Если ( PlatformNameTemp )
70   Возвращает *PlatformNameTemp
72 Возвращает NAME_None
```

<a id="sym-1030023"></a>

## FDeviceProfileServicesUIManager::HandleRefreshUIData

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 76 · function

```
void FDeviceProfileServicesUIManager::HandleRefreshUIData()
```

AST · строки 76–85

```
79 Вызывает DeviceToPlatformMap.Empty()
80 Цикл — for( int32 Idx = 0; Idx < UDeviceProfileManager::Get().Profiles.Num(); Idx++ )
82   Объявляет — UDeviceProfile* CurrentDevice = CastChecked<UDeviceProfile>( UDeviceProfileManager::Get().Profiles[Idx] );
83   Вызывает DeviceToPlatformMap.Add( CurrentDevice->GetName(), CurrentDevice->DeviceType )
```

<a id="sym-1030024"></a>

## FDeviceProfileServicesUIManager::CreatePlatformMap

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 88 · function

```
void FDeviceProfileServicesUIManager::CreatePlatformMap()
```

AST · строки 88–99

```
90 Вызывает PlatformList.Reset()
91 Вызывает DeviceTypeToIconMap.Empty()
93 Объявляет — TArray<ITargetPlatform*> Platforms = GetTargetPlatformManager()->GetTargetPlatforms();
94 Цикл — for (int32 Index = 0; Index < Platforms.Num(); ++Index)
96   Вызывает PlatformList.Add(MakeShareable(new FString(Platforms[Index]->IniPlatformName())))
97   Вызывает DeviceTypeToIconMap.Add( Platforms[Index]->PlatformName(), Platforms[Index]->GetPlatformInfo().GetIconStyleName(EPlatformIconSize::Normal) )
```

<a id="sym-1030025"></a>

## FDeviceProfileServicesUIManager::SetProfile

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.cpp, строка 102 · function

```
void FDeviceProfileServicesUIManager::SetProfile(const FString & DeviceProfileName)
```

AST · строки 102–150

```
105 Если ( DeviceProfileName != TEXT( "Default" ) )
107   Объявляет — const FString INISection = "SelectedProfile";
108   Объявляет — const FString INIKeyBase = "ProfileItem";
109   Объявляет — const int32 MaxItems = 4;
112   Объявляет — TArray< FString > CurItems;
113   Объявляет — FString CurItem;
116   Цикл — for( int32 ItemIdx = 0 ; ItemIdx < MaxItems; ++ItemIdx )
118     Если ( GConfig->GetString( *INISection, *FString::Printf( TEXT("%s%d"), *INIKeyBase, ItemIdx ), CurItem, GEditorPerProjectIni ) )
120       Вызывает CurItems.Add( CurItem )
125   Объявляет — const int32 ItemIndex = CurItems.Find( DeviceProfileName );
126   Если ( ItemIndex != INDEX_NONE )
128     Вызывает CurItems.RemoveAt( ItemIndex )
130   Иначе
130     Если ( CurItems.Num() == MaxItems )
133       Вызывает CurItems.RemoveAt( MaxItems -1 )
137   Вызывает CurItems.Insert( DeviceProfileName, 0 )
140   Вызывает GConfig->EmptySection( *INISection, GEditorPerProjectIni )
143   Цикл — for ( int32 ItemIdx = 0; ItemIdx < CurItems.Num(); ++ItemIdx )
145     Вызывает GConfig->SetString( *INISection, *FString::Printf( TEXT("%s%d"), *INIKeyBase, ItemIdx ), *CurItems[ItemIdx], GEditorPerProjectIni )
148   Вызывает GConfig->Flush( false, GEditorPerProjectIni )
```

<a id="sym-1030026"></a>

## FDeviceProfileServicesUIManager::FDeviceProfileServicesUIManager

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 24 · prototype

```
FDeviceProfileServicesUIManager::FDeviceProfileServicesUIManager()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030018)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1030027"></a>

## FDeviceProfileServicesUIManager::~FDeviceProfileServicesUIManager

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 27 · prototype

```
FDeviceProfileServicesUIManager::~FDeviceProfileServicesUIManager()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1030028"></a>

## FDeviceProfileServicesUIManager::GetDeviceIconName

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 33 · prototype

```
const FName FDeviceProfileServicesUIManager::GetDeviceIconName(const FString & DeviceName) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030019)

<a id="sym-1030029"></a>

## FDeviceProfileServicesUIManager::GetPlatformList

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 34 · prototype

```
const TArray<TSharedPtr<FString>> FDeviceProfileServicesUIManager::GetPlatformList()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030020)

<a id="sym-1030030"></a>

## FDeviceProfileServicesUIManager::GetProfilesByType

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 35 · prototype

```
void FDeviceProfileServicesUIManager::GetProfilesByType(TArray<UDeviceProfile * > & OutDeviceProfiles,const FString & InType)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030021)

<a id="sym-1030031"></a>

## FDeviceProfileServicesUIManager::GetPlatformIconName

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 36 · prototype

```
const FName FDeviceProfileServicesUIManager::GetPlatformIconName(const FString & DeviceName) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030022)

<a id="sym-1030032"></a>

## FDeviceProfileServicesUIManager::SetProfile

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 37 · prototype

```
void FDeviceProfileServicesUIManager::SetProfile(const FString & DeviceProfileName)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030025)

<a id="sym-1030033"></a>

## FDeviceProfileServicesUIManager::CreatePlatformMap

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 42 · prototype

```
void FDeviceProfileServicesUIManager::CreatePlatformMap()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030024)

Комментарий исходника

```
Generates the UI icon list.
```

<a id="sym-1030034"></a>

## FDeviceProfileServicesUIManager::HandleRefreshUIData

Source/Editor/DeviceProfileServices/Private/DeviceProfileServicesUIManager.h, строка 45 · prototype

```
void FDeviceProfileServicesUIManager::HandleRefreshUIData()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030023)

Комментарий исходника

```
Refresh the UI list - rebuild lists.
```

<a id="sym-1030035"></a>

## UCheckAndroidDeviceProfileCommandlet::Main

Source/Editor/DeviceProfileServices/Public/CheckAndroidDeviceProfileCommandlet.h, строка 41 · prototype

```
int32 UCheckAndroidDeviceProfileCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030014)

<a id="sym-1030036"></a>

## IDeviceProfileServicesModule::GetProfileServicesManager

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesModule.h, строка 22 · prototype

```
IDeviceProfileServicesUIManagerRef IDeviceProfileServicesModule::GetProfileServicesManager()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030037"></a>

## IDeviceProfileServicesModule::~IDeviceProfileServicesModule

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesModule.h, строка 27 · prototype

```
IDeviceProfileServicesModule::~IDeviceProfileServicesModule()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1030038"></a>

## IDeviceProfileServicesUIManager::GetDeviceIconName

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesUIManager.h, строка 30 · prototype

```
const FName IDeviceProfileServicesUIManager::GetDeviceIconName(const FString & DeviceName) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030039"></a>

## IDeviceProfileServicesUIManager::GetPlatformList

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesUIManager.h, строка 37 · prototype

```
const TArray<TSharedPtr<FString>> IDeviceProfileServicesUIManager::GetPlatformList()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030040"></a>

## IDeviceProfileServicesUIManager::GetProfilesByType

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesUIManager.h, строка 45 · prototype

```
void IDeviceProfileServicesUIManager::GetProfilesByType(TArray<UDeviceProfile * > & OutDeviceProfiles,const FString & InType)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030041"></a>

## IDeviceProfileServicesUIManager::GetPlatformIconName

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesUIManager.h, строка 53 · prototype

```
const FName IDeviceProfileServicesUIManager::GetPlatformIconName(const FString & DeviceName) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030042"></a>

## IDeviceProfileServicesUIManager::SetProfile

Source/Editor/DeviceProfileServices/Public/IDeviceProfileServicesUIManager.h, строка 60 · prototype

```
void IDeviceProfileServicesUIManager::SetProfile(const FString & DeviceProfileName)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030043"></a>

## FDistCurveEditorCommands::RegisterCommands

Source/Editor/DistCurveEditor/Private/CurveEditorActions.cpp, строка 10 · function

```
void FDistCurveEditorCommands::RegisterCommands()
```

AST · строки 10–39

```
12 Вызывает UI_COMMAND(RemoveCurve, "Remove Curve", "Remove Curve", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(RemoveAllCurves, "Remove All Curves", "Remove All Curves", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(SetTime, "Set Time", "Set Time", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(SetValue, "Set Value", "Set Value", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(SetColor, "Set Color", "Set Color", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(DeleteKeys, "Delete Key", "Delete Key", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ScaleTimes, "Scale All Times", "Scales the times of all points of all visible tracks", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ScaleValues, "Scale All Values", "Scales the values of all points of all visible tracks", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(ScaleSingleCurveTimes, "Scale Curve Times", "Scales the times of all points of this curve & its sub-curves", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(ScaleSingleCurveValues, "Scale Curve Values", "Scales the values of all points of this curve & its sub-curves", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ScaleSingleSubCurveValues, "Scale Sub-Curve Values", "Scales the values of all points of this curve", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(FitHorizontally, "Horizontal", "Fit Horizontally", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(FitVertically, "Vertical", "Fit Vertically", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(Fit, "Fit", "Fit to Selected", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(PanMode, "Pan", "Pan Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
27 Вызывает UI_COMMAND(ZoomMode, "Zoom", "Zoom Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает UI_COMMAND(CurveAuto, "Auto", "Curve Auto", EUserInterfaceActionType::ToggleButton, FInputChord())
29 Вызывает UI_COMMAND(CurveAutoClamped, "Auto/Clamped", "Curve Auto/Clamped", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND(CurveUser, "User", "Curve User", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(CurveBreak, "Break", "Curve Break", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(Linear, "Linear", "Linear", EUserInterfaceActionType::ToggleButton, FInputChord())
33 Вызывает UI_COMMAND(Constant, "Constant", "Constant", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(FlattenTangents, "Flatten", "Flatten Tangents", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(StraightenTangents, "Straighten", "Straighten Tangents", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(ShowAllTangents, "Show All", "ShowAll Tangents", EUserInterfaceActionType::ToggleButton, FInputChord())
37 Вызывает UI_COMMAND(CreateTab, "Create", "Create Tab", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(DeleteTab, "Delete", "Delete Tab", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1030044"></a>

## FDistCurveEditorCommands::FDistCurveEditorCommands

Source/Editor/DistCurveEditor/Private/CurveEditorActions.h, строка 22 · function

```
FDistCurveEditorCommands::FDistCurveEditorCommands()
```

AST · строки 22–25

```
23 Инициализирует — : TCommands<FDistCurveEditorCommands>("CurveEditor", NSLOCTEXT("Contexts", "CurveEditor", "CurveEditor"), NAME_None, FAppStyle::GetAppStyleSetName())
24 Пустое тело функции.
```

<a id="sym-1030045"></a>

## FDistCurveEditorCommands::RegisterCommands

Source/Editor/DistCurveEditor/Private/CurveEditorActions.h, строка 58 · prototype

```
void FDistCurveEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030043)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1030046"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 5 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorLabelProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030047"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 6 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorHideCurveProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030048"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 7 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorKeyProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030049"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 8 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorKeyHandleProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030050"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 9 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorLineProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030051"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 10 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorLabelBkgProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030052"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.cpp, строка 11 · prototype

```
IMPLEMENT_HIT_PROXY(HCurveEditorHideSubCurveProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1030053"></a>

## HCurveEditorLabelProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 14 · prototype

```
HCurveEditorLabelProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030054"></a>

## HCurveEditorLabelProxy::HCurveEditorLabelProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 18 · function

```
HCurveEditorLabelProxy::HCurveEditorLabelProxy(int32 InCurveIndex)
```

AST · строки 18–21

```
18 Инициализирует — : HHitProxy(HPP_UI), CurveIndex(InCurveIndex)
21 Пустое тело функции.
```

<a id="sym-1030055"></a>

## HCurveEditorHideCurveProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 26 · prototype

```
HCurveEditorHideCurveProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030056"></a>

## HCurveEditorHideCurveProxy::HCurveEditorHideCurveProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 30 · function

```
HCurveEditorHideCurveProxy::HCurveEditorHideCurveProxy(int32 InCurveIndex)
```

AST · строки 30–33

```
30 Инициализирует — : HHitProxy(HPP_UI), CurveIndex(InCurveIndex)
33 Пустое тело функции.
```

<a id="sym-1030057"></a>

## HCurveEditorKeyProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 38 · prototype

```
HCurveEditorKeyProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030058"></a>

## HCurveEditorKeyProxy::HCurveEditorKeyProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 44 · function

```
HCurveEditorKeyProxy::HCurveEditorKeyProxy(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

AST · строки 44–49

```
44 Инициализирует — : HHitProxy(HPP_UI), CurveIndex(InCurveIndex), SubIndex(InSubIndex), KeyIndex(InKeyIndex)
49 Пустое тело функции.
```

<a id="sym-1030059"></a>

## HCurveEditorKeyHandleProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 54 · prototype

```
HCurveEditorKeyHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030060"></a>

## HCurveEditorKeyHandleProxy::HCurveEditorKeyHandleProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 61 · function

```
HCurveEditorKeyHandleProxy::HCurveEditorKeyHandleProxy(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex,bool bInArriving)
```

AST · строки 61–67

```
61 Инициализирует — : HHitProxy(HPP_UI), CurveIndex(InCurveIndex), SubIndex(InSubIndex), KeyIndex(InKeyIndex), bArriving(bInArriving)
67 Пустое тело функции.
```

<a id="sym-1030061"></a>

## HCurveEditorLineProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 72 · prototype

```
HCurveEditorLineProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030062"></a>

## HCurveEditorLineProxy::HCurveEditorLineProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 77 · function

```
HCurveEditorLineProxy::HCurveEditorLineProxy(int32 InCurveIndex,int32 InSubIndex)
```

AST · строки 77–81

```
77 Инициализирует — : HHitProxy(HPP_UI), CurveIndex(InCurveIndex), SubIndex(InSubIndex)
81 Пустое тело функции.
```

<a id="sym-1030063"></a>

## HCurveEditorLabelBkgProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 86 · prototype

```
HCurveEditorLabelBkgProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030064"></a>

## HCurveEditorLabelBkgProxy::HCurveEditorLabelBkgProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 87 · function

```
HCurveEditorLabelBkgProxy::HCurveEditorLabelBkgProxy()
```

AST · строки 87–87

```
87 Инициализирует — : HHitProxy(HPP_UI)
87 Пустое тело функции.
```

<a id="sym-1030065"></a>

## HCurveEditorHideSubCurveProxy::DECLARE_HIT_PROXY

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 92 · prototype

```
HCurveEditorHideSubCurveProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1030066"></a>

## HCurveEditorHideSubCurveProxy::HCurveEditorHideSubCurveProxy

Source/Editor/DistCurveEditor/Private/CurveEditorHitProxies.h, строка 97 · function

```
HCurveEditorHideSubCurveProxy::HCurveEditorHideSubCurveProxy(int32 InCurveIndex,int32 InSubCurveIndex)
```

AST · строки 97–101

```
97 Инициализирует — : HHitProxy(HPP_UI), CurveIndex(InCurveIndex), SubCurveIndex(InSubCurveIndex)
101 Пустое тело функции.
```

<a id="sym-1030067"></a>

## FCurveEditorSharedData::FCurveEditorSharedData

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.cpp, строка 13 · function

```
FCurveEditorSharedData::FCurveEditorSharedData(UInterpCurveEdSetup * InEdSetup)
```

AST · строки 13–50

```
14 Инициализирует — : LabelEntryHeight(36)
16 Записывает в EditorOptions значение NewObject<UCurveEdOptions>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UCurveEdOptions::StaticClass(), FName(TEXT("EditorOptions"))))
17 Вызывает check(EditorOptions)
18 Записывает в MinViewRange значение EditorOptions->MinViewRange
19 Записывает в MaxViewRange значение EditorOptions->MaxViewRange
21 Записывает в EdSetup значение InEdSetup
23 Записывает в LabelContentBoxHeight значение 0
25 Записывает в RightClickCurveIndex значение INDEX_NONE
26 Записывает в RightClickCurveSubIndex значение INDEX_NONE
28 Записывает в EdMode значение CEM_Pan
30 Записывает в bShowPositionMarker значение false
31 Записывает в MarkerPosition значение 0.f
32 Записывает в MarkerColor значение FColor::White
34 Записывает в bShowEndMarker значение false
35 Записывает в EndMarkerPosition значение 0.f
37 Записывает в bShowRegionMarker значение false
38 Записывает в RegionStart значение 0.f
39 Записывает в RegionEnd значение 0.f
40 Записывает в RegionFillColor значение FColor(255,255,255,16)
42 Записывает в bShowAllCurveTangents значение false
44 Записывает в NotifyObject значение NULL
46 Записывает в StartIn значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewStartInput
47 Записывает в EndIn значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewEndInput
48 Записывает в StartOut значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewStartOutput
49 Записывает в EndOut значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewEndOutput
```

<a id="sym-1030068"></a>

## FCurveEditorSharedData::~FCurveEditorSharedData

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.cpp, строка 52 · function

```
FCurveEditorSharedData::~FCurveEditorSharedData()
```

AST · строки 52–55

```
53 Пустое тело функции.
```

<a id="sym-1030069"></a>

## FCurveEditorSharedData::SetCurveView

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.cpp, строка 57 · function

```
void FCurveEditorSharedData::SetCurveView(float InStartIn,float InEndIn,float InStartOut,float InEndOut)
```

AST · строки 57–71

```
60 Объявляет — float InSize = InEndIn - InStartIn;
61 Объявляет — float OutSize = InEndOut - InStartOut;
62 Если (InSize < MinViewRange || InSize > MaxViewRange || OutSize < MinViewRange || OutSize > MaxViewRange)
64   Завершает вызов без значения
67 Записывает в StartIn значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewStartInput = InStartIn
68 Записывает в EndIn значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewEndInput = InEndIn
69 Записывает в StartOut значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewStartOutput = InStartOut
70 Записывает в EndOut значение EdSetup->Tabs[ EdSetup->ActiveTab ].ViewEndOutput = InEndOut
```

<a id="sym-1030070"></a>

## FCurveEditorModKey::FCurveEditorModKey

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 39 · function

```
FCurveEditorModKey::FCurveEditorModKey(int32 InCurveIndex,int32 InKeyIndex)
```

AST · строки 39–43

```
41 Записывает в CurveIndex значение InCurveIndex
42 Записывает в KeyIndex значение InKeyIndex
```

<a id="sym-1030071"></a>

## FCurveEditorModKey::operator ==

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 45 · function

```
bool FCurveEditorModKey::operator ==(const FCurveEditorModKey & Other) const
```

AST · строки 45–48

```
47 Возвращает ((CurveIndex == Other.CurveIndex) && (KeyIndex == Other.KeyIndex))
```

<a id="sym-1030072"></a>

## FCurveEditorSelectedKey::FCurveEditorSelectedKey

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 64 · function

```
FCurveEditorSelectedKey::FCurveEditorSelectedKey(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

AST · строки 64–71

```
66 Записывает в CurveIndex значение InCurveIndex
67 Записывает в SubIndex значение InSubIndex
68 Записывает в KeyIndex значение InKeyIndex
69 Записывает в UnsnappedIn значение 0.0f
70 Записывает в UnsnappedOut значение 0.0f
```

<a id="sym-1030073"></a>

## FCurveEditorSelectedKey::operator ==

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 73 · function

```
bool FCurveEditorSelectedKey::operator ==(const FCurveEditorSelectedKey & Other) const
```

AST · строки 73–85

```
75 Если (CurveIndex == Other.CurveIndex && SubIndex == Other.SubIndex && KeyIndex == Other.KeyIndex)
79   Возвращает true
81 Иначе
83   Возвращает false
```

<a id="sym-1030074"></a>

## FCurveEditorSharedData::FCurveEditorSharedData

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 97 · prototype

```
FCurveEditorSharedData::FCurveEditorSharedData(UInterpCurveEdSetup * InEdSetup)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030067)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1030075"></a>

## FCurveEditorSharedData::~FCurveEditorSharedData

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 98 · prototype

```
FCurveEditorSharedData::~FCurveEditorSharedData()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030068)

<a id="sym-1030076"></a>

## FCurveEditorSharedData::SetCurveView

Source/Editor/DistCurveEditor/Private/CurveEditorSharedData.h, строка 101 · prototype

```
void FCurveEditorSharedData::SetCurveView(float StartIn,float EndIn,float StartOut,float EndOut)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030069)

Комментарий исходника

```
Sets up the viewing region
```

<a id="sym-1030077"></a>

## FCurveEditorViewportClient::FCurveEditorViewportClient

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 45 · function

```
FCurveEditorViewportClient::FCurveEditorViewportClient(TWeakPtr<SDistributionCurveEditor> InCurveEditor,TWeakPtr<SCurveEditorViewport> InCurveEditorViewport)
```

AST · строки 45–104

```
46 Инициализирует — : CurveEditorPtr(InCurveEditor) , CurveEditorViewportPtr(InCurveEditorViewport) , LabelWidth(200) , ColorKeyWidth(6) , ZoomSpeed(0.1f) , MouseZoomSpeed(0.015f) , HandleLength(30.f) , FitMargin(0.1f) , CurveDrawRes(5)
56 Вызывает check(CurveEditorPtr.IsValid() && CurveEditorViewportPtr.IsValid())
58 Записывает в SharedData значение CurveEditorPtr.Pin()->GetSharedData()
60 Записывает в LabelOrigin2D.X значение 0
61 Записывает в LabelOrigin2D.Y значение 0
63 Записывает в DragStartMouseX значение 0
64 Записывает в DragStartMouseY значение 0
65 Записывает в OldMouseX значение 0
66 Записывает в OldMouseY значение 0
68 Записывает в bPanning значение false
69 Записывает в bDraggingHandle значение false
70 Записывает в bMouseDown значение false
71 Записывает в bBegunMoving значение false
72 Записывает в MovementAxisLock значение AxisLock_None
73 Записывает в bBoxSelecting значение false
74 Записывает в bKeyAdded значение false
75 Записывает в BoxStartX значение 0
76 Записывает в BoxStartY значение 0
77 Записывает в BoxEndX значение 0
78 Записывает в BoxEndY значение 0
79 Записывает в DistanceDragged значение 0
81 Записывает в BackgroundColor значение SharedData->EditorOptions->BackgroundColor
82 Записывает в LabelColor значение SharedData->EditorOptions->LabelColor
83 Записывает в SelectedLabelColor значение SharedData->EditorOptions->SelectedLabelColor
84 Записывает в GridColor значение SharedData->EditorOptions->GridColor
85 Записывает в GridTextColor значение SharedData->EditorOptions->GridTextColor
86 Записывает в LabelBlockBkgColor значение SharedData->EditorOptions->LabelBlockBkgColor
87 Записывает в SelectedKeyColor значение SharedData->EditorOptions->SelectedKeyColor
89 Записывает в MouseOverCurveIndex значение INDEX_NONE
90 Записывает в MouseOverSubIndex значение INDEX_NONE
91 Записывает в MouseOverKeyIndex значение INDEX_NONE
93 Записывает в HandleCurveIndex значение INDEX_NONE
94 Записывает в HandleSubIndex значение INDEX_NONE
95 Записывает в HandleKeyIndex значение INDEX_NONE
96 Записывает в bHandleArriving значение false
98 Записывает в bSnapToFrames значение false
100 Записывает в bSnapEnabled значение false
101 Записывает в InSnapAmount значение 1.f
103 Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().AddRaw(this, &FCurveEditorViewportClient::HandleWindowDPIScaleChanged)
```

<a id="sym-1030078"></a>

## FCurveEditorViewportClient::~FCurveEditorViewportClient

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 106 · function

```
FCurveEditorViewportClient::~FCurveEditorViewportClient()
```

AST · строки 106–112

```
108 Если (FSlateApplication::IsInitialized())
110   Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().RemoveAll(this)
```

<a id="sym-1030079"></a>

## FCurveEditorViewportClient::Draw

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 114 · function

```
void FCurveEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 114–289

```
116 Если (!CurveEditorPtr.IsValid())
118   Завершает вызов без значения
121 Объявляет — FVector2D ScrollBarPos = GetViewportScrollBarPositions();
123 Вызывает UpdateScrollBars()
125 Записывает в LabelOrigin2D.Y значение -ScrollBarPos.Y
127 Если (Viewport->GetSizeXY().X <= LabelWidth || Viewport->GetSizeXY().Y <= 1)
129   Завершает вызов без значения
132 Вызывает Canvas->Clear(BackgroundColor)
134 Записывает в CurveViewX значение Viewport->GetSizeXY().X - LabelWidth
135 Записывает в CurveViewY значение Viewport->GetSizeXY().Y
137 Записывает в PixelsPerIn значение CurveViewX/(SharedData->EndIn - SharedData->StartIn)
138 Записывает в PixelsPerOut значение CurveViewY/(SharedData->EndOut - SharedData->StartOut)
141 Вызывает DrawGrid(Viewport, Canvas)
144 Если (SharedData->bShowRegionMarker)
146   Объявляет — FIntPoint RegionStartPos = CalcScreenPos(FVector2D(SharedData->RegionStart, 0));
147   Объявляет — FIntPoint RegionEndPos = CalcScreenPos(FVector2D(SharedData->RegionEnd, 0));
149   Вызывает Canvas->DrawTile(RegionStartPos.X, 0, RegionEndPos.X - RegionStartPos.X, CurveViewY, 0.f, 0.f, 1.f, 1.f, SharedData->RegionFillColor)
153 Цикл — for(int32 i=0; i<SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num(); i++)
156   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[i];
157   Если (!CURVEEDENTRY_HIDECURVE(Entry.bHideCurve))
159     Вызывает DrawEntry(Viewport, Canvas, Entry, i)
164 Если (Canvas->IsHitTesting())
166   Вызывает Canvas->SetHitProxy(new HCurveEditorLabelBkgProxy())
168 Вызывает Canvas->DrawTile( 0, 0, LabelWidth, CurveViewY, 0.f, 0.f, 1.f, 1.f, LabelBlockBkgColor,NULL,false)
169 Если (Canvas->IsHitTesting())
171   Вызывает Canvas->SetHitProxy(NULL)
175 Вызывает Canvas->PushRelativeTransform(FTranslationMatrix(FVector(LabelOrigin2D.X,LabelOrigin2D.Y,0)))
176 Объявляет — int32 CurrentKeyY = 0;
177 Цикл — for(int32 i=0; i<SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num(); i++)
180   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[i];
182   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
183   Если (EdInterface)
186     Если (Canvas->IsHitTesting())
188       Вызывает Canvas->SetHitProxy(new HCurveEditorLabelProxy(i))
190     Если (CURVEEDENTRY_SELECTED(Entry.bHideCurve))
192       Вызывает Canvas->DrawTile(0, CurrentKeyY, LabelWidth, SharedData->LabelEntryHeight, 0.f, 0.f, 1.f, 1.f, SelectedLabelColor)
194     Иначе
196       Вызывает Canvas->DrawTile( 0, CurrentKeyY, LabelWidth, SharedData->LabelEntryHeight, 0.f, 0.f, 1.f, 1.f, LabelColor)
198     Вызывает Canvas->DrawTile( 0, CurrentKeyY, ColorKeyWidth, SharedData->LabelEntryHeight, 0.f, 0.f, 1.f, 1.f, Entry.CurveColor)
199     Вызывает Canvas->DrawShadowedString( ColorKeyWidth+3, CurrentKeyY+4, *(Entry.CurveName), GEngine->GetSmallFont(), FLinearColor::White)
201     Если (Canvas->IsHitTesting())
203       Вызывает Canvas->SetHitProxy(NULL)
207     Объявляет — FColor ButtonColor = CURVEEDENTRY_HIDECURVE(Entry.bHideCurve) ? FColor(112,112,112) : FColor(255,200,0);
208     Если (Canvas->IsHitTesting())
210       Вызывает Canvas->SetHitProxy(new HCurveEditorHideCurveProxy(i))
212     Вызывает Canvas->DrawTile( LabelWidth - 12, CurrentKeyY + SharedData->LabelEntryHeight - 12, 8, 8, 0.f, 0.f, 1.f, 1.f, FLinearColor::Black)
213     Вызывает Canvas->DrawTile( LabelWidth - 11, CurrentKeyY + SharedData->LabelEntryHeight - 11, 6, 6, 0.f, 0.f, 1.f, 1.f, ButtonColor)
214     Если (Canvas->IsHitTesting())
216       Вызывает Canvas->SetHitProxy(NULL)
220     Объявляет — int32 SubCurveButtonOffset = 8;
222     Объявляет — int32 NumSubs = EdInterface->GetNumSubCurves();
223     Цикл — for (int32 ii = 0; ii < NumSubs; ii++)
225       Записывает в ButtonColor значение EdInterface->GetSubCurveButtonColor(ii, !!CURVEEDENTRY_HIDESUBCURVE(Entry.bHideCurve, ii))
227       Если (Canvas->IsHitTesting())
229         Вызывает Canvas->SetHitProxy(new HCurveEditorHideSubCurveProxy(i, ii))
231       Вызывает Canvas->DrawTile(SubCurveButtonOffset + 0, CurrentKeyY + SharedData->LabelEntryHeight - 12, 8, 8, 0.f, 0.f, 1.f, 1.f, FLinearColor::Black)
232       Вызывает Canvas->DrawTile(SubCurveButtonOffset + 1, CurrentKeyY + SharedData->LabelEntryHeight - 11, 6, 6, 0.f, 0.f, 1.f, 1.f, ButtonColor)
234       Обновляет SubCurveButtonOffset операцией += с 12
236       Если (Canvas->IsHitTesting())
238         Вызывает Canvas->SetHitProxy(NULL)
243   Обновляет CurrentKeyY операцией += с SharedData->LabelEntryHeight
246   Вызывает Canvas->DrawTile( 0, CurrentKeyY-1, LabelWidth, 1, 0.f, 0.f, 0.f, 0.f, FLinearColor::Black)
249 Вызывает Canvas->PopTransform()
252 Вызывает Canvas->DrawTile( 0, 0, LabelWidth, 1, 0.f, 0.f, 0.f, 0.f, FLinearColor::Black)
255 Вызывает Canvas->DrawTile(LabelWidth, 0, 1, CurveViewY, 0.f, 0.f, 0.f, 0.f, FLinearColor::Black)
258 Если (bBoxSelecting)
260   Объявляет — int32 MinX = FMath::Min(BoxStartX, BoxEndX);
261   Объявляет — int32 MinY = FMath::Min(BoxStartY, BoxEndY);
262   Объявляет — int32 MaxX = FMath::Max(BoxStartX, BoxEndX);
263   Объявляет — int32 MaxY = FMath::Max(BoxStartY, BoxEndY);
264   Объявляет — FCanvasBoxItem BoxItem( FVector2D(MinX, MinY), FVector2D(MaxX-MinX, MaxY-MinY) );
265   Вызывает BoxItem.SetColor( FLinearColor::Red )
266   Вызывает Canvas->DrawItem( BoxItem )
269 Объявляет — FCanvasLineItem LineItem;
270 Если (SharedData->bShowPositionMarker)
272   Объявляет — FIntPoint MarkerScreenPos = CalcScreenPos(FVector2D(SharedData->MarkerPosition, 0));
273   Если (MarkerScreenPos.X >= LabelWidth)
275     Вызывает LineItem.SetColor( SharedData->MarkerColor )
276     Вызывает LineItem.Draw( Canvas, FVector2D(MarkerScreenPos.X, 0), FVector2D(MarkerScreenPos.X, CurveViewY) )
280 Если (SharedData->bShowEndMarker)
282   Объявляет — FIntPoint EndScreenPos = CalcScreenPos(FVector2D(SharedData->EndMarkerPosition, 0));
283   Если (EndScreenPos.X >= LabelWidth)
285     Вызывает LineItem.SetColor( FLinearColor::White )
286     Вызывает LineItem.Draw( Canvas, FVector2D(EndScreenPos.X, 0), FVector2D(EndScreenPos.X, CurveViewY) )
```

<a id="sym-1030080"></a>

## FCurveEditorViewportClient::InputKey

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 291 · function

```
bool FCurveEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 291–699

```
293 Объявляет — bool bHandled = false;
295 Объявляет — FViewport* Viewport = EventArgs.Viewport;
296 Объявляет — const FKey& Key = EventArgs.Key;
297 Объявляет — const EInputEvent Event = EventArgs.Event;
299 Объявляет — bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
300 Объявляет — bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
301 Объявляет — bool bAltDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
303 Объявляет — int32 HitX = Viewport->GetMouseX();
304 Объявляет — int32 HitY = Viewport->GetMouseY();
305 Объявляет — FIntPoint MousePos = FIntPoint(HitX, HitY);
307 Если (Key == EKeys::LeftMouseButton)
309   Записывает в bHandled значение true
311   Если (SharedData->EdMode == FCurveEditorSharedData::CEM_Pan)
313     Если (Event == IE_Pressed)
315       Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(HitX,HitY);
316       Если (HitResult && !ProcessNonGraphHit( HitResult ))
318         Если (HitResult->IsA(HCurveEditorKeyProxy::StaticGetType()))
320           Объявляет — int32 CurveIndex = ((HCurveEditorKeyProxy*)HitResult)->CurveIndex;
321           Объявляет — int32 SubIndex = ((HCurveEditorKeyProxy*)HitResult)->SubIndex;
322           Объявляет — int32 KeyIndex = ((HCurveEditorKeyProxy*)HitResult)->KeyIndex;
324           Если (!bCtrlDown && !bShiftDown)
326             Вызывает SharedData->SelectedKeys.Empty()
329           Если (!bShiftDown)
331             Если (KeyIsInSelection(CurveIndex, SubIndex, KeyIndex))
333               Вызывает RemoveKeyFromSelection(CurveIndex, SubIndex, KeyIndex)
335             Иначе
337               Вызывает AddKeyToSelection(CurveIndex, SubIndex, KeyIndex)
340           Иначе
342             Объявляет — const bool bSelectKeys = !KeyIsInSelection(CurveIndex, SubIndex, KeyIndex);
344             Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[CurveIndex];
345             Если (!CURVEEDENTRY_HIDECURVE(Entry.bHideCurve))
347               Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
348               Если (EdInterface)
350                 Цикл — for (int32 SubIdx = 0; SubIdx < EdInterface->GetNumSubCurves(); SubIdx++)
353                   Если (bSelectKeys)
355                     Вызывает AddKeyToSelection(CurveIndex, SubIdx, KeyIndex)
357                   Иначе
359                     Вызывает RemoveKeyFromSelection(CurveIndex, SubIdx, KeyIndex)
366           Вызывает BeginMoveSelectedKeys()
367           Записывает в bBegunMoving значение true
368           Записывает в MovementAxisLock значение AxisLock_None
370         Иначе
370           Если (HitResult->IsA(HCurveEditorKeyHandleProxy::StaticGetType()))
372             Объявляет — HCurveEditorKeyHandleProxy* HandleProxy = (HCurveEditorKeyHandleProxy*)HitResult;
374             Записывает в HandleCurveIndex значение ((HCurveEditorKeyHandleProxy*)HitResult)->CurveIndex
375             Записывает в HandleSubIndex значение ((HCurveEditorKeyHandleProxy*)HitResult)->SubIndex
376             Записывает в HandleKeyIndex значение ((HCurveEditorKeyHandleProxy*)HitResult)->KeyIndex
377             Записывает в bHandleArriving значение ((HCurveEditorKeyHandleProxy*)HitResult)->bArriving
380             Если (SharedData->NotifyObject)
382               Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[HandleProxy->CurveIndex];
383               Объявляет — TArray<UObject*> CurvesAboutToChange;
384               Вызывает CurvesAboutToChange.Add(Entry.CurveObject)
385               Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
388             Записывает в bDraggingHandle значение true
390           Иначе
390             Если (HitResult->IsA(HCurveEditorLineProxy::StaticGetType()))
392               Если (bCtrlDown)
395                 Объявляет — int32 CurveIndex = ((HCurveEditorLineProxy*)HitResult)->CurveIndex;
396                 Объявляет — int32 SubIndex = ((HCurveEditorLineProxy*)HitResult)->SubIndex;
398                 Объявляет — int32 NewKeyIndex = AddNewKeypoint(CurveIndex, SubIndex, FIntPoint(HitX, HitY));
400                 Вызывает CurveEditorViewportPtr.Pin()->RefreshViewport()
403                 Если (NewKeyIndex != INDEX_NONE)
405                   Вызывает SharedData->SelectedKeys.Empty()
406                   Вызывает AddKeyToSelection(CurveIndex, SubIndex, NewKeyIndex)
407                   Записывает в bKeyAdded значение true
410               Иначе
412                 Записывает в bPanning значение true
416       Иначе
416         Если (bCtrlDown && bAltDown)
418           Записывает в BoxStartX значение BoxEndX = HitX
419           Записывает в BoxStartY значение BoxEndY = HitY
421           Записывает в bBoxSelecting значение true
423         Иначе
423           Если (bCtrlDown)
425             Вызывает BeginMoveSelectedKeys()
426             Записывает в bBegunMoving значение true
427             Записывает в MovementAxisLock значение AxisLock_None
429           Иначе
431             Записывает в bPanning значение true
434       Записывает в DragStartMouseX значение OldMouseX = HitX
435       Записывает в DragStartMouseY значение OldMouseY = HitY
436       Записывает в bMouseDown значение true
437       Записывает в DistanceDragged значение 0
438       Вызывает Viewport->LockMouseToViewport(true)
439       Вызывает Viewport->InvalidateHitProxy()
441     Иначе
441       Если (Event == IE_Released)
443         Если (!bKeyAdded)
445           Если (bBoxSelecting)
447             Объявляет — int32 MinX = FMath::Max(0, FMath::Min(BoxStartX, BoxEndX));
448             Объявляет — int32 MinY = FMath::Max(0, FMath::Min(BoxStartY, BoxEndY));
449             Объявляет — int32 MaxX = FMath::Min(Viewport->GetSizeXY().X - 1, FMath::Max(BoxStartX, BoxEndX));
450             Объявляет — int32 MaxY = FMath::Min(Viewport->GetSizeXY().Y - 1, FMath::Max(BoxStartY, BoxEndY));
451             Объявляет — int32 TestSizeX = MaxX - MinX + 1;
452             Объявляет — int32 TestSizeY = MaxY - MinY + 1;
455             Объявляет — TArray<HHitProxy*> ProxyMap;
456             Вызывает Viewport->GetHitProxyMap(FIntRect(MinX, MinY, MaxX + 1, MaxY + 1), ProxyMap)
458             Объявляет — TArray<FCurveEditorSelectedKey> NewSelection;
461             Цикл — for(int32 Y=0; Y < TestSizeY; Y++)
463               Цикл — for(int32 X=0; X < TestSizeX; X++)
465                 Объявляет — HHitProxy* HitProxy = ProxyMap[Y * TestSizeX + X];
467                 Если (HitProxy && HitProxy->IsA(HCurveEditorKeyProxy::StaticGetType()))
469                   Объявляет — int32 CurveIndex = ((HCurveEditorKeyProxy*)HitProxy)->CurveIndex;
470                   Объявляет — int32 SubIndex = ((HCurveEditorKeyProxy*)HitProxy)->SubIndex;
471                   Объявляет — int32 KeyIndex = ((HCurveEditorKeyProxy*)HitProxy)->KeyIndex;
473                   Вызывает NewSelection.Add(FCurveEditorSelectedKey(CurveIndex, SubIndex, KeyIndex))
479             Если (!bShiftDown)
481               Вызывает SharedData->SelectedKeys.Empty()
485             Цикл — for(int32 i=0; i<NewSelection.Num(); i++)
487               Вызывает AddKeyToSelection(NewSelection[i].CurveIndex, NewSelection[i].SubIndex, NewSelection[i].KeyIndex)
490           Иначе
492             Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(HitX,HitY);
494             Если (!HitResult && DistanceDragged < 4)
496               Вызывает SharedData->SelectedKeys.Empty()
501         Если (bBegunMoving)
503           Вызывает EndMoveSelectedKeys()
504           Записывает в bBegunMoving значение false
507           Записывает в MovementAxisLock значение AxisLock_None
511   Иначе
511     Если (SharedData->EdMode == FCurveEditorSharedData::CEM_Zoom)
513       Если (Event == IE_Pressed)
515         Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(HitX,HitY);
516         Если (HitResult)
518           Вызывает ProcessNonGraphHit( HitResult )
523   Если (Event == IE_Released)
525     Записывает в bMouseDown значение false
526     Записывает в DistanceDragged значение 0
527     Записывает в bPanning значение false
529     Если (bDraggingHandle && SharedData->NotifyObject)
531       Вызывает SharedData->NotifyObject->PostEditCurve()
533     Записывает в bDraggingHandle значение false
534     Записывает в bBoxSelecting значение false
535     Записывает в bKeyAdded значение false
537     Вызывает Viewport->LockMouseToViewport(false)
538     Вызывает Viewport->InvalidateHitProxy()
541 Иначе
541   Если (Key == EKeys::RightMouseButton)
543     Записывает в bHandled значение true
545     Если (Event == IE_Released)
547       Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(HitX,HitY);
548       Если (HitResult)
550         Если (HitResult->IsA(HCurveEditorLabelProxy::StaticGetType()))
552           Записывает в SharedData->RightClickCurveIndex значение ((HCurveEditorLabelProxy*)HitResult)->CurveIndex
554           Вызывает CurveEditorPtr.Pin()->OpenLabelMenu()
556         Иначе
556           Если (HitResult->IsA(HCurveEditorKeyProxy::StaticGetType()))
558             Если (SharedData->EdMode == FCurveEditorSharedData::CEM_Pan)
560               Объявляет — int32 CurveIndex = ((HCurveEditorKeyProxy*)HitResult)->CurveIndex;
561               Объявляет — int32 SubIndex = ((HCurveEditorKeyProxy*)HitResult)->SubIndex;
562               Объявляет — int32 KeyIndex = ((HCurveEditorKeyProxy*)HitResult)->KeyIndex;
564               Если (!KeyIsInSelection(CurveIndex, SubIndex, KeyIndex))
566                 Вызывает SharedData->SelectedKeys.Empty()
567                 Вызывает AddKeyToSelection(CurveIndex, SubIndex, KeyIndex)
570               Вызывает CurveEditorPtr.Pin()->OpenKeyMenu()
573           Иначе
573             Если (HitResult->IsA(HCurveEditorLineProxy::StaticGetType()))
575               Записывает в SharedData->RightClickCurveIndex значение ((HCurveEditorLineProxy*)HitResult)->CurveIndex
576               Записывает в SharedData->RightClickCurveSubIndex значение ((HCurveEditorLineProxy*)HitResult)->SubIndex
578               Вызывает CurveEditorPtr.Pin()->OpenCurveMenu()
581       Иначе
583         Если (SharedData->EdMode != FCurveEditorSharedData::CEM_Zoom)
586           Вызывает CurveEditorPtr.Pin()->OpenGeneralMenu()
591   Иначе
591     Если (((Key == EKeys::MouseScrollDown) || (Key == EKeys::MouseScrollUp && Event == IE_Pressed)) && (Event == IE_Pressed))
593       Записывает в bHandled значение true
596       Объявляет — float Direction = (Key == EKeys::MouseScrollDown) ? -1.0f : 1.0f;
597       Объявляет — float SizeIn = SharedData->EndIn - SharedData->StartIn;
598       Объявляет — float DeltaIn = ZoomSpeed * SizeIn * Direction;
600       Объявляет — float SizeOut = SharedData->EndOut - SharedData->StartOut;
601       Объявляет — float DeltaOut = ZoomSpeed * SizeOut * Direction;
603       Объявляет — float NewStartIn = SharedData->StartIn + DeltaIn;
604       Объявляет — float NewEndIn = SharedData->EndIn - DeltaIn;
605       Объявляет — float NewStartOut = SharedData->StartOut + DeltaOut;
606       Объявляет — float NewEndOut = SharedData->EndOut - DeltaOut;
608       Если (GetDefault<ULevelEditorViewportSettings>()->bCenterZoomAroundCursor)
610         Объявляет — float MouseX = Viewport->GetMouseX()-LabelWidth;
611         Объявляет — float MouseY = Viewport->GetMouseY();
612         Объявляет — float ViewportWidth = Viewport->GetSizeXY().X-LabelWidth;
613         Объявляет — float ViewportHeight = Viewport->GetSizeXY().Y;
614         Вызывает check(ViewportWidth > 0)
615         Вызывает check(ViewportHeight > 0)
620         Объявляет — float OffsetX = ((MouseX / ViewportWidth)-.5f)*2.0f*DeltaIn;
622         Объявляет — float OffsetY = -((MouseY / ViewportHeight)-.5f)*2.0f*DeltaOut;
624         Обновляет NewStartIn операцией += с OffsetX
625         Обновляет NewEndIn операцией += с OffsetX
626         Обновляет NewStartOut операцией += с OffsetY
627         Обновляет NewEndOut операцией += с OffsetY
630       Вызывает SharedData->SetCurveView(NewStartIn, NewEndIn, NewStartOut, NewEndOut)
631       Вызывает Viewport->Invalidate()
633     Иначе
633       Если (Event == IE_Pressed)
635         Если ( Key == EKeys::Platform_Delete )
637           Вызывает CurveEditorPtr.Pin()->OnDeleteKeys()
638           Записывает в bHandled значение true
640         Иначе
640           Если (Key == EKeys::Z && bCtrlDown)
642             Если (SharedData->NotifyObject)
644               Вызывает SharedData->NotifyObject->DesireUndo()
646             Записывает в bHandled значение true
648           Иначе
648             Если (Key == EKeys::Y && bCtrlDown)
650               Если (SharedData->NotifyObject)
652                 Вызывает SharedData->NotifyObject->DesireRedo()
654               Записывает в bHandled значение true
656             Иначе
656               Если (Key == EKeys::Z)
658                 Если (!bBoxSelecting && !bBegunMoving && !bDraggingHandle)
660                   Записывает в SharedData->EdMode значение FCurveEditorSharedData::CEM_Zoom
662                 Записывает в bHandled значение true
664               Иначе
664                 Если ((Key == EKeys::F) && bCtrlDown)
666                   Если (!bBoxSelecting && !bBegunMoving && !bDraggingHandle)
668                     Вызывает CurveEditorPtr.Pin()->OnFit()
670                   Записывает в bHandled значение true
672                 Иначе
675                   Объявляет — UUnrealEdOptions* UnrealEdOptions = GUnrealEd->GetUnrealEdOptions();
677                   Если (UnrealEdOptions)
679                     Объявляет — FString Cmd = UnrealEdOptions->GetExecCommand(Key, bAltDown, bCtrlDown, bShiftDown, TEXT("CurveEditor"));
681                     Если (Cmd.Len())
683                       Вызывает Exec(*Cmd)
684                       Записывает в bHandled значение true
689       Иначе
689         Если (Event == IE_Released)
691           Если (Key == EKeys::Z)
693             Записывает в SharedData->EdMode значение FCurveEditorSharedData::CEM_Pan
694             Записывает в bHandled значение true
698 Возвращает bHandled
```

<a id="sym-1030081"></a>

## FCurveEditorViewportClient::MouseMove

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 701 · function

```
void FCurveEditorViewportClient::MouseMove(FViewport * Viewport,int32 X,int32 Y)
```

AST · строки 701–801

```
703 Объявляет — bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
704 Объявляет — bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
706 Объявляет — int32 DeltaX = OldMouseX - X;
707 Записывает в OldMouseX значение X
709 Объявляет — int32 DeltaY = OldMouseY - Y;
710 Записывает в OldMouseY значение Y
713 Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(X,Y);
714 Если (HitResult && HitResult->IsA(HCurveEditorKeyProxy::StaticGetType()))
716   Записывает в MouseOverCurveIndex значение ((HCurveEditorKeyProxy*)HitResult)->CurveIndex
717   Записывает в MouseOverSubIndex значение ((HCurveEditorKeyProxy*)HitResult)->SubIndex
718   Записывает в MouseOverKeyIndex значение ((HCurveEditorKeyProxy*)HitResult)->KeyIndex
720 Иначе
722   Записывает в MouseOverCurveIndex значение INDEX_NONE
723   Записывает в MouseOverSubIndex значение INDEX_NONE
724   Записывает в MouseOverKeyIndex значение INDEX_NONE
728 Если (SharedData->EdMode == FCurveEditorSharedData::CEM_Pan)
730   Если (bMouseDown)
733     Обновляет DistanceDragged операцией += с (FMath::Abs<int32>(DeltaX) + FMath::Abs<int32>(DeltaY))
736     Объявляет — float DeltaIn = (DeltaX / PixelsPerIn)/GetDPIScale();
737     Объявляет — float DeltaOut = (-DeltaY / PixelsPerOut)/GetDPIScale();
740     Если (bDraggingHandle)
742       Объявляет — FVector2D HandleVal = CalcValuePoint(FIntPoint(X,Y));
743       Вызывает MoveCurveHandle(HandleVal)
745     Иначе
745       Если (bBoxSelecting)
747         Записывает в BoxEndX значение X
748         Записывает в BoxEndY значение Y
750       Иначе
750         Если (bPanning)
752           Вызывает SharedData->SetCurveView(SharedData->StartIn + DeltaIn, SharedData->EndIn + DeltaIn, SharedData->StartOut + DeltaOut, SharedData->EndOut + DeltaOut)
754         Иначе
754           Если (bBegunMoving && DistanceDragged > 4)
758             Если (bShiftDown && MovementAxisLock == AxisLock_None)
761               Если (FMath::Abs(X - DragStartMouseX) > FMath::Abs(Y - DragStartMouseY))
763                 Записывает в MovementAxisLock значение AxisLock_Horizontal
765               Иначе
767                 Записывает в MovementAxisLock значение AxisLock_Vertical
771             Вызывает MoveSelectedKeys( MovementAxisLock == AxisLock_Vertical ? 0 : -DeltaIn, MovementAxisLock == AxisLock_Horizontal ? 0 : -DeltaOut)
778 Иначе
778   Если (SharedData->EdMode == FCurveEditorSharedData::CEM_Zoom)
780     Объявляет — bool bLeftMouseDown = Viewport->KeyState(EKeys::LeftMouseButton);
781     Объявляет — bool bRightMouseDown = Viewport->KeyState(EKeys::RightMouseButton);
783     Объявляет — float ZoomDeltaIn = 0.f;
784     Если (bRightMouseDown)
786       Объявляет — float SizeIn = SharedData->EndIn - SharedData->StartIn;
787       Записывает в ZoomDeltaIn значение MouseZoomSpeed * SizeIn * FMath::Clamp<int32>(DeltaX - DeltaY, -5, 5)
790     Объявляет — float ZoomDeltaOut = 0.f;
791     Если (bLeftMouseDown)
793       Объявляет — float SizeOut = SharedData->EndOut - SharedData->StartOut;
794       Записывает в ZoomDeltaOut значение MouseZoomSpeed * SizeOut * FMath::Clamp<int32>(-DeltaY + DeltaX, -5, 5)
797     Вызывает SharedData->SetCurveView(SharedData->StartIn - ZoomDeltaIn, SharedData->EndIn + ZoomDeltaIn, SharedData->StartOut - ZoomDeltaOut, SharedData->EndOut + ZoomDeltaOut)
800 Вызывает Viewport->InvalidateDisplay()
```

<a id="sym-1030082"></a>

## FCurveEditorViewportClient::CapturedMouseMove

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 803 · function

```
void FCurveEditorViewportClient::CapturedMouseMove(FViewport * Viewport,int32 X,int32 Y)
```

Передаёт управление MouseMove с аргументами Viewport, X, Y. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает MouseMove(Viewport, X, Y)
```

<a id="sym-1030083"></a>

## FCurveEditorViewportClient::InputAxis

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 808 · function

```
bool FCurveEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 808–818

```
810 Если (Args.Key == EKeys::MouseX || Args.Key == EKeys::MouseY)
812   Объявляет — int32 X = Args.Viewport->GetMouseX();
813   Объявляет — int32 Y = Args.Viewport->GetMouseY();
814   Вызывает MouseMove(Args.Viewport, X, Y)
815   Возвращает true
817 Возвращает false
```

<a id="sym-1030084"></a>

## FCurveEditorViewportClient::Exec

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 820 · function

```
void FCurveEditorViewportClient::Exec(const TCHAR * Cmd)
```

AST · строки 820–866

```
822 Объявляет — const TCHAR* Str = Cmd;
824 Если (FParse::Command(&Str, TEXT("CURVEEDITOR")))
826   Если (FParse::Command(&Str, TEXT("ChangeInterpModeAUTO")))
828     Вызывает CurveEditorPtr.Pin()->OnSetTangentType(CIM_CurveAuto)
830   Если (FParse::Command(&Str, TEXT("ChangeInterpModeAUTOCLAMPED")))
832     Вызывает CurveEditorPtr.Pin()->OnSetTangentType(CIM_CurveAutoClamped)
834   Иначе
834     Если (FParse::Command(&Str, TEXT("ChangeInterpModeUSER")))
836       Вызывает CurveEditorPtr.Pin()->OnSetTangentType(CIM_CurveUser)
838     Иначе
838       Если (FParse::Command(&Str, TEXT("ChangeInterpModeBREAK")))
840         Вызывает CurveEditorPtr.Pin()->OnSetTangentType(CIM_CurveBreak)
842       Иначе
842         Если (FParse::Command(&Str, TEXT("ChangeInterpModeLINEAR")))
844           Вызывает CurveEditorPtr.Pin()->OnSetTangentType(CIM_Linear)
846         Иначе
846           Если (FParse::Command(&Str, TEXT("ChangeInterpModeCONSTANT")))
848             Вызывает CurveEditorPtr.Pin()->OnSetTangentType(CIM_Constant)
850           Иначе
850             Если (FParse::Command(&Str, TEXT("FitViewHorizontally")))
852               Вызывает CurveEditorPtr.Pin()->OnFitHorizontally()
854             Иначе
854               Если (FParse::Command(&Str, TEXT("FitViewVertically")))
856                 Вызывает CurveEditorPtr.Pin()->OnFitVertically()
859               Иначе
859                 Если (FParse::Command(&Str, TEXT("FitViewToAll")) || FParse::Command(&Str, TEXT("FitViewToSelected")) || FParse::Command(&Str, TEXT("FitView")))
863                   Вызывает CurveEditorPtr.Pin()->OnFit()
```

<a id="sym-1030085"></a>

## FCurveEditorViewportClient::GetViewportVerticalScrollBarRatio

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 868 · function

```
float FCurveEditorViewportClient::GetViewportVerticalScrollBarRatio() const
```

AST · строки 868–882

```
870 Если (SharedData->LabelContentBoxHeight == 0.0f)
872   Возвращает 1.0f
875 Объявляет — float WidgetHeight = 1.0f;
876 Если (CurveEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
878   Записывает в WidgetHeight значение CurveEditorViewportPtr.Pin()->GetViewport()->GetSizeXY().Y
881 Возвращает WidgetHeight / SharedData->LabelContentBoxHeight
```

<a id="sym-1030086"></a>

## FCurveEditorViewportClient::ProcessNonGraphHit

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 884 · function

```
bool FCurveEditorViewportClient::ProcessNonGraphHit(HHitProxy * HitResult)
```

AST · строки 884–918

```
886 Вызывает check(HitResult)
887 Если (HitResult->IsA(HCurveEditorLabelProxy::StaticGetType()))
890   Если (SharedData->NotifyObject != NULL)
892     Объявляет — const int32 CurveIndex = ((HCurveEditorLabelProxy*)HitResult)->CurveIndex;
894     Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[ SharedData->EdSetup->ActiveTab ].Curves[ CurveIndex ];
896     Вызывает SharedData->NotifyObject->OnCurveLabelClicked(Entry.CurveObject)
898   Возвращает true
900 Иначе
900   Если (HitResult->IsA(HCurveEditorHideCurveProxy::StaticGetType()))
902     Объявляет — int32 CurveIndex = ((HCurveEditorHideCurveProxy*)HitResult)->CurveIndex;
904     Вызывает ToggleCurveHidden(CurveIndex)
905     Возвращает true
907   Иначе
907     Если (HitResult->IsA(HCurveEditorHideSubCurveProxy::StaticGetType()))
909       Объявляет — HCurveEditorHideSubCurveProxy* SubCurveProxy = (HCurveEditorHideSubCurveProxy*)HitResult;
911       Объявляет — int32 CurveIndex = SubCurveProxy->CurveIndex;
912       Объявляет — int32 SubCurveIndex = SubCurveProxy->SubCurveIndex;
914       Вызывает ToggleSubCurveHidden(CurveIndex, SubCurveIndex)
915       Возвращает true
917 Возвращает false
```

<a id="sym-1030087"></a>

## FCurveEditorViewportClient::UpdateScrollBars

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 920 · function

```
void FCurveEditorViewportClient::UpdateScrollBars()
```

AST · строки 920–941

```
922 Записывает в SharedData->LabelContentBoxHeight значение SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num() * SharedData->LabelEntryHeight
924 Если (CurveEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
926   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
927   Объявляет — float VDistFromBottom = CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
929   Если (VRatio < 1.0f)
931     Если (VDistFromBottom < 1.0f)
933       Вызывает CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->SetState(FMath::Clamp(1.0f - VRatio - VDistFromBottom, 0.0f, 1.0f), VRatio)
935     Иначе
937       Вызывает CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->SetState(0.0f, VRatio)
```

<a id="sym-1030088"></a>

## FCurveEditorViewportClient::ChangeViewportScrollBarPosition

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 943 · function

```
void FCurveEditorViewportClient::ChangeViewportScrollBarPosition(EScrollDirection Direction)
```

AST · строки 943–961

```
945 Если (CurveEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
947   Объявляет — float Ratio = GetViewportVerticalScrollBarRatio();
948   Объявляет — float DistFromBottom = CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
949   Объявляет — float OneMinusRatio = 1.0f - Ratio;
950   Объявляет — float Diff = 0.1f * OneMinusRatio;
952   Если (Direction == Scroll_Down)
954     Обновляет Diff операцией *= с -1.0f
957   Вызывает CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->SetState(FMath::Clamp(OneMinusRatio - DistFromBottom + Diff, 0.0f, OneMinusRatio), Ratio)
959   Вызывает CurveEditorViewportPtr.Pin()->RefreshViewport()
```

<a id="sym-1030089"></a>

## FCurveEditorViewportClient::GetViewportScrollBarPositions

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 963 · function

```
FVector2D FCurveEditorViewportClient::GetViewportScrollBarPositions() const
```

AST · строки 963–982

```
965 Объявляет — FVector2D Positions = FVector2D::ZeroVector;
966 Если (CurveEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
968   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
969   Объявляет — float VDistFromBottom = CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
971   Если ((CurveEditorViewportPtr.Pin()->GetVerticalScrollBar()->GetVisibility() == EVisibility::Visible) && VDistFromBottom < 1.0f)
973     Записывает в Positions.Y значение FMath::Clamp(1.0f - VRatio - VDistFromBottom, 0.0f, 1.0f) * SharedData->LabelContentBoxHeight
975   Иначе
977     Записывает в Positions.Y значение 0.0f
981 Возвращает Positions
```

<a id="sym-1030090"></a>

## FCurveEditorViewportClient::DrawEntry

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 984 · function

```
void FCurveEditorViewportClient::DrawEntry(FViewport * Viewport,FCanvas * Canvas,const FCurveEdEntry & Entry,int32 CurveIndex)
```

AST с фрагментами · строки 984–1222

```
986 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
987 Если (!EdInterface)
989   Завершает вызов без значения
992 Объявляет — int32 NumSubs = EdInterface->GetNumSubCurves();
993 Объявляет — int32 NumKeys = EdInterface->GetNumKeys();
995 Объявляет — FCanvasLineItem LineItem;
996 Цикл — for(int32 SubIdx=0; SubIdx<NumSubs; SubIdx++)
998   Если (CURVEEDENTRY_HIDESUBCURVE(Entry.bHideCurve, SubIdx))
1000     Переходит к следующей итерации — continue;
1003   Объявляет — FVector2D OldKey(0.f, 0.f);
1004   Объявляет — FIntPoint OldKeyPos(0, 0);
1007   Цикл — for(int32 KeyIdx=0; KeyIdx<NumKeys; KeyIdx++)
1009     Объявляет — FVector2D NewKey;
1010     Записывает в NewKey.X значение EdInterface->GetKeyIn(KeyIdx)
1011     Записывает в NewKey.Y значение EdInterface->EvalSub(SubIdx, NewKey.X)
1013     Объявляет — FIntPoint NewKeyPos = CalcScreenPos(NewKey);
1016     Объявляет — bool bSectionVisible = true;
1017     Если (NewKey.X < SharedData->StartIn || OldKey.X > SharedData->EndIn)
1019       Записывает в bSectionVisible значение false
1022     Если (KeyIdx>0 && bSectionVisible)
1024       Объявляет — float KeyDiff = NewKey.X - OldKey.X;
1027       Объявляет — float Scalar = 1.0f;
1028       Объявляет — float KeyDiffTemp = KeyDiff;
1029       Цикл с условием — while (FMath::TruncToInt(KeyDiffTemp / Scalar) > 1)
1031         Обновляет Scalar операцией *= с 10.0f
1033       Объявляет — float DrawTrackInRes = CurveDrawRes/PixelsPerIn;
1034       Обновляет DrawTrackInRes операцией *= с Scalar
1035       Объявляет — int32 NumSteps = FMath::CeilToInt(KeyDiff/DrawTrackInRes);
1037       Если (Scalar > 1.0f)
1039         Объявляет — const int32 MinStepsToConsider = 30;
1040         Если (NumSteps < MinStepsToConsider)
1043           Записывает в NumSteps значение MinStepsToConsider
1047       Объявляет — float DrawSubstep = KeyDiff/NumSteps;
1050       Объявляет — FVector2D Old = OldKey;
1051       Объявляет — FIntPoint OldPos = OldKeyPos;
1053       Объявляет — EInterpCurveMode InterpMode = EdInterface->GetKeyInterpMode(KeyIdx-1);
1055       Вызывает LineItem.SetColor( Entry.CurveColor )
1056       Если (Canvas->IsHitTesting())
1056         Вызывает Canvas->SetHitProxy(new HCurveEditorLineProxy(CurveIndex, SubIdx))
1058       Если (InterpMode == CIM_Constant)
1060         Вызывает LineItem.Draw( Canvas, OldKeyPos, FVector2D(NewKeyPos.X, OldKeyPos.Y) )
1061         Вызывает LineItem.Draw( Canvas, FVector2D(NewKeyPos.X, OldKeyPos.Y), NewKeyPos )
1063       Иначе
1063         Если (InterpMode == CIM_Linear && !Entry.bColorCurve)
1065           Вызывает LineItem.Draw( Canvas, OldKeyPos, NewKeyPos )
1067         Иначе
1070           Цикл — for(int32 j=1; j<NumSteps+1; j++)
1072             Объявляет — FVector2D New;
1073             Записывает в New.X значение OldKey.X + j*DrawSubstep
1074             Записывает в New.Y значение EdInterface->EvalSub(SubIdx, New.X)
1076             Объявляет — FColor StepColor = Entry.bColorCurve ? GetLineColor(EdInterface, New.X, !!Entry.bFloatingPointColorCurve) : Entry.CurveColor;
1078             Объявляет — FIntPoint NewPos = CalcScreenPos(New);
1080             Вызывает LineItem.SetColor( StepColor )
1081             Вызывает LineItem.Draw( Canvas, OldPos, NewPos )
1083             Записывает в Old значение New
1084             Записывает в OldPos значение NewPos
1088       Если (Canvas->IsHitTesting())
1088         Вызывает Canvas->SetHitProxy(NULL)
1091     Записывает в OldKey значение NewKey
1092     Записывает в OldKeyPos значение NewKeyPos
1096   Если (Canvas->IsHitTesting())
1096     Вызывает Canvas->SetHitProxy(new HCurveEditorLineProxy(CurveIndex, SubIdx))
1098   Если (NumKeys > 0)
1100     Объявляет — float RangeStart, RangeEnd;
1101     Вызывает EdInterface->GetInRange(RangeStart, RangeEnd)
1103     Если (RangeStart > SharedData->StartIn)
1105       Объявляет — FVector2D FirstKey;
1106       Записывает в FirstKey.X значение RangeStart
1107       Записывает в FirstKey.Y значение EdInterface->GetKeyOut(SubIdx, 0)
1109       Объявляет — FColor StepColor = Entry.bColorCurve ? GetLineColor(EdInterface, RangeStart, !!Entry.bFloatingPointColorCurve) : Entry.CurveColor;
1110       Объявляет — FIntPoint FirstKeyPos = CalcScreenPos(FirstKey);
1112       Вызывает LineItem.SetColor( StepColor )
1113       Вызывает LineItem.Draw( Canvas, FVector2D(LabelWidth, FirstKeyPos.Y), FirstKeyPos )
1117     Если (RangeEnd < SharedData->EndIn)
1119       Объявляет — FVector2D LastKey;
1120       Записывает в LastKey.X значение RangeEnd
1121       Записывает в LastKey.Y значение EdInterface->GetKeyOut(SubIdx, NumKeys-1)
1121       Операция — ;
1123       Объявляет — FColor StepColor = Entry.bColorCurve ? GetLineColor(EdInterface, RangeEnd, !!Entry.bFloatingPointColorCurve) : Entry.CurveColor;
1124       Объявляет — FIntPoint LastKeyPos = CalcScreenPos(LastKey);
1126       Вызывает LineItem.SetColor( StepColor )
1127       Вызывает LineItem.Draw( Canvas, LastKeyPos, FVector2D(LabelWidth+CurveViewX, LastKeyPos.Y) )
1130   Иначе
1132     Объявляет — FIntPoint OriginPos = CalcScreenPos(FVector2D::ZeroVector);
1133     Вызывает LineItem.SetColor( Entry.CurveColor )
1134     Вызывает LineItem.Draw( Canvas, FVector2D(LabelWidth, OriginPos.Y), FVector2D(LabelWidth+CurveViewX, OriginPos.Y) )
1137   Если (Canvas->IsHitTesting())
1137     Вызывает Canvas->SetHitProxy(NULL)
1140   Цикл — for(int32 KeyIdx=0; KeyIdx<NumKeys; KeyIdx++)
1142     Объявляет — FVector2D NewKey;
1143     Записывает в NewKey.X значение EdInterface->GetKeyIn(KeyIdx)
1144     Записывает в NewKey.Y значение EdInterface->GetKeyOut(SubIdx, KeyIdx)
1146     Объявляет — FIntPoint NewKeyPos = CalcScreenPos(NewKey);
1148     Объявляет — FCurveEditorSelectedKey TestKey(CurveIndex, SubIdx, KeyIdx);
1149     Объявляет — bool bSelectedKey = SharedData->SelectedKeys.Contains(TestKey);
1150     Объявляет — FColor BorderColor = EdInterface->GetKeyColor(SubIdx, KeyIdx, Entry.CurveColor);
1151     Объявляет — FColor CenterColor = bSelectedKey ? SelectedKeyColor.ToFColor(true) : Entry.CurveColor;
1153     Если (Canvas->IsHitTesting())
1153       Вызывает Canvas->SetHitProxy(new HCurveEditorKeyProxy(CurveIndex, SubIdx, KeyIdx))
1154     Вызывает Canvas->DrawTile( NewKeyPos.X-3, NewKeyPos.Y-3, 7, 7, 0.f, 0.f, 1.f, 1.f, BorderColor)
1155     Вызывает Canvas->DrawTile( NewKeyPos.X-2, NewKeyPos.Y-2, 5, 5, 0.f, 0.f, 1.f, 1.f, CenterColor)
1156     Если (Canvas->IsHitTesting())
1156       Вызывает Canvas->SetHitProxy(NULL)
1159     Если (bSelectedKey || SharedData->bShowAllCurveTangents)
1161       Объявляет — float ArriveTangent, LeaveTangent;
1162       Вызывает EdInterface->GetTangents(SubIdx, KeyIdx, ArriveTangent, LeaveTangent)
1164       Объявляет — EInterpCurveMode PrevMode = (KeyIdx > 0) ? EdInterface->GetKeyInterpMode(KeyIdx-1) : EInterpCurveMode(255);
1165       Объявляет — EInterpCurveMode NextMode = (KeyIdx < NumKeys-1) ? EdInterface->GetKeyInterpMode(KeyIdx) : EInterpCurveMode(255);
1168       Если (PrevMode == CIM_CurveAuto || PrevMode == CIM_CurveAutoClamped || PrevMode == CIM_CurveUser || PrevMode == CIM_CurveBreak)
1170         Объявляет — FVector2D HandleDir = CalcTangentDir((PixelsPerOut/PixelsPerIn) * ArriveTangent);
1172         Объявляет — FIntPoint HandlePos;
1173         Записывает в HandlePos.X значение NewKeyPos.X - FMath::RoundToInt(HandleDir.X * HandleLength)
1174         Записывает в HandlePos.Y значение NewKeyPos.Y - FMath::RoundToInt(HandleDir.Y * HandleLength)
1175         Вызывает LineItem.SetColor( FLinearColor::White )
1176         Вызывает LineItem.Draw( Canvas, NewKeyPos, HandlePos )
1179         Если (Canvas->IsHitTesting())
1179           Вызывает Canvas->SetHitProxy(new HCurveEditorKeyHandleProxy(CurveIndex, SubIdx, KeyIdx, true))
1180         Вызывает Canvas->DrawTile(HandlePos.X - 2, HandlePos.Y - 2, 5, 5, 0.f, 0.f, 1.f, 1.f, FColor::White)
1181         Если (Canvas->IsHitTesting())
1181           Вызывает Canvas->SetHitProxy(NULL)
1185       Если (NextMode == CIM_CurveAuto || NextMode == CIM_CurveAutoClamped || NextMode == CIM_CurveUser || NextMode == CIM_CurveBreak)
1187         Объявляет — FVector2D HandleDir = CalcTangentDir((PixelsPerOut/PixelsPerIn) * LeaveTangent);
1189         Объявляет — FIntPoint HandlePos;
1190         Записывает в HandlePos.X значение NewKeyPos.X + FMath::RoundToInt(HandleDir.X * HandleLength)
1191         Записывает в HandlePos.Y значение NewKeyPos.Y + FMath::RoundToInt(HandleDir.Y * HandleLength)
1193         Вызывает LineItem.SetColor( FLinearColor::White )
1194         Вызывает LineItem.Draw( Canvas, NewKeyPos, HandlePos )
1196         Если (Canvas->IsHitTesting())
1196           Вызывает Canvas->SetHitProxy(new HCurveEditorKeyHandleProxy(CurveIndex, SubIdx, KeyIdx, false))
1197         Вызывает Canvas->DrawTile(HandlePos.X - 2, HandlePos.Y - 2, 5, 5, 0.f, 0.f, 1.f, 1.f, FColor::White)
1198         Если (Canvas->IsHitTesting())
1198           Вызывает Canvas->SetHitProxy(NULL)
1203     Если (CurveIndex == MouseOverCurveIndex && SubIdx == MouseOverSubIndex && KeyIdx == MouseOverKeyIndex)
1207       Объявляет — FString KeyComment;
1208       Если (bSnapToFrames)
1210         Записывает в KeyComment значение FString::Printf(TEXT("(%" INT64_FMT "f,%3.2f)"), FMath::RoundToInt(NewKey.X/InSnapAmount), NewKey.Y)
1212       Иначе
1214         Записывает в KeyComment значение FString::Printf(TEXT("(%3.2f,%3.2f)"), NewKey.X, NewKey.Y)
1217       Объявляет — FCanvasTextItem TextItem( FVector2D(NewKeyPos.X + 5, NewKeyPos.Y - 5), FText::FromString(KeyComment), GEditor->GetSmallFont(), GridTextColor );
1218       Вызывает Canvas->DrawItem( TextItem )
```

<a id="sym-1030091"></a>

## CurveEditor::GetGridSpacing

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1226 · function

```
float CurveEditor::GetGridSpacing(int32 GridNum)
```

AST · строки 1226–1236

```
1228 Если (GridNum & 0x01)
1230   Возвращает FMath::Pow( 10.f, 0.5f*((float)(GridNum-1)) + 1.f )
1232 Иначе
1234   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(GridNum)) + 1.f )
```

<a id="sym-1030092"></a>

## CurveEditor::CalculateBestFrameStep

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1239 · function

```
uint32 CurveEditor::CalculateBestFrameStep(float SnapAmount,float PixelsPerSec,float MinPixelsPerGrid)
```

AST · строки 1239–1280

```
1241 Объявляет — uint32 FrameRate = FMath::CeilToInt(1.0f / SnapAmount);
1242 Объявляет — uint32 FrameStep = 1;
1245 Объявляет — uint32 MinFrameStep = FrameRate;
1246 Объявляет — uint32 i = 2;
1247 Цикл с условием — while ( i < MinFrameStep )
1249   Если ( MinFrameStep % i == 0 )
1251     Обновляет MinFrameStep операцией /= с i
1252     Записывает в i значение 1
1254   Операция — i++
1258 Цикл с условием — while ( FrameStep * SnapAmount * PixelsPerSec < MinPixelsPerGrid )
1260   Операция — FrameStep++
1261   Если ( FrameStep < FrameRate )
1264     Цикл с условием — while ( !(FrameStep % MinFrameStep == 0 && FrameRate % FrameStep == 0) )
1266       Операция — FrameStep++
1269   Иначе
1272     Цикл с условием — while ( FrameStep % FrameRate != 0 )
1274       Операция — FrameStep++
1279 Возвращает FrameStep
```

<a id="sym-1030093"></a>

## FCurveEditorViewportClient::DrawGrid

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1283 · function

```
void FCurveEditorViewportClient::DrawGrid(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 1283–1414

```
1286 Объявляет — int32 MinPixelsPerInGrid = 35;
1287 Объявляет — int32 MinPixelsPerOutGrid = 25;
1289 Объявляет — float MinGridSpacing = 0.001f;
1290 Объявляет — int32 GridNum = 0;
1292 Объявляет — float InGridSpacing = MinGridSpacing;
1293 Цикл с условием — while(InGridSpacing * PixelsPerIn < MinPixelsPerInGrid)
1295   Записывает в InGridSpacing значение MinGridSpacing * CurveEditor::GetGridSpacing(GridNum)
1296   Операция — GridNum++
1299 Записывает в GridNum значение 0
1301 Объявляет — float OutGridSpacing = MinGridSpacing;
1302 Цикл с условием — while(OutGridSpacing * PixelsPerOut < MinPixelsPerOutGrid)
1304   Записывает в OutGridSpacing значение MinGridSpacing * CurveEditor::GetGridSpacing(GridNum)
1305   Операция — GridNum++
1308 Объявляет — int32 XL, YL;
1309 Вызывает StringSize(GEngine->GetSmallFont(), XL, YL, TEXT("0123456789"))
1313 Объявляет — uint32 FrameStep = 1;
1314 Объявляет — uint32 AuxFrameStep = 1;
1316 Если (bSnapToFrames)
1318   Записывает в InGridSpacing значение InSnapAmount
1319   Записывает в FrameStep значение CurveEditor::CalculateBestFrameStep(InSnapAmount, PixelsPerIn, MinPixelsPerInGrid)
1320   Записывает в AuxFrameStep значение CurveEditor::CalculateBestFrameStep(InSnapAmount, PixelsPerIn, 6)
1323 Объявляет — const static FLinearColor NormalLine(FColor(80, 80, 80));
1324 Объявляет — const static FLinearColor ImportantLine(FColor(110, 110, 110));
1327 Объявляет — FCanvasLineItem LineItem;
1328 Объявляет — int32 InNum = FMath::FloorToInt(SharedData->StartIn/InGridSpacing);
1329 Цикл с условием — while(InNum * InGridSpacing < SharedData->EndIn)
1331   Объявляет — FLinearColor LineColor = GridColor;
1334   Если (bSnapToFrames)
1336     Записывает в LineColor значение NormalLine
1337     Если (InNum % FrameStep == 0)
1339       Записывает в LineColor значение ImportantLine
1345   Объявляет — FIntPoint GridPos = CalcScreenPos(FVector2D(InNum * InGridSpacing, 0.f));
1346   Если (!bSnapToFrames || (FMath::Abs(InNum) % AuxFrameStep == 0))
1348     Вызывает LineItem.SetColor( LineColor )
1349     Вызывает LineItem.Draw( Canvas, FVector2D(GridPos.X, 0), FVector2D(GridPos.X, CurveViewY) )
1351   Операция — InNum++
1355 Объявляет — int32 OutNum = FMath::FloorToInt(SharedData->StartOut/OutGridSpacing);
1356 Цикл с условием — while(OutNum*OutGridSpacing < SharedData->EndOut)
1358   Объявляет — FIntPoint GridPos = CalcScreenPos(FVector2D(0.f, OutNum*OutGridSpacing));
1359   Вызывает LineItem.SetColor( GridColor )
1360   Вызывает LineItem.Draw( Canvas, FVector2D(LabelWidth, GridPos.Y), FVector2D(LabelWidth + CurveViewX, GridPos.Y) )
1361   Операция — OutNum++
1366 Объявляет — FIntPoint OriginPos = CalcScreenPos(FVector2D::ZeroVector);
1368 Вызывает LineItem.Draw( Canvas, FVector2D(LabelWidth, OriginPos.Y), FVector2D(LabelWidth+CurveViewX, OriginPos.Y) )
1369 Вызывает LineItem.Draw( Canvas, FVector2D(OriginPos.X, 0), FVector2D(OriginPos.X, CurveViewY) )
1372 Объявляет — FCanvasTextItem TextItem( FVector2D::ZeroVector, FText::GetEmpty(), GEditor->GetSmallFont(), GridTextColor );
1374 Записывает в InNum значение FMath::FloorToInt(SharedData->StartIn/InGridSpacing)
1375 Цикл с условием — while(InNum*InGridSpacing < SharedData->EndIn)
1378   Объявляет — FIntPoint GridPos = CalcScreenPos(FVector2D(InNum*InGridSpacing, 0.f));
1381   Если (!bSnapToFrames || FMath::Abs(InNum) % FrameStep == 0)
1383     Объявляет — FString Label;
1384     Если (bSnapToFrames)
1387       Записывает в Label значение FString::Printf(TEXT("%d"), InNum)
1389     Иначе
1392       Записывает в Label значение FString::Printf(TEXT("%3.2f"), InNum*InGridSpacing)
1394     Записывает в TextItem.Text значение FText::FromString( Label )
1395     Вызывает Canvas->DrawItem( TextItem, GridPos.X + 2, CurveViewY - YL - 2 )
1397   Операция — InNum++
1402 Записывает в OutNum значение FMath::FloorToInt(SharedData->StartOut/OutGridSpacing)
1403 Цикл с условием — while(OutNum*OutGridSpacing < SharedData->EndOut)
1405   Объявляет — FIntPoint GridPos = CalcScreenPos(FVector2D(0.f, OutNum*OutGridSpacing));
1406   Если (GridPos.Y < CurveViewY - YL)
1408     Объявляет — FString ScaleLabel = FString::Printf(TEXT("%3.2f"), OutNum*OutGridSpacing);
1409     Записывает в TextItem.Text значение FText::FromString( ScaleLabel )
1410     Вызывает Canvas->DrawItem( TextItem, LabelWidth + 2, GridPos.Y - YL - 2 )
1412   Операция — OutNum++
```

<a id="sym-1030094"></a>

## FCurveEditorViewportClient::CalcScreenPos

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1416 · function

```
FIntPoint FCurveEditorViewportClient::CalcScreenPos(const FVector2D & Val)
```

AST · строки 1416–1422

```
1418 Объявляет — FIntPoint Result;
1419 Записывает в Result.X значение LabelWidth + ((Val.X - SharedData->StartIn) * PixelsPerIn)
1420 Записывает в Result.Y значение CurveViewY - ((Val.Y - SharedData->StartOut) * PixelsPerOut)
1421 Возвращает Result
```

<a id="sym-1030095"></a>

## FCurveEditorViewportClient::CalcValuePoint

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1424 · function

```
FVector2D FCurveEditorViewportClient::CalcValuePoint(const FVector2D & Pos)
```

AST · строки 1424–1430

```
1426 Объявляет — FVector2D Result;
1427 Записывает в Result.X значение SharedData->StartIn + ((Pos.X - LabelWidth) / PixelsPerIn)
1428 Записывает в Result.Y значение SharedData->StartOut + ((CurveViewY - Pos.Y) / PixelsPerOut)
1429 Возвращает Result
```

<a id="sym-1030096"></a>

## FCurveEditorViewportClient::GetLineColor

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1432 · function

```
FColor FCurveEditorViewportClient::GetLineColor(FCurveEdInterface * EdInterface,float InVal,bool bFloatingPointColor)
```

AST · строки 1432–1485

```
1434 Объявляет — FColor StepColor;
1436 Объявляет — int32 NumSubs = EdInterface->GetNumSubCurves();
1437 Если (NumSubs == 3)
1439   Если (bFloatingPointColor == true)
1441     Объявляет — float Value;
1443     Записывает в Value значение EdInterface->EvalSub(0, InVal)
1444     Обновляет Value операцией *= с 255.f
1445     Записывает в StepColor.R значение FMath::RoundToInt(FMath::Clamp<float>(Value, 0.f, 255.f))
1446     Записывает в Value значение EdInterface->EvalSub(1, InVal)
1447     Обновляет Value операцией *= с 255.f
1448     Записывает в StepColor.G значение FMath::RoundToInt(FMath::Clamp<float>(Value, 0.f, 255.f))
1449     Записывает в Value значение EdInterface->EvalSub(2, InVal)
1450     Обновляет Value операцией *= с 255.f
1451     Записывает в StepColor.B значение FMath::RoundToInt(FMath::Clamp<float>(Value, 0.f, 255.f))
1453   Иначе
1455     Записывает в StepColor.R значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->EvalSub(0, InVal), 0.f, 255.f))
1456     Записывает в StepColor.G значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->EvalSub(1, InVal), 0.f, 255.f))
1457     Записывает в StepColor.B значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->EvalSub(2, InVal), 0.f, 255.f))
1459   Записывает в StepColor.A значение 255
1461 Иначе
1461   Если (NumSubs == 1)
1463     Если (bFloatingPointColor == true)
1465       Объявляет — float Value;
1467       Записывает в Value значение EdInterface->EvalSub(0, InVal)
1468       Обновляет Value операцией *= с 255.f
1469       Записывает в StepColor.R значение FMath::RoundToInt(FMath::Clamp<float>(Value, 0.f, 255.f))
1471     Иначе
1473       Записывает в StepColor.R значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->EvalSub(0, InVal), 0.f, 255.f))
1475     Записывает в StepColor.G значение StepColor.R
1476     Записывает в StepColor.B значение StepColor.R
1477     Записывает в StepColor.A значение 255
1479   Иначе
1481     Записывает в StepColor значение FColor(0,0,0)
1484 Возвращает StepColor
```

<a id="sym-1030097"></a>

## FCurveEditorViewportClient::CalcTangentDir

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1487 · function

```
FVector2D FCurveEditorViewportClient::CalcTangentDir(float Tangent)
```

AST · строки 1487–1491

```
1489 Объявляет — const float Angle = FMath::Atan(Tangent);
1490 Возвращает FVector2D(FMath::Cos(Angle), -FMath::Sin(Angle))
```

<a id="sym-1030098"></a>

## FCurveEditorViewportClient::CalcTangent

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1493 · function

```
float FCurveEditorViewportClient::CalcTangent(const FVector2D & HandleDelta)
```

AST · строки 1493–1498

```
1497 Возвращает HandleDelta.Y / FMath::Max<double>(HandleDelta.X, KINDA_SMALL_NUMBER)
```

<a id="sym-1030099"></a>

## FCurveEditorViewportClient::AddNewKeypoint

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1500 · function

```
int32 FCurveEditorViewportClient::AddNewKeypoint(int32 InCurveIndex,int32 InSubIndex,const FIntPoint & ScreenPos)
```

AST · строки 1500–1530

```
1502 Вызывает check(InCurveIndex >= 0 && InCurveIndex < SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num())
1504 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[InCurveIndex];
1505 Объявляет — FVector2D NewKeyVal = CalcValuePoint(FVector2D(ScreenPos) / GetDPIScale());
1506 Объявляет — float NewKeyIn = SnapIn(NewKeyVal.X);
1508 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1510 Объявляет — int32 NewKeyIndex = INDEX_NONE;
1511 Если (EdInterface)
1514   Если (SharedData->NotifyObject)
1516     Объявляет — TArray<UObject*> CurvesAboutToChange;
1517     Вызывает CurvesAboutToChange.Add(Entry.CurveObject)
1518     Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
1521   Записывает в NewKeyIndex значение EdInterface->CreateNewKey(NewKeyIn)
1522   Вызывает EdInterface->SetKeyInterpMode(NewKeyIndex, CIM_CurveAutoClamped)
1524   Если (SharedData->NotifyObject)
1526     Вызывает SharedData->NotifyObject->PostEditCurve()
1529 Возвращает NewKeyIndex
```

<a id="sym-1030100"></a>

## FCurveEditorViewportClient::MoveSelectedKeys

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1532 · function

```
void FCurveEditorViewportClient::MoveSelectedKeys(float DeltaIn,float DeltaOut)
```

AST · строки 1532–1636

```
1536 Объявляет — TArray<FCurveEditorModKey> MovedInKeys;
1538 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
1540   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[i];
1542   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
1543   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1546   Если (FMath::Abs<float>(DeltaOut) > 0.f)
1548     Обновляет SelKey.UnsnappedOut операцией += с DeltaOut
1549     Объявляет — float NewOut = SelKey.UnsnappedOut;
1552     Если (Entry.bColorCurve && (Entry.bFloatingPointColorCurve == false))
1554       Записывает в NewOut значение FMath::Clamp<float>(NewOut, 0.f, 255.9f)
1556     Если (Entry.bClamp)
1558       Записывает в NewOut значение FMath::Clamp<float>(NewOut, Entry.ClampLow, Entry.ClampHigh)
1560     Вызывает EdInterface->SetKeyOut(SelKey.SubIndex, SelKey.KeyIndex, NewOut)
1563   Объявляет — FCurveEditorModKey KeyToTest(SelKey.CurveIndex, SelKey.KeyIndex);
1567   Если (FMath::Abs<float>(DeltaIn) > 0.f && !MovedInKeys.Contains(KeyToTest))
1569     Обновляет SelKey.UnsnappedIn операцией += с DeltaIn
1570     Объявляет — float NewIn = SnapIn(SelKey.UnsnappedIn);
1572     Объявляет — int32 OldKeyIndex = SelKey.KeyIndex;
1573     Объявляет — int32 NewKeyIndex = EdInterface->SetKeyIn(SelKey.KeyIndex, NewIn);
1574     Записывает в SelKey.KeyIndex значение NewKeyIndex
1577     Объявляет — int32 KeyMove = NewKeyIndex - OldKeyIndex;
1578     Если (KeyMove > 0)
1580       Цикл — for(int32 j=0; j<SharedData->SelectedKeys.Num(); j++)
1582         Если (j == i)
1583           Переходит к следующей итерации — continue;
1585         Объявляет — FCurveEditorSelectedKey& TestKey = SharedData->SelectedKeys[j];
1586         Если (TestKey.CurveIndex == SelKey.CurveIndex && TestKey.KeyIndex > OldKeyIndex && TestKey.KeyIndex <= NewKeyIndex)
1590           Операция — TestKey.KeyIndex--
1593         Иначе
1593           Если (TestKey.CurveIndex == SelKey.CurveIndex && TestKey.KeyIndex == OldKeyIndex)
1596             Вызывает check(TestKey.SubIndex != SelKey.SubIndex)
1597             Записывает в TestKey.KeyIndex значение NewKeyIndex
1601     Иначе
1601       Если (KeyMove < 0)
1603         Цикл — for(int32 j=0; j<SharedData->SelectedKeys.Num(); j++)
1605           Если (j == i)
1606             Переходит к следующей итерации — continue;
1608           Объявляет — FCurveEditorSelectedKey& TestKey = SharedData->SelectedKeys[j];
1609           Если (TestKey.CurveIndex == SelKey.CurveIndex && TestKey.KeyIndex < OldKeyIndex && TestKey.KeyIndex >= NewKeyIndex)
1613             Операция — TestKey.KeyIndex++
1616           Иначе
1616             Если (TestKey.CurveIndex == SelKey.CurveIndex && TestKey.KeyIndex == OldKeyIndex)
1619               Вызывает check(TestKey.SubIndex != SelKey.SubIndex)
1620               Записывает в TestKey.KeyIndex значение NewKeyIndex
1626     Записывает в KeyToTest.KeyIndex значение NewKeyIndex
1627     Вызывает MovedInKeys.Add(KeyToTest)
1632 Если (SharedData->NotifyObject)
1634   Вызывает SharedData->NotifyObject->MovedKey()
```

<a id="sym-1030101"></a>

## FCurveEditorViewportClient::MoveCurveHandle

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1638 · function

```
void FCurveEditorViewportClient::MoveCurveHandle(const FVector2D & NewHandleVal)
```

AST · строки 1638–1688

```
1640 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[HandleCurveIndex];
1641 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1642 Вызывает check(EdInterface)
1644 Объявляет — FVector2D KeyVal;
1645 Записывает в KeyVal.X значение EdInterface->GetKeyIn(HandleKeyIndex)
1646 Записывает в KeyVal.Y значение EdInterface->GetKeyOut(HandleSubIndex, HandleKeyIndex)
1649 Объявляет — FVector2D HandleDelta = NewHandleVal - KeyVal;
1652 Если (bHandleArriving)
1654   Обновляет HandleDelta операцией *= с -1.f
1657 Объявляет — float NewTangent = CalcTangent(HandleDelta);
1659 Объявляет — float ArriveTangent, LeaveTangent;
1660 Вызывает EdInterface->GetTangents(HandleSubIndex, HandleKeyIndex, ArriveTangent, LeaveTangent)
1663 Объявляет — EInterpCurveMode InterpMode = EdInterface->GetKeyInterpMode(HandleKeyIndex);
1664 Если (InterpMode == CIM_CurveAuto || InterpMode == CIM_CurveAutoClamped)
1666   Вызывает EdInterface->SetKeyInterpMode(HandleKeyIndex, CIM_CurveUser)
1670 Если (InterpMode != CIM_CurveBreak)
1672   Записывает в ArriveTangent значение NewTangent
1673   Записывает в LeaveTangent значение NewTangent
1675 Иначе
1677   Если (bHandleArriving)
1679     Записывает в ArriveTangent значение NewTangent
1681   Иначе
1683     Записывает в LeaveTangent значение NewTangent
1687 Вызывает EdInterface->SetTangents(HandleSubIndex, HandleKeyIndex, ArriveTangent, LeaveTangent)
```

<a id="sym-1030102"></a>

## FCurveEditorViewportClient::AddKeyToSelection

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1690 · function

```
void FCurveEditorViewportClient::AddKeyToSelection(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

AST · строки 1690–1696

```
1692 Если (!KeyIsInSelection(InCurveIndex, InSubIndex, InKeyIndex))
1694   Вызывает SharedData->SelectedKeys.Add(FCurveEditorSelectedKey(InCurveIndex, InSubIndex, InKeyIndex))
```

<a id="sym-1030103"></a>

## FCurveEditorViewportClient::RemoveKeyFromSelection

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1698 · function

```
void FCurveEditorViewportClient::RemoveKeyFromSelection(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

AST · строки 1698–1710

```
1700 Объявляет — FCurveEditorSelectedKey TestKey(InCurveIndex, InSubIndex, InKeyIndex);
1702 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
1704   Если (SharedData->SelectedKeys[i] == TestKey)
1706     Вызывает SharedData->SelectedKeys.RemoveAt(i)
1707     Завершает вызов без значения
```

<a id="sym-1030104"></a>

## FCurveEditorViewportClient::KeyIsInSelection

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1712 · function

```
bool FCurveEditorViewportClient::KeyIsInSelection(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

AST · строки 1712–1725

```
1714 Объявляет — FCurveEditorSelectedKey TestKey(InCurveIndex, InSubIndex, InKeyIndex);
1716 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
1718   Если (SharedData->SelectedKeys[i] == TestKey)
1720     Возвращает true
1724 Возвращает false
```

<a id="sym-1030105"></a>

## FCurveEditorViewportClient::SetInSnap

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1727 · function

```
void FCurveEditorViewportClient::SetInSnap(bool bEnabled,float SnapAmount,bool bInSnapToFrames)
```

AST · строки 1727–1732

```
1729 Записывает в bSnapEnabled значение bEnabled
1730 Записывает в InSnapAmount значение SnapAmount
1731 Записывает в bSnapToFrames значение bInSnapToFrames
```

<a id="sym-1030106"></a>

## FCurveEditorViewportClient::UpdateViewportClientWindowDPIScale

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1734 · function

```
float FCurveEditorViewportClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 1734–1747

```
1736 Объявляет — float DPIScale = 1.f;
1737 Если (CurveEditorViewportPtr.IsValid())
1739   Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(CurveEditorViewportPtr.Pin().ToSharedRef());
1740   Если (WidgetWindow.IsValid())
1742     Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
1746 Возвращает DPIScale
```

<a id="sym-1030107"></a>

## FCurveEditorViewportClient::SnapIn

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1749 · function

```
float FCurveEditorViewportClient::SnapIn(float InValue)
```

AST · строки 1749–1759

```
1751 Если (bSnapEnabled)
1753   Возвращает InSnapAmount * FMath::RoundToFloat(InValue/InSnapAmount)
1755 Иначе
1757   Возвращает InValue
```

<a id="sym-1030108"></a>

## FCurveEditorViewportClient::BeginMoveSelectedKeys

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1761 · function

```
void FCurveEditorViewportClient::BeginMoveSelectedKeys()
```

AST · строки 1761–1787

```
1763 Объявляет — TArray<UObject*> CurvesAboutToChange;
1765 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
1767   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[i];
1769   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
1770   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1771   Вызывает check(EdInterface)
1773   Записывает в SharedData->SelectedKeys[i].UnsnappedIn значение EdInterface->GetKeyIn(SelKey.KeyIndex)
1774   Записывает в SharedData->SelectedKeys[i].UnsnappedOut значение EdInterface->GetKeyOut(SelKey.SubIndex, SelKey.KeyIndex)
1777   Если (Entry.CurveObject)
1779     Вызывает CurvesAboutToChange.AddUnique(Entry.CurveObject)
1783 Если (SharedData->NotifyObject)
1785   Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
```

<a id="sym-1030109"></a>

## FCurveEditorViewportClient::EndMoveSelectedKeys

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1789 · function

```
void FCurveEditorViewportClient::EndMoveSelectedKeys()
```

AST · строки 1789–1795

```
1791 Если (SharedData->NotifyObject)
1793   Вызывает SharedData->NotifyObject->PostEditCurve()
```

<a id="sym-1030110"></a>

## FCurveEditorViewportClient::ToggleCurveHidden

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1797 · function

```
void FCurveEditorViewportClient::ToggleCurveHidden(int32 InCurveIndex)
```

AST · строки 1797–1815

```
1799 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[InCurveIndex];
1800 Вызывает CURVEEDENTRY_TOGGLE_HIDECURVE(Entry.bHideCurve)
1803 Объявляет — int32 i=0;
1804 Цикл с условием — while(i<SharedData->SelectedKeys.Num())
1806   Если (SharedData->SelectedKeys[i].CurveIndex == InCurveIndex)
1808     Вызывает SharedData->SelectedKeys.RemoveAt(i)
1810   Иначе
1812     Операция — i++
```

<a id="sym-1030111"></a>

## FCurveEditorViewportClient::ToggleSubCurveHidden

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1817 · function

```
void FCurveEditorViewportClient::ToggleSubCurveHidden(int32 InCurveIndex,int32 InSubCurveIndex)
```

AST · строки 1817–1822

```
1819 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[InCurveIndex];
1820 Вызывает check(InSubCurveIndex < 6)
1821 Вызывает CURVEEDENTRY_TOGGLE_HIDESUBCURVE(Entry.bHideCurve, InSubCurveIndex)
```

<a id="sym-1030112"></a>

## FCurveEditorViewportClient::HandleWindowDPIScaleChanged

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.cpp, строка 1824 · function

```
void FCurveEditorViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> InWindow)
```

AST · строки 1824–1831

```
1826 Вызывает RequestUpdateDPIScale()
1827 Если (CurveEditorViewportPtr.IsValid())
1829   Вызывает CurveEditorViewportPtr.Pin()->RefreshViewport()
```

<a id="sym-1030113"></a>

## FCurveEditorViewportClient::FCurveEditorViewportClient

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 33 · prototype

```
FCurveEditorViewportClient::FCurveEditorViewportClient(TWeakPtr<SDistributionCurveEditor> InCurveEditor,TWeakPtr<SCurveEditorViewport> InCurveEditorViewport)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030077)

Комментарий исходника

```
Constructor
```

<a id="sym-1030114"></a>

## FCurveEditorViewportClient::Draw

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 37 · prototype

```
void FCurveEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030079)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-1030115"></a>

## FCurveEditorViewportClient::InputKey

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 38 · prototype

```
bool FCurveEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030080)

<a id="sym-1030116"></a>

## FCurveEditorViewportClient::MouseMove

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 39 · prototype

```
void FCurveEditorViewportClient::MouseMove(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030081)

<a id="sym-1030117"></a>

## FCurveEditorViewportClient::CapturedMouseMove

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 40 · prototype

```
void FCurveEditorViewportClient::CapturedMouseMove(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030082)

<a id="sym-1030118"></a>

## FCurveEditorViewportClient::InputAxis

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 41 · prototype

```
bool FCurveEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030083)

<a id="sym-1030119"></a>

## FCurveEditorViewportClient::Exec

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 44 · prototype

```
void FCurveEditorViewportClient::Exec(const TCHAR * Cmd)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030084)

Комментарий исходника

```
Exec handler
```

<a id="sym-1030120"></a>

## FCurveEditorViewportClient::GetViewportVerticalScrollBarRatio

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 47 · prototype

```
float FCurveEditorViewportClient::GetViewportVerticalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030085)

Комментарий исходника

```
Returns the ratio of the size of the particle emitters to the size of the viewport
```

<a id="sym-1030121"></a>

## FCurveEditorViewportClient::SetInSnap

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 50 · prototype

```
void FCurveEditorViewportClient::SetInSnap(bool bEnabled,float SnapAmount,bool bInSnapToFrames)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030105)

Комментарий исходника

```
Set snap behavior
```

<a id="sym-1030122"></a>

## FCurveEditorViewportClient::UpdateViewportClientWindowDPIScale

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 53 · prototype

```
float FCurveEditorViewportClient::UpdateViewportClientWindowDPIScale() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030106)

Комментарий исходника

```
FViewport interface
```

<a id="sym-1030123"></a>

## FCurveEditorViewportClient::ProcessNonGraphHit

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 64 · prototype

```
bool FCurveEditorViewportClient::ProcessNonGraphHit(HHitProxy * HitResult)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030086)

Комментарий исходника

```
Checks to see if the hit was on a non-graph element and processes
```

<a id="sym-1030124"></a>

## FCurveEditorViewportClient::UpdateScrollBars

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 67 · prototype

```
void FCurveEditorViewportClient::UpdateScrollBars()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030087)

Комментарий исходника

```
Updates the states of the scrollbars
```

<a id="sym-1030125"></a>

## FCurveEditorViewportClient::ChangeViewportScrollBarPosition

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 70 · prototype

```
void FCurveEditorViewportClient::ChangeViewportScrollBarPosition(EScrollDirection Direction)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030088)

Комментарий исходника

```
Changes the position of the vertical scrollbar (on a mouse scrollwheel event)
```

<a id="sym-1030126"></a>

## FCurveEditorViewportClient::GetViewportScrollBarPositions

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 73 · prototype

```
FVector2D FCurveEditorViewportClient::GetViewportScrollBarPositions() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030089)

Комментарий исходника

```
Returns the positions of the scrollbars relative to the Particle Particles
```

<a id="sym-1030127"></a>

## FCurveEditorViewportClient::DrawEntry

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 76 · prototype

```
void FCurveEditorViewportClient::DrawEntry(FViewport * Viewport,FCanvas * Canvas,const FCurveEdEntry & Entry,int32 CurveIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030090)

Комментарий исходника

```
Drawing utils
```

<a id="sym-1030128"></a>

## FCurveEditorViewportClient::DrawGrid

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 77 · prototype

```
void FCurveEditorViewportClient::DrawGrid(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030093)

<a id="sym-1030129"></a>

## FCurveEditorViewportClient::CalcScreenPos

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 80 · prototype

```
FIntPoint FCurveEditorViewportClient::CalcScreenPos(const FVector2D & Val)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030094)

Комментарий исходника

```
Helper methods
```

<a id="sym-1030130"></a>

## FCurveEditorViewportClient::CalcValuePoint

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 81 · prototype

```
FVector2D FCurveEditorViewportClient::CalcValuePoint(const FVector2D & Pos)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030095)

<a id="sym-1030131"></a>

## FCurveEditorViewportClient::GetLineColor

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 82 · prototype

```
FColor FCurveEditorViewportClient::GetLineColor(FCurveEdInterface * EdInterface,float InVal,bool bFloatingPointColor)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030096)

<a id="sym-1030132"></a>

## FCurveEditorViewportClient::CalcTangentDir

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 83 · prototype

```
FVector2D FCurveEditorViewportClient::CalcTangentDir(float Tangent)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030097)

<a id="sym-1030133"></a>

## FCurveEditorViewportClient::CalcTangent

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 84 · prototype

```
float FCurveEditorViewportClient::CalcTangent(const FVector2D & HandleDelta)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030098)

<a id="sym-1030134"></a>

## FCurveEditorViewportClient::SnapIn

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 85 · prototype

```
float FCurveEditorViewportClient::SnapIn(float InValue)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030107)

<a id="sym-1030135"></a>

## FCurveEditorViewportClient::AddNewKeypoint

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 88 · prototype

```
int32 FCurveEditorViewportClient::AddNewKeypoint(int32 InCurveIndex,int32 InSubIndex,const FIntPoint & ScreenPos)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030099)

Комментарий исходника

```
Adds a new key
```

<a id="sym-1030136"></a>

## FCurveEditorViewportClient::AddKeyToSelection

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 91 · prototype

```
void FCurveEditorViewportClient::AddKeyToSelection(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030102)

Комментарий исходника

```
Add/remove a key to/from the selection
```

<a id="sym-1030137"></a>

## FCurveEditorViewportClient::RemoveKeyFromSelection

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 92 · prototype

```
void FCurveEditorViewportClient::RemoveKeyFromSelection(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030103)

<a id="sym-1030138"></a>

## FCurveEditorViewportClient::KeyIsInSelection

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 95 · prototype

```
bool FCurveEditorViewportClient::KeyIsInSelection(int32 InCurveIndex,int32 InSubIndex,int32 InKeyIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030104)

Комментарий исходника

```
Returns true if the specified key is currently selected
```

<a id="sym-1030139"></a>

## FCurveEditorViewportClient::BeginMoveSelectedKeys

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 98 · prototype

```
void FCurveEditorViewportClient::BeginMoveSelectedKeys()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030108)

Комментарий исходника

```
Handles keys being moved by the user
```

<a id="sym-1030140"></a>

## FCurveEditorViewportClient::MoveSelectedKeys

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 99 · prototype

```
void FCurveEditorViewportClient::MoveSelectedKeys(float DeltaIn,float DeltaOut)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030100)

<a id="sym-1030141"></a>

## FCurveEditorViewportClient::EndMoveSelectedKeys

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 100 · prototype

```
void FCurveEditorViewportClient::EndMoveSelectedKeys()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030109)

<a id="sym-1030142"></a>

## FCurveEditorViewportClient::MoveCurveHandle

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 103 · prototype

```
void FCurveEditorViewportClient::MoveCurveHandle(const FVector2D & NewHandleVal)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030101)

Комментарий исходника

```
Handles keys being moved by the user
```

<a id="sym-1030143"></a>

## FCurveEditorViewportClient::ToggleCurveHidden

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 106 · prototype

```
void FCurveEditorViewportClient::ToggleCurveHidden(int32 InCurveIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030110)

Комментарий исходника

```
Hide/show curves
```

<a id="sym-1030144"></a>

## FCurveEditorViewportClient::ToggleSubCurveHidden

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 107 · prototype

```
void FCurveEditorViewportClient::ToggleSubCurveHidden(int32 InCurveIndex,int32 InSubCurveIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030111)

<a id="sym-1030145"></a>

## FCurveEditorViewportClient::HandleWindowDPIScaleChanged

Source/Editor/DistCurveEditor/Private/CurveEditorViewportClient.h, строка 109 · prototype

```
void FCurveEditorViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030112)

<a id="sym-1030146"></a>

## FDistributionCurveEditorModule::FDistributionCurveEditorModule

Source/Editor/DistCurveEditor/Private/DistCurveEditorModule.cpp, строка 21 · function

```
FDistributionCurveEditorModule::FDistributionCurveEditorModule()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1030147"></a>

## FDistributionCurveEditorModule::StartupModule

Source/Editor/DistCurveEditor/Private/DistCurveEditorModule.cpp, строка 26 · function

```
void FDistributionCurveEditorModule::StartupModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1030148"></a>

## FDistributionCurveEditorModule::ShutdownModule

Source/Editor/DistCurveEditor/Private/DistCurveEditorModule.cpp, строка 31 · function

```
void FDistributionCurveEditorModule::ShutdownModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1030149"></a>

## FDistributionCurveEditorModule::CreateCurveEditorWidget

Source/Editor/DistCurveEditor/Private/DistCurveEditorModule.cpp, строка 35 · function

```
TSharedRef<IDistributionCurveEditor> FDistributionCurveEditorModule::CreateCurveEditorWidget(UInterpCurveEdSetup * EdSetup,FCurveEdNotifyInterface * NotifyObject)
```

AST · строки 35–38

```
37 Возвращает CreateCurveEditorWidget(EdSetup, NotifyObject, IDistributionCurveEditor::FCurveEdOptions())
```

<a id="sym-1030150"></a>

## FDistributionCurveEditorModule::CreateCurveEditorWidget

Source/Editor/DistCurveEditor/Private/DistCurveEditorModule.cpp, строка 40 · function

```
TSharedRef<IDistributionCurveEditor> FDistributionCurveEditorModule::CreateCurveEditorWidget(UInterpCurveEdSetup * EdSetup,FCurveEdNotifyInterface * NotifyObject,IDistributionCurveEditor::FCurveEdOptions Options)
```

AST · строки 40–44

```
42 Объявляет — TSharedRef<IDistributionCurveEditor> Widget = SNew(SDistributionCurveEditor).EdSetup(EdSetup).NotifyObject(NotifyObject).CurveEdOptions(Options);
43 Возвращает Widget
```

<a id="sym-1030151"></a>

## IMPLEMENT_MODULE

Source/Editor/DistCurveEditor/Private/DistCurveEditorModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FDistributionCurveEditorModule,DistCurveEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1030152"></a>

## SCurveEditorViewport::~SCurveEditorViewport

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 20 · function

```
SCurveEditorViewport::~SCurveEditorViewport()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1030153"></a>

## SCurveEditorViewport::Construct

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 24 · function

```
void SCurveEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 24–69

```
26 Записывает в CurveEditorPtr значение InArgs._CurveEditor
28 Объявляет — bool bAlwaysShowScrollbar = InArgs._CurveEdOptions.bAlwaysShowScrollbar;
30 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ShowEffectWhenDisabled(false) ] ] +SHorizontalBox::Slot() .AutoWidth() [ bAlwaysShowScrollbar ? ( SAssignNew(ViewportVerticalScrollBar, SScrollBar) .AlwaysShowScrollbar(true) .OnUserScrolled(this, &SCurveEditorViewport::OnViewportVerticalScrollBarScrolled) ) : ( SAssignNew(ViewportVerticalScrollBar, SScrollBar) .Visibility(this, &SCurveEditorViewport::GetViewportVerticalScrollBarVisibility) .OnUserScrolled(this, &SCurveEditorViewport::OnViewportVerticalScrollBarScrolled) ) ] ]
63 Записывает в ViewportClient значение MakeShareable(new FCurveEditorViewportClient(CurveEditorPtr, SharedThis(this)))
65 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
67 Записывает в PrevViewportHeight значение 0
68 Вызывает AdjustScrollBar()
```

<a id="sym-1030154"></a>

## SCurveEditorViewport::RefreshViewport

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 71 · function

```
void SCurveEditorViewport::RefreshViewport()
```

AST · строки 71–75

```
73 Вызывает Viewport->Invalidate()
74 Вызывает Viewport->InvalidateDisplay()
```

<a id="sym-1030155"></a>

## SCurveEditorViewport::SetVerticalScrollBarPosition

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 77 · function

```
void SCurveEditorViewport::SetVerticalScrollBarPosition(float Position)
```

AST · строки 77–82

```
79 Объявляет — float Ratio = ViewportClient->GetViewportVerticalScrollBarRatio();
80 Объявляет — float MaxOffset = (Ratio < 1.0f)? 1.0f - Ratio: 0.0f;
81 Вызывает OnViewportVerticalScrollBarScrolled(MaxOffset * Position)
```

<a id="sym-1030156"></a>

## SCurveEditorViewport::AdjustScrollBar

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 84 · function

```
void SCurveEditorViewport::AdjustScrollBar()
```

Передаёт управление OnViewportVerticalScrollBarScrolled с аргументами 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 84–88

```
87 Вызывает OnViewportVerticalScrollBarScrolled(0.0f)
```

<a id="sym-1030157"></a>

## SCurveEditorViewport::GetViewport

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 90 · function

```
TSharedPtr<FSceneViewport> SCurveEditorViewport::GetViewport() const
```

AST · строки 90–93

```
92 Возвращает Viewport
```

<a id="sym-1030158"></a>

## SCurveEditorViewport::GetViewportClient

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 95 · function

```
TSharedPtr<FCurveEditorViewportClient> SCurveEditorViewport::GetViewportClient() const
```

AST · строки 95–98

```
97 Возвращает ViewportClient
```

<a id="sym-1030159"></a>

## SCurveEditorViewport::GetViewportWidget

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 100 · function

```
TSharedPtr<SViewport> SCurveEditorViewport::GetViewportWidget() const
```

AST · строки 100–103

```
102 Возвращает ViewportWidget
```

<a id="sym-1030160"></a>

## SCurveEditorViewport::GetVerticalScrollBar

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 105 · function

```
TSharedPtr<SScrollBar> SCurveEditorViewport::GetVerticalScrollBar() const
```

AST · строки 105–108

```
107 Возвращает ViewportVerticalScrollBar
```

<a id="sym-1030161"></a>

## SCurveEditorViewport::Tick

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 110 · function

```
void SCurveEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 110–119

```
113 Объявляет — const int32 CurrentHeight = AllottedGeometry.GetLocalSize().Y;
114 Если (CurrentHeight != PrevViewportHeight)
116   Записывает в PrevViewportHeight значение CurrentHeight
117   Вызывает AdjustScrollBar()
```

<a id="sym-1030162"></a>

## SCurveEditorViewport::GetViewportVerticalScrollBarVisibility

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 121 · function

```
EVisibility SCurveEditorViewport::GetViewportVerticalScrollBarVisibility() const
```

AST · строки 121–124

```
123 Возвращает (ViewportClient->GetViewportVerticalScrollBarRatio() < 1.0f)? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-1030163"></a>

## SCurveEditorViewport::OnViewportVerticalScrollBarScrolled

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.cpp, строка 126 · function

```
void SCurveEditorViewport::OnViewportVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 126–133

```
128 Объявляет — float Ratio = ViewportClient->GetViewportVerticalScrollBarRatio();
129 Объявляет — float MaxOffset = (Ratio < 1.0f)? 1.0f - Ratio: 0.0f;
130 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
131 Вызывает ViewportVerticalScrollBar->SetState(InScrollOffsetFraction, Ratio)
132 Вызывает RefreshViewport()
```

<a id="sym-1030164"></a>

## SCurveEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 26 · function

```
SCurveEditorViewport::SLATE_BEGIN_ARGS(SCurveEditorViewport)
```

AST · строки 26–28

```
27 Инициализирует — : _CurveEdOptions(IDistributionCurveEditor::FCurveEdOptions())
28 Пустое тело функции.
```

<a id="sym-1030165"></a>

## SCurveEditorViewport::SLATE_ARGUMENT

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 30 · prototype

```
SCurveEditorViewport::SLATE_ARGUMENT(TWeakPtr<SDistributionCurveEditor>,CurveEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1030166"></a>

## SCurveEditorViewport::Construct

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 38 · prototype

```
void SCurveEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030153)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1030167"></a>

## SCurveEditorViewport::RefreshViewport

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 41 · prototype

```
void SCurveEditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030154)

Комментарий исходника

```
Refreshes the viewport
```

<a id="sym-1030168"></a>

## SCurveEditorViewport::IsVisible

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 44 · prototype

```
bool SCurveEditorViewport::IsVisible() const
```

Комментарий исходника

```
Returns true if the viewport is visible
```

<a id="sym-1030169"></a>

## SCurveEditorViewport::SetVerticalScrollBarPosition

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 47 · prototype

```
void SCurveEditorViewport::SetVerticalScrollBarPosition(float Position)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030155)

Комментарий исходника

```
Scrolls the scrollbar... expected range is from 0.0 to 1.0
```

<a id="sym-1030170"></a>

## SCurveEditorViewport::AdjustScrollBar

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 53 · prototype

```
void SCurveEditorViewport::AdjustScrollBar()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030156)

Комментарий исходника

```
Updates the scroll bar for the current state of the window's size and content layout.  This should be called
when either the window size changes or the vertical size of the content contained in the window changes.
```

<a id="sym-1030171"></a>

## SCurveEditorViewport::GetViewport

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 56 · prototype

```
TSharedPtr<FSceneViewport> SCurveEditorViewport::GetViewport() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030157)

Комментарий исходника

```
Accessors
```

<a id="sym-1030172"></a>

## SCurveEditorViewport::GetViewportClient

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 57 · prototype

```
TSharedPtr<FCurveEditorViewportClient> SCurveEditorViewport::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030158)

<a id="sym-1030173"></a>

## SCurveEditorViewport::GetViewportWidget

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 58 · prototype

```
TSharedPtr<SViewport> SCurveEditorViewport::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030159)

<a id="sym-1030174"></a>

## SCurveEditorViewport::GetVerticalScrollBar

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 59 · prototype

```
TSharedPtr<SScrollBar> SCurveEditorViewport::GetVerticalScrollBar() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030160)

<a id="sym-1030175"></a>

## SCurveEditorViewport::Tick

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 62 · prototype

```
void SCurveEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030161)

<a id="sym-1030176"></a>

## SCurveEditorViewport::GetViewportVerticalScrollBarVisibility

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 65 · prototype

```
EVisibility SCurveEditorViewport::GetViewportVerticalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030162)

Комментарий исходника

```
Returns the visibility of the viewport scrollbars
```

<a id="sym-1030177"></a>

## SCurveEditorViewport::OnViewportVerticalScrollBarScrolled

Source/Editor/DistCurveEditor/Private/SCurveEditorViewport.h, строка 68 · prototype

```
void SCurveEditorViewport::OnViewportVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030163)

Комментарий исходника

```
Called when the viewport scrollbars are scrolled
```

<a id="sym-1030178"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 59 · prototype

```
DEFINE_LOG_CATEGORY(LogCurveEd)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1030179"></a>

## SDistributionCurveEditor::SDistributionCurveEditor

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 61 · function

```
SDistributionCurveEditor::SDistributionCurveEditor()
```

AST · строки 61–65

```
62 Инициализирует — : UICommandList(new FUICommandList()) , FitMargin(0.1f)
64 Пустое тело функции.
```

<a id="sym-1030180"></a>

## SDistributionCurveEditor::~SDistributionCurveEditor

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 67 · function

```
SDistributionCurveEditor::~SDistributionCurveEditor()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1030181"></a>

## SDistributionCurveEditor::Construct

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 71 · function

```
void SDistributionCurveEditor::Construct(const FArguments & InArgs)
```

AST · строки 71–88

```
73 Записывает в SharedData значение MakeShareable(new FCurveEditorSharedData(InArgs._EdSetup))
74 Записывает в SharedData->NotifyObject значение InArgs._NotifyObject
77 Вызывает FDistCurveEditorCommands::Register()
79 Цикл — for (int32 TabIdx = 0; TabIdx < SharedData->EdSetup->Tabs.Num(); TabIdx++)
81   Объявляет — FCurveEdTab* Tab = &SharedData->EdSetup->Tabs[TabIdx];
82   Вызывает TabNames.Add(MakeShareable(new FString(Tab->TabName)))
85 Вызывает BindCommands()
87 Вызывает CreateLayout(InArgs._CurveEdOptions)
```

<a id="sym-1030182"></a>

## SDistributionCurveEditor::RefreshViewport

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 90 · function

```
void SDistributionCurveEditor::RefreshViewport()
```

AST · строки 90–94

```
92 Вызывает Viewport->GetViewport()->Invalidate()
93 Вызывает Viewport->GetViewport()->InvalidateDisplay()
```

<a id="sym-1030183"></a>

## SDistributionCurveEditor::CurveChanged

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 96 · function

```
void SDistributionCurveEditor::CurveChanged()
```

AST · строки 96–101

```
98 Вызывает SharedData->SelectedKeys.Empty()
100 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030184"></a>

## SDistributionCurveEditor::SetCurveVisible

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 103 · function

```
void SDistributionCurveEditor::SetCurveVisible(const UObject * InCurve,bool bShow)
```

AST · строки 103–118

```
105 Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
107   Объявляет — FCurveEdTab* Tab = &(SharedData->EdSetup->Tabs[TabIndex]);
108   Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
110     Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
111     Если (Entry->CurveObject == InCurve)
113       Вызывает CURVEEDENTRY_SET_HIDECURVE(Entry->bHideCurve, !bShow)
114       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1030185"></a>

## SDistributionCurveEditor::ClearAllVisibleCurves

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 120 · function

```
void SDistributionCurveEditor::ClearAllVisibleCurves()
```

AST · строки 120–131

```
122 Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
124   Объявляет — FCurveEdTab* Tab = &(SharedData->EdSetup->Tabs[TabIndex]);
125   Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
127     Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
128     Вызывает CURVEEDENTRY_SET_HIDECURVE(Entry->bHideCurve, true)
```

<a id="sym-1030186"></a>

## SDistributionCurveEditor::SetCurveSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 133 · function

```
void SDistributionCurveEditor::SetCurveSelected(const UObject * InCurve,bool bSelected)
```

AST · строки 133–148

```
135 Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
137   Объявляет — FCurveEdTab* Tab = &(SharedData->EdSetup->Tabs[TabIndex]);
138   Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
140     Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
141     Если (Entry->CurveObject == InCurve)
143       Вызывает CURVEEDENTRY_SET_SELECTED(Entry->bHideCurve, bSelected)
144       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1030187"></a>

## SDistributionCurveEditor::ClearAllSelectedCurves

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 150 · function

```
void SDistributionCurveEditor::ClearAllSelectedCurves()
```

AST · строки 150–161

```
152 Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
154   Объявляет — FCurveEdTab* Tab = &(SharedData->EdSetup->Tabs[TabIndex]);
155   Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
157     Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
158     Вызывает CURVEEDENTRY_SET_SELECTED(Entry->bHideCurve, false)
```

<a id="sym-1030188"></a>

## SDistributionCurveEditor::ScrollToFirstSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 163 · function

```
void SDistributionCurveEditor::ScrollToFirstSelected()
```

AST · строки 163–188

```
165 Объявляет — int32 CurveCount = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num();
167 Если ((int32)(SharedData->LabelEntryHeight * CurveCount) < SharedData->LabelContentBoxHeight)
170   Завершает вызов без значения
173 Объявляет — int32 SelectedIndex = -1;
174 Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveCount; CurveIndex++)
176   Объявляет — FCurveEdEntry* Entry = &(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[CurveIndex]);
177   Если (CURVEEDENTRY_SELECTED(Entry->bHideCurve))
179     Записывает в SelectedIndex значение CurveIndex
180     Выходит из ближайшего цикла или switch — break;
184 Если ((SelectedIndex >= 0) && (SelectedIndex < CurveCount))
186   Вызывает Viewport->SetVerticalScrollBarPosition((float)SelectedIndex / (float)(CurveCount - 1))
```

<a id="sym-1030189"></a>

## SDistributionCurveEditor::SetActiveTabToFirstSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 190 · function

```
void SDistributionCurveEditor::SetActiveTabToFirstSelected()
```

AST · строки 190–215

```
192 Если (SharedData->EdSetup->Tabs.Num() == 1)
195   Завершает вызов без значения
199 Объявляет — int32 TabIdx = SharedData->EdSetup->ActiveTab;
200 Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
202   Объявляет — FCurveEdTab* Tab = &(SharedData->EdSetup->Tabs[TabIndex]);
203   Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
205     Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
206     Если (CURVEEDENTRY_SELECTED(Entry->bHideCurve))
208       Записывает в TabIdx значение TabIndex
214 Записывает в SharedData->EdSetup->ActiveTab значение TabIdx
```

<a id="sym-1030190"></a>

## SDistributionCurveEditor::SetPositionMarker

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 217 · function

```
void SDistributionCurveEditor::SetPositionMarker(bool bEnabled,float InPosition,const FColor & InMarkerColor)
```

AST · строки 217–224

```
219 Записывает в SharedData->bShowPositionMarker значение bEnabled
220 Записывает в SharedData->MarkerPosition значение InPosition
221 Записывает в SharedData->MarkerColor значение InMarkerColor
223 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030191"></a>

## SDistributionCurveEditor::SetEndMarker

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 226 · function

```
void SDistributionCurveEditor::SetEndMarker(bool bEnabled,float InEndPosition)
```

AST · строки 226–232

```
228 Записывает в SharedData->bShowEndMarker значение bEnabled
229 Записывает в SharedData->EndMarkerPosition значение InEndPosition
231 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030192"></a>

## SDistributionCurveEditor::SetRegionMarker

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 234 · function

```
void SDistributionCurveEditor::SetRegionMarker(bool bEnabled,float InRegionStart,float InRegionEnd,const FColor & InRegionFillColor)
```

AST · строки 234–242

```
236 Записывает в SharedData->bShowRegionMarker значение bEnabled
237 Записывает в SharedData->RegionStart значение InRegionStart
238 Записывает в SharedData->RegionEnd значение InRegionEnd
239 Записывает в SharedData->RegionFillColor значение InRegionFillColor
241 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030193"></a>

## SDistributionCurveEditor::GetSharedData

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 244 · function

```
TSharedPtr<FCurveEditorSharedData> SDistributionCurveEditor::GetSharedData()
```

AST · строки 244–247

```
246 Возвращает SharedData
```

<a id="sym-1030194"></a>

## SDistributionCurveEditor::GetEdSetup

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 249 · function

```
UInterpCurveEdSetup * SDistributionCurveEditor::GetEdSetup()
```

AST · строки 249–252

```
251 Возвращает SharedData->EdSetup
```

<a id="sym-1030195"></a>

## SDistributionCurveEditor::GetStartIn

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 254 · function

```
float SDistributionCurveEditor::GetStartIn()
```

AST · строки 254–257

```
256 Возвращает SharedData->StartIn
```

<a id="sym-1030196"></a>

## SDistributionCurveEditor::GetEndIn

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 259 · function

```
float SDistributionCurveEditor::GetEndIn()
```

AST · строки 259–262

```
261 Возвращает SharedData->EndIn
```

<a id="sym-1030197"></a>

## SDistributionCurveEditor::SetViewInterval

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 264 · function

```
void SDistributionCurveEditor::SetViewInterval(float StartIn,float EndIn)
```

AST · строки 264–269

```
266 Вызывает SharedData->SetCurveView(StartIn, EndIn, SharedData->StartOut, SharedData->EndOut)
268 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030198"></a>

## SDistributionCurveEditor::SetInSnap

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 271 · function

```
void SDistributionCurveEditor::SetInSnap(bool bEnabled,float SnapAmount,bool bInSnapToFrames)
```

AST · строки 271–277

```
273 Если (Viewport.IsValid() && Viewport->GetViewportClient().IsValid())
275   Вызывает Viewport->GetViewportClient()->SetInSnap(bEnabled, SnapAmount, bInSnapToFrames)
```

<a id="sym-1030199"></a>

## SDistributionCurveEditor::CreateLayout

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 279 · function

```
void SDistributionCurveEditor::CreateLayout(FCurveEdOptions CurveEdOptions)
```

AST · строки 279–300

```
281 Записывает в Toolbar значение BuildToolBar()
283 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ Toolbar.ToSharedRef() ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(Viewport, SCurveEditorViewport) .CurveEditor(SharedThis(this)) .CurveEdOptions(CurveEdOptions) ] ]
```

<a id="sym-1030200"></a>

## SDistributionCurveEditor::GetLargeIconVisibility

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 302 · function

```
EVisibility SDistributionCurveEditor::GetLargeIconVisibility() const
```

AST · строки 302–305

```
304 Возвращает FMultiBoxSettings::UseSmallToolBarIcons.Get() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1030201"></a>

## SDistributionCurveEditor::BuildToolBar

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 307 · function

```
TSharedRef<SHorizontalBox> SDistributionCurveEditor::BuildToolBar()
```

AST · строки 307–389

```
309 Записывает в SelectedTab значение TabNames[0]
311 Объявляет — FToolBarBuilder ToolbarBuilder( UICommandList, FMultiBoxCustomization::None );
312 Вызывает ToolbarBuilder.BeginSection("CurveEditorFit")
314 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().FitHorizontally)
315 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().FitVertically)
316 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().Fit)
318 Вызывает ToolbarBuilder.EndSection()
320 Вызывает ToolbarBuilder.BeginSection("CurveEditorMode")
322 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().PanMode)
323 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().ZoomMode)
325 Вызывает ToolbarBuilder.EndSection()
327 Вызывает ToolbarBuilder.BeginSection("CurveEditorTangentTypes")
329 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().CurveAuto)
330 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().CurveAutoClamped)
331 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().CurveUser)
332 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().CurveBreak)
333 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().Linear)
334 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().Constant)
336 Вызывает ToolbarBuilder.EndSection()
338 Вызывает ToolbarBuilder.BeginSection("CurveEditorTangentOptions")
340 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().FlattenTangents)
341 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().StraightenTangents)
342 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().ShowAllTangents)
344 Вызывает ToolbarBuilder.EndSection()
346 Вызывает ToolbarBuilder.BeginSection("CurveEditorTabs")
348 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().CreateTab)
349 Вызывает ToolbarBuilder.AddToolBarButton(FDistCurveEditorCommands::Get().DeleteTab)
350 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .WidthOverride(175) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4) [ SNew(STextBlock) .Text(LOCTEXT("CurrentTab", "Current Tab: ")) .Visibility( this, &SDistributionCurveEditor::GetLargeIconVisibility ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(4,0) [ SAssignNew(TabNamesComboBox, STextComboBox) .OptionsSource(&TabNames) .OnSelectionChanged(this, &SDistributionCurveEditor::TabSelectionChanged) .InitiallySelectedItem(SelectedTab) ] ] )
374 Вызывает ToolbarBuilder.EndSection()
376 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(4,0) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ ToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-1030202"></a>

## SDistributionCurveEditor::BindCommands

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 391 · function

```
void SDistributionCurveEditor::BindCommands()
```

AST · строки 391–520

```
393 Объявляет — const FDistCurveEditorCommands& Commands = FDistCurveEditorCommands::Get();
395 Вызывает UICommandList->MapAction( Commands.RemoveCurve, FExecuteAction::CreateSP(SharedThis(this), &SDistributionCurveEditor::OnRemoveCurve))
399 Вызывает UICommandList->MapAction( Commands.RemoveAllCurves, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnRemoveAllCurves))
403 Вызывает UICommandList->MapAction( Commands.SetTime, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTime))
407 Вызывает UICommandList->MapAction( Commands.SetValue, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetValue))
411 Вызывает UICommandList->MapAction( Commands.SetColor, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetColor))
415 Вызывает UICommandList->MapAction( Commands.DeleteKeys, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnDeleteKeys))
419 Вызывает UICommandList->MapAction( Commands.ScaleTimes, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnScaleTimes, ECurveScaleScope::All))
423 Вызывает UICommandList->MapAction( Commands.ScaleValues, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnScaleValues, ECurveScaleScope::All))
427 Вызывает UICommandList->MapAction( Commands.ScaleSingleCurveTimes, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnScaleTimes, ECurveScaleScope::Current))
431 Вызывает UICommandList->MapAction( Commands.ScaleSingleCurveValues, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnScaleValues, ECurveScaleScope::Current))
435 Вызывает UICommandList->MapAction( Commands.ScaleSingleSubCurveValues, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnScaleValues, ECurveScaleScope::CurrentSub))
439 Вызывает UICommandList->MapAction( Commands.FitHorizontally, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnFitHorizontally))
443 Вызывает UICommandList->MapAction( Commands.FitVertically, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnFitVertically))
447 Вызывает UICommandList->MapAction( Commands.Fit, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnFit))
451 Вызывает UICommandList->MapAction( Commands.PanMode, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetMode, (int32)FCurveEditorSharedData::CEM_Pan), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsModeChecked, (int32)FCurveEditorSharedData::CEM_Pan))
457 Вызывает UICommandList->MapAction( Commands.ZoomMode, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetMode, (int32)FCurveEditorSharedData::CEM_Zoom), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsModeChecked, (int32)FCurveEditorSharedData::CEM_Zoom))
463 Вызывает UICommandList->MapAction( Commands.CurveAuto, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTangentType, (int32)CIM_CurveAuto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsTangentTypeChecked, (int32)CIM_CurveAuto))
469 Вызывает UICommandList->MapAction( Commands.CurveAutoClamped, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTangentType, (int32)CIM_CurveAutoClamped), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsTangentTypeChecked, (int32)CIM_CurveAutoClamped))
475 Вызывает UICommandList->MapAction( Commands.CurveUser, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTangentType, (int32)CIM_CurveUser), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsTangentTypeChecked, (int32)CIM_CurveUser))
481 Вызывает UICommandList->MapAction( Commands.CurveBreak, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTangentType, (int32)CIM_CurveBreak), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsTangentTypeChecked, (int32)CIM_CurveBreak))
487 Вызывает UICommandList->MapAction( Commands.Linear, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTangentType, (int32)CIM_Linear), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsTangentTypeChecked, (int32)CIM_Linear))
493 Вызывает UICommandList->MapAction( Commands.Constant, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnSetTangentType, (int32)CIM_Constant), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsTangentTypeChecked, (int32)CIM_Constant))
499 Вызывает UICommandList->MapAction( Commands.FlattenTangents, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnFlattenTangents))
503 Вызывает UICommandList->MapAction( Commands.StraightenTangents, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnStraightenTangents))
507 Вызывает UICommandList->MapAction( Commands.ShowAllTangents, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnShowAllTangents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDistributionCurveEditor::IsShowAllTangentsChecked))
513 Вызывает UICommandList->MapAction( Commands.CreateTab, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnCreateTab))
517 Вызывает UICommandList->MapAction( Commands.DeleteTab, FExecuteAction::CreateSP(this, &SDistributionCurveEditor::OnDeleteTab))
```

<a id="sym-1030203"></a>

## SDistributionCurveEditor::OnRemoveCurve

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 522 · function

```
void SDistributionCurveEditor::OnRemoveCurve()
```

AST · строки 522–534

```
524 Если (SharedData->RightClickCurveIndex < 0 || SharedData->RightClickCurveIndex >= SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num())
526   Завершает вызов без значения
529 Вызывает SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.RemoveAt(SharedData->RightClickCurveIndex)
531 Вызывает SharedData->SelectedKeys.Empty()
533 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030204"></a>

## SDistributionCurveEditor::OnRemoveAllCurves

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 536 · function

```
void SDistributionCurveEditor::OnRemoveAllCurves()
```

AST · строки 536–551

```
538 Объявляет — bool bShouldPromptOnCurveRemoveAll;
539 Вызывает GConfig->GetBool(TEXT("CurveEditor"), TEXT("bShouldPromptOnCurveRemoveAll"), bShouldPromptOnCurveRemoveAll, GEditorIni)
541 Если (!bShouldPromptOnCurveRemoveAll || EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveAllCurvesPrompt", "Are you sure you want to 'Remove All Curves'?")))
543   Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
545     Вызывает SharedData->EdSetup->Tabs[TabIndex].Curves.Empty()
548   Вызывает SharedData->SelectedKeys.Empty()
549   Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030205"></a>

## SDistributionCurveEditor::OnSetTime

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 553 · function

```
void SDistributionCurveEditor::OnSetTime()
```

AST · строки 553–576

```
555 Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[0];
556 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
557 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
559 Объявляет — FString DefaultText = FString::Printf(TEXT("%.2f"), EdInterface->GetKeyIn(SelKey.KeyIndex));
561 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("SetTime", "Time: ")) .DefaultText(FText::FromString( DefaultText ) ) .OnTextCommitted(this, &SDistributionCurveEditor::KeyTimeCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
569 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1030206"></a>

## SDistributionCurveEditor::OnSetValue

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 578 · function

```
void SDistributionCurveEditor::OnSetValue()
```

AST · строки 578–601

```
580 Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[0];
581 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
582 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
584 Объявляет — FString DefaultText = FString::Printf(TEXT("%.2f"), EdInterface->GetKeyOut(SelKey.SubIndex, SelKey.KeyIndex));
586 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("SetValue", "Value: ")) .DefaultText(FText::FromString(DefaultText)) .OnTextCommitted(this, &SDistributionCurveEditor::KeyValueCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
594 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1030207"></a>

## SDistributionCurveEditor::OnSetColor

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 603 · function

```
void SDistributionCurveEditor::OnSetColor()
```

AST · строки 603–712

```
606 Если (SharedData->SelectedKeys.Num() != 1)
607   Завершает вызов без значения
610 Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[0];
611 Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
612 Если (!Entry.bColorCurve)
613   Завершает вызов без значения
616 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
617 Если (EdInterface->GetNumSubCurves() != 3)
618   Завершает вызов без значения
620 Если (SharedData->NotifyObject)
623   Объявляет — TArray<UObject*> CurvesAboutToChange;
624   Если (Entry.CurveObject)
626     Вызывает CurvesAboutToChange.AddUnique(Entry.CurveObject)
628     Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
633 Объявляет — FColor InputColor;
634 Если (Entry.bFloatingPointColorCurve)
636   Объявляет — float Value;
638   Записывает в Value значение EdInterface->GetKeyOut(0, SelKey.KeyIndex) * 255.f
639   Записывает в InputColor.R значение FMath::RoundToInt(Value)
640   Записывает в Value значение EdInterface->GetKeyOut(1, SelKey.KeyIndex) * 255.f
641   Записывает в InputColor.G значение FMath::RoundToInt(Value)
642   Записывает в Value значение EdInterface->GetKeyOut(2, SelKey.KeyIndex) * 255.f
643   Записывает в InputColor.B значение FMath::RoundToInt(Value)
645 Иначе
647   Записывает в InputColor.R значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->GetKeyOut(0, SelKey.KeyIndex), 0.f, 255.f))
648   Записывает в InputColor.G значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->GetKeyOut(1, SelKey.KeyIndex), 0.f, 255.f))
649   Записывает в InputColor.B значение FMath::RoundToInt(FMath::Clamp<float>(EdInterface->GetKeyOut(2, SelKey.KeyIndex), 0.f, 255.f))
653 Объявляет — FLinearColor TempColor = InputColor;
654 Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(InputColor, FOnLinearColorValueChanged::CreateLambda([&TempColor](FLinearColor NewValue){ TempColor = NewValue.ToFColorSRGB(); }));
655 Записывает в PickerArgs.bIsModal значение true
656 Записывает в PickerArgs.bClampValue значение true
657 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
659 Если (OpenColorPicker(PickerArgs))
661   Объявляет — float Value;
662   Если (Entry.bFloatingPointColorCurve)
664     Записывает в Value значение (float)TempColor.R / 255.f
665     Если (Entry.bClamp)
667       Записывает в Value значение FMath::Clamp<float>(Value, Entry.ClampLow, Entry.ClampHigh)
669     Вызывает EdInterface->SetKeyOut(0, SelKey.KeyIndex, Value)
670     Записывает в Value значение (float)TempColor.G / 255.f
671     Если (Entry.bClamp)
673       Записывает в Value значение FMath::Clamp<float>(Value, Entry.ClampLow, Entry.ClampHigh)
675     Вызывает EdInterface->SetKeyOut(1, SelKey.KeyIndex, Value)
676     Записывает в Value значение (float)TempColor.B / 255.f
677     Если (Entry.bClamp)
679       Записывает в Value значение FMath::Clamp<float>(Value, Entry.ClampLow, Entry.ClampHigh)
681     Вызывает EdInterface->SetKeyOut(2, SelKey.KeyIndex, Value)
683   Иначе
685     Записывает в Value значение (float)(TempColor.R)
686     Если (Entry.bClamp)
688       Записывает в Value значение FMath::Clamp<float>(Value, Entry.ClampLow, Entry.ClampHigh)
690     Вызывает EdInterface->SetKeyOut(0, SelKey.KeyIndex, Value)
691     Записывает в Value значение (float)(TempColor.G)
692     Если (Entry.bClamp)
694       Записывает в Value значение FMath::Clamp<float>(Value, Entry.ClampLow, Entry.ClampHigh)
696     Вызывает EdInterface->SetKeyOut(1, SelKey.KeyIndex, Value)
697     Записывает в Value значение (float)(TempColor.B)
698     Если (Entry.bClamp)
700       Записывает в Value значение FMath::Clamp<float>(Value, Entry.ClampLow, Entry.ClampHigh)
702     Вызывает EdInterface->SetKeyOut(2, SelKey.KeyIndex, Value)
706 Если (SharedData->NotifyObject)
708   Вызывает SharedData->NotifyObject->PostEditCurve()
711 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030208"></a>

## SDistributionCurveEditor::OnSetColor::__anonff3c61440102

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 654 · function

```
SDistributionCurveEditor::OnSetColor::__anonff3c61440102(FLinearColor NewValue)
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [&TempColor]
654 Записывает в TempColor значение NewValue.ToFColorSRGB()
```

<a id="sym-1030209"></a>

## SDistributionCurveEditor::OnDeleteKeys

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 714 · function

```
void SDistributionCurveEditor::OnDeleteKeys()
```

AST · строки 714–786

```
717 Объявляет — TArray<UObject*> CurvesAboutToChange;
718 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
720   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[i];
721   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
723   Если (Entry.CurveObject)
725     Вызывает CurvesAboutToChange.AddUnique(Entry.CurveObject)
730 Если (SharedData->NotifyObject)
732   Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
736 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
738   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[i];
740   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
741   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
743   Вызывает EdInterface->DeleteKey(SelKey.KeyIndex)
746   Объявляет — int32 j=i+1;
747   Цикл с условием — while(j<SharedData->SelectedKeys.Num())
750     Если (SharedData->SelectedKeys[j].CurveIndex == SelKey.CurveIndex)
753       Если (SharedData->SelectedKeys[j].KeyIndex == SelKey.KeyIndex)
755         Вызывает SharedData->SelectedKeys.RemoveAt(j)
758       Иначе
758         Если (SharedData->SelectedKeys[j].KeyIndex > SelKey.KeyIndex)
760           Операция — SharedData->SelectedKeys[j].KeyIndex--
761           Операция — j++
764         Иначе
766           Операция — j++
770     Иначе
772       Операция — j++
777 Если (SharedData->NotifyObject)
779   Вызывает SharedData->NotifyObject->PostEditCurve()
783 Вызывает SharedData->SelectedKeys.Empty()
785 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030210"></a>

## SDistributionCurveEditor::OnScaleTimes

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 788 · function

```
void SDistributionCurveEditor::OnScaleTimes(ECurveScaleScope::Type Scope)
```

AST · строки 788–818

```
790 Объявляет — FString DefaultText = FString::Printf(TEXT("%.2f"), 1.0f);
792 Объявляет — FText Label;
793 Если (Scope == ECurveScaleScope::All)
795   Записывает в Label значение LOCTEXT("ScaleTimeAll", "Time Scale (All): ")
797 Иначе
797   Если (Scope == ECurveScaleScope::Current || Scope == ECurveScaleScope::CurrentSub)
799     Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SharedData->RightClickCurveIndex];
800     Записывает в Label значение FText::Format(LOCTEXT("ScaleTime", "Time Scale ({0}): "), FText::FromString(Entry.CurveName))
803 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(Label) .DefaultText(FText::FromString( DefaultText )) .OnTextCommitted(this, &SDistributionCurveEditor::ScaleTimeCommitted, Scope) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
811 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1030211"></a>

## SDistributionCurveEditor::OnScaleValues

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 820 · function

```
void SDistributionCurveEditor::OnScaleValues(ECurveScaleScope::Type Scope)
```

AST · строки 820–855

```
822 Объявляет — FString DefaultText = FString::Printf(TEXT("%.2f"), 1.0f);
824 Объявляет — FText Label;
825 Если (Scope == ECurveScaleScope::All)
827   Записывает в Label значение LOCTEXT("ScaleValueAll", "Scale Values (All): ")
829 Иначе
829   Если (Scope == ECurveScaleScope::Current)
831     Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SharedData->RightClickCurveIndex];
832     Записывает в Label значение FText::Format(LOCTEXT("ScaleValue", "Scale Values ({0}): "), FText::FromString(Entry.CurveName))
834   Иначе
834     Если ( Scope == ECurveScaleScope::CurrentSub)
836       Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SharedData->RightClickCurveIndex];
837       Записывает в Label значение FText::Format(LOCTEXT("ScaleSubValue", "Scale Sub-Value ({0}:{1}): "), FText::FromString(Entry.CurveName), FText::AsNumber(SharedData->RightClickCurveSubIndex))
840 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(Label) .DefaultText(FText::FromString( DefaultText )) .OnTextCommitted(this, &SDistributionCurveEditor::ScaleValueCommitted, Scope) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
848 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1030212"></a>

## SDistributionCurveEditor::OnFitHorizontally

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 857 · function

```
void SDistributionCurveEditor::OnFitHorizontally()
```

Передаёт управление FitViewHorizontally без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает FitViewHorizontally()
```

<a id="sym-1030213"></a>

## SDistributionCurveEditor::OnFitVertically

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 862 · function

```
void SDistributionCurveEditor::OnFitVertically()
```

Передаёт управление FitViewVertically без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 862–865

```
864 Вызывает FitViewVertically()
```

<a id="sym-1030214"></a>

## SDistributionCurveEditor::OnFit

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 867 · function

```
void SDistributionCurveEditor::OnFit()
```

AST · строки 867–871

```
869 Вызывает FitViewHorizontally()
870 Вызывает FitViewVertically()
```

<a id="sym-1030215"></a>

## SDistributionCurveEditor::OnFitToSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 873 · function

```
void SDistributionCurveEditor::OnFitToSelected()
```

AST · строки 873–924

```
875 Объявляет — float MinOut = BIG_NUMBER;
876 Объявляет — float MaxOut = -BIG_NUMBER;
877 Объявляет — float MinIn = BIG_NUMBER;
878 Объявляет — float MaxIn = -BIG_NUMBER;
880 Цикл — for(int32 i = 0; i < SharedData->SelectedKeys.Num(); ++i)
882   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[ i ];
884   Объявляет — FCurveEdEntry& CurveEntry = SharedData->EdSetup->Tabs[ SharedData->EdSetup->ActiveTab ].Curves[ SelKey.CurveIndex ];
885   Объявляет — FCurveEdInterface* CurveInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(CurveEntry);
887   Если (!CURVEEDENTRY_HIDESUBCURVE(CurveEntry.bHideCurve, SelKey.SubIndex))
889     Объявляет — const float KeyIn = CurveInterface->GetKeyIn(SelKey.KeyIndex);
890     Объявляет — const float KeyOut = CurveInterface->GetKeyOut(SelKey.SubIndex, SelKey.KeyIndex);
893     Записывает в MinOut значение FMath::Min<float>(KeyOut, MinOut)
894     Записывает в MaxOut значение FMath::Max<float>(KeyOut, MaxOut)
895     Записывает в MinIn значение FMath::Min<float>(KeyIn, MinIn)
896     Записывает в MaxIn значение FMath::Max<float>(KeyIn, MaxIn)
900 Объявляет — float SizeOut = MaxOut - MinOut;
901 Объявляет — float SizeIn = MaxIn - MinIn;
904 Если (SizeOut < SharedData->MinViewRange)
906   Обновляет MinOut операцией -= с SharedData->MinViewRange * 0.5f
907   Обновляет MaxOut операцией += с SharedData->MinViewRange * 0.5f
908   Записывает в SizeOut значение MaxOut - MinOut
910 Если (SizeIn < SharedData->MinViewRange)
912   Обновляет MinIn операцией -= с SharedData->MinViewRange * 0.5f
913   Обновляет MaxIn операцией += с SharedData->MinViewRange * 0.5f
914   Записывает в SizeIn значение MaxIn - MinIn
917 Вызывает SharedData->SetCurveView( MinIn - FitMargin * SizeIn, MaxIn + FitMargin * SizeIn, MinOut - FitMargin * SizeOut, MaxOut + FitMargin * SizeOut)
923 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030216"></a>

## SDistributionCurveEditor::OnSetMode

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 926 · function

```
void SDistributionCurveEditor::OnSetMode(int32 NewMode)
```

AST · строки 926–929

```
928 Записывает в SharedData->EdMode значение (FCurveEditorSharedData::ECurveEdMode)NewMode
```

<a id="sym-1030217"></a>

## SDistributionCurveEditor::IsModeChecked

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 931 · function

```
bool SDistributionCurveEditor::IsModeChecked(int32 Mode) const
```

AST · строки 931–934

```
933 Возвращает (FCurveEditorSharedData::ECurveEdMode)Mode == SharedData->EdMode
```

<a id="sym-1030218"></a>

## SDistributionCurveEditor::OnSetTangentType

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 936 · function

```
void SDistributionCurveEditor::OnSetTangentType(int32 NewType)
```

AST · строки 936–948

```
938 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
940   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[i];
941   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
942   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
944   Вызывает EdInterface->SetKeyInterpMode(SelKey.KeyIndex, (EInterpCurveMode)NewType)
947 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030219"></a>

## SDistributionCurveEditor::IsTangentTypeChecked

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 950 · function

```
bool SDistributionCurveEditor::IsTangentTypeChecked(int32 Type) const
```

AST · строки 950–970

```
952 Если (SharedData->SelectedKeys.Num() == 0)
954   Возвращает false
957 Объявляет — EInterpCurveMode Mode = (EInterpCurveMode)Type;
958 Цикл — for(int32 i=0; i<SharedData->SelectedKeys.Num(); i++)
960   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[i];
961   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
962   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
964   Если (Mode != EdInterface->GetKeyInterpMode(SelKey.KeyIndex))
966     Возвращает false
969 Возвращает true
```

<a id="sym-1030220"></a>

## SDistributionCurveEditor::OnFlattenTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 972 · function

```
void SDistributionCurveEditor::OnFlattenTangents()
```

AST · строки 972–976

```
974 Объявляет — bool bDoStraighten = false;
975 Вызывает ModifyTangents(bDoStraighten)
```

<a id="sym-1030221"></a>

## SDistributionCurveEditor::OnStraightenTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 978 · function

```
void SDistributionCurveEditor::OnStraightenTangents()
```

AST · строки 978–982

```
980 Объявляет — bool bDoStraighten = true;
981 Вызывает ModifyTangents(bDoStraighten)
```

<a id="sym-1030222"></a>

## SDistributionCurveEditor::OnShowAllTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 984 · function

```
void SDistributionCurveEditor::OnShowAllTangents()
```

AST · строки 984–989

```
986 Записывает в SharedData->bShowAllCurveTangents значение !SharedData->bShowAllCurveTangents
988 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030223"></a>

## SDistributionCurveEditor::IsShowAllTangentsChecked

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 991 · function

```
bool SDistributionCurveEditor::IsShowAllTangentsChecked() const
```

AST · строки 991–994

```
993 Возвращает SharedData->bShowAllCurveTangents
```

<a id="sym-1030224"></a>

## SDistributionCurveEditor::OnCreateTab

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 996 · function

```
void SDistributionCurveEditor::OnCreateTab()
```

AST · строки 996–1011

```
998 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("SetTabName", "Tab Name: ")) .OnTextCommitted(this, &SDistributionCurveEditor::TabNameCommitted) .ClearKeyboardFocusOnCommit(false);
1004 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1030225"></a>

## SDistributionCurveEditor::OnDeleteTab

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1013 · function

```
void SDistributionCurveEditor::OnDeleteTab()
```

AST · строки 1013–1034

```
1015 Если (TabNamesComboBox->GetSelectedItem().IsValid())
1017   Если (TabNamesComboBox->GetSelectedItem() == TabNames[0])
1019     Вызывает FSlateNotificationManager::Get().AddNotification( FNotificationInfo( LOCTEXT("DefaultTabCannotBeDeleted", "Default tab can not be deleted!") ) )
1020     Завершает вызов без значения
1024   Объявляет — FString Name = *TabNamesComboBox->GetSelectedItem();
1025   Вызывает SharedData->EdSetup->RemoveTab(Name)
1026   Вызывает TabNames.Remove(TabNamesComboBox->GetSelectedItem())
1029   Записывает в SelectedTab значение TabNames[0]
1030   Вызывает TabNamesComboBox->RefreshOptions()
1032   Вызывает SetTabSelection(SelectedTab, true)
```

<a id="sym-1030226"></a>

## SDistributionCurveEditor::OpenLabelMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1036 · function

```
void SDistributionCurveEditor::OpenLabelMenu()
```

AST · строки 1036–1047

```
1038 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1040 Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), FWidgetPath(), BuildMenuWidgetLabel(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1030227"></a>

## SDistributionCurveEditor::OpenKeyMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1049 · function

```
void SDistributionCurveEditor::OpenKeyMenu()
```

AST · строки 1049–1060

```
1051 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1053 Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), FWidgetPath(), BuildMenuWidgetKey(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1030228"></a>

## SDistributionCurveEditor::OpenGeneralMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1062 · function

```
void SDistributionCurveEditor::OpenGeneralMenu()
```

AST · строки 1062–1073

```
1064 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1066 Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), FWidgetPath(), BuildMenuWidgetGeneral(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1030229"></a>

## SDistributionCurveEditor::OpenCurveMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1075 · function

```
void SDistributionCurveEditor::OpenCurveMenu()
```

AST · строки 1075–1086

```
1077 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1079 Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), FWidgetPath(), BuildMenuWidgetCurve(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1030230"></a>

## SDistributionCurveEditor::CloseEntryPopup

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1088 · function

```
void SDistributionCurveEditor::CloseEntryPopup()
```

AST · строки 1088–1094

```
1090 Если (EntryMenu.IsValid())
1092   Вызывает EntryMenu.Pin()->Dismiss()
```

<a id="sym-1030231"></a>

## SDistributionCurveEditor::BuildMenuWidgetLabel

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1096 · function

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetLabel()
```

AST · строки 1096–1106

```
1098 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1099 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1101 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().RemoveCurve)
1102 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().RemoveAllCurves)
1105 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1030232"></a>

## SDistributionCurveEditor::BuildMenuWidgetKey

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1108 · function

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetKey()
```

AST · строки 1108–1140

```
1110 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1111 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1113 Вызывает MenuBuilder.BeginSection("DistributionCurveWidgetKey")
1115 Если (SharedData->SelectedKeys.Num() == 1)
1117   Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().SetTime)
1118   Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().SetValue)
1120   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[0];
1121   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
1122   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1124   Если (Entry.bColorCurve && EdInterface->GetNumSubCurves() == 3)
1126     Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().SetColor)
1130 Вызывает MenuBuilder.EndSection()
1132 Вызывает MenuBuilder.BeginSection("DistributionCurveWidgetKey2")
1134 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().DeleteKeys)
1136 Вызывает MenuBuilder.EndSection()
1139 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1030233"></a>

## SDistributionCurveEditor::BuildMenuWidgetGeneral

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1142 · function

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetGeneral()
```

AST · строки 1142–1155

```
1144 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1145 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1147 Вызывает MenuBuilder.BeginSection("AllCurvesSection", LOCTEXT("AllCurvesMenuHeader", "All Curves"))
1149 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleTimes)
1150 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleValues)
1152 Вызывает MenuBuilder.EndSection()
1154 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1030234"></a>

## SDistributionCurveEditor::BuildMenuWidgetCurve

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1157 · function

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetCurve()
```

AST · строки 1157–1184

```
1159 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1160 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1162 Вызывает MenuBuilder.BeginSection("AllCurvesSection", LOCTEXT("AllCurvesMenuHeader", "All Curves"))
1164 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleTimes)
1165 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleValues)
1167 Вызывает MenuBuilder.EndSection()
1169 Вызывает MenuBuilder.BeginSection("CurrentCurveSection", LOCTEXT("CurrentCurveMenuHeader", "Current Curve"))
1171 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleSingleCurveTimes)
1172 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleSingleCurveValues)
1174 Вызывает MenuBuilder.EndSection()
1176 Вызывает MenuBuilder.BeginSection("SubCurveSection", LOCTEXT("SubCurveMenuHeader", "Sub-Curve"))
1178 Вызывает MenuBuilder.AddMenuEntry(FDistCurveEditorCommands::Get().ScaleSingleSubCurveValues)
1180 Вызывает MenuBuilder.EndSection()
1183 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1030235"></a>

## SDistributionCurveEditor::TabSelectionChanged

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1186 · function

```
void SDistributionCurveEditor::TabSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

Передаёт управление SetTabSelection с аргументами NewSelection, false. Сам вызов записан как отдельная инструкция.

AST · строки 1186–1189

```
1188 Вызывает SetTabSelection(NewSelection, false)
```

<a id="sym-1030236"></a>

## SDistributionCurveEditor::SetTabSelection

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1191 · function

```
void SDistributionCurveEditor::SetTabSelection(TSharedPtr<FString> NewSelection,bool bUpdateWidget)
```

AST · строки 1191–1213

```
1193 Цикл — for (int32 TabIdx = 0; TabIdx < SharedData->EdSetup->Tabs.Num(); TabIdx++)
1195   Объявляет — FCurveEdTab* Tab = &SharedData->EdSetup->Tabs[TabIdx];
1196   Если (Tab->TabName == *NewSelection)
1198     Записывает в SharedData->EdSetup->ActiveTab значение TabIdx
1199     Вызывает SharedData->SelectedKeys.Empty()
1200     Вызывает Viewport->RefreshViewport()
1202     Если (bUpdateWidget)
1204       Вызывает TabNamesComboBox->SetSelectedItem(NewSelection)
1207     Завершает вызов без значения
1212 Вызывает check(false)
```

<a id="sym-1030237"></a>

## SDistributionCurveEditor::KeyTimeCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1215 · function

```
void SDistributionCurveEditor::KeyTimeCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 1215–1247

```
1217 Если (CommitInfo == ETextCommit::OnEnter)
1219   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[0];
1220   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
1221   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1223   Если (SharedData->NotifyObject)
1226     Объявляет — TArray<UObject*> CurvesAboutToChange;
1227     Если (Entry.CurveObject)
1229       Вызывает CurvesAboutToChange.AddUnique(Entry.CurveObject)
1231       Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
1236   Вызывает EdInterface->SetKeyIn(SelKey.KeyIndex, atof(TCHAR_TO_ANSI( *CommentText.ToString() )))
1238   Если (SharedData->NotifyObject)
1240     Вызывает SharedData->NotifyObject->PostEditCurve()
1243   Вызывает Viewport->RefreshViewport()
1246 Вызывает CloseEntryPopup()
```

<a id="sym-1030238"></a>

## SDistributionCurveEditor::KeyValueCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1249 · function

```
void SDistributionCurveEditor::KeyValueCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 1249–1286

```
1251 Если (CommitInfo == ETextCommit::OnEnter)
1253   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[0];
1254   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SelKey.CurveIndex];
1255   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1257   Если (SharedData->NotifyObject)
1260     Объявляет — TArray<UObject*> CurvesAboutToChange;
1261     Если (Entry.CurveObject)
1263       Вызывает CurvesAboutToChange.AddUnique(Entry.CurveObject)
1265       Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
1270   Объявляет — float NewNum = atof(TCHAR_TO_ANSI( *CommentText.ToString() ));
1271   Если (Entry.bClamp)
1273     Записывает в NewNum значение FMath::Clamp<float>(NewNum, Entry.ClampLow, Entry.ClampHigh)
1275   Вызывает EdInterface->SetKeyOut(SelKey.SubIndex, SelKey.KeyIndex, NewNum)
1277   Если (SharedData->NotifyObject)
1279     Вызывает SharedData->NotifyObject->PostEditCurve()
1282   Вызывает Viewport->RefreshViewport()
1285 Вызывает CloseEntryPopup()
```

<a id="sym-1030239"></a>

## SDistributionCurveEditor::ScaleTimeCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1288 · function

```
void SDistributionCurveEditor::ScaleTimeCommitted(const FText & CommentText,ETextCommit::Type CommitInfo,ECurveScaleScope::Type Scope)
```

AST · строки 1288–1348

```
1290 Если (CommitInfo == ETextCommit::OnEnter)
1292   Объявляет — float ScaleByValue = atof(TCHAR_TO_ANSI( *CommentText.ToString() ));
1293   Объявляет — bool bNotified = NotifyPendingCurveChange(false);
1295   Операция — struct Local { static void ScaleCurveTime(FCurveEdEntry& Entry, float InScaleByValue) { FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry); if(EdInterface) { // For each key if (InScaleByValue >= 1.0f) { for (int32 KeyIndex = EdInterface->GetNumKeys() - 1; KeyIndex >= 0; KeyIndex--) { float InVal = EdInterface->GetKeyIn(KeyIndex); EdInterface->SetKeyIn(KeyIndex, InVal * InScaleByValue); } } else { for (int32 KeyIndex = 0; KeyIndex < EdInterface->GetNumKeys(); KeyIndex++) { float InVal = EdInterface->GetKeyIn(KeyIndex); EdInterface->SetKeyIn(KeyIndex, InVal * InScaleByValue); } } } } }
1324   Если (Scope == ECurveScaleScope::All)
1327     Цикл — for (int32 CurveIdx = 0; CurveIdx < SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num(); CurveIdx++)
1329       Вызывает Local::ScaleCurveTime(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[CurveIdx], ScaleByValue)
1332   Иначе
1332     Если (Scope == ECurveScaleScope::Current || Scope == ECurveScaleScope::CurrentSub)
1335       Вызывает check(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.IsValidIndex(SharedData->RightClickCurveIndex))
1336       Вызывает Local::ScaleCurveTime(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SharedData->RightClickCurveIndex], ScaleByValue)
1339   Если (bNotified && SharedData->NotifyObject)
1341     Вызывает SharedData->NotifyObject->PostEditCurve()
1344   Вызывает Viewport->RefreshViewport()
1347 Вызывает CloseEntryPopup()
```

<a id="sym-1030240"></a>

## SDistributionCurveEditor::ScaleTimeCommitted::Local::ScaleCurveTime

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1297 · function

```
void SDistributionCurveEditor::ScaleTimeCommitted::Local::ScaleCurveTime(FCurveEdEntry & Entry,float InScaleByValue)
```

AST · строки 1297–1320

```
1299 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1300 Если (EdInterface)
1303   Если (InScaleByValue >= 1.0f)
1305     Цикл — for (int32 KeyIndex = EdInterface->GetNumKeys() - 1; KeyIndex >= 0; KeyIndex--)
1307       Объявляет — float InVal = EdInterface->GetKeyIn(KeyIndex);
1308       Вызывает EdInterface->SetKeyIn(KeyIndex, InVal * InScaleByValue)
1311   Иначе
1313     Цикл — for (int32 KeyIndex = 0; KeyIndex < EdInterface->GetNumKeys(); KeyIndex++)
1315       Объявляет — float InVal = EdInterface->GetKeyIn(KeyIndex);
1316       Вызывает EdInterface->SetKeyIn(KeyIndex, InVal * InScaleByValue)
```

<a id="sym-1030241"></a>

## SDistributionCurveEditor::ScaleValueCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1351 · function

```
void SDistributionCurveEditor::ScaleValueCommitted(const FText & CommentText,ETextCommit::Type CommitInfo,ECurveScaleScope::Type Scope)
```

AST · строки 1351–1422

```
1353 Если (CommitInfo == ETextCommit::OnEnter)
1355   Объявляет — float ScaleByValue = atof(TCHAR_TO_ANSI( *CommentText.ToString() ));
1356   Объявляет — bool bNotified = NotifyPendingCurveChange(false);
1358   Операция — struct Local { static void ScaleCurveValue(FCurveEdEntry& Entry, int32 SubCurve, float InScaleByValue) { FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry); if(EdInterface) { if(SubCurve != INDEX_NONE) { check(SubCurve >= 0); check(SubCurve < EdInterface->GetNumSubCurves()); // For each key for (int32 KeyIndex = 0; KeyIndex < EdInterface->GetNumKeys(); KeyIndex++) { float OutVal = EdInterface->GetKeyOut(SubCurve, KeyIndex); EdInterface->SetKeyOut(SubCurve, KeyIndex, OutVal * InScaleByValue); } } else { // For each sub-curve for (int32 SubIndex = 0; SubIndex < EdInterface->GetNumSubCurves(); SubIndex++) { // For each key for (int32 KeyIndex = 0; KeyIndex < EdInterface->GetNumKeys(); KeyIndex++) { float OutVal = EdInterface->GetKeyOut(SubIndex, KeyIndex); EdInterface->SetKeyOut(SubIndex, KeyIndex, OutVal * InScaleByValue); } } } } } }
1395   Если (Scope == ECurveScaleScope::All)
1397     Цикл — for (int32 CurveIdx = 0; CurveIdx < SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num(); CurveIdx++)
1399       Вызывает Local::ScaleCurveValue(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[CurveIdx], INDEX_NONE, ScaleByValue)
1402   Иначе
1402     Если (Scope == ECurveScaleScope::Current)
1404       Вызывает check(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.IsValidIndex(SharedData->RightClickCurveIndex))
1405       Вызывает Local::ScaleCurveValue(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SharedData->RightClickCurveIndex], INDEX_NONE, ScaleByValue)
1407     Иначе
1407       Если (Scope == ECurveScaleScope::CurrentSub)
1409         Вызывает check(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.IsValidIndex(SharedData->RightClickCurveIndex))
1410         Вызывает Local::ScaleCurveValue(SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[SharedData->RightClickCurveIndex], SharedData->RightClickCurveSubIndex, ScaleByValue)
1413   Если (bNotified && SharedData->NotifyObject)
1415     Вызывает SharedData->NotifyObject->PostEditCurve()
1418   Вызывает Viewport->RefreshViewport()
1421 Вызывает CloseEntryPopup()
```

<a id="sym-1030242"></a>

## SDistributionCurveEditor::ScaleValueCommitted::Local::ScaleCurveValue

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1360 · function

```
void SDistributionCurveEditor::ScaleValueCommitted::Local::ScaleCurveValue(FCurveEdEntry & Entry,int32 SubCurve,float InScaleByValue)
```

AST · строки 1360–1391

```
1362 Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1363 Если (EdInterface)
1365   Если (SubCurve != INDEX_NONE)
1367     Вызывает check(SubCurve >= 0)
1368     Вызывает check(SubCurve < EdInterface->GetNumSubCurves())
1371     Цикл — for (int32 KeyIndex = 0; KeyIndex < EdInterface->GetNumKeys(); KeyIndex++)
1373       Объявляет — float OutVal = EdInterface->GetKeyOut(SubCurve, KeyIndex);
1374       Вызывает EdInterface->SetKeyOut(SubCurve, KeyIndex, OutVal * InScaleByValue)
1377   Иначе
1380     Цикл — for (int32 SubIndex = 0; SubIndex < EdInterface->GetNumSubCurves(); SubIndex++)
1383       Цикл — for (int32 KeyIndex = 0; KeyIndex < EdInterface->GetNumKeys(); KeyIndex++)
1385         Объявляет — float OutVal = EdInterface->GetKeyOut(SubIndex, KeyIndex);
1386         Вызывает EdInterface->SetKeyOut(SubIndex, KeyIndex, OutVal * InScaleByValue)
```

<a id="sym-1030243"></a>

## SDistributionCurveEditor::TabNameCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1424 · function

```
void SDistributionCurveEditor::TabNameCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 1424–1465

```
1426 Если (CommitInfo == ETextCommit::OnEnter)
1428   Если (CommentText.IsEmpty())
1430     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText( LOCTEXT( "EmptyTabName", "Tab must be given a name") ) )
1432   Иначе
1434     Объявляет — bool bFound = false;
1437     Цикл — for (int32 TabIndex = 0; TabIndex < SharedData->EdSetup->Tabs.Num(); TabIndex++)
1439       Объявляет — FCurveEdTab* Tab = &SharedData->EdSetup->Tabs[TabIndex];
1440       Если (Tab->TabName == CommentText.ToString())
1442         Объявляет — FFormatNamedArguments Arguments;
1443         Вызывает Arguments.Add(TEXT("Name"), CommentText)
1444         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT( "TabNameInUse", "Name '{Name}' already in use!" ), Arguments ))
1445         Записывает в bFound значение true
1446         Выходит из ближайшего цикла или switch — break;
1450     Если (!bFound)
1453       Вызывает SharedData->EdSetup->CreateNewTab( *CommentText.ToString() )
1454       Записывает в SharedData->EdSetup->ActiveTab значение TabNames.Num()
1455       Вызывает TabNames.Add(MakeShareable(new FString( *CommentText.ToString() )))
1456       Записывает в SelectedTab значение TabNames[TabNames.Num() - 1]
1457       Вызывает TabNamesComboBox->RefreshOptions()
1459       Вызывает SetTabSelection(SelectedTab, true)
1464 Вызывает CloseEntryPopup()
```

<a id="sym-1030244"></a>

## SDistributionCurveEditor::NotifyPendingCurveChange

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1467 · function

```
bool SDistributionCurveEditor::NotifyPendingCurveChange(bool bSelectedOnly)
```

AST · строки 1467–1488

```
1469 Если (SharedData->NotifyObject)
1472   Объявляет — TArray<UObject*> CurvesAboutToChange;
1473   Цикл — for (int32 CurveIdx = 0; CurveIdx < SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves.Num(); CurveIdx++)
1475     Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves[CurveIdx];
1476     Если (Entry.CurveObject)
1478       Вызывает CurvesAboutToChange.AddUnique(Entry.CurveObject)
1482   Вызывает SharedData->NotifyObject->PreEditCurve(CurvesAboutToChange)
1484   Возвращает true
1487 Возвращает false
```

<a id="sym-1030245"></a>

## SDistributionCurveEditor::FitViewHorizontally

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1490 · function

```
void SDistributionCurveEditor::FitViewHorizontally()
```

AST · строки 1490–1518

```
1492 Объявляет — float MinIn = BIG_NUMBER;
1493 Объявляет — float MaxIn = -BIG_NUMBER;
1495 Вызывает IterateKeys([&](int32 KeyIndex, int32 SubCurveIndex, FCurveEdEntry& CurveEntry, FCurveEdInterface& EdInterface){ const float KeyIn = EdInterface.GetKeyIn(KeyIndex); // Update overall min and max MinIn = FMath::Min<float>(KeyIn, MinIn); MaxIn = FMath::Max<float>(KeyIn, MaxIn); })
1505 Объявляет — float Size = MaxIn - MinIn;
1508 Если (Size < SharedData->MinViewRange)
1510   Обновляет MinIn операцией -= с 0.005f
1511   Обновляет MaxIn операцией += с 0.005f
1512   Записывает в Size значение MaxIn - MinIn
1515 Вызывает SharedData->SetCurveView(MinIn - FitMargin*Size, MaxIn + FitMargin*Size, SharedData->StartOut, SharedData->EndOut)
1517 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030246"></a>

## SDistributionCurveEditor::FitViewHorizontally::__anonff3c61440202

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1495 · function

```
SDistributionCurveEditor::FitViewHorizontally::__anonff3c61440202(int32 KeyIndex, int32 SubCurveIndex, FCurveEdEntry& CurveEntry, FCurveEdInterface& EdInterface)
```

Лямбда AST · строки 1495–1503

```
1495 Захват лямбды — [&]
1497 Объявляет — const float KeyIn = EdInterface.GetKeyIn(KeyIndex);
1500 Записывает в MinIn значение FMath::Min<float>(KeyIn, MinIn)
1501 Записывает в MaxIn значение FMath::Max<float>(KeyIn, MaxIn)
```

<a id="sym-1030247"></a>

## SDistributionCurveEditor::IterateKeys

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1520 · function

```
void SDistributionCurveEditor::IterateKeys(TFunctionRef<void (int32,int32,FCurveEdEntry &,FCurveEdInterface &)> IteratorCallback)
```

AST · строки 1520–1563

```
1522 Если (SharedData->SelectedKeys.Num() == 0)
1524   Перебор — for (FCurveEdEntry& Entry : SharedData->EdSetup->Tabs[SharedData->EdSetup->ActiveTab].Curves)
1526     Если (CURVEEDENTRY_HIDECURVE(Entry.bHideCurve))
1528       Переходит к следующей итерации — continue;
1531     Если (FCurveEdInterface* CurveInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry))
1534       Цикл — for(int32 SubIndex = 0; SubIndex < CurveInterface->GetNumSubCurves(); SubIndex++)
1536         Если (CURVEEDENTRY_HIDESUBCURVE(Entry.bHideCurve, SubIndex))
1538           Переходит к следующей итерации — continue;
1542         Цикл — for(int32 KeyIndex = 0; KeyIndex < CurveInterface->GetNumKeys(); KeyIndex++)
1544           Вызывает IteratorCallback(KeyIndex, SubIndex, Entry, *CurveInterface)
1550 Иначе
1550   Перебор — for (FCurveEditorSelectedKey& SelKey : SharedData->SelectedKeys)
1552     Объявляет — FCurveEdEntry& CurveEntry = SharedData->EdSetup->Tabs[ SharedData->EdSetup->ActiveTab ].Curves[ SelKey.CurveIndex ];
1554     Если (CURVEEDENTRY_HIDESUBCURVE(CurveEntry.bHideCurve, SelKey.SubIndex))
1556       Переходит к следующей итерации — continue;
1558     Иначе
1558       Если (FCurveEdInterface* CurveInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(CurveEntry))
1560         Вызывает IteratorCallback(SelKey.KeyIndex, SelKey.SubIndex, CurveEntry, *CurveInterface)
```

<a id="sym-1030248"></a>

## SDistributionCurveEditor::FitViewVertically

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1565 · function

```
void SDistributionCurveEditor::FitViewVertically()
```

AST · строки 1565–1593

```
1567 Объявляет — float MinOut = BIG_NUMBER;
1568 Объявляет — float MaxOut = -BIG_NUMBER;
1570 Вызывает IterateKeys([&](int32 KeyIndex, int32 SubCurveIndex, FCurveEdEntry& CurveEntry, FCurveEdInterface& EdInterface){ const float KeyOut = EdInterface.GetKeyOut(SubCurveIndex, KeyIndex); // Update overall min and max MinOut = FMath::Min<float>(KeyOut, MinOut); MaxOut = FMath::Max<float>(KeyOut, MaxOut); })
1580 Объявляет — float Size = MaxOut - MinOut;
1583 Если (Size < SharedData->MinViewRange)
1585   Обновляет MinOut операцией -= с 0.005f
1586   Обновляет MaxOut операцией += с 0.005f
1587   Записывает в Size значение MaxOut - MinOut
1590 Вызывает SharedData->SetCurveView(SharedData->StartIn, SharedData->EndIn, MinOut - FitMargin*Size, MaxOut + FitMargin*Size)
1592 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030249"></a>

## SDistributionCurveEditor::FitViewVertically::__anonff3c61440302

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1570 · function

```
SDistributionCurveEditor::FitViewVertically::__anonff3c61440302(int32 KeyIndex, int32 SubCurveIndex, FCurveEdEntry& CurveEntry, FCurveEdInterface& EdInterface)
```

Лямбда AST · строки 1570–1578

```
1570 Захват лямбды — [&]
1572 Объявляет — const float KeyOut = EdInterface.GetKeyOut(SubCurveIndex, KeyIndex);
1575 Записывает в MinOut значение FMath::Min<float>(KeyOut, MinOut)
1576 Записывает в MaxOut значение FMath::Max<float>(KeyOut, MaxOut)
```

<a id="sym-1030250"></a>

## SDistributionCurveEditor::ModifyTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1595 · function

```
void SDistributionCurveEditor::ModifyTangents(bool bDoStraighten)
```

AST · строки 1595–1630

```
1597 Цикл — for(int32 i = 0; i < SharedData->SelectedKeys.Num(); ++i)
1599   Объявляет — FCurveEditorSelectedKey& SelKey = SharedData->SelectedKeys[ i ];
1600   Объявляет — FCurveEdEntry& Entry = SharedData->EdSetup->Tabs[ SharedData->EdSetup->ActiveTab ].Curves[ SelKey.CurveIndex ];
1601   Объявляет — FCurveEdInterface* EdInterface = UInterpCurveEdSetup::GetCurveEdInterfacePointer(Entry);
1604   Объявляет — EInterpCurveMode CurInterpMode = EdInterface->GetKeyInterpMode(SelKey.KeyIndex);
1605   Если (CurInterpMode == CIM_CurveAuto || CurInterpMode == CIM_CurveAutoClamped)
1607     Вызывает EdInterface->SetKeyInterpMode(SelKey.KeyIndex, CIM_CurveUser)
1610   Если (bDoStraighten)
1613     Объявляет — float CurInTangent, CurOutTangent;
1614     Вызывает EdInterface->GetTangents(SelKey.SubIndex, SelKey.KeyIndex, CurInTangent, CurOutTangent)
1617     Объявляет — float StraightTangent = (CurInTangent + CurOutTangent) * 0.5f;
1620     Вызывает EdInterface->SetTangents(SelKey.SubIndex, SelKey.KeyIndex, StraightTangent, StraightTangent)
1622   Иначе
1625     Вызывает EdInterface->SetTangents(SelKey.SubIndex, SelKey.KeyIndex, 0.0f, 0.0f)
1629 Вызывает Viewport->RefreshViewport()
```

<a id="sym-1030251"></a>

## SDistributionCurveEditor::GetSelectedTab

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.cpp, строка 1632 · function

```
TSharedPtr<FString> SDistributionCurveEditor::GetSelectedTab() const
```

AST · строки 1632–1635

```
1634 Возвращает SelectedTab
```

<a id="sym-1030252"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 30 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCurveEd,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1030253"></a>

## SDistributionCurveEditor::SLATE_BEGIN_ARGS

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 55 · function

```
SDistributionCurveEditor::SLATE_BEGIN_ARGS(SDistributionCurveEditor)
```

AST · строки 55–59

```
56 Инициализирует — : _EdSetup(NULL) , _NotifyObject(NULL) , _CurveEdOptions(FCurveEdOptions())
59 Пустое тело функции.
```

<a id="sym-1030254"></a>

## SDistributionCurveEditor::SLATE_ARGUMENT

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 61 · prototype

```
SDistributionCurveEditor::SLATE_ARGUMENT(UInterpCurveEdSetup *,EdSetup)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1030255"></a>

## SDistributionCurveEditor::~SDistributionCurveEditor

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 68 · prototype

```
SDistributionCurveEditor::~SDistributionCurveEditor()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030180)

<a id="sym-1030256"></a>

## SDistributionCurveEditor::Construct

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 71 · prototype

```
void SDistributionCurveEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030181)

Комментарий исходника

```
SCompoundWidget functions
```

<a id="sym-1030257"></a>

## SDistributionCurveEditor::RefreshViewport

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 74 · prototype

```
void SDistributionCurveEditor::RefreshViewport()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030182)

Комментарий исходника

```
IDistributionCurveEditor interface
```

<a id="sym-1030258"></a>

## SDistributionCurveEditor::CurveChanged

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 75 · prototype

```
void SDistributionCurveEditor::CurveChanged()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030183)

<a id="sym-1030259"></a>

## SDistributionCurveEditor::SetCurveVisible

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 76 · prototype

```
void SDistributionCurveEditor::SetCurveVisible(const UObject * InCurve,bool bShow)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030184)

<a id="sym-1030260"></a>

## SDistributionCurveEditor::ClearAllVisibleCurves

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 77 · prototype

```
void SDistributionCurveEditor::ClearAllVisibleCurves()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030185)

<a id="sym-1030261"></a>

## SDistributionCurveEditor::SetCurveSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 78 · prototype

```
void SDistributionCurveEditor::SetCurveSelected(const UObject * InCurve,bool bSelected)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030186)

<a id="sym-1030262"></a>

## SDistributionCurveEditor::ClearAllSelectedCurves

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 79 · prototype

```
void SDistributionCurveEditor::ClearAllSelectedCurves()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030187)

<a id="sym-1030263"></a>

## SDistributionCurveEditor::ScrollToFirstSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 80 · prototype

```
void SDistributionCurveEditor::ScrollToFirstSelected()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030188)

<a id="sym-1030264"></a>

## SDistributionCurveEditor::SetActiveTabToFirstSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 81 · prototype

```
void SDistributionCurveEditor::SetActiveTabToFirstSelected()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030189)

<a id="sym-1030265"></a>

## SDistributionCurveEditor::GetEdSetup

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 82 · prototype

```
UInterpCurveEdSetup * SDistributionCurveEditor::GetEdSetup()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030194)

<a id="sym-1030266"></a>

## SDistributionCurveEditor::GetStartIn

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 83 · prototype

```
float SDistributionCurveEditor::GetStartIn()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030195)

<a id="sym-1030267"></a>

## SDistributionCurveEditor::GetEndIn

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 84 · prototype

```
float SDistributionCurveEditor::GetEndIn()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030196)

<a id="sym-1030268"></a>

## SDistributionCurveEditor::SetPositionMarker

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 85 · prototype

```
void SDistributionCurveEditor::SetPositionMarker(bool bEnabled,float InPosition,const FColor & InMarkerColor)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030190)

<a id="sym-1030269"></a>

## SDistributionCurveEditor::SetEndMarker

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 86 · prototype

```
void SDistributionCurveEditor::SetEndMarker(bool bEnabled,float InEndPosition)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030191)

<a id="sym-1030270"></a>

## SDistributionCurveEditor::SetRegionMarker

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 87 · prototype

```
void SDistributionCurveEditor::SetRegionMarker(bool bEnabled,float InRegionStart,float InRegionEnd,const FColor & InRegionFillColor)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030192)

<a id="sym-1030271"></a>

## SDistributionCurveEditor::SetInSnap

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 88 · prototype

```
void SDistributionCurveEditor::SetInSnap(bool bEnabled,float SnapAmount,bool bInSnapToFrames)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030198)

<a id="sym-1030272"></a>

## SDistributionCurveEditor::SetViewInterval

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 89 · prototype

```
void SDistributionCurveEditor::SetViewInterval(float StartIn,float EndIn)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030197)

<a id="sym-1030273"></a>

## SDistributionCurveEditor::FitViewHorizontally

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 91 · prototype

```
void SDistributionCurveEditor::FitViewHorizontally()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030245)

Комментарий исходника

```
Fits the curve editor view horizontally to the curve data
```

<a id="sym-1030274"></a>

## SDistributionCurveEditor::FitViewVertically

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 93 · prototype

```
void SDistributionCurveEditor::FitViewVertically()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030248)

Комментарий исходника

```
Fits the curve editor view vertically to the curve data
```

<a id="sym-1030275"></a>

## SDistributionCurveEditor::GetSharedData

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 96 · prototype

```
TSharedPtr<FCurveEditorSharedData> SDistributionCurveEditor::GetSharedData()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030193)

Комментарий исходника

```
Accessors
```

<a id="sym-1030276"></a>

## SDistributionCurveEditor::OnDeleteKeys

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 99 · prototype

```
void SDistributionCurveEditor::OnDeleteKeys()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030209)

Комментарий исходника

```
Toolbar/menu command methods
```

<a id="sym-1030277"></a>

## SDistributionCurveEditor::OnFit

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 100 · prototype

```
void SDistributionCurveEditor::OnFit()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030214)

<a id="sym-1030278"></a>

## SDistributionCurveEditor::OnFitToSelected

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 101 · prototype

```
void SDistributionCurveEditor::OnFitToSelected()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030215)

<a id="sym-1030279"></a>

## SDistributionCurveEditor::OnFitHorizontally

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 102 · prototype

```
void SDistributionCurveEditor::OnFitHorizontally()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030212)

<a id="sym-1030280"></a>

## SDistributionCurveEditor::OnFitVertically

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 103 · prototype

```
void SDistributionCurveEditor::OnFitVertically()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030213)

<a id="sym-1030281"></a>

## SDistributionCurveEditor::OnSetTangentType

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 104 · prototype

```
void SDistributionCurveEditor::OnSetTangentType(int32 NewType)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030218)

<a id="sym-1030282"></a>

## SDistributionCurveEditor::OpenLabelMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 107 · prototype

```
void SDistributionCurveEditor::OpenLabelMenu()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030226)

Комментарий исходника

```
Methods for opening context menus
```

<a id="sym-1030283"></a>

## SDistributionCurveEditor::OpenKeyMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 108 · prototype

```
void SDistributionCurveEditor::OpenKeyMenu()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030227)

<a id="sym-1030284"></a>

## SDistributionCurveEditor::OpenGeneralMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 109 · prototype

```
void SDistributionCurveEditor::OpenGeneralMenu()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030228)

<a id="sym-1030285"></a>

## SDistributionCurveEditor::OpenCurveMenu

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 110 · prototype

```
void SDistributionCurveEditor::OpenCurveMenu()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030229)

<a id="sym-1030286"></a>

## SDistributionCurveEditor::CloseEntryPopup

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 112 · prototype

```
void SDistributionCurveEditor::CloseEntryPopup()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030230)

<a id="sym-1030287"></a>

## SDistributionCurveEditor::CreateLayout

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 115 · prototype

```
void SDistributionCurveEditor::CreateLayout(FCurveEdOptions CurveEdOptions)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030199)

Комментарий исходника

```
Creates the geometry mode controls
```

<a id="sym-1030288"></a>

## SDistributionCurveEditor::GetLargeIconVisibility

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 118 · prototype

```
EVisibility SDistributionCurveEditor::GetLargeIconVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030200)

Комментарий исходника

```
Query whether or not we're in small icon mode
```

<a id="sym-1030289"></a>

## SDistributionCurveEditor::BuildToolBar

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 121 · prototype

```
TSharedRef<SHorizontalBox> SDistributionCurveEditor::BuildToolBar()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030201)

Комментарий исходника

```
Builds the toolbar widget for the ParticleSystem editor
```

<a id="sym-1030290"></a>

## SDistributionCurveEditor::BindCommands

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 124 · prototype

```
void SDistributionCurveEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030202)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-1030291"></a>

## SDistributionCurveEditor::OnRemoveCurve

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 127 · prototype

```
void SDistributionCurveEditor::OnRemoveCurve()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030203)

Комментарий исходника

```
Toolbar/menu command methods
```

<a id="sym-1030292"></a>

## SDistributionCurveEditor::OnRemoveAllCurves

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 128 · prototype

```
void SDistributionCurveEditor::OnRemoveAllCurves()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030204)

<a id="sym-1030293"></a>

## SDistributionCurveEditor::OnSetTime

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 129 · prototype

```
void SDistributionCurveEditor::OnSetTime()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030205)

<a id="sym-1030294"></a>

## SDistributionCurveEditor::OnSetValue

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 130 · prototype

```
void SDistributionCurveEditor::OnSetValue()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030206)

<a id="sym-1030295"></a>

## SDistributionCurveEditor::OnSetColor

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 131 · prototype

```
void SDistributionCurveEditor::OnSetColor()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030207)

<a id="sym-1030296"></a>

## SDistributionCurveEditor::OnScaleTimes

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 132 · prototype

```
void SDistributionCurveEditor::OnScaleTimes(ECurveScaleScope::Type Scope)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030210)

<a id="sym-1030297"></a>

## SDistributionCurveEditor::OnScaleValues

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 133 · prototype

```
void SDistributionCurveEditor::OnScaleValues(ECurveScaleScope::Type Scope)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030211)

<a id="sym-1030298"></a>

## SDistributionCurveEditor::OnScaleSingleCurveTimes

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 134 · prototype

```
void SDistributionCurveEditor::OnScaleSingleCurveTimes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1030299"></a>

## SDistributionCurveEditor::OnScaleSingleCurveValues

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 135 · prototype

```
void SDistributionCurveEditor::OnScaleSingleCurveValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-1030300"></a>

## SDistributionCurveEditor::OnSetMode

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 136 · prototype

```
void SDistributionCurveEditor::OnSetMode(int32 NewMode)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030216)

<a id="sym-1030301"></a>

## SDistributionCurveEditor::IsModeChecked

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 137 · prototype

```
bool SDistributionCurveEditor::IsModeChecked(int32 Mode) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030217)

<a id="sym-1030302"></a>

## SDistributionCurveEditor::IsTangentTypeChecked

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 138 · prototype

```
bool SDistributionCurveEditor::IsTangentTypeChecked(int32 Type) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030219)

<a id="sym-1030303"></a>

## SDistributionCurveEditor::OnFlattenTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 139 · prototype

```
void SDistributionCurveEditor::OnFlattenTangents()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030220)

<a id="sym-1030304"></a>

## SDistributionCurveEditor::OnStraightenTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 140 · prototype

```
void SDistributionCurveEditor::OnStraightenTangents()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030221)

<a id="sym-1030305"></a>

## SDistributionCurveEditor::OnShowAllTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 141 · prototype

```
void SDistributionCurveEditor::OnShowAllTangents()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030222)

<a id="sym-1030306"></a>

## SDistributionCurveEditor::IsShowAllTangentsChecked

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 142 · prototype

```
bool SDistributionCurveEditor::IsShowAllTangentsChecked() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030223)

<a id="sym-1030307"></a>

## SDistributionCurveEditor::OnCreateTab

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 143 · prototype

```
void SDistributionCurveEditor::OnCreateTab()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030224)

<a id="sym-1030308"></a>

## SDistributionCurveEditor::OnDeleteTab

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 144 · prototype

```
void SDistributionCurveEditor::OnDeleteTab()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030225)

<a id="sym-1030309"></a>

## SDistributionCurveEditor::BuildMenuWidgetLabel

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 147 · prototype

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetLabel()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030231)

Комментарий исходника

```
Methods for building context menus
```

<a id="sym-1030310"></a>

## SDistributionCurveEditor::BuildMenuWidgetKey

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 148 · prototype

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetKey()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030232)

<a id="sym-1030311"></a>

## SDistributionCurveEditor::BuildMenuWidgetGeneral

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 149 · prototype

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetGeneral()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030233)

<a id="sym-1030312"></a>

## SDistributionCurveEditor::BuildMenuWidgetCurve

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 150 · prototype

```
TSharedRef<SWidget> SDistributionCurveEditor::BuildMenuWidgetCurve()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030234)

<a id="sym-1030313"></a>

## SDistributionCurveEditor::TabSelectionChanged

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 153 · prototype

```
void SDistributionCurveEditor::TabSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030235)

Комментарий исходника

```
Methods related to the tab combobox
```

<a id="sym-1030314"></a>

## SDistributionCurveEditor::SetTabSelection

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 154 · prototype

```
void SDistributionCurveEditor::SetTabSelection(TSharedPtr<FString> NewSelection,bool bUpdateWidget)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030236)

<a id="sym-1030315"></a>

## SDistributionCurveEditor::KeyTimeCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 157 · prototype

```
void SDistributionCurveEditor::KeyTimeCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030237)

Комментарий исходника

```
On commit callbacks for various user input dialogs
```

<a id="sym-1030316"></a>

## SDistributionCurveEditor::KeyValueCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 158 · prototype

```
void SDistributionCurveEditor::KeyValueCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030238)

<a id="sym-1030317"></a>

## SDistributionCurveEditor::ScaleTimeCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 159 · prototype

```
void SDistributionCurveEditor::ScaleTimeCommitted(const FText & CommentText,ETextCommit::Type CommitInfo,ECurveScaleScope::Type Scope)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030239)

<a id="sym-1030318"></a>

## SDistributionCurveEditor::ScaleValueCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 160 · prototype

```
void SDistributionCurveEditor::ScaleValueCommitted(const FText & CommentText,ETextCommit::Type CommitInfo,ECurveScaleScope::Type Scope)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030241)

<a id="sym-1030319"></a>

## SDistributionCurveEditor::TabNameCommitted

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 161 · prototype

```
void SDistributionCurveEditor::TabNameCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030243)

<a id="sym-1030320"></a>

## SDistributionCurveEditor::NotifyPendingCurveChange

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 164 · prototype

```
bool SDistributionCurveEditor::NotifyPendingCurveChange(bool bSelectedOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030244)

Комментарий исходника

```
Helper function to handle undo/redo
```

<a id="sym-1030321"></a>

## SDistributionCurveEditor::ModifyTangents

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 167 · prototype

```
void SDistributionCurveEditor::ModifyTangents(bool bDoStraighten)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030250)

Комментарий исходника

```
Straightens or flattens all curve tangents
```

<a id="sym-1030322"></a>

## SDistributionCurveEditor::GetSelectedTab

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 170 · prototype

```
TSharedPtr<FString> SDistributionCurveEditor::GetSelectedTab() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030251)

Комментарий исходника

```
Helper method to set selected tab
```

<a id="sym-1030323"></a>

## SDistributionCurveEditor::IterateKeys

Source/Editor/DistCurveEditor/Private/SDistributionCurveEditor.h, строка 173 · prototype

```
void SDistributionCurveEditor::IterateKeys(TFunctionRef<void (int32,int32,FCurveEdEntry &,FCurveEdInterface &)> IteratorCallback)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030247)

Комментарий исходника

```
Helper function to iterate all selected curve keys if any are selected, otherwise all the keys in all the curves
```

<a id="sym-1030324"></a>

## IDistributionCurveEditorModule::CreateCurveEditorWidget

Source/Editor/DistCurveEditor/Public/DistCurveEditorModule.h, строка 24 · prototype

```
TSharedRef<IDistributionCurveEditor> IDistributionCurveEditorModule::CreateCurveEditorWidget(UInterpCurveEdSetup * EdSetup,FCurveEdNotifyInterface * NotifyObject)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030325"></a>

## IDistributionCurveEditorModule::CreateCurveEditorWidget

Source/Editor/DistCurveEditor/Public/DistCurveEditorModule.h, строка 25 · prototype

```
TSharedRef<IDistributionCurveEditor> IDistributionCurveEditorModule::CreateCurveEditorWidget(UInterpCurveEdSetup * EdSetup,FCurveEdNotifyInterface * NotifyObject,IDistributionCurveEditor::FCurveEdOptions Options)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030326"></a>

## FCurveEdNotifyInterface::PreEditCurve

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 17 · function

```
void FCurveEdNotifyInterface::PreEditCurve(TArray<UObject * > CurvesAboutToChange)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1030327"></a>

## FCurveEdNotifyInterface::PostEditCurve

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 18 · function

```
void FCurveEdNotifyInterface::PostEditCurve()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1030328"></a>

## FCurveEdNotifyInterface::MovedKey

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 20 · function

```
void FCurveEdNotifyInterface::MovedKey()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1030329"></a>

## FCurveEdNotifyInterface::DesireUndo

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 22 · function

```
void FCurveEdNotifyInterface::DesireUndo()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1030330"></a>

## FCurveEdNotifyInterface::DesireRedo

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 23 · function

```
void FCurveEdNotifyInterface::DesireRedo()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1030331"></a>

## FCurveEdNotifyInterface::OnCurveLabelClicked

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 30 · function

```
void FCurveEdNotifyInterface::OnCurveLabelClicked(UObject * CurveObject)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1030332"></a>

## IDistributionCurveEditor::RefreshViewport

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 42 · prototype

```
void IDistributionCurveEditor::RefreshViewport()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030333"></a>

## IDistributionCurveEditor::CurveChanged

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 45 · prototype

```
void IDistributionCurveEditor::CurveChanged()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030334"></a>

## IDistributionCurveEditor::SetCurveVisible

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 48 · prototype

```
void IDistributionCurveEditor::SetCurveVisible(const UObject * InCurve,bool bShow)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030335"></a>

## IDistributionCurveEditor::ClearAllVisibleCurves

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 51 · prototype

```
void IDistributionCurveEditor::ClearAllVisibleCurves()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030336"></a>

## IDistributionCurveEditor::SetCurveSelected

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 54 · prototype

```
void IDistributionCurveEditor::SetCurveSelected(const UObject * InCurve,bool bSelected)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030337"></a>

## IDistributionCurveEditor::ClearAllSelectedCurves

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 57 · prototype

```
void IDistributionCurveEditor::ClearAllSelectedCurves()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030338"></a>

## IDistributionCurveEditor::ScrollToFirstSelected

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 60 · prototype

```
void IDistributionCurveEditor::ScrollToFirstSelected()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030339"></a>

## IDistributionCurveEditor::SetActiveTabToFirstSelected

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 63 · prototype

```
void IDistributionCurveEditor::SetActiveTabToFirstSelected()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030340"></a>

## IDistributionCurveEditor::GetEdSetup

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 66 · prototype

```
UInterpCurveEdSetup * IDistributionCurveEditor::GetEdSetup()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030341"></a>

## IDistributionCurveEditor::GetStartIn

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 67 · prototype

```
float IDistributionCurveEditor::GetStartIn()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030342"></a>

## IDistributionCurveEditor::GetEndIn

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 68 · prototype

```
float IDistributionCurveEditor::GetEndIn()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030343"></a>

## IDistributionCurveEditor::SetPositionMarker

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 69 · prototype

```
void IDistributionCurveEditor::SetPositionMarker(bool bEnabled,float InPosition,const FColor & InMarkerColor)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030344"></a>

## IDistributionCurveEditor::SetEndMarker

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 70 · prototype

```
void IDistributionCurveEditor::SetEndMarker(bool bEnabled,float InEndPosition)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030345"></a>

## IDistributionCurveEditor::SetRegionMarker

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 71 · prototype

```
void IDistributionCurveEditor::SetRegionMarker(bool bEnabled,float InRegionStart,float InRegionEnd,const FColor & InRegionFillColor)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030346"></a>

## IDistributionCurveEditor::SetInSnap

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 72 · prototype

```
void IDistributionCurveEditor::SetInSnap(bool bEnabled,float SnapAmount,bool bInSnapToFrames)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030347"></a>

## IDistributionCurveEditor::SetViewInterval

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 73 · prototype

```
void IDistributionCurveEditor::SetViewInterval(float StartIn,float EndIn)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030348"></a>

## IDistributionCurveEditor::FitViewHorizontally

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 76 · prototype

```
void IDistributionCurveEditor::FitViewHorizontally()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030349"></a>

## IDistributionCurveEditor::FitViewVertically

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 77 · prototype

```
void IDistributionCurveEditor::FitViewVertically()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030350"></a>

## IDistributionCurveEditor::FCurveEdOptions::FCurveEdOptions

Source/Editor/DistCurveEditor/Public/IDistCurveEditor.h, строка 83 · function

```
IDistributionCurveEditor::FCurveEdOptions::FCurveEdOptions()
```

AST · строки 83–85

```
84 Инициализирует — :bAlwaysShowScrollbar(false)
85 Пустое тело функции.
```

<a id="sym-1030351"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Documentation/Private/Documentation.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogDocumentation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1030352"></a>

## FDocumentation::Create

Source/Editor/Documentation/Private/Documentation.cpp, строка 45 · function

```
TSharedRef<IDocumentation> FDocumentation::Create()
```

AST · строки 45–48

```
47 Возвращает MakeShareable( new FDocumentation() )
```

<a id="sym-1030353"></a>

## FDocumentation::FDocumentation

Source/Editor/Documentation/Private/Documentation.cpp, строка 50 · function

```
FDocumentation::FDocumentation()
```

AST · строки 50–77

```
52 Если (FApp::CanEverRender() && !IsRunningCommandlet())
54   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
55   Вызывает MainFrameModule.OnMainFrameSDKNotInstalled().AddRaw(this, &FDocumentation::HandleSDKNotInstalled)
57   Если (const UDocumentationSettings* DocSettings = GetDefault<UDocumentationSettings>())
59     Перебор — for (const FDocumentationBaseUrl& BaseUrl : DocSettings->DocumentationBaseUrls)
61       Если (!RegisterBaseUrl(BaseUrl.Id, BaseUrl.Url))
63         Вызывает UE_LOGF(LogDocumentation, Warning, "Could not register documentation base URL: %ls", *BaseUrl.Id)
68   Вызывает AddSourcePath(FPaths::Combine(FPaths::ProjectDir(), TEXT("Documentation"), TEXT("Source")))
69   Перебор — for (TSharedRef<IPlugin> Plugin : IPluginManager::Get().GetEnabledPlugins())
71     Вызывает AddSourcePath(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Documentation"), TEXT("Source")))
73   Вызывает AddSourcePath(FPaths::Combine(FPaths::EngineDir(), TEXT("Documentation"), TEXT("Source")))
76 Вызывает RegisterConfigRedirects()
```

<a id="sym-1030354"></a>

## FDocumentation::~FDocumentation

Source/Editor/Documentation/Private/Documentation.cpp, строка 79 · function

```
FDocumentation::~FDocumentation()
```

AST · строки 79–82

```
80 Пустое тело функции.
```

<a id="sym-1030355"></a>

## FDocumentation::OpenHome

Source/Editor/Documentation/Private/Documentation.cpp, строка 84 · function

```
bool FDocumentation::OpenHome(FDocumentationSourceInfo Source,const FString & BaseUrlId) const
```

AST · строки 84–87

```
86 Возвращает Open(TEXT("%ROOT%"), Source, BaseUrlId)
```

<a id="sym-1030356"></a>

## FDocumentation::OpenHome

Source/Editor/Documentation/Private/Documentation.cpp, строка 89 · function

```
bool FDocumentation::OpenHome(const FCultureRef & Culture,FDocumentationSourceInfo Source,const FString & BaseUrlId) const
```

AST · строки 89–92

```
91 Возвращает Open(TEXT("%ROOT%"), Culture, Source, BaseUrlId)
```

<a id="sym-1030357"></a>

## FDocumentation::OpenAPIHome

Source/Editor/Documentation/Private/Documentation.cpp, строка 94 · function

```
bool FDocumentation::OpenAPIHome(FDocumentationSourceInfo Source) const
```

AST · строки 94–107

```
96 Объявляет — FString Url;
97 Вызывает FUnrealEdMisc::Get().GetURL(TEXT("APIDocsURL"), Url, true)
99 Если (!Url.IsEmpty())
101   Вызывает FUnrealEdMisc::Get().ReplaceDocumentationURLWildcards(Url, FInternationalization::Get().GetCurrentCulture())
102   Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
104   Возвращает true
106 Возвращает false
```

<a id="sym-1030358"></a>

## FDocumentation::Open

Source/Editor/Documentation/Private/Documentation.cpp, строка 109 · function

```
bool FDocumentation::Open(const FString & Link,FDocumentationSourceInfo Source,const FString & BaseUrlId) const
```

AST · строки 109–112

```
111 Возвращает OpenUrl(Link, FInternationalization::Get().GetCurrentCulture(), Source, BaseUrlId)
```

<a id="sym-1030359"></a>

## FDocumentation::Open

Source/Editor/Documentation/Private/Documentation.cpp, строка 114 · function

```
bool FDocumentation::Open(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo Source,const FString & BaseUrlId) const
```

Возвращает результат OpenUrl с аргументами Link, Culture, Source, BaseUrlId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает OpenUrl(Link, Culture, Source, BaseUrlId)
```

<a id="sym-1030360"></a>

## FDocumentation::CreateAnchor

Source/Editor/Documentation/Private/Documentation.cpp, строка 119 · function

```
TSharedRef<SWidget> FDocumentation::CreateAnchor(const TAttribute<FString> & Link,const FString & PreviewLink,const FString & PreviewExcerptName,const TAttribute<FString> & BaseUrlId) const
```

AST · строки 119–126

```
121 Возвращает SNew( SDocumentationAnchor ) .Link(Link) .PreviewLink(PreviewLink) .PreviewExcerptName(PreviewExcerptName) .BaseUrlId(BaseUrlId)
```

<a id="sym-1030361"></a>

## FDocumentation::GetPage

Source/Editor/Documentation/Private/Documentation.cpp, строка 128 · function

```
TSharedRef<IDocumentationPage> FDocumentation::GetPage(const FString & Link,const TSharedPtr<FParserConfiguration> & Config,const FDocumentationStyle & Style)
```

AST · строки 128–149

```
130 Объявляет — TSharedPtr< IDocumentationPage > Page;
131 Объявляет — const TWeakPtr< IDocumentationPage >* ExistingPagePtr = LoadedPages.Find( Link );
133 Если ( ExistingPagePtr != NULL )
135   Объявляет — const TSharedPtr< IDocumentationPage > ExistingPage = ExistingPagePtr->Pin();
136   Если ( ExistingPage.IsValid() )
138     Записывает в Page значение ExistingPage
142 Если ( !Page.IsValid() )
144   Записывает в Page значение FDocumentationPage::Create( Link, FUDNParser::Create( Config, Style ) )
145   Вызывает LoadedPages.Add( Link, TWeakPtr< IDocumentationPage >( Page ) )
148 Возвращает Page.ToSharedRef()
```

<a id="sym-1030362"></a>

## FDocumentation::PageExists

Source/Editor/Documentation/Private/Documentation.cpp, строка 151 · function

```
bool FDocumentation::PageExists(const FString & Link) const
```

AST · строки 151–168

```
153 Объявляет — const TWeakPtr< IDocumentationPage >* ExistingPagePtr = LoadedPages.Find(Link);
154 Если (ExistingPagePtr != NULL)
156   Возвращает true
159 Перебор — for (const FString& SourcePath : SourcePaths)
161   Объявляет — FString LinkPath = FDocumentationLink::ToSourcePath(Link, SourcePath);
162   Если (FPaths::FileExists(LinkPath))
164     Возвращает true
167 Возвращает false
```

<a id="sym-1030363"></a>

## FDocumentation::PageExists

Source/Editor/Documentation/Private/Documentation.cpp, строка 170 · function

```
bool FDocumentation::PageExists(const FString & Link,const FCultureRef & Culture) const
```

AST · строки 170–187

```
172 Объявляет — const TWeakPtr< IDocumentationPage >* ExistingPagePtr = LoadedPages.Find(Link);
173 Если (ExistingPagePtr != NULL)
175   Возвращает true
178 Перебор — for (const FString& SourcePath : SourcePaths)
180   Объявляет — FString LinkPath = FDocumentationLink::ToSourcePath(Link, Culture, SourcePath);
181   Если (FPaths::FileExists(LinkPath))
183     Возвращает true
186 Возвращает false
```

<a id="sym-1030364"></a>

## FDocumentation::GetSourcePaths

Source/Editor/Documentation/Private/Documentation.cpp, строка 189 · function

```
const TArray<FString> & FDocumentation::GetSourcePaths() const
```

Границы Ctags · строки 189–192

```
191 Возвращает SourcePaths
```

<a id="sym-1030365"></a>

## FDocumentation::CreateToolTip

Source/Editor/Documentation/Private/Documentation.cpp, строка 194 · function

```
TSharedRef<class SToolTip> FDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedPtr<SWidget> & OverrideContent,const FString & Link,const FString & ExcerptName) const
```

AST · строки 194–197

```
196 Возвращает CreateToolTip(Text, OverrideContent, Link, ExcerptName, FText())
```

<a id="sym-1030366"></a>

## FDocumentation::CreateToolTip

Source/Editor/Documentation/Private/Documentation.cpp, строка 199 · function

```
TSharedRef<class SToolTip> FDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedPtr<SWidget> & OverrideContent,const FString & Link,const FString & ExcerptName,const TAttribute<FText> & Shortcut) const
```

AST · строки 199–238

```
201 Объявляет — TSharedPtr< SDocumentationToolTip > DocToolTip;
203 Если ( !Text.IsBound() && Text.Get().IsEmpty() )
205   Возвращает SNew( SToolTip )
208 Если ( OverrideContent.IsValid() )
210   Операция — SAssignNew( DocToolTip, SDocumentationToolTip ) .DocumentationLink( Link ) .ExcerptName( ExcerptName ) .Shortcut(Shortcut) [ OverrideContent.ToSharedRef() ]
218 Иначе
220   Вызывает SAssignNew(DocToolTip, SDocumentationToolTip) .Text(Text) .DocumentationLink(Link) .ExcerptName(ExcerptName) .Shortcut(Shortcut)
227 Возвращает SNew( SToolTip ) .IsInteractive( DocToolTip.ToSharedRef(), &SDocumentationToolTip::IsInteractive ) // Emulate text-only tool-tip styling that SToolTip uses when no custom content is supplied. We want documentation tool-tips to // be styled just like text-only tool-tips .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) // The documentation tooltip has padding built in, so that it can style its own background within the tooltip borders. .TextMargin(FMargin(0.0f)) [ DocToolTip.ToSharedRef() ]
```

<a id="sym-1030367"></a>

## FDocumentation::CreateToolTip

Source/Editor/Documentation/Private/Documentation.cpp, строка 240 · function

```
TSharedRef<class SToolTip> FDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedRef<SWidget> & OverrideContent,const TSharedPtr<SVerticalBox> & DocVerticalBox,const FString & Link,const FString & ExcerptName) const
```

AST · строки 240–269

```
242 Объявляет — TSharedRef<SDocumentationToolTip> DocToolTip = SNew(SDocumentationToolTip) .Text(Text) .DocumentationLink(Link) .ExcerptName(ExcerptName) .AddDocumentation(false) .DocumentationMargin(7) [ OverrideContent ];
253 Если (DocVerticalBox.IsValid())
255   Вызывает DocToolTip->AddDocumentation(DocVerticalBox)
258 Возвращает SNew(SToolTip) .IsInteractive(DocToolTip, &SDocumentationToolTip::IsInteractive) // Emulate text-only tool-tip styling that SToolTip uses when no custom content is supplied. We want documentation tool-tips to // be styled just like text-only tool-tips .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) // The documentation tooltip has padding built in, so that it can style its own background within the tooltip borders. .TextMargin(FMargin(0.0f)) [ DocToolTip ]
```

<a id="sym-1030368"></a>

## FDocumentation::HandleSDKNotInstalled

Source/Editor/Documentation/Private/Documentation.cpp, строка 271 · function

```
void FDocumentation::HandleSDKNotInstalled(const FString & PlatformName,const FString & InDocumentationPage)
```

AST · строки 271–278

```
273 Если (FPackageName::IsValidLongPackageName(InDocumentationPage, true))
275   Завершает вызов без значения
277 Вызывает IDocumentation::Get()->Open(InDocumentationPage)
```

<a id="sym-1030369"></a>

## FDocumentation::RegisterBaseUrl

Source/Editor/Documentation/Private/Documentation.cpp, строка 280 · function

```
bool FDocumentation::RegisterBaseUrl(const FString & Id,const FString & Url)
```

AST · строки 280–293

```
282 Если (!Id.IsEmpty() && !Url.IsEmpty())
284   Если (!RegisteredBaseUrls.Contains(Id))
286     Вызывает RegisteredBaseUrls.Add(Id, Url)
287     Возвращает true
289   Вызывает UE_LOGF(LogDocumentation, Warning, "Could not register documentation base URL with ID: %ls. This ID is already in use.", *Id)
290   Возвращает false
292 Возвращает false
```

<a id="sym-1030370"></a>

## FDocumentation::GetBaseUrl

Source/Editor/Documentation/Private/Documentation.cpp, строка 295 · function

```
FString FDocumentation::GetBaseUrl(const FString & Id) const
```

AST · строки 295–310

```
297 Если (!Id.IsEmpty())
299   Объявляет — const FString* BaseUrl = RegisteredBaseUrls.Find(Id);
300   Если (BaseUrl != NULL && !BaseUrl->IsEmpty())
302     Возвращает *BaseUrl
304   Вызывает UE_LOGF(LogDocumentation, Warning, "Could not resolve base URL with ID: %ls. It may not have been registered.", *Id)
307 Объявляет — FString DefaultUrl;
308 Вызывает FUnrealEdMisc::Get().GetURL(TEXT("DocumentationURL"), DefaultUrl, true)
309 Возвращает DefaultUrl
```

<a id="sym-1030371"></a>

## FDocumentation::AddSourcePath

Source/Editor/Documentation/Private/Documentation.cpp, строка 312 · function

```
bool FDocumentation::AddSourcePath(const FString & Path)
```

AST · строки 312–320

```
314 Если (!Path.IsEmpty() && FPaths::DirectoryExists(Path))
316   Вызывает SourcePaths.Add(Path)
317   Возвращает true
319 Возвращает false
```

<a id="sym-1030372"></a>

## FDocumentation::RegisterRedirect

Source/Editor/Documentation/Private/Documentation.cpp, строка 322 · function

```
bool FDocumentation::RegisterRedirect(const FName & Owner,const FDocumentationRedirect & Redirect)
```

Возвращает результат RedirectRegistry.Register с аргументами Owner, Redirect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает RedirectRegistry.Register(Owner, Redirect)
```

<a id="sym-1030373"></a>

## FDocumentation::UnregisterRedirects

Source/Editor/Documentation/Private/Documentation.cpp, строка 327 · function

```
void FDocumentation::UnregisterRedirects(const FName & Owner)
```

Передаёт управление RedirectRegistry.UnregisterAll с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает RedirectRegistry.UnregisterAll(Owner)
```

<a id="sym-1030374"></a>

## FDocumentation::OpenUrl

Source/Editor/Documentation/Private/Documentation.cpp, строка 332 · function

```
bool FDocumentation::OpenUrl(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo Source,const FString & BaseUrlId) const
```

AST · строки 332–401

```
335 Объявляет — const FDocumentationUrl OriginalUrl(Link, BaseUrlId);
338 Объявляет — const FDocumentationUrl TargetUrl = RedirectUrl(OriginalUrl);
341 Если (TargetUrl.Link.StartsWith(TEXT("http")) || TargetUrl.Link.StartsWith(TEXT("https")))
343   Объявляет — FText Message = LOCTEXT("OpeningURLMessage", "You are about to open an external URL. This will open your web browser. Do you want to proceed?");
344   Объявляет — FText URLDialog = LOCTEXT("OpeningURLTitle", "Open external link");
346   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(Message, URLDialog, "SuppressOpenURLWarning");
347   Записывает в Info.ConfirmText значение LOCTEXT("OpenURL_yes", "Yes")
348   Записывает в Info.CancelText значение LOCTEXT("OpenURL_no", "No")
349   Объявляет — FSuppressableWarningDialog OpenURLWarning(Info);
350   Если (OpenURLWarning.ShowModal() == FSuppressableWarningDialog::Cancel)
352     Возвращает false
354   Иначе
356     Вызывает FPlatformProcess::LaunchURL(*TargetUrl.Link, nullptr, nullptr)
357     Возвращает true
361 Объявляет — FString DocumentationUrl;
363 Если (!FParse::Param(FCommandLine::Get(), TEXT("testdocs")))
366   Объявляет — const FString DiskPath = FDocumentationLink::ToFilePath(TargetUrl.Link, Culture);
367   Если (FPaths::FileExists(DiskPath))
369     Записывает в DocumentationUrl значение FDocumentationLink::ToFileUrl(TargetUrl.Link, Culture, Source)
371   Иначе
371     Если (const FCulturePtr FallbackCulture = FInternationalization::Get().GetCulture(TEXT("en")))
373       Объявляет — const FString FallbackDiskPath = FDocumentationLink::ToFilePath(TargetUrl.Link, FallbackCulture.ToSharedRef());
374       Если (FPaths::FileExists(FallbackDiskPath))
376         Записывает в DocumentationUrl значение FDocumentationLink::ToFileUrl(TargetUrl.Link, FallbackCulture.ToSharedRef(), Source)
381 Если (DocumentationUrl.IsEmpty())
383   Записывает в DocumentationUrl значение FDocumentationLink::ToUrl(TargetUrl.Link, Culture, Source, TargetUrl.BaseUrlId)
386 Если (!DocumentationUrl.IsEmpty())
388   Вызывает FPlatformProcess::LaunchURL(*DocumentationUrl, nullptr, nullptr)
390   Если (FEngineAnalytics::IsAvailable())
392     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Documentation"), TEXT("OpenedPage"), TargetUrl.Link)
395   Возвращает true
397 Иначе
399   Возвращает false
```

<a id="sym-1030375"></a>

## FDocumentation::RedirectUrl

Source/Editor/Documentation/Private/Documentation.cpp, строка 403 · function

```
FDocumentationUrl FDocumentation::RedirectUrl(const FDocumentationUrl & OriginalUrl) const
```

AST · строки 403–415

```
405 Объявляет — FDocumentationRedirect Redirect;
406 Если (!RedirectRegistry.GetRedirect(OriginalUrl.Link, Redirect))
408   Возвращает OriginalUrl
410 Иначе
412   Вызывает UE_LOGF(LogDocumentation, Log, "Documentation link \"%ls\" was redirected to \"%ls\"", *OriginalUrl.ToString(), *Redirect.ToUrl.ToString())
413   Возвращает Redirect.ToUrl
```

<a id="sym-1030376"></a>

## FDocumentation::RegisterConfigRedirects

Source/Editor/Documentation/Private/Documentation.cpp, строка 417 · function

```
void FDocumentation::RegisterConfigRedirects()
```

AST · строки 417–433

```
420 Вызывает UnregisterRedirects(NAME_None)
422 Объявляет — const UDocumentationSettings* DocumentationSettings = GetDefault<UDocumentationSettings>();
423 Если (!DocumentationSettings)
425   Завершает вызов без значения
429 Перебор — for (const FDocumentationRedirect& ConfigRedirect : ReverseIterate(DocumentationSettings->DocumentationRedirects))
431   Вызывает RegisterRedirect(NAME_None, ConfigRedirect)
```

<a id="sym-1030377"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Documentation/Private/Documentation.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDocumentation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1030378"></a>

## FDocumentation::Create

Source/Editor/Documentation/Private/Documentation.h, строка 23 · prototype

```
TSharedRef<IDocumentation> FDocumentation::Create()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030352)

<a id="sym-1030379"></a>

## FDocumentation::~FDocumentation

Source/Editor/Documentation/Private/Documentation.h, строка 27 · prototype

```
FDocumentation::~FDocumentation()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030354)

<a id="sym-1030380"></a>

## FDocumentation::OpenHome

Source/Editor/Documentation/Private/Documentation.h, строка 29 · prototype

```
bool FDocumentation::OpenHome(FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030355)

<a id="sym-1030381"></a>

## FDocumentation::OpenHome

Source/Editor/Documentation/Private/Documentation.h, строка 31 · prototype

```
bool FDocumentation::OpenHome(const FCultureRef & Culture,FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030356)

<a id="sym-1030382"></a>

## FDocumentation::OpenAPIHome

Source/Editor/Documentation/Private/Documentation.h, строка 33 · prototype

```
bool FDocumentation::OpenAPIHome(FDocumentationSourceInfo Source=FDocumentationSourceInfo ()) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030357)

<a id="sym-1030383"></a>

## FDocumentation::Open

Source/Editor/Documentation/Private/Documentation.h, строка 35 · prototype

```
bool FDocumentation::Open(const FString & Link,FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030358)

<a id="sym-1030384"></a>

## FDocumentation::Open

Source/Editor/Documentation/Private/Documentation.h, строка 37 · prototype

```
bool FDocumentation::Open(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030359)

<a id="sym-1030385"></a>

## FDocumentation::CreateAnchor

Source/Editor/Documentation/Private/Documentation.h, строка 39 · prototype

```
TSharedRef<SWidget> FDocumentation::CreateAnchor(const TAttribute<FString> & Link,const FString & PreviewLink=FString (),const FString & PreviewExcerptName=FString (),const TAttribute<FString> & BaseUrlId=FString ()) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030360)

<a id="sym-1030386"></a>

## FDocumentation::GetPage

Source/Editor/Documentation/Private/Documentation.h, строка 41 · prototype

```
TSharedRef<IDocumentationPage> FDocumentation::GetPage(const FString & Link,const TSharedPtr<FParserConfiguration> & Config,const FDocumentationStyle & Style=FDocumentationStyle ())
```

[Разбор связанной реализации](symbols-1031.md#sym-1030361)

<a id="sym-1030387"></a>

## FDocumentation::PageExists

Source/Editor/Documentation/Private/Documentation.h, строка 43 · prototype

```
bool FDocumentation::PageExists(const FString & Link) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030362)

<a id="sym-1030388"></a>

## FDocumentation::PageExists

Source/Editor/Documentation/Private/Documentation.h, строка 45 · prototype

```
bool FDocumentation::PageExists(const FString & Link,const FCultureRef & Culture) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030363)

<a id="sym-1030389"></a>

## FDocumentation::GetSourcePaths

Source/Editor/Documentation/Private/Documentation.h, строка 47 · prototype

```
const TArray<FString> & FDocumentation::GetSourcePaths() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030364)

<a id="sym-1030390"></a>

## FDocumentation::CreateToolTip

Source/Editor/Documentation/Private/Documentation.h, строка 49 · prototype

```
TSharedRef<class SToolTip> FDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedPtr<SWidget> & OverrideContent,const FString & Link,const FString & ExcerptName) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030365)

<a id="sym-1030391"></a>

## FDocumentation::CreateToolTip

Source/Editor/Documentation/Private/Documentation.h, строка 51 · prototype

```
TSharedRef<class SToolTip> FDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedPtr<SWidget> & OverrideContent,const FString & Link,const FString & ExcerptName,const TAttribute<FText> & Shortcut) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030366)

<a id="sym-1030392"></a>

## FDocumentation::CreateToolTip

Source/Editor/Documentation/Private/Documentation.h, строка 53 · prototype

```
TSharedRef<class SToolTip> FDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedRef<SWidget> & OverrideContent,const TSharedPtr<SVerticalBox> & DocVerticalBox,const FString & Link,const FString & ExcerptName) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030367)

<a id="sym-1030393"></a>

## FDocumentation::RegisterBaseUrl

Source/Editor/Documentation/Private/Documentation.h, строка 55 · prototype

```
bool FDocumentation::RegisterBaseUrl(const FString & Id,const FString & Url)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030369)

<a id="sym-1030394"></a>

## FDocumentation::GetBaseUrl

Source/Editor/Documentation/Private/Documentation.h, строка 57 · prototype

```
FString FDocumentation::GetBaseUrl(const FString & Id) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030370)

<a id="sym-1030395"></a>

## FDocumentation::RegisterRedirect

Source/Editor/Documentation/Private/Documentation.h, строка 59 · prototype

```
bool FDocumentation::RegisterRedirect(const FName & Owner,const FDocumentationRedirect & Redirect)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030372)

<a id="sym-1030396"></a>

## FDocumentation::UnregisterRedirects

Source/Editor/Documentation/Private/Documentation.h, строка 61 · prototype

```
void FDocumentation::UnregisterRedirects(const FName & Owner)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030373)

<a id="sym-1030397"></a>

## FDocumentation::FDocumentation

Source/Editor/Documentation/Private/Documentation.h, строка 65 · prototype

```
FDocumentation::FDocumentation()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030353)

<a id="sym-1030398"></a>

## FDocumentation::OpenUrl

Source/Editor/Documentation/Private/Documentation.h, строка 74 · prototype

```
bool FDocumentation::OpenUrl(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo Source,const FString & BaseUrlId) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030374)

Комментарий исходника

```
Builds and opens a documentation url given individual components/parameters
@param Link Identifier for the page (could be a full url or individual page id)
@param Culture Desired locale for resulting documentation url
@param Source Metadata about the page request used by analytics
@return Was the documentation url successfully opened?
```

<a id="sym-1030399"></a>

## FDocumentation::RedirectUrl

Source/Editor/Documentation/Private/Documentation.h, строка 81 · prototype

```
FDocumentationUrl FDocumentation::RedirectUrl(const FDocumentationUrl & OriginalUrl) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030375)

Комментарий исходника

```
Redirects a documentation url
@param OriginalUrl Original url
@return Redirected documentation url
```

<a id="sym-1030400"></a>

## FDocumentation::RegisterConfigRedirects

Source/Editor/Documentation/Private/Documentation.h, строка 84 · prototype

```
void FDocumentation::RegisterConfigRedirects()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030376)

Комментарий исходника

```
Registers all redirects from editor config file
```

<a id="sym-1030401"></a>

## FDocumentation::HandleSDKNotInstalled

Source/Editor/Documentation/Private/Documentation.h, строка 96 · prototype

```
void FDocumentation::HandleSDKNotInstalled(const FString & PlatformName,const FString & InDocumentationPage)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030368)

<a id="sym-1030402"></a>

## FDocumentation::AddSourcePath

Source/Editor/Documentation/Private/Documentation.h, строка 98 · prototype

```
bool FDocumentation::AddSourcePath(const FString & Path)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030371)

<a id="sym-1030403"></a>

## FDocumentationLink::GetUrlRoot

Source/Editor/Documentation/Private/DocumentationLink.h, строка 15 · function

```
FString FDocumentationLink::GetUrlRoot(const FString & BaseUrlId=FString ())
```

AST · строки 15–18

```
17 Возвращает IDocumentation::Get()->GetBaseUrl(BaseUrlId)
```

<a id="sym-1030404"></a>

## FDocumentationLink::GetHomeUrl

Source/Editor/Documentation/Private/DocumentationLink.h, строка 20 · function

```
FString FDocumentationLink::GetHomeUrl()
```

AST · строки 20–23

```
22 Возвращает GetHomeUrl(FInternationalization::Get().GetCurrentCulture())
```

<a id="sym-1030405"></a>

## FDocumentationLink::GetHomeUrl

Source/Editor/Documentation/Private/DocumentationLink.h, строка 25 · function

```
FString FDocumentationLink::GetHomeUrl(const FCultureRef & Culture)
```

AST · строки 25–32

```
27 Объявляет — FString Url;
28 Вызывает FUnrealEdMisc::Get().GetURL( TEXT("DocumentationURL"), Url, true )
29 Вызывает FUnrealEdMisc::Get().ReplaceDocumentationURLWildcards(Url, Culture)
31 Возвращает Url
```

<a id="sym-1030406"></a>

## FDocumentationLink::ToUrl

Source/Editor/Documentation/Private/DocumentationLink.h, строка 34 · function

```
FString FDocumentationLink::ToUrl(const FString & Link,FDocumentationSourceInfo const & Source,const FString & BaseUrlId=FString ())
```

AST · строки 34–37

```
36 Возвращает ToUrl(Link, FInternationalization::Get().GetCurrentCulture(), Source, BaseUrlId)
```

<a id="sym-1030407"></a>

## FDocumentationLink::ToUrl

Source/Editor/Documentation/Private/DocumentationLink.h, строка 39 · function

```
FString FDocumentationLink::ToUrl(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo const & Source,const FString & BaseUrlId=FString ())
```

AST · строки 39–64

```
43 Объявляет — FString UrlRoot = GetUrlRoot(BaseUrlId);
44 Объявляет — FString RootPath;
45 Объявляет — FString QueryString;
46 Объявляет — FString Anchor;
47 Вызывает SplitLink(UrlRoot, RootPath, QueryString, Anchor)
54 Объявляет — FString LinkPath;
55 Вызывает SplitLink(Link, LinkPath, QueryString, Anchor)
56 Объявляет — const FString TrimmedPartialPath = LinkPath.TrimChar('/');
59 Вызывает AddSourceInfoToQueryString(QueryString, Source)
61 Объявляет — FString AssembledUrl = RootPath + QueryString + Anchor;
62 Вызывает FUnrealEdMisc::Get().ReplaceDocumentationURLWildcards(AssembledUrl, Culture, TrimmedPartialPath)
63 Возвращает AssembledUrl
```

<a id="sym-1030408"></a>

## FDocumentationLink::ToFilePath

Source/Editor/Documentation/Private/DocumentationLink.h, строка 66 · function

```
FString FDocumentationLink::ToFilePath(const FString & Link)
```

AST · строки 66–86

```
68 Объявляет — FInternationalization& I18N = FInternationalization::Get();
70 Объявляет — FString FilePath = ToFilePath(Link, I18N.GetCurrentCulture());
72 Если (!FPaths::FileExists(FilePath))
74   Объявляет — const FCulturePtr FallbackCulture = I18N.GetCulture(TEXT("en"));
75   Если (FallbackCulture.IsValid())
77     Объявляет — const FString FallbackFilePath = ToFilePath(Link, FallbackCulture.ToSharedRef());
78     Если (FPaths::FileExists(FallbackFilePath))
80       Записывает в FilePath значение FallbackFilePath
85 Возвращает FilePath
```

<a id="sym-1030409"></a>

## FDocumentationLink::ToFilePath

Source/Editor/Documentation/Private/DocumentationLink.h, строка 88 · function

```
FString FDocumentationLink::ToFilePath(const FString & Link,const FCultureRef & Culture)
```

AST · строки 88–98

```
90 Объявляет — FString Path;
91 Объявляет — FString Anchor;
92 Объявляет — FString QueryString;
93 Вызывает SplitLink(Link, Path, QueryString, Anchor)
95 Объявляет — static FString Version = FString::FromInt(FEngineVersion::Current().GetMajor()) + TEXT(".") + FString::FromInt(FEngineVersion::Current().GetMinor());
96 Объявляет — const FString PartialPath = FString::Printf(TEXT("%s/%s%s/index.html"), *Version, *(Culture->GetName()), *Path);
97 Возвращает FString::Printf(TEXT("%sDocumentation/HTML/%s"), *FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), *PartialPath)
```

<a id="sym-1030410"></a>

## FDocumentationLink::ToFileUrl

Source/Editor/Documentation/Private/DocumentationLink.h, строка 100 · function

```
FString FDocumentationLink::ToFileUrl(const FString & Link,FDocumentationSourceInfo const & SourceInfo)
```

AST · строки 100–121

```
102 Объявляет — FInternationalization& I18N = FInternationalization::Get();
104 Объявляет — FCultureRef Culture = I18N.GetCurrentCulture();
105 Объявляет — FString FilePath = ToFilePath(Link, Culture);
107 Если (!FPaths::FileExists(FilePath))
109   Объявляет — const FCulturePtr FallbackCulture = I18N.GetCulture(TEXT("en"));
110   Если (FallbackCulture.IsValid())
112     Объявляет — const FString FallbackFilePath = ToFilePath(Link, FallbackCulture.ToSharedRef());
113     Если (FPaths::FileExists(FallbackFilePath))
115       Записывает в Culture значение FallbackCulture.ToSharedRef()
120 Возвращает ToFileUrl(Link, Culture, SourceInfo)
```

<a id="sym-1030411"></a>

## FDocumentationLink::ToFileUrl

Source/Editor/Documentation/Private/DocumentationLink.h, строка 123 · function

```
FString FDocumentationLink::ToFileUrl(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo const & SourceInfo)
```

AST · строки 123–133

```
125 Объявляет — FString Path;
126 Объявляет — FString Anchor;
127 Объявляет — FString QueryString;
128 Вызывает SplitLink(Link, Path, QueryString, Anchor)
130 Вызывает AddSourceInfoToQueryString(QueryString, SourceInfo)
132 Возвращает FString::Printf(TEXT("file:///%s%s%s"), *ToFilePath(Link, Culture), *QueryString, *Anchor)
```

<a id="sym-1030412"></a>

## FDocumentationLink::ToSourcePath

Source/Editor/Documentation/Private/DocumentationLink.h, строка 135 · function

```
FString FDocumentationLink::ToSourcePath(const FString & Link,const FString & BasePath=FString ())
```

AST · строки 135–155

```
137 Объявляет — FInternationalization& I18N = FInternationalization::Get();
139 Объявляет — FString SourcePath = ToSourcePath(Link, I18N.GetCurrentCulture(), BasePath);
141 Если (!FPaths::FileExists(SourcePath))
143   Объявляет — const FCulturePtr FallbackCulture = I18N.GetCulture(TEXT("en"));
144   Если (FallbackCulture.IsValid())
146     Объявляет — const FString FallbackSourcePath = ToSourcePath(Link, FallbackCulture.ToSharedRef(), BasePath);
147     Если (FPaths::FileExists(FallbackSourcePath))
149       Записывает в SourcePath значение FallbackSourcePath
154 Возвращает SourcePath
```

<a id="sym-1030413"></a>

## FDocumentationLink::ToSourcePath

Source/Editor/Documentation/Private/DocumentationLink.h, строка 157 · function

```
FString FDocumentationLink::ToSourcePath(const FString & Link,const FCultureRef & Culture,const FString & BasePath=FString ())
```

AST · строки 157–184

```
159 Объявляет — FString Path;
160 Объявляет — FString Anchor;
161 Объявляет — FString QueryString;
162 Вызывает SplitLink(Link, Path, QueryString, Anchor)
164 Объявляет — FString DocSourcePath = BasePath;
165 Если (DocSourcePath.IsEmpty() && !IDocumentation::Get()->GetSourcePaths().IsEmpty())
167   Записывает в DocSourcePath значение IDocumentation::Get()->GetSourcePaths().Last()
169 Объявляет — const FString FullDirectoryPath = FPaths::Combine(DocSourcePath, Path);
171 Объявляет — const FString WildCard = FString::Printf(TEXT("%s/*.%s.udn"), *FullDirectoryPath, *(Culture->GetUnrealLegacyThreeLetterISOLanguageName()));
173 Объявляет — TArray<FString> Filenames;
174 Вызывает IFileManager::Get().FindFiles(Filenames, *WildCard, true, false)
176 Если (Filenames.Num() > 0)
178   Возвращает FPaths::Combine(FullDirectoryPath, Filenames[0])
182 Объявляет — FString Category = FPaths::GetBaseFilename(Link);
183 Возвращает FString::Printf(TEXT("%s/%s.%s.udn"), *FullDirectoryPath, *Category, *(Culture->GetUnrealLegacyThreeLetterISOLanguageName()))
```

<a id="sym-1030414"></a>

## FDocumentationLink::AddSourceInfoToQueryString

Source/Editor/Documentation/Private/DocumentationLink.h, строка 187 · function

```
void FDocumentationLink::AddSourceInfoToQueryString(FString & QueryString,FDocumentationSourceInfo const & Info)
```

AST · строки 187–200

```
189 Если (Info.IsEmpty() == false)
191   Если (QueryString.IsEmpty())
193     Записывает в QueryString значение FString::Printf(TEXT("?utm_source=%s&utm_medium=%s&utm_campaign=%s"), *Info.Source, *Info.Medium, *Info.Campaign)
195   Иначе
197     Записывает в QueryString значение FString::Printf(TEXT("%s&utm_source=%s&utm_medium=%s&utm_campaign=%s"), *QueryString, *Info.Source, *Info.Medium, *Info.Campaign)
```

<a id="sym-1030415"></a>

## FDocumentationLink::SplitLink

Source/Editor/Documentation/Private/DocumentationLink.h, строка 209 · function

```
void FDocumentationLink::SplitLink(const FString & Link,FString & Path,FString & QueryString,FString & Anchor)
```

AST · строки 209–258

```
211 Объявляет — FString CleanedLink = Link;
212 Вызывает CleanedLink.TrimStartAndEndInline()
214 Если ( CleanedLink == TEXT("%ROOT%") )
216   Вызывает Path.Empty()
218 Иначе
220   Объявляет — FString PathAndQueryString;
221   Объявляет — FString InAnchor = FString(Anchor).TrimChar('#');
222   Если ( !CleanedLink.Split( TEXT("#"), &PathAndQueryString, &Anchor ) )
224     Записывает в PathAndQueryString значение CleanedLink
226   Иначе
226     Если ( !Anchor.IsEmpty() )
229       Записывает в Anchor значение FString( TEXT("#") ) + Anchor
231     Иначе
231       Если (!InAnchor.IsEmpty())
233         Записывает в Anchor значение FString(TEXT("#")) + InAnchor
236   Если ( Anchor.EndsWith( TEXT("/"), ESearchCase::CaseSensitive ) )
238     Вызывает Anchor.LeftInline( Anchor.Len() - 1 )
241   Если ( PathAndQueryString.EndsWith( TEXT("/"), ESearchCase::CaseSensitive ) )
243     Вызывает PathAndQueryString.LeftInline(PathAndQueryString.Len() - 1, EAllowShrinking::No)
247   Объявляет — FString InQuery = FString(QueryString).TrimChar('?');
248   Если (!PathAndQueryString.Split(TEXT("?"), &Path, &QueryString))
250     Записывает в Path значение PathAndQueryString
252   Иначе
252     Если (!QueryString.IsEmpty())
255       Записывает в QueryString значение FString(TEXT("?")) + InQuery + QueryString
```

<a id="sym-1030416"></a>

## FDocumentationModule::StartupModule

Source/Editor/Documentation/Private/DocumentationModule.cpp, строка 27 · function

```
void FDocumentationModule::StartupModule()
```

AST · строки 27–32

```
29 Записывает в Documentation значение FDocumentation::Create()
31 Записывает в FMultiBoxSettings::ToolTipConstructor значение FMultiBoxSettings::FConstructToolTip::CreateRaw( this, &FDocumentationModule::ConstructDefaultToolTip )
```

<a id="sym-1030417"></a>

## FDocumentationModule::ShutdownModule

Source/Editor/Documentation/Private/DocumentationModule.cpp, строка 34 · function

```
void FDocumentationModule::ShutdownModule()
```

AST · строки 34–43

```
36 Если ( FModuleManager::Get().IsModuleLoaded("Slate") )
38   Вызывает FMultiBoxSettings::ResetToolTipConstructor()
```

<a id="sym-1030418"></a>

## FDocumentationModule::GetDocumentation

Source/Editor/Documentation/Private/DocumentationModule.cpp, строка 45 · function

```
class:TSharedRef FDocumentationModule::GetDocumentation() const
```

Возвращает результат Documentation.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Documentation.ToSharedRef()
```

<a id="sym-1030419"></a>

## FDocumentationModule::ConstructDefaultToolTip

Source/Editor/Documentation/Private/DocumentationModule.cpp, строка 52 · function

```
TSharedRef<SToolTip> FDocumentationModule::ConstructDefaultToolTip(const TAttribute<FText> & ToolTipText,const TSharedPtr<SWidget> & OverrideContent,const TSharedPtr<const FUICommandInfo> & Action,bool ShowActionShortcut=false)
```

AST · строки 52–108

```
54 Операция — struct Local { /** Appends the key binding to the end of the provided ToolTip */ static FText GetCommandShortcut(TSharedPtr< const FUICommandInfo> Command) { if (Command.IsValid() && (Command->GetFirstValidChord()->IsValidChord())) { return Command->GetInputText(); } else { return FText(); } } }
70 Если ( Action.IsValid() )
72   Объявляет — TAttribute<FText> Shortcut;
73   Если (ShowActionShortcut)
75     Записывает в Shortcut значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::GetCommandShortcut, Action))
78   Возвращает Documentation->CreateToolTip( ToolTipText, OverrideContent, FString( TEXT("Shared/") ) + Action->GetBindingContext().ToString(), Action->GetCommandName().ToString(), Shortcut)
80 Иначе
82   Если (!ToolTipText.Get().IsEmpty())
84     Объявляет — TOptional<FString> TooltipNS = FTextInspector::GetNamespace(ToolTipText.Get());
85     Объявляет — TOptional<FString> TooltipKey = FTextInspector::GetKey(ToolTipText.Get());
86     Если (TooltipNS.IsSet() && TooltipKey.IsSet())
88       Возвращает Documentation->CreateToolTip(ToolTipText, OverrideContent, FString(TEXT("Shared/MenuEntries/")) + TooltipNS.GetValue(), TooltipKey.GetValue())
93 Объявляет — TSharedPtr< SWidget > ToolTipContent;
94 Если ( OverrideContent.IsValid() )
96   Записывает в ToolTipContent значение OverrideContent
98 Иначе
100   Записывает в ToolTipContent значение SNullWidget::NullWidget
103 Возвращает SNew( SToolTip ) .Text( ToolTipText ) [ ToolTipContent.ToSharedRef() ]
```

<a id="sym-1030420"></a>

## FDocumentationModule::ConstructDefaultToolTip::Local::GetCommandShortcut

Source/Editor/Documentation/Private/DocumentationModule.cpp, строка 57 · function

```
FText FDocumentationModule::ConstructDefaultToolTip::Local::GetCommandShortcut(TSharedPtr<const FUICommandInfo> Command)
```

AST · строки 57–67

```
59 Если (Command.IsValid() && (Command->GetFirstValidChord()->IsValidChord()))
61   Возвращает Command->GetInputText()
63 Иначе
65   Возвращает FText()
```

<a id="sym-1030421"></a>

## FDocumentationPage::Create

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 7 · function

```
TSharedRef<IDocumentationPage> FDocumentationPage::Create(const FString & Link,const TSharedRef<FUDNParser> & Parser)
```

AST · строки 7–10

```
9 Возвращает MakeShareable( new FDocumentationPage( Link, Parser ) )
```

<a id="sym-1030422"></a>

## FDocumentationPage::~FDocumentationPage

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 12 · function

```
FDocumentationPage::~FDocumentationPage()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-1030423"></a>

## FDocumentationPage::GetExcerptContent

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 17 · function

```
bool FDocumentationPage::GetExcerptContent(FExcerpt & Excerpt)
```

AST · строки 17–38

```
19 Если (FString* AliasName = StoredMetadata.ExcerptAliases.Find(Excerpt.Name))
21   Если (HasExcerpt(*AliasName))
23     Записывает в Excerpt.Name значение *AliasName
26 Цикл — for (int32 Index = 0; Index < StoredExcerpts.Num(); ++Index)
28   Если ( Excerpt.Name == StoredExcerpts[ Index ].Name )
30     Вызывает Parser->GetExcerptContent( Link, StoredExcerpts[ Index ] )
31     Записывает в Excerpt.Content значение StoredExcerpts[ Index ].Content
32     Записывает в Excerpt.RichText значение StoredExcerpts[ Index ].RichText
33     Возвращает true
37 Возвращает false
```

<a id="sym-1030424"></a>

## FDocumentationPage::HasExcerpt

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 40 · function

```
bool FDocumentationPage::HasExcerpt(const FString & ExcerptName)
```

Возвращает результат StoredMetadata.ExcerptNames.Contains с аргументами  ExcerptName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает StoredMetadata.ExcerptNames.Contains( ExcerptName )
```

<a id="sym-1030425"></a>

## FDocumentationPage::GetNumExcerpts

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 45 · function

```
int32 FDocumentationPage::GetNumExcerpts() const
```

Возвращает результат StoredExcerpts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает StoredExcerpts.Num()
```

<a id="sym-1030426"></a>

## FDocumentationPage::GetExcerpt

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 50 · function

```
bool FDocumentationPage::GetExcerpt(const FString & ExcerptName,FExcerpt & Excerpt)
```

AST · строки 50–62

```
52 Перебор — for (const FExcerpt& StoredExcerpt : StoredExcerpts)
54   Если (StoredExcerpt.Name == ExcerptName)
56     Записывает в Excerpt значение StoredExcerpt
57     Возвращает true
61 Возвращает false
```

<a id="sym-1030427"></a>

## FDocumentationPage::GetExcerpts

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 64 · function

```
void FDocumentationPage::GetExcerpts(TArray<FExcerpt> & Excerpts)
```

AST · строки 64–71

```
66 Вызывает Excerpts.Empty()
67 Цикл — for (int32 i = 0; i < StoredExcerpts.Num(); ++i)
69   Вызывает Excerpts.Add(StoredExcerpts[i])
```

<a id="sym-1030428"></a>

## FDocumentationPage::GetTitle

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 73 · function

```
FText FDocumentationPage::GetTitle()
```

AST · строки 73–76

```
75 Возвращает StoredMetadata.Title
```

<a id="sym-1030429"></a>

## FDocumentationPage::Reload

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 78 · function

```
void FDocumentationPage::Reload()
```

AST · строки 78–83

```
80 Вызывает StoredExcerpts.Empty()
81 Записывает в StoredMetadata значение FUDNPageMetadata()
82 Вызывает Parser->Parse( Link, StoredExcerpts, StoredMetadata )
```

<a id="sym-1030430"></a>

## FDocumentationPage::SetTextWrapAt

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 85 · function

```
void FDocumentationPage::SetTextWrapAt(TAttribute<float> WrapAt)
```

Передаёт управление Parser->SetWrapAt с аргументами  WrapAt . Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Parser->SetWrapAt( WrapAt )
```

<a id="sym-1030431"></a>

## FDocumentationPage::FDocumentationPage

Source/Editor/Documentation/Private/DocumentationPage.cpp, строка 90 · function

```
FDocumentationPage::FDocumentationPage(const FString & InLink,const TSharedRef<FUDNParser> & InParser)
```

AST · строки 90–95

```
91 Инициализирует — : Link( InLink ) , Parser( InParser )
94 Вызывает Parser->Parse( Link, StoredExcerpts, StoredMetadata )
```

<a id="sym-1030432"></a>

## FDocumentationPage::Create

Source/Editor/Documentation/Private/DocumentationPage.h, строка 18 · prototype

```
TSharedRef<IDocumentationPage> FDocumentationPage::Create(const FString & Link,const TSharedRef<FUDNParser> & Parser)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030421)

Комментарий исходника

```
Returns an instance of class containing content from the link argument
```

<a id="sym-1030433"></a>

## FDocumentationPage::~FDocumentationPage

Source/Editor/Documentation/Private/DocumentationPage.h, строка 22 · prototype

```
FDocumentationPage::~FDocumentationPage()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030422)

<a id="sym-1030434"></a>

## FDocumentationPage::HasExcerpt

Source/Editor/Documentation/Private/DocumentationPage.h, строка 23 · prototype

```
bool FDocumentationPage::HasExcerpt(const FString & ExcerptName)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030424)

<a id="sym-1030435"></a>

## FDocumentationPage::GetNumExcerpts

Source/Editor/Documentation/Private/DocumentationPage.h, строка 24 · prototype

```
int32 FDocumentationPage::GetNumExcerpts() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030425)

<a id="sym-1030436"></a>

## FDocumentationPage::GetExcerpt

Source/Editor/Documentation/Private/DocumentationPage.h, строка 25 · prototype

```
bool FDocumentationPage::GetExcerpt(const FString & ExcerptName,FExcerpt & Excerpt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030426)

<a id="sym-1030437"></a>

## FDocumentationPage::GetExcerpts

Source/Editor/Documentation/Private/DocumentationPage.h, строка 26 · prototype

```
void FDocumentationPage::GetExcerpts(TArray<FExcerpt> & Excerpts)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030427)

<a id="sym-1030438"></a>

## FDocumentationPage::GetExcerptContent

Source/Editor/Documentation/Private/DocumentationPage.h, строка 27 · prototype

```
bool FDocumentationPage::GetExcerptContent(FExcerpt & Excerpt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030423)

<a id="sym-1030439"></a>

## FDocumentationPage::GetTitle

Source/Editor/Documentation/Private/DocumentationPage.h, строка 29 · prototype

```
FText FDocumentationPage::GetTitle()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030428)

<a id="sym-1030440"></a>

## FDocumentationPage::Reload

Source/Editor/Documentation/Private/DocumentationPage.h, строка 31 · prototype

```
void FDocumentationPage::Reload()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030429)

<a id="sym-1030441"></a>

## FDocumentationPage::SetTextWrapAt

Source/Editor/Documentation/Private/DocumentationPage.h, строка 33 · prototype

```
void FDocumentationPage::SetTextWrapAt(TAttribute<float> WrapAt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030430)

<a id="sym-1030442"></a>

## FDocumentationPage::FDocumentationPage

Source/Editor/Documentation/Private/DocumentationPage.h, строка 37 · prototype

```
FDocumentationPage::FDocumentationPage(const FString & InLink,const TSharedRef<FUDNParser> & InParser)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030431)

<a id="sym-1030443"></a>

## FDocumentationRedirectRegistry::Register

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.cpp, строка 8 · function

```
bool FDocumentationRedirectRegistry::Register(const FName & Owner,const FDocumentationRedirect & Redirect)
```

AST · строки 8–49

```
10 Если (!Redirect.ToUrl.IsValid())
12   Вызывает UE_LOGF(LogDocumentation, Warning, "Documentation redirect target for \"%ls\" is not valid.", *Redirect.From)
13   Возвращает false
17 Объявляет — FString FromLink;
18 Если (!FUnrealEdMisc::Get().GetURL(*Redirect.From, FromLink))
21   Записывает в FromLink значение Redirect.From
24 Объявляет — FDocumentationRedirects& Redirects = RegisteredRedirects.FindOrAdd(FromLink);
26 Если (Owner.IsNone())
28   Вызывает Redirects.Global.Add(Redirect)
30 Иначе
32   Ветка препроцессора — #if !UE_BUILD_SHIPPING
33     Вызывает ensureMsgf(!Redirects.Owned.ContainsByPredicate([&Owner](const FOwnedDocumentationRedirect& OwnedRedirect) { return OwnedRedirect.Owner == Owner; }), TEXT("Attempting to register a redirect for \"%s\" multiple times with the same owner name (%s). Was this intended?"), *FromLink, *Owner.ToString())
39   Объявляет — FOwnedDocumentationRedirect OwnedRedirect;
40   Записывает в OwnedRedirect.Owner значение Owner
41   Записывает в OwnedRedirect.Redirect значение Redirect
43   Вызывает Redirects.Owned.Add(MoveTemp(OwnedRedirect))
46 Вызывает UE_LOGF(LogDocumentation, Log, "[%ls] Documentation redirect registered: %ls -> %ls.", !Owner.IsNone() ? *Owner.ToString() : TEXT("Global"), *FromLink, *Redirect.ToUrl.ToString())
48 Возвращает true
```

<a id="sym-1030444"></a>

## FDocumentationRedirectRegistry::Register::__anon3f5ccce40102

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.cpp, строка 34 · function

```
FDocumentationRedirectRegistry::Register::__anon3f5ccce40102(const FOwnedDocumentationRedirect& OwnedRedirect)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&Owner]
35 Возвращает OwnedRedirect.Owner == Owner
```

<a id="sym-1030445"></a>

## FDocumentationRedirectRegistry::UnregisterAll

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.cpp, строка 51 · function

```
void FDocumentationRedirectRegistry::UnregisterAll(const FName & Owner)
```

AST · строки 51–72

```
53 Цикл — for (auto RedirectsIt = RegisteredRedirects.CreateIterator(); RedirectsIt; ++RedirectsIt)
55   Объявляет — FDocumentationRedirects& Redirects = RedirectsIt->Value;
57   Если (Owner.IsNone())
59     Вызывает Redirects.Global.Reset()
61   Иначе
63     Вызывает Redirects.Owned.RemoveAll([&Owner](const FOwnedDocumentationRedirect& Redirect) { return Redirect.Owner == Owner; })
67   Если (Redirects.Owned.IsEmpty() && Redirects.Global.IsEmpty())
69     Вызывает RedirectsIt.RemoveCurrent()
```

<a id="sym-1030446"></a>

## FDocumentationRedirectRegistry::UnregisterAll::__anon3f5ccce40202

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.cpp, строка 63 · function

```
FDocumentationRedirectRegistry::UnregisterAll::__anon3f5ccce40202(const FOwnedDocumentationRedirect& Redirect)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [&Owner]
63 Возвращает Redirect.Owner == Owner
```

<a id="sym-1030447"></a>

## FDocumentationRedirectRegistry::GetRedirect

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.cpp, строка 74 · function

```
bool FDocumentationRedirectRegistry::GetRedirect(const FString & Link,FDocumentationRedirect & OutRedirect) const
```

AST · строки 74–93

```
76 Если (const FDocumentationRedirects* Redirects = RegisteredRedirects.Find(Link))
79   Если (!Redirects->Owned.IsEmpty())
81     Записывает в OutRedirect значение Redirects->Owned.Last().Redirect
82     Возвращает true
85   Если (!Redirects->Global.IsEmpty())
87     Записывает в OutRedirect значение Redirects->Global.Last()
88     Возвращает true
92 Возвращает false
```

<a id="sym-1030448"></a>

## FDocumentationRedirectRegistry::Register

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.h, строка 27 · prototype

```
bool FDocumentationRedirectRegistry::Register(const FName & Owner,const FDocumentationRedirect & Redirect)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030443)

Комментарий исходника

```
Registers a new documentation redirect for an owner
@param Owner Name of the owner for the redirect
@param Redirect Redirect to register
@return Was the redirect successfully registered?
```

<a id="sym-1030449"></a>

## FDocumentationRedirectRegistry::UnregisterAll

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.h, строка 33 · prototype

```
void FDocumentationRedirectRegistry::UnregisterAll(const FName & Owner)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030445)

Комментарий исходника

```
Unregisters all redirects for an owner
@param Owner Name of the owner
```

<a id="sym-1030450"></a>

## FDocumentationRedirectRegistry::GetRedirect

Source/Editor/Documentation/Private/DocumentationRedirectRegistry.h, строка 41 · prototype

```
bool FDocumentationRedirectRegistry::GetRedirect(const FString & Link,FDocumentationRedirect & OutRedirect) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030447)

Комментарий исходника

```
Retrieves the highest priority redirect for a documentation link
@param Link Documentation link to get redirect for
@param OutRedirect Redirect for the documentation link
@return Was there a valid redirect for the documentation link?
```

<a id="sym-1030451"></a>

## FDocumentationStyleSet::Instance

Source/Editor/Documentation/Private/DocumentationStyleSet.cpp, строка 12 · prototype

```
TUniquePtr<FDocumentationStyleSet> FDocumentationStyleSet::Instance(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1030452"></a>

## FDocumentationStyleSet::GetStyleSetName

Source/Editor/Documentation/Private/DocumentationStyleSet.cpp, строка 14 · function

```
const FName & FDocumentationStyleSet::GetStyleSetName() const
```

Границы Ctags · строки 14–17

```
16 Возвращает StyleName
```

<a id="sym-1030453"></a>

## FDocumentationStyleSet::Get

Source/Editor/Documentation/Private/DocumentationStyleSet.cpp, строка 19 · function

```
const FDocumentationStyleSet & FDocumentationStyleSet::Get()
```

Границы Ctags · строки 19–26

```
21 Если (!Instance.IsValid())
23   Записывает в Instance значение TUniquePtr<FDocumentationStyleSet>(new FDocumentationStyleSet)
25 Возвращает *(Instance.Get())
```

<a id="sym-1030454"></a>

## FDocumentationStyleSet::Shutdown

Source/Editor/Documentation/Private/DocumentationStyleSet.cpp, строка 28 · function

```
void FDocumentationStyleSet::Shutdown()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Instance.Reset()
```

<a id="sym-1030455"></a>

## FDocumentationStyleSet::FDocumentationStyleSet

Source/Editor/Documentation/Private/DocumentationStyleSet.cpp, строка 33 · function

```
FDocumentationStyleSet::FDocumentationStyleSet()
```

AST · строки 33–74

```
34 Инициализирует — : FSlateStyleSet(StyleName)
36 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
37 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
38 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
39 Объявляет — const FVector2D Icon128x128(128.0f, 128.0f);
41 Объявляет — const FLinearColor DarkHeaderBackground = COLOR("#383838FF");
42 Объявляет — const FLinearColor ContentBackground = COLOR("#4F4F4FFF");
43 Объявляет — const FLinearColor ItemBackground = COLOR("#808080FF");
44 Объявляет — const FLinearColor ItemBackgroundHighlight = COLOR("#A0A0A0FF");
46 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
48 Вызывает Set("ToolTip.Header", new FSlateColorBrush(DarkHeaderBackground))
50 Вызывает Set("ToolTip.ScrollBox", FScrollBoxStyle() .SetTopShadowBrush(FSlateNoResource()) .SetBottomShadowBrush(FSlateNoResource()) )
54 Вызывает Set("ToolTip.Scrollbar", FScrollBarStyle(FAppStyle::GetWidgetStyle<FScrollBarStyle>("ScrollBar")) .SetNormalThumbImage(FSlateRoundedBoxBrush(ItemBackground, 4.0f)) .SetDraggedThumbImage(FSlateRoundedBoxBrush(ItemBackgroundHighlight, 4.0f)) .SetHoveredThumbImage(FSlateRoundedBoxBrush(ItemBackgroundHighlight, 4.0f)) .SetVerticalBackgroundImage(FSlateColorBrush(DarkHeaderBackground)) .SetHorizontalBackgroundImage(FSlateColorBrush(DarkHeaderBackground)) )
61 Вызывает Set("ToolTip.ContentBackground", new FSlateColorBrush(ContentBackground))
63 Вызывает Set("ToolTip.TopSeparator", new BORDER_BRUSH("Common/Selector", FMargin(0.0f, 1.0f, 0.0f, 0.0f), FStyleColors::Black))
65 Вызывает Set("ToolTip.KeybindBorder", new FSlateRoundedBoxBrush(ItemBackground, 4.0f))
66 Объявляет — const FTextBlockStyle KeybindText = FTextBlockStyle(FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(DEFAULT_FONT("Bold", 10)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f));
69 Вызывает Set("ToolTip.KeybindText", FTextBlockStyle(KeybindText))
71 Вызывает Set("ToolTip.ToggleKeybindBorder", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.0f, FLinearColor(0.1f, 0.1f, 0.1f), 1.0f))
73 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1030456"></a>

## FDocumentationStyleSet::~FDocumentationStyleSet

Source/Editor/Documentation/Private/DocumentationStyleSet.cpp, строка 76 · function

```
FDocumentationStyleSet::~FDocumentationStyleSet()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1030457"></a>

## FDocumentationStyleSet::GetStyleSetName

Source/Editor/Documentation/Private/DocumentationStyleSet.h, строка 11 · prototype

```
const FName & FDocumentationStyleSet::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030452)

<a id="sym-1030458"></a>

## FDocumentationStyleSet::Get

Source/Editor/Documentation/Private/DocumentationStyleSet.h, строка 13 · prototype

```
const FDocumentationStyleSet & FDocumentationStyleSet::Get()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030453)

<a id="sym-1030459"></a>

## FDocumentationStyleSet::Shutdown

Source/Editor/Documentation/Private/DocumentationStyleSet.h, строка 14 · prototype

```
void FDocumentationStyleSet::Shutdown()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030454)

<a id="sym-1030460"></a>

## FDocumentationStyleSet::~FDocumentationStyleSet

Source/Editor/Documentation/Private/DocumentationStyleSet.h, строка 16 · prototype

```
FDocumentationStyleSet::~FDocumentationStyleSet()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030456)

<a id="sym-1030461"></a>

## FDocumentationStyleSet::FDocumentationStyleSet

Source/Editor/Documentation/Private/DocumentationStyleSet.h, строка 19 · prototype

```
FDocumentationStyleSet::FDocumentationStyleSet()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030455)

<a id="sym-1030462"></a>

## SDocumentationAnchor::Construct

Source/Editor/Documentation/Private/SDocumentationAnchor.cpp, строка 19 · function

```
void SDocumentationAnchor::Construct(const FArguments & InArgs)
```

AST · строки 19–66

```
21 Записывает в Link значение InArgs._Link
22 Записывает в BaseUrlId значение InArgs._BaseUrlId
24 Вызывает SetVisibility(TAttribute<EVisibility>::CreateLambda([this]() { return Link.Get(FString()).IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }))
29 Объявляет — TAttribute<FText> ToolTipText = InArgs._ToolTipText;
30 Если (!ToolTipText.IsBound() && ToolTipText.Get().IsEmpty())
32   Записывает в ToolTipText значение NSLOCTEXT("DocumentationAnchor", "DefaultToolTip", "Click to open documentation")
35 Объявляет — const FString PreviewLink = InArgs._PreviewLink;
36 Объявляет — const FString PreviewExcerptName = InArgs._PreviewExcerptName;
37 Если (!PreviewLink.IsEmpty() && !PreviewExcerptName.IsEmpty() && BaseUrlId.Get().IsEmpty())
39   Объявляет — TSharedRef<IDocumentation> Documentation = IDocumentation::Get();
40   Если (Documentation->PageExists(PreviewLink))
42     Объявляет — TSharedPtr<IDocumentationPage> DocumentationPage = Documentation->GetPage(PreviewLink, NULL);
44     Объявляет — FExcerpt Excerpt;
45     Если (DocumentationPage->HasExcerpt(PreviewExcerptName))
47       Если (DocumentationPage->GetExcerpt(PreviewExcerptName, Excerpt))
49         Если (FString* BaseUrlValue = Excerpt.Variables.Find(TEXT("BaseUrl")))
51           Записывает в BaseUrlId значение *BaseUrlValue
59 Операция — ChildSlot [ SAssignNew(Button, SSimpleButton) .OnClicked(this, &SDocumentationAnchor::OnClicked) .Icon(FAppStyle::Get().GetBrush("Icons.Help")) .ToolTip(IDocumentation::Get()->CreateToolTip(ToolTipText, nullptr, PreviewLink, PreviewExcerptName)) ]
```

<a id="sym-1030463"></a>

## SDocumentationAnchor::Construct::__anon83eca0670102

Source/Editor/Documentation/Private/SDocumentationAnchor.cpp, строка 25 · function

```
SDocumentationAnchor::Construct::__anon83eca0670102()
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [this]
26 Возвращает Link.Get(FString()).IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1030464"></a>

## SDocumentationAnchor::OnClicked

Source/Editor/Documentation/Private/SDocumentationAnchor.cpp, строка 69 · function

```
FReply SDocumentationAnchor::OnClicked() const
```

AST · строки 69–73

```
71 Вызывает IDocumentation::Get()->Open(Link.Get(FString()), FDocumentationSourceInfo(TEXT("doc_anchors")), BaseUrlId.Get(FString()))
72 Возвращает FReply::Handled()
```

<a id="sym-1030465"></a>

## SDocumentationAnchor::SLATE_BEGIN_ARGS

Source/Editor/Documentation/Private/SDocumentationAnchor.h, строка 14 · function

```
SDocumentationAnchor::SLATE_BEGIN_ARGS(SDocumentationAnchor)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-1030466"></a>

## SDocumentationAnchor::SLATE_ARGUMENT

Source/Editor/Documentation/Private/SDocumentationAnchor.h, строка 16 · prototype

```
SDocumentationAnchor::SLATE_ARGUMENT(FString,PreviewLink)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1030467"></a>

## SDocumentationAnchor::OnClicked

Source/Editor/Documentation/Private/SDocumentationAnchor.h, строка 29 · prototype

```
FReply SDocumentationAnchor::OnClicked() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030464)

<a id="sym-1030468"></a>

## SDocumentationToolTip::Construct

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 46 · function

```
void SDocumentationToolTip::Construct(const FArguments & InArgs)
```

AST · строки 46–126

```
48 Записывает в TextContent значение InArgs._Text
49 Записывает в StyleInfo значение FAppStyle::GetWidgetStyle<FTextBlockStyle>(InArgs._Style)
50 Записывает в SubduedStyleInfo значение FAppStyle::GetWidgetStyle<FTextBlockStyle>(InArgs._SubduedStyle)
51 Записывает в HyperlinkTextStyleInfo значение FAppStyle::GetWidgetStyle<FTextBlockStyle>(InArgs._HyperlinkTextStyle)
52 Записывает в HyperlinkButtonStyleInfo значение FAppStyle::GetWidgetStyle<FButtonStyle>(InArgs._HyperlinkButtonStyle)
53 Записывает в KeybindStyleInfo значение FDocumentationStyleSet::Get().GetWidgetStyle<FTextBlockStyle>("ToolTip.KeybindText")
54 Записывает в ColorAndOpacity значение InArgs._ColorAndOpacity
55 Записывает в DocumentationLink значение InArgs._DocumentationLink
56 Записывает в bAddDocumentation значение InArgs._AddDocumentation
57 Записывает в DocumentationMargin значение InArgs._DocumentationMargin
58 Записывает в IsDisplayingDocumentationLink значение false
59 Записывает в Shortcut значение InArgs._Shortcut
60 Записывает в OverrideFullTooltipContent значение InArgs._OverrideExtendedToolTipContent
61 Записывает в OverridePromptContent значение InArgs._OverridePromptContent
62 Записывает в AlwaysExpandTooltip значение InArgs._AlwaysExpandTooltip
64 Записывает в ExcerptName значение InArgs._ExcerptName
65 Записывает в IsShowingFullTip значение false
67 Если ( InArgs._Content.Widget != SNullWidget::NullWidget )
71   Записывает в OverrideContent значение InArgs._Content.Widget
74 Вызывает SAssignNew(SimpleTipContent, SBox)
75 Вызывает SAssignNew(DocumentationControls, SHorizontalBox)
76 Вызывает SAssignNew(FullTipContent, SBox)
77 Если (OverrideFullTooltipContent.IsValid())
79   Вызывает FullTipContent->SetContent(OverrideFullTooltipContent.ToSharedRef())
80   Вызывает FullTipContent->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SDocumentationToolTip::GetOverriddenFullToolTipVisibility))
83 Вызывает ConstructSimpleTipContent()
84 Операция — ChildSlot [ SAssignNew(WidgetContent, SBox) .Padding(UE::UnrealEd::Private::WidgetContentPadding) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SimpleTipContent.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ FullTipContent.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(DocumentationControlBox, SBox) .Visibility(this, &SDocumentationToolTip::GetControlVisibility) [ SNew(SBorder) .Padding(0,1,0,0) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.TopSeparator")) [ SNew(SBorder) .Padding(9) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.Header")) [ DocumentationControls.ToSharedRef() ] ] ] ] ] ]
123 Записывает в TransitionStartTime значение 0
124 Записывает в bFullTipContentIsReady значение OverrideFullTooltipContent.IsValid()
125 Записывает в bIsPromptVisible значение !IsShowingFullTip
```

<a id="sym-1030469"></a>

## SDocumentationToolTip::ConstructSimpleTipContent

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 128 · function

```
void SDocumentationToolTip::ConstructSimpleTipContent()
```

AST · строки 128–224

```
133 Если (!DocumentationLink.IsEmpty() && !ExcerptName.IsEmpty())
135   Объявляет — TSharedRef<IDocumentation> Documentation = IDocumentation::Get();
136   Если (Documentation->PageExists(DocumentationLink))
138     Записывает в DocumentationPage значение Documentation->GetPage(DocumentationLink, NULL)
140     Объявляет — FExcerpt Excerpt;
141     Если (DocumentationPage->HasExcerpt(ExcerptName))
143       Если (DocumentationPage->GetExcerpt(ExcerptName, Excerpt))
145         Если (FString* TooltipValue = Excerpt.Variables.Find(TEXT("ToolTipOverride")))
147           Записывает в TextContent значение FText::FromString(*TooltipValue)
154 Объявляет — TSharedPtr< SVerticalBox > VerticalBox;
155 Объявляет — TSharedPtr< SHorizontalBox > TextBox;
156 Если ( !OverrideContent.IsValid() )
158   Вызывает SimpleTipContent->SetContent( SNew(SBorder) .Padding(9.f) .BorderImage(FAppStyle::GetNoBrush()) [ SAssignNew( VerticalBox, SVerticalBox ) +SVerticalBox::Slot() .FillHeight( 1.0f ) [ SAssignNew(TextBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( TextContent ) .TextStyle( &StyleInfo ) .ColorAndOpacity( ColorAndOpacity ) .WrapTextAt_Static( &SToolTip::GetToolTipWrapWidth ) ] ] ] )
183   Операция — TextBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .Visibility(this, &SDocumentationToolTip::GetShortcutVisibility) .Padding(9.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.KeybindBorder")) .Padding(4.0f, 2.0f) [ SNew(STextBlock) .TextStyle(&KeybindStyleInfo) .Text(Shortcut) ] ] ]
203 Иначе
205   Вызывает SimpleTipContent->SetContent( SNew(SBorder) .Padding(9.f) .BorderImage(FAppStyle::GetNoBrush()) [ SAssignNew( VerticalBox, SVerticalBox ) +SVerticalBox::Slot() .FillHeight( 1.0f ) [ OverrideContent.ToSharedRef() ] ] )
220 Если (bAddDocumentation)
222   Вызывает AddDocumentation(VerticalBox)
```

<a id="sym-1030470"></a>

## SDocumentationToolTip::AddDocumentation

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 226 · function

```
void SDocumentationToolTip::AddDocumentation(TSharedPtr<SVerticalBox> VerticalBox)
```

AST · строки 226–357

```
228 Если ( !DocumentationLink.IsEmpty() || OverrideFullTooltipContent.IsValid() )
230   Если ( !DocumentationPage.IsValid() )
232     Записывает в DocumentationPage значение IDocumentation::Get()->GetPage( DocumentationLink, NULL )
235   Если ( DocumentationPage->HasExcerpt( ExcerptName ) || OverrideFullTooltipContent.IsValid())
237     Если (OverridePromptContent.IsValid())
239       Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .Visibility(this, &SDocumentationToolTip::GetPromptVisibility) .HeightOverride(this, &SDocumentationToolTip::GetPromptHeight) [ SAssignNew(PromptContent,SBox) [ OverridePromptContent.ToSharedRef() ] ] ]
254     Иначе
256       Объявляет — FText MacShortcut = NSLOCTEXT("SToolTip", "MacRichTooltipShortcut", "Command + Option");
257       Объявляет — FText WinShortcut = NSLOCTEXT("SToolTip", "WinRichTooltipShortcut", "Ctrl + Alt");
259       Объявляет — FText KeyboardShortcut;
260       Ветка препроцессора — #if PLATFORM_MAC
261         Записывает в KeyboardShortcut значение MacShortcut
262         Ветка препроцессора — #else
263           Записывает в KeyboardShortcut значение WinShortcut
266       Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign( HAlign_Center ) [ SNew(SBox) .Visibility(this, &SDocumentationToolTip::GetPromptVisibility) .HeightOverride(this, &SDocumentationToolTip::GetPromptHeight) [ SAssignNew(PromptContent, SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0, 5, 0, 0) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew( STextBlock ) .TextStyle( &SubduedStyleInfo ) .Text( NSLOCTEXT( "SToolTip", "AdvancedToolTipMessage", "Hold" ) ) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5, 5, 5, 0) [ SNew( SBorder ) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.ToggleKeybindBorder")) .Padding(4, 2) [ SNew(STextBlock) .TextStyle(&SubduedStyleInfo) .Text(FText::Format(NSLOCTEXT("SToolTip", "AdvancedToolTipKeybind", "{0}"), KeyboardShortcut)) .Visibility(this, &SDocumentationToolTip::GetPromptVisibility) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0, 5, 0, 0) .AutoWidth() [ SNew(STextBlock) .TextStyle(&SubduedStyleInfo) .Text(NSLOCTEXT("SToolTip", "AdvancedToolTipMessageEnd", "for more")) ] ] ] ]
317   Записывает в IsDisplayingDocumentationLink значение GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink
318   Если (IsDisplayingDocumentationLink)
321     Объявляет — FString OptionalExcerptName;
322     Если (!ExcerptName.IsEmpty())
324       Записывает в OptionalExcerptName значение FString(TEXT(" [")) + ExcerptName + TEXT("]")
326     Операция — DocumentationControls->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Left) .Padding(0, 0, 9, 0) [ SNew(STextBlock) .Text(FText::FromString(DocumentationLink + OptionalExcerptName)) .TextStyle(FAppStyle::Get(), "Documentation.Text") ]
336     Если (!DocumentationPage->HasExcerpt(ExcerptName) && FSlateApplication::Get().SupportsSourceAccess())
338       Объявляет — FString DocPath = FDocumentationLink::ToSourcePath(DocumentationLink, FInternationalization::Get().GetCurrentCulture());
339       Если (!FPaths::FileExists(DocPath))
341         Записывает в DocPath значение FPaths::ConvertRelativePathToFull(DocPath)
344       Операция — DocumentationControls->AddSlot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SHyperlink) .Text(NSLOCTEXT("SToolTip", "EditDocumentationMessage_Create", "create")) .TextStyle(&HyperlinkTextStyleInfo) .UnderlineStyle(&HyperlinkButtonStyleInfo) .OnNavigate(this, &SDocumentationToolTip::CreateExcerpt, DocPath, ExcerptName) ]
```

<a id="sym-1030471"></a>

## SDocumentationToolTip::CreateExcerpt

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 359 · function

```
void SDocumentationToolTip::CreateExcerpt(FString FileSource,FString InExcerptName)
```

AST · строки 359–430

```
361 Объявляет — FText CheckoutFailReason;
362 Объявляет — bool bNewFile = true;
363 Объявляет — bool bCheckoutOrAddSucceeded = true;
364 Если (FPaths::FileExists(FileSource))
367   Записывает в bNewFile значение false
368   Записывает в bCheckoutOrAddSucceeded значение SourceControlHelpers::CheckoutOrMarkForAdd(FileSource, NSLOCTEXT("SToolTip", "DocumentationSCCActionDesc", "tool tip excerpt"), FOnPostCheckOut(), /*out*/ CheckoutFailReason)
371 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter( *FileSource, EFileWrite::FILEWRITE_Append | EFileWrite::FILEWRITE_AllowRead | EFileWrite::FILEWRITE_EvenIfReadOnly );
373 Если (bNewFile)
375   Объявляет — FString UdnHeader;
376   Обновляет UdnHeader операцией += с "Availability:NoPublish"
377   Обновляет UdnHeader операцией += с LINE_TERMINATOR
378   Обновляет UdnHeader операцией += с "Title:"
379   Обновляет UdnHeader операцией += с LINE_TERMINATOR
380   Обновляет UdnHeader операцией += с "Crumbs:"
381   Обновляет UdnHeader операцией += с LINE_TERMINATOR
382   Обновляет UdnHeader операцией += с "Description:"
383   Обновляет UdnHeader операцией += с LINE_TERMINATOR
385   Вызывает FileWriter->Serialize( TCHAR_TO_ANSI( *UdnHeader ), UdnHeader.Len() )
388 Объявляет — FString NewExcerpt;
389 Обновляет NewExcerpt операцией += с LINE_TERMINATOR
390 Обновляет NewExcerpt операцией += с "[EXCERPT:"
391 Обновляет NewExcerpt операцией += с InExcerptName
392 Обновляет NewExcerpt операцией += с "]"
393 Обновляет NewExcerpt операцией += с LINE_TERMINATOR
395 Обновляет NewExcerpt операцией += с TextContent.Get().ToString()
396 Обновляет NewExcerpt операцией += с LINE_TERMINATOR
398 Обновляет NewExcerpt операцией += с "[/EXCERPT:"
399 Обновляет NewExcerpt операцией += с InExcerptName
400 Обновляет NewExcerpt операцией += с "]"
401 Обновляет NewExcerpt операцией += с LINE_TERMINATOR
403 Если (!bNewFile)
405   Вызывает FileWriter->Seek( FMath::Max( FileWriter->TotalSize(), (int64)0 ) )
408 Вызывает FileWriter->Serialize( TCHAR_TO_ANSI( *NewExcerpt ), NewExcerpt.Len() )
410 Вызывает FileWriter->Close()
411 Операция — delete FileWriter
413 Если (bNewFile)
416   Записывает в bCheckoutOrAddSucceeded значение SourceControlHelpers::CheckoutOrMarkForAdd(FileSource, NSLOCTEXT("SToolTip", "DocumentationSCCActionDesc", "tool tip excerpt"), FOnPostCheckOut(), /*out*/ CheckoutFailReason)
419 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
420 Вызывает SourceCodeAccessModule.GetAccessor().OpenFileAtLine(FileSource, 0)
422 Если (!bCheckoutOrAddSucceeded)
424   Объявляет — FNotificationInfo Info(CheckoutFailReason);
425   Записывает в Info.ExpireDuration значение 3.0f
426   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
429 Вызывает ReloadDocumentation()
```

<a id="sym-1030472"></a>

## SDocumentationToolTip::ConstructFullTipContent

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 432 · function

```
void SDocumentationToolTip::ConstructFullTipContent()
```

AST · строки 432–578

```
434 Объявляет — TArray< FExcerpt > Excerpts;
435 Вызывает DocumentationPage->GetExcerpts( Excerpts )
437 Если ( Excerpts.Num() > 0 )
439   Объявляет — int32 ExcerptIndex = 0;
440   Если ( !ExcerptName.IsEmpty() )
442     Цикл — for (int Index = 0; Index < Excerpts.Num(); Index++)
444       Если ( Excerpts[ Index ].Name == ExcerptName )
446         Записывает в ExcerptIndex значение Index
447         Выходит из ближайшего цикла или switch — break;
452   Если ( !Excerpts[ ExcerptIndex ].Content.IsValid() )
454     Вызывает DocumentationPage->GetExcerptContent( Excerpts[ ExcerptIndex ] )
457   Если ( Excerpts[ ExcerptIndex ].Content.IsValid() )
459     Объявляет — TSharedPtr< SVerticalBox > Box;
460     Объявляет — TSharedPtr< SWidget > FullTipBox = SNew(SBox) .Padding(DocumentationMargin) .Visibility(this, &SDocumentationToolTip::GetFullTipVisibility) [ SNew(SBorder) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.TopSeparator")) .Padding(0,1,0,0) [ SNew(SBorder) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.ContentBackground")) .Padding(0) [ SAssignNew(Box, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .MaxHeight(750) [ SNew(SScrollBox) .Style(FDocumentationStyleSet::Get(), "ToolTip.ScrollBox") .ScrollBarStyle(FDocumentationStyleSet::Get(), "ToolTip.ScrollBar") +SScrollBox::Slot() .Padding(14.0f) .FillSize(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ Excerpts[ExcerptIndex].Content.ToSharedRef() ] ] ] ] ] ];
496     Объявляет — FString* FullDocumentationLink = Excerpts[ ExcerptIndex ].Variables.Find( TEXT("ToolTipFullLink") );
497     Объявляет — FString* ExcerptBaseUrl = Excerpts[ExcerptIndex].Variables.Find(TEXT("BaseUrl"));
498     Если ( FullDocumentationLink != NULL && !FullDocumentationLink->IsEmpty() )
500       Объявляет — FString BaseUrl = FString();
501       Если (ExcerptBaseUrl != NULL)
503         Записывает в BaseUrl значение *ExcerptBaseUrl
506       Операция — Box->AddSlot() .AutoHeight() [ SNew(SBorder) .Padding(9.0f) .BorderImage(FDocumentationStyleSet::Get().GetBrush("ToolTip.Header")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .ContentPadding(FMargin(0.0f, 4.5f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0,0,3,0) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Help.Solid")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText")) .Text(NSLOCTEXT("SToolTip", "LearnMoreButton", "Learn More Online")) ] ] .OnClicked_Static([](FString Link, FString BaseUrl) -> FReply { if (!IDocumentation::Get()->Open(Link, FDocumentationSourceInfo(TEXT("rich_tooltips")), BaseUrl)) { FNotificationInfo Info(NSLOCTEXT("SToolTip", "FailedToOpenLink", "Failed to Open Link")); FSlateNotificationManager::Get().AddNotification(Info); } return FReply::Handled(); }, *FullDocumentationLink, BaseUrl) ] ] ]
556     Если (IsDisplayingDocumentationLink && FSlateApplication::Get().SupportsSourceAccess() )
558       Операция — DocumentationControls->AddSlot() .AutoWidth() .HAlign( HAlign_Right ) [ SNew( SHyperlink ) .Text( NSLOCTEXT( "SToolTip", "EditDocumentationMessage_Edit", "edit" ) ) .TextStyle( &HyperlinkTextStyleInfo ) .UnderlineStyle( &HyperlinkButtonStyleInfo ) // todo: needs to update to point to the "real" source file used for the excerpt .OnNavigate_Static([](FString Link, int32 LineNumber) { ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess"); SourceCodeAccessModule.GetAccessor().OpenFileAtLine(Link, LineNumber); }, FPaths::ConvertRelativePathToFull(FDocumentationLink::ToSourcePath(DocumentationLink, FInternationalization::Get().GetCurrentCulture())), Excerpts[ExcerptIndex].LineNumber) ]
574     Вызывает FullTipContent->SetContent(FullTipBox.ToSharedRef())
575     Записывает в bFullTipContentIsReady значение true
```

<a id="sym-1030473"></a>

## SDocumentationToolTip::ConstructFullTipContent::__anone37386170102

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 543 · function

```
FReply SDocumentationToolTip::ConstructFullTipContent::__anone37386170102(FString Link, FString BaseUrl)
```

Лямбда AST · строки 543–550

```
543 Захват лямбды — []
544 Если (!IDocumentation::Get()->Open(Link, FDocumentationSourceInfo(TEXT("rich_tooltips")), BaseUrl))
546   Объявляет — FNotificationInfo Info(NSLOCTEXT("SToolTip", "FailedToOpenLink", "Failed to Open Link"));
547   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
549 Возвращает FReply::Handled()
```

<a id="sym-1030474"></a>

## SDocumentationToolTip::ConstructFullTipContent::__anone37386170202

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 567 · function

```
SDocumentationToolTip::ConstructFullTipContent::__anone37386170202(FString Link, int32 LineNumber)
```

Лямбда AST · строки 567–570

```
567 Захват лямбды — []
568 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
569 Вызывает SourceCodeAccessModule.GetAccessor().OpenFileAtLine(Link, LineNumber)
```

<a id="sym-1030475"></a>

## SDocumentationToolTip::ReloadDocumentation

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 580 · function

```
FReply SDocumentationToolTip::ReloadDocumentation()
```

AST · строки 580–598

```
582 Записывает в bFullTipContentIsReady значение false
584 Вызывает DocumentationControls->ClearChildren()
585 Вызывает ConstructSimpleTipContent()
587 Если ( DocumentationPage.IsValid() )
589   Вызывает DocumentationPage->Reload()
591   Если ( DocumentationPage->HasExcerpt( ExcerptName ) )
593     Вызывает ConstructFullTipContent()
597 Возвращает FReply::Handled()
```

<a id="sym-1030476"></a>

## SDocumentationToolTip::Tick

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 600 · function

```
void SDocumentationToolTip::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 600–659

```
602 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
603 Объявляет — const bool NeedsUpdate = !OverrideFullTooltipContent.IsValid() && IsDisplayingDocumentationLink != GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink;
604 Если (TransitionStartTime > 0)
606   Объявляет — const float TransitionPercentage = (InCurrentTime - TransitionStartTime) / TransitionLength;
607   Если (TransitionPercentage >= 1.0f)
610     Записывает в TransitionStartTime значение 0
614 Если ( !IsShowingFullTip && ((ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown()) || ShouldAlwaysExpand()) )
616   Если (!OverrideFullTooltipContent.IsValid())
618     Если ( !bFullTipContentIsReady && DocumentationPage.IsValid() && DocumentationPage->HasExcerpt(ExcerptName))
620       Вызывает ConstructFullTipContent()
622     Иначе
622       Если ( GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
624         Вызывает ReloadDocumentation()
628   Если ( bFullTipContentIsReady)
630     Если (!OverrideFullTooltipContent.IsValid())
633       Если (FEngineAnalytics::IsAvailable())
635         Объявляет — TArray<FAnalyticsEventAttribute> Params;
636         Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("Page"), DocumentationLink))
637         Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("Excerpt"), ExcerptName))
639         Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Documentation.FullTooltipShown"), Params)
642     Записывает в bIsPromptVisible значение false
643     Записывает в TransitionStartTime значение InCurrentTime
644     Записывает в TransitionLength значение UE::UnrealEd::Private::CVarTooltipExpandTimeValue
646   Записывает в IsShowingFullTip значение true
648 Иначе
648   Если ( ( IsShowingFullTip || NeedsUpdate ) && (( !ModifierKeys.IsAltDown() || !ModifierKeys.IsControlDown() ) && !ShouldAlwaysExpand() ))
650     Если ( NeedsUpdate )
652       Записывает в IsDisplayingDocumentationLink значение GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink
653       Вызывает ReloadDocumentation()
656     Записывает в IsShowingFullTip значение false
657     Записывает в bIsPromptVisible значение true
```

<a id="sym-1030477"></a>

## SDocumentationToolTip::IsInteractive

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 661 · function

```
bool SDocumentationToolTip::IsInteractive() const
```

AST · строки 661–665

```
663 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
664 Возвращает ((OverrideFullTooltipContent.IsValid() || DocumentationPage.IsValid()) && ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() )
```

<a id="sym-1030478"></a>

## SDocumentationToolTip::ComputeDesiredSize

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 667 · function

```
FVector2D SDocumentationToolTip::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 667–687

```
669 Объявляет — FVector2D SimpleTipSize = SimpleTipContent->GetDesiredSize();
670 Объявляет — FVector2D TransitionStartSize = SimpleTipSize + (2 * UE::UnrealEd::Private::WidgetContentPadding);
671 Если (GetControlVisibility() == EVisibility::Visible)
673   Обновляет TransitionStartSize.Y операцией += с DocumentationControlBox->GetDesiredSize().Y
674   Записывает в TransitionStartSize.X значение FMath::Max(TransitionStartSize.X, DocumentationControlBox->GetDesiredSize().X + (2 * UE::UnrealEd::Private::WidgetContentPadding))
676 Если (TransitionStartTime > 0 && !IsDisplayingDocumentationLink)
678   Объявляет — const float TransitionPercentage = FMath::Clamp(((FSlateApplication::Get().GetCurrentTime() - TransitionStartTime) / TransitionLength), 0, 1);
680   Объявляет — const FVector2D TransitionEndSize = (IsShowingFullTip) ? WidgetContent->GetDesiredSize() : TransitionStartSize;
681   Возвращает (TransitionStartSize - ((TransitionStartSize - TransitionEndSize) * FMath::InterpEaseOut<float>(0.f, 1.f, TransitionPercentage, 4.f)))
686 Возвращает (IsShowingFullTip) ? WidgetContent->GetDesiredSize() : TransitionStartSize
```

<a id="sym-1030479"></a>

## SDocumentationToolTip::GetOverriddenFullToolTipVisibility

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 689 · function

```
EVisibility SDocumentationToolTip::GetOverriddenFullToolTipVisibility() const
```

Выбирает возвращаемое выражение по условию IsShowingFullTip. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 689–692

```
691 Возвращает IsShowingFullTip ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1030480"></a>

## SDocumentationToolTip::GetPromptVisibility

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 694 · function

```
EVisibility SDocumentationToolTip::GetPromptVisibility() const
```

AST · строки 694–697

```
696 Возвращает (bIsPromptVisible) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1030481"></a>

## SDocumentationToolTip::GetFullTipVisibility

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 699 · function

```
EVisibility SDocumentationToolTip::GetFullTipVisibility() const
```

AST · строки 699–702

```
701 Возвращает (IsShowingFullTip) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1030482"></a>

## SDocumentationToolTip::GetControlVisibility

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 704 · function

```
EVisibility SDocumentationToolTip::GetControlVisibility() const
```

AST · строки 704–711

```
706 Если (IsDisplayingDocumentationLink && (IsShowingFullTip || !DocumentationPage.IsValid() || !DocumentationPage->HasExcerpt(ExcerptName)) && !OverrideFullTooltipContent.IsValid())
708   Возвращает EVisibility::Visible
710 Возвращает EVisibility::Collapsed
```

<a id="sym-1030483"></a>

## SDocumentationToolTip::GetShortcutVisibility

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 713 · function

```
EVisibility SDocumentationToolTip::GetShortcutVisibility() const
```

AST · строки 713–720

```
715 Если ((Shortcut.IsSet() || Shortcut.IsBound()) && !Shortcut.Get().IsEmpty())
717   Возвращает EVisibility::Visible
719 Возвращает EVisibility::Collapsed
```

<a id="sym-1030484"></a>

## SDocumentationToolTip::ShouldAlwaysExpand

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 722 · function

```
bool SDocumentationToolTip::ShouldAlwaysExpand() const
```

AST · строки 722–725

```
724 Возвращает AlwaysExpandTooltip.IsSet() && AlwaysExpandTooltip.Get()
```

<a id="sym-1030485"></a>

## SDocumentationToolTip::GetPromptHeight

Source/Editor/Documentation/Private/SDocumentationToolTip.cpp, строка 727 · function

```
FOptionalSize SDocumentationToolTip::GetPromptHeight() const
```

AST · строки 727–740

```
729 Объявляет — const float DesiredHeight = PromptContent->GetDesiredSize().Y;
730 Если (IsShowingFullTip)
732   Если (TransitionStartTime > 0)
734     Объявляет — const float TransitionPercentage = FMath::Clamp(((FSlateApplication::Get().GetCurrentTime() - TransitionStartTime) / (0.75 * TransitionLength)), 0, 1);
735     Возвращает DesiredHeight * (1 - FMath::InterpEaseOut<float>(0.f, 1.f, TransitionPercentage, 4.f))
737   Возвращает 0.0f
739 Возвращает DesiredHeight
```

<a id="sym-1030486"></a>

## FUDNParser::Create

Source/Editor/Documentation/Private/UDNParser.cpp, строка 78 · function

```
TSharedRef<FUDNParser> FUDNParser::Create(const TSharedPtr<FParserConfiguration> & ParserConfig,const FDocumentationStyle & Style)
```

AST · строки 78–102

```
80 Объявляет — TSharedPtr< FParserConfiguration > FinalParserConfig = ParserConfig;
81 Если ( !FinalParserConfig.IsValid() )
83   Операция — struct Local { static void OpenLink( const FString& Link ) { if ( !IDocumentation::Get()->Open( Link, FDocumentationSourceInfo(TEXT("udn_parser")) ) ) { FNotificationInfo Info( NSLOCTEXT("FUDNParser", "FailedToOpenLink", "Failed to Open Link") ); FSlateNotificationManager::Get().AddNotification(Info); } } }
95   Записывает в FinalParserConfig значение FParserConfiguration::Create()
96   Записывает в FinalParserConfig->OnNavigate значение FOnNavigate::CreateStatic( &Local::OpenLink )
99 Объявляет — TSharedRef< FUDNParser > Parser = MakeShareable( new FUDNParser( FinalParserConfig.ToSharedRef(), Style ) );
100 Вызывает Parser->Initialize()
101 Возвращает Parser
```

<a id="sym-1030487"></a>

## FUDNParser::Create::Local::OpenLink

Source/Editor/Documentation/Private/UDNParser.cpp, строка 85 · function

```
void FUDNParser::Create::Local::OpenLink(const FString & Link)
```

AST · строки 85–92

```
87 Если ( !IDocumentation::Get()->Open( Link, FDocumentationSourceInfo(TEXT("udn_parser")) ) )
89   Объявляет — FNotificationInfo Info( NSLOCTEXT("FUDNParser", "FailedToOpenLink", "Failed to Open Link") );
90   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1030488"></a>

## FUDNParser::FUDNParser

Source/Editor/Documentation/Private/UDNParser.cpp, строка 104 · function

```
FUDNParser::FUDNParser(const TSharedRef<FParserConfiguration> & InConfiguration,const FDocumentationStyle & InStyle)
```

AST · строки 104–111

```
105 Инициализирует — : Configuration( InConfiguration ) , Style(InStyle) , WrapAt(450.f) , ContentWidth(450.f)
109 Пустое тело функции.
```

<a id="sym-1030489"></a>

## FUDNParser::Initialize

Source/Editor/Documentation/Private/UDNParser.cpp, строка 113 · function

```
void FUDNParser::Initialize()
```

AST · строки 113–283

```
115 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
116 Вызывает MessageLogModule.RegisterLogListing( UDNParseErrorLog, LOCTEXT("UDNParser", "UDN Parse Errors") )
119 Вызывает TokenLibrary.Add(FTokenPair(TEXT("#"), EUDNToken::Pound))
120 Вызывает TokenLibrary.Add(FTokenPair(TEXT("["), EUDNToken::OpenBracket))
121 Вызывает TokenLibrary.Add(FTokenPair(TEXT("]"), EUDNToken::CloseBracket))
122 Вызывает TokenLibrary.Add(FTokenPair(TEXT("("), EUDNToken::OpenParenthesis))
123 Вызывает TokenLibrary.Add(FTokenPair(TEXT(")"), EUDNToken::CloseParenthesis))
124 Вызывает TokenLibrary.Add(FTokenPair(TEXT("1."), EUDNToken::Numbering))
125 Вызывает TokenLibrary.Add(FTokenPair(TEXT("!"), EUDNToken::Bang))
126 Вызывает TokenLibrary.Add(FTokenPair(TEXT("EXCERPT"), EUDNToken::Excerpt))
127 Вызывает TokenLibrary.Add(FTokenPair(TEXT("VAR"), EUDNToken::Variable))
128 Вызывает TokenLibrary.Add(FTokenPair(TEXT(":"), EUDNToken::Colon))
129 Вызывает TokenLibrary.Add(FTokenPair(TEXT("/"), EUDNToken::Slash))
130 Вызывает TokenLibrary.Add(FTokenPair(TEXT("-"), EUDNToken::Dash))
131 Вызывает TokenLibrary.Add(FTokenPair(TEXT("Availability:"), EUDNToken::MetadataAvailability))
132 Вызывает TokenLibrary.Add(FTokenPair(TEXT("Title:"), EUDNToken::MetadataTitle))
133 Вызывает TokenLibrary.Add(FTokenPair(TEXT("Crumbs:"), EUDNToken::MetadataCrumbs))
134 Вызывает TokenLibrary.Add(FTokenPair(TEXT("Description:"), EUDNToken::MetadataDescription))
135 Вызывает TokenLibrary.Add(FTokenPair(TEXT("BaseUrl:"), EUDNToken::MetadataBaseUrl))
136 Вызывает TokenLibrary.Add(FTokenPair(TEXT("%"), EUDNToken::Percentage))
137 Вызывает TokenLibrary.Add(FTokenPair(TEXT("*"), EUDNToken::Asterisk))
140 Объявляет — TArray<EUDNToken::Type> TokenArray;
142 Вызывает TokenArray.Empty()
143 Вызывает TokenArray.Add(EUDNToken::Asterisk)
144 Вызывает TokenArray.Add(EUDNToken::Asterisk)
145 Вызывает TokenArray.Add(EUDNToken::Content)
146 Вызывает TokenArray.Add(EUDNToken::Asterisk)
147 Вызывает TokenArray.Add(EUDNToken::Asterisk)
148 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::BoldContent))
150 Вызывает TokenArray.Empty()
151 Вызывает TokenArray.Add(EUDNToken::Percentage)
152 Вызывает TokenArray.Add(EUDNToken::Content)
153 Вызывает TokenArray.Add(EUDNToken::Percentage)
154 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::VariableReference))
156 Вызывает TokenArray.Empty()
157 Вызывает TokenArray.Add(EUDNToken::Numbering)
158 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::NumberedContent, true))
160 Вызывает TokenArray.Empty()
161 Цикл — for (int32 i = 0; i < 3; ++i)
163   Вызывает TokenArray.Add(EUDNToken::Dash)
165 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::HorizontalRule))
167 Вызывает TokenArray.Empty()
168 Вызывает TokenArray.Add(EUDNToken::Dash)
169 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::BulletContent, true))
171 Вызывает TokenArray.Empty()
172 Вызывает TokenArray.Add(EUDNToken::Pound)
173 Вызывает TokenArray.Add(EUDNToken::Pound)
174 Вызывает TokenArray.Add(EUDNToken::Pound)
175 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::Header3, true))
177 Вызывает TokenArray.Empty()
178 Вызывает TokenArray.Add(EUDNToken::Pound)
179 Вызывает TokenArray.Add(EUDNToken::Pound)
180 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::Header2, true))
182 Вызывает TokenArray.Empty()
183 Вызывает TokenArray.Add(EUDNToken::Pound)
184 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::Header1, true))
186 Вызывает TokenArray.Empty()
187 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
188 Вызывает TokenArray.Add(EUDNToken::Content)
189 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
190 Вызывает TokenArray.Add(EUDNToken::OpenParenthesis)
191 Вызывает TokenArray.Add(EUDNToken::Content)
192 Вызывает TokenArray.Add(EUDNToken::CloseParenthesis)
193 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::Link))
195 Вызывает TokenArray.Empty()
196 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
197 Вызывает TokenArray.Add(EUDNToken::Bang)
198 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
199 Вызывает TokenArray.Add(EUDNToken::Content)
200 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
201 Вызывает TokenArray.Add(EUDNToken::OpenParenthesis)
202 Вызывает TokenArray.Add(EUDNToken::Content)
203 Вызывает TokenArray.Add(EUDNToken::CloseParenthesis)
204 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
205 Вызывает TokenArray.Add(EUDNToken::OpenParenthesis)
206 Вызывает TokenArray.Add(EUDNToken::Content)
207 Вызывает TokenArray.Add(EUDNToken::CloseParenthesis)
208 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::ImageLink))
210 Вызывает TokenArray.Empty()
211 Вызывает TokenArray.Add(EUDNToken::Bang)
212 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
213 Вызывает TokenArray.Add(EUDNToken::Content)
214 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
215 Вызывает TokenArray.Add(EUDNToken::OpenParenthesis)
216 Вызывает TokenArray.Add(EUDNToken::Content)
217 Вызывает TokenArray.Add(EUDNToken::CloseParenthesis)
218 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::Image))
220 Вызывает TokenArray.Empty()
221 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
222 Вызывает TokenArray.Add(EUDNToken::Excerpt)
223 Вызывает TokenArray.Add(EUDNToken::Colon)
224 Вызывает TokenArray.Add(EUDNToken::Content)
225 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
226 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::ExcerptOpen))
228 Вызывает TokenArray.Empty()
229 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
230 Вызывает TokenArray.Add(EUDNToken::Slash)
231 Вызывает TokenArray.Add(EUDNToken::Excerpt)
232 Вызывает TokenArray.Add(EUDNToken::Colon)
233 Вызывает TokenArray.Add(EUDNToken::Content)
234 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
235 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::ExcerptClose))
237 Вызывает TokenArray.Empty()
238 Вызывает TokenArray.Add(EUDNToken::MetadataAvailability)
239 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::MetadataAvailability, true))
241 Вызывает TokenArray.Empty()
242 Вызывает TokenArray.Add(EUDNToken::MetadataTitle)
243 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::MetadataTitle, true))
245 Вызывает TokenArray.Empty()
246 Вызывает TokenArray.Add(EUDNToken::MetadataCrumbs)
247 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::MetadataCrumbs, true))
249 Вызывает TokenArray.Empty()
250 Вызывает TokenArray.Add(EUDNToken::MetadataDescription)
251 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::MetadataDescription, true))
253 Вызывает TokenArray.Empty()
254 Вызывает TokenArray.Add(EUDNToken::MetadataBaseUrl)
255 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::MetadataBaseUrl, true))
257 Вызывает TokenArray.Empty()
258 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
259 Вызывает TokenArray.Add(EUDNToken::Variable)
260 Вызывает TokenArray.Add(EUDNToken::Colon)
261 Вызывает TokenArray.Add(EUDNToken::Content)
262 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
263 Вызывает TokenArray.Add(EUDNToken::Content)
264 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
265 Вызывает TokenArray.Add(EUDNToken::Variable)
266 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
267 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::Variable))
269 Вызывает TokenArray.Empty()
270 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
271 Вызывает TokenArray.Add(EUDNToken::Variable)
272 Вызывает TokenArray.Add(EUDNToken::Colon)
273 Вызывает TokenArray.Add(EUDNToken::Content)
274 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
275 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::VariableOpen))
277 Вызывает TokenArray.Empty()
278 Вызывает TokenArray.Add(EUDNToken::OpenBracket)
279 Вызывает TokenArray.Add(EUDNToken::Slash)
280 Вызывает TokenArray.Add(EUDNToken::Variable)
281 Вызывает TokenArray.Add(EUDNToken::CloseBracket)
282 Вызывает LineLibrary.Add(FTokenConfiguration(TokenArray, FUDNLine::VariableClose))
```

<a id="sym-1030490"></a>

## FUDNParser::~FUDNParser

Source/Editor/Documentation/Private/UDNParser.cpp, строка 285 · function

```
FUDNParser::~FUDNParser()
```

AST · строки 285–292

```
287 Если ( FModuleManager::Get().IsModuleLoaded("MessageLog") )
289   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
290   Вызывает MessageLogModule.UnregisterLogListing(UDNParseErrorLog)
```

<a id="sym-1030491"></a>

## FUDNParser::LoadLink

Source/Editor/Documentation/Private/UDNParser.cpp, строка 294 · function

```
bool FUDNParser::LoadLink(const FString & Link,TArray<FString> & ContentLines)
```

AST · строки 294–360

```
296 Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
298 Если (!FPaths::FileExists(Link))
300   Возвращает false
303 Объявляет — TArray<uint8> Buffer;
304 Объявляет — bool bLoadSuccess = FFileHelper::LoadFileToArray(Buffer, *Link);
305 Если ( bLoadSuccess )
307   Объявляет — FString Result;
308   Вызывает FFileHelper::BufferToString( Result, Buffer.GetData(), Buffer.Num() )
312   Объявляет — TCHAR* Ptr = Result.GetCharArray().GetData();
315   Объявляет — bool bIsDone = false;
316   Цикл с условием — while (!bIsDone)
319     Объявляет — TCHAR* Start = Ptr;
322     Цикл с условием — while (*Ptr && *Ptr!='\r' && *Ptr!='\n')
324       Операция — Ptr++
328     Если (*Ptr == 0)
330       Записывает в bIsDone значение 1
334     Иначе
334       Если ( *Ptr=='\r' && *(Ptr+1)=='\n' )
337         Записывает в *Ptr++ значение 0
338         Записывает в *Ptr++ значение 0
340       Иначе
343         Записывает в *Ptr++ значение 0
346     Вызывает ContentLines.Add(Start)
349 Иначе
351   Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("LoadingError", "Loading document '{0}' failed."), FText::FromString(Link)))
354 Если ( !bLoadSuccess && GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
356   Вызывает UDNParserLog.Open()
359 Возвращает bLoadSuccess
```

<a id="sym-1030492"></a>

## FUDNParser::Parse

Source/Editor/Documentation/Private/UDNParser.cpp, строка 362 · function

```
bool FUDNParser::Parse(const FString & Link,TArray<FExcerpt> & OutExcerpts,FUDNPageMetadata & OutMetadata)
```

AST · строки 362–393

```
364 Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
367 Объявляет — const TArray<FString> SourcePaths = IDocumentation::Get()->GetSourcePaths();
368 Перебор — for (const FString& SourcePath : SourcePaths)
370   Объявляет — FString DocFilePath = FDocumentationLink::ToSourcePath(Link, SourcePath);
371   Объявляет — TArray<FString> ContentLines;
372   Если (LoadLink(DocFilePath, ContentLines))
374     Объявляет — TArray<FExcerpt> TempExcerpts;
375     Объявляет — bool bParseSuccess = ParseSymbols(DocFilePath, ContentLines, FPaths::GetPath(DocFilePath), TempExcerpts, OutMetadata);
377     Если (bParseSuccess)
379       Вызывает OutExcerpts.Append(TempExcerpts)
381     Иначе
383       Если (GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink)
385         Вызывает UDNParserLog.Open()
388       Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("GeneralParsingError", "Parsing document '{0}' failed."), FText::FromString(DocFilePath)))
392 Возвращает true
```

<a id="sym-1030493"></a>

## FUDNParser::GetExcerptContent

Source/Editor/Documentation/Private/UDNParser.cpp, строка 395 · function

```
bool FUDNParser::GetExcerptContent(const FString & Link,FExcerpt & Excerpt)
```

AST · строки 395–422

```
397 Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
399 Объявляет — FString SourcePath = FDocumentationLink::ToSourcePath(Link);
400 Если (!Excerpt.SourcePath.IsEmpty())
402   Записывает в SourcePath значение Excerpt.SourcePath
404 Объявляет — TArray<FString> ContentLines;
406 Если ( LoadLink(SourcePath, ContentLines ) )
408   Записывает в Excerpt.Content значение GenerateExcerptContent(SourcePath, Excerpt, ContentLines, Excerpt.LineNumber )
409   Возвращает true
411 Иначе
413   Если ( GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
415     Вызывает UDNParserLog.Open()
418   Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("GeneralExcerptError", "Generating a Widget for document '{0}' Excerpt '{1}' failed."), FText::FromString(SourcePath), FText::FromString(Excerpt.Name) ))
421 Возвращает false
```

<a id="sym-1030494"></a>

## FUDNParser::SetWrapAt

Source/Editor/Documentation/Private/UDNParser.cpp, строка 424 · function

```
void FUDNParser::SetWrapAt(TAttribute<float> InWrapAt)
```

Выполняет присваивание WrapAt из InWrapAt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–427

```
426 Записывает в WrapAt значение InWrapAt
```

<a id="sym-1030495"></a>

## FUDNParser::FTokenConfiguration::CalculatedExpectedContentStrings

Source/Editor/Documentation/Private/UDNParser.cpp, строка 429 · function

```
int32 FUDNParser::FTokenConfiguration::CalculatedExpectedContentStrings()
```

Границы Ctags · строки 429–437

```
431 Объявляет — int32 ExpectedContentStrings = 0;
432 Цикл — for (int32 i = 0; i < TokensAccepted.Num(); ++i)
434   Если (TokensAccepted[i] == EUDNToken::Content)
434     Операция — ++ExpectedContentStrings
436 Возвращает ExpectedContentStrings
```

<a id="sym-1030496"></a>

## FUDNParser::GetDynamicBrushFromImagePath

Source/Editor/Documentation/Private/UDNParser.cpp, строка 439 · function

```
TSharedPtr<FSlateDynamicImageBrush> FUDNParser::GetDynamicBrushFromImagePath(FString Filename)
```

AST · строки 439–470

```
441 Объявляет — FName BrushName( *Filename );
443 Если (FPaths::GetExtension(Filename) == TEXT("png"))
445   Объявляет — FArchive* ImageArchive = IFileManager::Get().CreateFileReader(*Filename);
446   Если (ImageArchive && FSlateApplication::IsInitialized())
448     Если (FSlateRenderer* Renderer = FSlateApplicationBase::Get().GetRenderer())
450       Объявляет — TSharedPtr<FSlateDynamicImageBrush> AlreadyExistingImageBrush;
451       Цикл — for (int32 i = 0; i < DynamicBrushesUsed.Num(); ++i)
453         Если (DynamicBrushesUsed[i]->GetResourceName() == BrushName)
453           Записывает в AlreadyExistingImageBrush значение DynamicBrushesUsed[i]
453           Выходит из ближайшего цикла или switch — break;
456       Если (AlreadyExistingImageBrush.IsValid())
458         Возвращает AlreadyExistingImageBrush
460       Иначе
462         Объявляет — FIntPoint Size = Renderer->GenerateDynamicImageResource(BrushName);
463         Возвращает MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(Size.X, Size.Y)))
469 Возвращает TSharedPtr<FSlateDynamicImageBrush>()
```

<a id="sym-1030497"></a>

## FUDNParser::ConvertSymbolIntoAString

Source/Editor/Documentation/Private/UDNParser.cpp, строка 472 · function

```
FString FUDNParser::ConvertSymbolIntoAString(const FUDNToken & Token)
```

AST · строки 472–488

```
474 Если (Token.TokenType == EUDNToken::Content)
476   Возвращает Token.Content
479 Цикл — for (int32 i = 0; i < TokenLibrary.Num(); ++i)
481   Объявляет — auto& LibraryToken = TokenLibrary[i];
482   Если (LibraryToken.TokenType == Token.TokenType)
484     Возвращает LibraryToken.ParseText
487 Возвращает FString()
```

<a id="sym-1030498"></a>

## FUDNParser::ConvertSymbolsIntoAString

Source/Editor/Documentation/Private/UDNParser.cpp, строка 490 · function

```
FString FUDNParser::ConvertSymbolsIntoAString(const TArray<FUDNToken> & TokenList,int32 StartingAfterIndex)
```

AST · строки 490–509

```
492 Объявляет — bool bIsInVariableSubstitution = false;
493 Объявляет — FString Output;
494 Цикл — for (int32 i = StartingAfterIndex; i < TokenList.Num(); ++i)
496   Объявляет — auto& Token = TokenList[i];
498   Если (Token.TokenType == EUDNToken::Percentage)
500     Записывает в bIsInVariableSubstitution значение !bIsInVariableSubstitution
503   Если (!bIsInVariableSubstitution && Token.TokenType != EUDNToken::Percentage)
505     Обновляет Output операцией += с ConvertSymbolIntoAString(Token)
508 Возвращает Output
```

<a id="sym-1030499"></a>

## FUDNParser::ParseLineIntoSymbols

Source/Editor/Documentation/Private/UDNParser.cpp, строка 511 · function

```
bool FUDNParser::ParseLineIntoSymbols(int32 LineNumber,const FString & Line,TArray<FUDNToken> & SymbolList)
```

AST · строки 511–612

```
513 Если (!Line.IsEmpty())
515   Объявляет — FString ChoppedLine;
517   Объявляет — bool bFoundSymbol = false;
518   Цикл — for (int32 i = 0; i < TokenLibrary.Num(); ++i)
520     Объявляет — auto& Symbol = TokenLibrary[i];
521     Объявляет — FString TrimmedLine = Line;
522     Вызывает TrimmedLine.TrimStartInline()
523     Если (TrimmedLine.StartsWith(Symbol.ParseText))
525       Записывает в ChoppedLine значение TrimmedLine.RightChop(Symbol.ParseText.Len())
527       Вызывает SymbolList.Add(FUDNToken(Symbol.TokenType))
529       Записывает в bFoundSymbol значение true
530       Выходит из ближайшего цикла или switch — break;
534   Если (!bFoundSymbol)
536     Операция — struct Local { static bool CharIsValid(const TCHAR& Char) { return Char != LITERAL(TCHAR, '[') && Char != LITERAL(TCHAR, ']') && Char != LITERAL(TCHAR, '(') && Char != LITERAL(TCHAR, ')') && Char != LITERAL(TCHAR, '%') && Char != LITERAL(TCHAR, '*'); } static bool FirstCharIsValid(const TCHAR& Char) { return Char != LITERAL(TCHAR, '[') && Char != LITERAL(TCHAR, ']') && Char != LITERAL(TCHAR, '(') && Char != LITERAL(TCHAR, ')') && Char != LITERAL(TCHAR, '!') && Char != LITERAL(TCHAR, ':') && Char != LITERAL(TCHAR, '/') && Char != LITERAL(TCHAR, '%') && Char != LITERAL(TCHAR, '*'); } }
564     Объявляет — int32 CharIdx = 0;
565     Цикл — for (; CharIdx < Line.Len(); ++CharIdx)
567       Объявляет — auto Char = Line[CharIdx];
568       Объявляет — bool bIsContentChar = CharIdx == 0 ? Local::FirstCharIsValid(Char) : Local::CharIsValid(Char);
570       Если ( !bIsContentChar && CharIdx != 0 )
572         Объявляет — FString LeftString = Line.Left(CharIdx);
573         Записывает в ChoppedLine значение Line.RightChop(CharIdx)
575         Вызывает SymbolList.Add(FUDNToken(EUDNToken::Content, LeftString))
577         Записывает в bFoundSymbol значение true
578         Выходит из ближайшего цикла или switch — break;
583     Если (CharIdx == Line.Len())
585       Записывает в ChoppedLine значение FString()
586       Вызывает SymbolList.Add(FUDNToken(EUDNToken::Content, Line))
587       Записывает в bFoundSymbol значение true
591   Если (!bFoundSymbol)
594     Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
595     Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("TokenParseError", "Line {0}: Token '{1}' could not be parsed properly."), FText::AsNumber(LineNumber), FText::FromString(Line)))
597     Если ( GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
599       Вызывает UDNParserLog.Open()
602     Возвращает false
604   Иначе
606     Возвращает ParseLineIntoSymbols(LineNumber, ChoppedLine, SymbolList)
611 Возвращает true
```

<a id="sym-1030500"></a>

## FUDNParser::ParseLineIntoSymbols::Local::CharIsValid

Source/Editor/Documentation/Private/UDNParser.cpp, строка 538 · function

```
bool FUDNParser::ParseLineIntoSymbols::Local::CharIsValid(const TCHAR & Char)
```

AST · строки 538–547

```
540 Возвращает Char != LITERAL(TCHAR, '[') && Char != LITERAL(TCHAR, ']') && Char != LITERAL(TCHAR, '(') && Char != LITERAL(TCHAR, ')') && Char != LITERAL(TCHAR, '%') && Char != LITERAL(TCHAR, '*')
```

<a id="sym-1030501"></a>

## FUDNParser::ParseLineIntoSymbols::Local::FirstCharIsValid

Source/Editor/Documentation/Private/UDNParser.cpp, строка 549 · function

```
bool FUDNParser::ParseLineIntoSymbols::Local::FirstCharIsValid(const TCHAR & Char)
```

AST · строки 549–561

```
551 Возвращает Char != LITERAL(TCHAR, '[') && Char != LITERAL(TCHAR, ']') && Char != LITERAL(TCHAR, '(') && Char != LITERAL(TCHAR, ')') && Char != LITERAL(TCHAR, '!') && Char != LITERAL(TCHAR, ':') && Char != LITERAL(TCHAR, '/') && Char != LITERAL(TCHAR, '%') && Char != LITERAL(TCHAR, '*')
```

<a id="sym-1030502"></a>

## FUDNParser::ParseLineIntoUDNContent

Source/Editor/Documentation/Private/UDNParser.cpp, строка 614 · function

```
FUDNLine FUDNParser::ParseLineIntoUDNContent(int32 LineNumber,const FString & Line)
```

AST · строки 614–751

```
616 Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
618 Объявляет — FString TrimmedLine = Line;
619 Вызывает TrimmedLine.TrimStartInline()
621 Объявляет — FUDNLine OutputLine;
623 Объявляет — TArray<FUDNToken> SymbolList;
624 Объявляет — bool bSuccessful = ParseLineIntoSymbols(LineNumber, TrimmedLine, SymbolList);
626 Если (bSuccessful)
628   Если (SymbolList.Num() > 0)
630     Объявляет — bool bLineWasMatched = false;
631     Цикл — for (int32 i = 0; i < LineLibrary.Num() && !bLineWasMatched; ++i)
633       Объявляет — auto& LineConfig = LineLibrary[i];
635       Объявляет — TArray<FString> Contents;
636       Объявляет — FString CurrentContentString;
638       Объявляет — bool bMatch = true;
639       Объявляет — bool bInVariableSubstitution = false;
641       Объявляет — int32 SymbolIdx = 0;
642       Цикл — for (int32 TokenIdx = 0; bMatch && TokenIdx < LineConfig.TokensAccepted.Num(); ++TokenIdx)
644         Объявляет — EUDNToken::Type& Token = LineConfig.TokensAccepted[TokenIdx];
645         Если (SymbolIdx < SymbolList.Num())
647           Объявляет — FUDNToken& Symbol = SymbolList[SymbolIdx];
648           Если (bInVariableSubstitution && Symbol.TokenType != EUDNToken::Percentage)
650             Операция — ++SymbolIdx
652           Иначе
652             Если (Symbol.TokenType == EUDNToken::Percentage)
654               Записывает в bInVariableSubstitution значение !bInVariableSubstitution
655               Операция — ++SymbolIdx
657             Иначе
659               Если (Token == EUDNToken::Content)
661                 Вызывает check(TokenIdx + 1 < LineConfig.TokensAccepted.Num() && LineConfig.TokensAccepted[TokenIdx+1] != EUDNToken::Content)
662                 Объявляет — EUDNToken::Type& NextToken = LineConfig.TokensAccepted[TokenIdx+1];
664                 Если (Symbol.TokenType == NextToken)
666                   Вызывает Contents.Add(CurrentContentString)
667                   Вызывает CurrentContentString.Empty()
669                 Иначе
671                   Обновляет CurrentContentString операцией += с ConvertSymbolIntoAString(Symbol)
672                   Операция — ++SymbolIdx
673                   Операция — --TokenIdx
676               Иначе
678                 Если (Symbol.TokenType != Token)
680                   Записывает в bMatch значение false
682                 Операция — ++SymbolIdx
686         Иначе
688           Если (bInVariableSubstitution)
690             Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableSubstitutionError", "Line {0}: Line '{1}' variable substitution was not terminated"), FText::AsNumber(LineNumber), FText::FromString(Line)))
693           Если (Token != EUDNToken::Content)
695             Записывает в bMatch значение false
700       Если (bMatch && (SymbolIdx == SymbolList.Num() || LineConfig.bAcceptTrailingSymbolDumpAsContent))
702         Если (LineConfig.CalculatedExpectedContentStrings() == Contents.Num())
704           Записывает в OutputLine.ContentType значение LineConfig.OutputLineType
705           Перебор — for (const FString& Content : Contents)
707             Вызывает OutputLine.AdditionalContent.Add(Content)
709           Если (LineConfig.bAcceptTrailingSymbolDumpAsContent)
711             Вызывает OutputLine.AdditionalContent.Add(ConvertSymbolsIntoAString(SymbolList, SymbolIdx).TrimStart())
714         Иначе
716           Если ( GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
718             Вызывает UDNParserLog.Open()
721           Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("LineConvertError", "Line {0}: Line '{1}' could not converted into a Slate widget."), FText::AsNumber(LineNumber), FText::FromString(Line)))
723         Вызывает check(!bLineWasMatched)
724         Записывает в bLineWasMatched значение true
728     Если (!bLineWasMatched)
730       Записывает в OutputLine.ContentType значение FUDNLine::Content
731       Вызывает OutputLine.AdditionalContent.Add(ConvertSymbolsIntoAString(SymbolList))
734   Иначе
737     Записывает в OutputLine.ContentType значение FUDNLine::Whitespace
740 Иначе
742   Если ( GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
744     Вызывает UDNParserLog.Open()
747   Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("LineParseError", "Line {0}: Line '{1}' could not be parsed into symbols properly."), FText::AsNumber(LineNumber), FText::FromString(Line)))
750 Возвращает OutputLine
```

<a id="sym-1030503"></a>

## FUDNParser::AppendExcerpt

Source/Editor/Documentation/Private/UDNParser.cpp, строка 753 · function

```
void FUDNParser::AppendExcerpt(TSharedPtr<SVerticalBox> Box,TSharedRef<SWidget> Content)
```

AST · строки 753–772

```
755 Операция — Box->AddSlot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .HAlign(HAlign_Left) .WidthOverride(ContentWidth) .Padding(FMargin(0,0,0,8.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ Content ] ] ]
```

<a id="sym-1030504"></a>

## AddLineSeperator

Source/Editor/Documentation/Private/UDNParser.cpp, строка 774 · function

```
void AddLineSeperator(FExcerpt & Excerpt)
```

AST · строки 774–781

```
776 Если (!Excerpt.RichText.IsEmpty())
778   Обновляет Excerpt.RichText операцией += с LINE_TERMINATOR
779   Обновляет Excerpt.RichText операцией += с LINE_TERMINATOR
```

<a id="sym-1030505"></a>

## FUDNParser::AddContentToExcerpt

Source/Editor/Documentation/Private/UDNParser.cpp, строка 783 · function

```
void FUDNParser::AddContentToExcerpt(TSharedPtr<SVerticalBox> Box,const FString & ContentSource,FExcerpt & Excerpt)
```

AST · строки 783–797

```
785 Если ( !ContentSource.IsEmpty() )
787   Вызывает AppendExcerpt(Box, SNew(STextBlock) .Text(FText::FromString(ContentSource)) .TextStyle(FAppStyle::Get(), Style.ContentStyleName) .WrapTextAt(WrapAt) )
794   Вызывает AddLineSeperator(Excerpt)
795   Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s</>"), *Style.ContentStyleName.ToString(), *ContentSource)
```

<a id="sym-1030506"></a>

## FUDNParser::AddCaptionToExcerpt

Source/Editor/Documentation/Private/UDNParser.cpp, строка 799 · function

```
void FUDNParser::AddCaptionToExcerpt(TSharedPtr<SVerticalBox> Box,const FString & ContentSource,FExcerpt & Excerpt)
```

AST · строки 799–830

```
801 Если (!ContentSource.IsEmpty())
803   Вызывает AppendExcerpt(Box, SNew(SBox) .WidthOverride(ContentWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(IndentWidth) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ImageCaptionLabel", "Image: {0}"), FText::FromString(ContentSource))) .TextStyle(FAppStyle::Get(), Style.ItalicContentStyleName) .ColorAndOpacity(FStyleColors::Foreground) .WrapTextAt(WrapAt.Get() - IndentWidth) ] ] )
827   Вызывает AddLineSeperator(Excerpt)
828   Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s</>"), *Style.ContentStyleName.ToString(), *ContentSource)
```

<a id="sym-1030507"></a>

## FUDNParser::AddListItemToExcerpt

Source/Editor/Documentation/Private/UDNParser.cpp, строка 832 · function

```
void FUDNParser::AddListItemToExcerpt(TSharedPtr<SVerticalBox> Box,const FString & LeftContentSource,const FString & RightContentSource,FExcerpt & Excerpt)
```

AST · строки 832–873

```
834 Если (!LeftContentSource.IsEmpty() && !RightContentSource.IsEmpty())
836   Операция — Box->AddSlot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .HAlign(HAlign_Left) .WidthOverride(ContentWidth) .Padding(FMargin(0, 0, 0, 8.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(IndentWidth) .Padding(FMargin(16.f, 0, 0, 0)) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(LeftContentSource)) .TextStyle(FAppStyle::Get(), Style.ContentStyleName) ] ] + SHorizontalBox::Slot() .FillWidth(100.0f) [ SNew(STextBlock) .Text(FText::FromString(RightContentSource)) .TextStyle(FAppStyle::Get(), Style.ContentStyleName) .WrapTextAt(WrapAt.Get() - IndentWidth) ] ] ]
870   Вызывает AddLineSeperator(Excerpt)
871   Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s %s</>"), *Style.ContentStyleName.ToString(), *LeftContentSource, *RightContentSource)
```

<a id="sym-1030508"></a>

## FUDNParser::GenerateExcerptContent

Source/Editor/Documentation/Private/UDNParser.cpp, строка 875 · function

```
TSharedRef<SWidget> FUDNParser::GenerateExcerptContent(const FString & InLink,FExcerpt & Excerpt,const TArray<FString> & ContentLines,int32 StartingLineIndex)
```

AST · строки 875–1190

```
877 Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
879 Объявляет — const FString FullPath = FPaths::GetPath(InLink);
881 Объявляет — bool bCriticalError = false;
882 Объявляет — FString VariableName;
883 Объявляет — FString CurrentStringContent;
884 Объявляет — int32 CurrentNumbering = 1;
886 Объявляет — TSharedPtr<SVerticalBox> Box;
887 Объявляет — TArray<FString> ExcerptStack;
889 Цикл — for (int32 CurrentLineNumber = StartingLineIndex; CurrentLineNumber < ContentLines.Num(); ++CurrentLineNumber)
891   Объявляет — const FString& CurrentLine = ContentLines[ CurrentLineNumber ];
892   Объявляет — const FUDNLine& Line = ParseLineIntoUDNContent(CurrentLineNumber, CurrentLine);
894   Если (Line.ContentType == FUDNLine::ExcerptOpen)
896     Вызывает ExcerptStack.Push(Line.AdditionalContent[0])
897     Записывает в Box значение SNew( SVerticalBox )
899   Иначе
899     Если (Line.ContentType == FUDNLine::ExcerptClose)
901       Если (ExcerptStack.Num() == 0 || Line.AdditionalContent[0] != ExcerptStack.Top())
903         Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
904         Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("ExcerptCloseError", "Line {0}: Excerpt {1} improperly closed."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
905         Записывает в bCriticalError значение true
906         Выходит из ближайшего цикла или switch — break;
909       Объявляет — FString ExcerptName = ExcerptStack.Pop();
911       Если ( ExcerptStack.Num() == 0 )
913         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
914         Выходит из ближайшего цикла или switch — break;
917     Иначе
917       Если ( Line.ContentType == FUDNLine::VariableOpen )
919         Если ( !VariableName.IsEmpty() )
921           Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
922           Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableOpenError", "Line {0}: Excerpt {1} improperly attempting to define a variable within a variable."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
923           Записывает в bCriticalError значение true
924           Выходит из ближайшего цикла или switch — break;
927         Записывает в VariableName значение Line.AdditionalContent[0]
929         Если ( VariableName.IsEmpty() )
931           Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
932           Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableWithOutName", "Line {0}: Excerpt {1} improperly attempted to define a variable with no name."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
933           Записывает в bCriticalError значение true
934           Выходит из ближайшего цикла или switch — break;
937       Иначе
937         Если ( Line.ContentType == FUDNLine::VariableClose )
939           Если ( VariableName.IsEmpty() )
941             Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
942             Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableCloseError", "Line {0}: Excerpt {1} improperly attempting to close a variable tag it never opened."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
943             Записывает в bCriticalError значение true
944             Выходит из ближайшего цикла или switch — break;
947           Вызывает VariableName.Empty()
949         Иначе
949           Если ( Line.ContentType == FUDNLine::Variable )
951             Если ( Line.AdditionalContent.Num() != 2 )
953               Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
954               Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("Variable", "Line {0}: Excerpt {1} improperly attempted to define a variable with no name."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
955               Записывает в bCriticalError значение true
956               Выходит из ближайшего цикла или switch — break;
959             Записывает в VariableName значение Line.AdditionalContent[0]
961             Если ( VariableName.IsEmpty() )
963               Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
964               Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableWithOutName", "Line {0}: Excerpt {1} improperly attempted to define a variable with no name."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
965               Записывает в bCriticalError значение true
966               Выходит из ближайшего цикла или switch — break;
971   Объявляет — FString ConcatenatedPath;
972   Объявляет — TSharedPtr<FSlateDynamicImageBrush> DynamicBrush;
974   Если (Line.ContentType == FUDNLine::Content && !CurrentStringContent.IsEmpty())
976     Обновляет CurrentStringContent операцией += с LINE_TERMINATOR
980   Если ( VariableName.IsEmpty() )
982     Выбор ветви — switch (Line.ContentType)
984       Ветка FUDNLine::Whitespace
986         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
987         Вызывает CurrentStringContent.Empty()
988         Выходит из ближайшего цикла или switch — break;
989       Ветка FUDNLine::Content
990         Обновляет CurrentStringContent операцией += с Line.AdditionalContent[0]
991         Выходит из ближайшего цикла или switch — break;
992       Ветка FUDNLine::BoldContent
993         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
994         Вызывает CurrentStringContent.Empty()
996         Вызывает AppendExcerpt(Box, SNew(STextBlock) .Text(FText::FromString(Line.AdditionalContent[0])) .TextStyle(FAppStyle::Get(), Style.BoldContentStyleName) )
1002         Вызывает AddLineSeperator(Excerpt)
1003         Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s</>"), *Style.BoldContentStyleName.ToString(), *Line.AdditionalContent[0])
1004         Выходит из ближайшего цикла или switch — break;
1005       Ветка FUDNLine::NumberedContent
1006         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1007         Вызывает CurrentStringContent.Empty()
1008         Вызывает AddListItemToExcerpt(Box, FString::Printf(TEXT("%i."), CurrentNumbering), Line.AdditionalContent[0], Excerpt)
1009         Операция — ++CurrentNumbering
1010         Выходит из ближайшего цикла или switch — break;
1011       Ветка FUDNLine::BulletContent
1012         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1013         Вызывает CurrentStringContent.Empty()
1014         Вызывает AddListItemToExcerpt(Box, TEXT("•"), Line.AdditionalContent[0], Excerpt)
1015         Выходит из ближайшего цикла или switch — break;
1016       Ветка FUDNLine::HorizontalRule
1017         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1018         Вызывает CurrentStringContent.Empty()
1020         Операция — Box->AddSlot() .Padding(0.0f, 8.0f, 0.0f, 16.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Documentation.Separator")) .Padding(0.0f, 1.0f) [ SNew(SBox) .WidthOverride(ContentWidth) .HeightOverride(0) ] ]
1033         Вызывает AddLineSeperator(Excerpt)
1034         Выходит из ближайшего цикла или switch — break;
1035       Ветка FUDNLine::Header1
1036         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1037         Вызывает CurrentStringContent.Empty()
1039         Вызывает AppendExcerpt(Box, SNew(STextBlock) .Text(FText::FromString(Line.AdditionalContent[0])) .TextStyle(FAppStyle::Get(), Style.Header1StyleName) )
1045         Вызывает AddLineSeperator(Excerpt)
1046         Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s</>"), *Style.Header1StyleName.ToString(), *Line.AdditionalContent[0])
1047         Выходит из ближайшего цикла или switch — break;
1048       Ветка FUDNLine::Header2
1049         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1050         Вызывает CurrentStringContent.Empty()
1052         Вызывает AppendExcerpt(Box, SNew(STextBlock) .Text(FText::FromString(Line.AdditionalContent[0])) .TextStyle(FAppStyle::Get(), Style.Header2StyleName) )
1058         Вызывает AddLineSeperator(Excerpt)
1059         Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s</>"), *Style.Header2StyleName.ToString(), *Line.AdditionalContent[0])
1060         Выходит из ближайшего цикла или switch — break;
1061       Ветка FUDNLine::Header3
1062         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1063         Вызывает CurrentStringContent.Empty()
1065         Вызывает AppendExcerpt(Box, SNew(STextBlock) .Text(FText::FromString(Line.AdditionalContent[0])) .TextStyle(FAppStyle::Get(), Style.Header3StyleName) )
1071         Вызывает AddLineSeperator(Excerpt)
1072         Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"%s\">%s</>"), *Style.Header3StyleName.ToString(), *Line.AdditionalContent[0])
1073         Выходит из ближайшего цикла или switch — break;
1074       Ветка FUDNLine::Link
1075         Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1076         Вызывает CurrentStringContent.Empty()
1078         Вызывает AppendExcerpt(Box, SNew(SHyperlink) .Text(FText::FromString(Line.AdditionalContent[0])) .TextStyle(FAppStyle::Get(), Style.HyperlinkTextStyleName) .UnderlineStyle(FAppStyle::Get(), Style.HyperlinkButtonStyleName) .OnNavigate( this, &FUDNParser::HandleHyperlinkNavigate, Line.AdditionalContent[1]) )
1086         Вызывает AddLineSeperator(Excerpt)
1088         Если (Line.AdditionalContent[1].Contains(LinkPrefixes::DocLinkSpecifier))
1090           Объявляет — const FString Link = Line.AdditionalContent[1].RightChop(LinkPrefixes::DocLinkSpecifier.Len());
1091           Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<a id=\"udn\" href=\"%s\" style=\"%s\">%s</>"), *Link, *Style.HyperlinkStyleName.ToString(), *Line.AdditionalContent[0])
1093         Иначе
1093           Если (Line.AdditionalContent[1].Contains(LinkPrefixes::AssetLinkSpecifier))
1095             Объявляет — const FString Link = Line.AdditionalContent[1].RightChop(LinkPrefixes::AssetLinkSpecifier.Len());
1096             Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<a id=\"asset\" href=\"%s\" style=\"%s\">%s</>"), *Link, *Style.HyperlinkStyleName.ToString(), *Line.AdditionalContent[0])
1098           Иначе
1098             Если (Line.AdditionalContent[1].Contains(LinkPrefixes::CodeLinkSpecifier))
1100               Объявляет — const FString Link = Line.AdditionalContent[1].RightChop(LinkPrefixes::CodeLinkSpecifier.Len());
1101               Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<a id=\"code\" href=\"%s\" style=\"%s\">%s</>"), *Link, *Style.HyperlinkStyleName.ToString(), *Line.AdditionalContent[0])
1103             Иначе
1105               Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<a id=\"browser\" href=\"%s\" style=\"%s\">%s</>"), *InLink, *Style.HyperlinkStyleName.ToString(), *Line.AdditionalContent[0])
1107         Выходит из ближайшего цикла или switch — break;
1108       Ветка FUDNLine::Image
1109         Записывает в ConcatenatedPath значение FullPath / TEXT("Images") / Line.AdditionalContent[1]
1110         Записывает в DynamicBrush значение GetDynamicBrushFromImagePath(ConcatenatedPath)
1111         Если (DynamicBrush.IsValid())
1113           Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1114           Вызывает CurrentStringContent.Empty()
1116           Вызывает AppendExcerpt(Box, SNew( SImage ) .Image(DynamicBrush.Get()) .ToolTipText(FText::FromString(Line.AdditionalContent[0])) .DesiredSizeOverride(GetImageDesiredSize(DynamicBrush, ContentWidth.Get().Get())) )
1123           Вызывает DynamicBrushesUsed.AddUnique(DynamicBrush)
1125           Если (!Line.AdditionalContent[0].IsEmpty())
1127             Вызывает AddCaptionToExcerpt(Box, Line.AdditionalContent[0], Excerpt)
1131         Вызывает AddLineSeperator(Excerpt)
1132         Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<img src=\"%s\"></>"), *ConcatenatedPath)
1133         Выходит из ближайшего цикла или switch — break;
1134       Ветка FUDNLine::ImageLink
1135         Записывает в ConcatenatedPath значение FullPath / TEXT("Images") / Line.AdditionalContent[1]
1136         Записывает в DynamicBrush значение GetDynamicBrushFromImagePath(ConcatenatedPath)
1137         Если (DynamicBrush.IsValid())
1139           Вызывает AddContentToExcerpt(Box, CurrentStringContent, Excerpt)
1140           Вызывает CurrentStringContent.Empty()
1142           Вызывает AppendExcerpt(Box, SNew(SButton) .ContentPadding(0) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked( FOnClicked::CreateSP( this, &FUDNParser::OnImageLinkClicked, Line.AdditionalContent[2] ) ) [ SNew( SImage ) .Image(DynamicBrush.Get()) .ToolTipText(FText::FromString(Line.AdditionalContent[0])) ] )
1154           Вызывает DynamicBrushesUsed.AddUnique(DynamicBrush)
1157         Вызывает AddLineSeperator(Excerpt)
1158         Обновляет Excerpt.RichText операцией += с FString::Printf(TEXT("<img src=\"%s\" href=\"%s\"></>"), *ConcatenatedPath, *Line.AdditionalContent[2])
1159         Выходит из ближайшего цикла или switch — break;
1160       Ветка default
1160         Выходит из ближайшего цикла или switch — break;
1165 Если ( ExcerptStack.Num() > 0 )
1167   Если ( !bCriticalError )
1169     Вызывает UDNParserLog.NewPage( FText::FromString( InLink + TEXT(" [") + Excerpt.Name + TEXT("]") ) )
1172   Цикл — for (int32 i = 0; i < ExcerptStack.Num(); ++i)
1174     Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("ExcerptMismatchError", "Excerpt {0} was never closed."), FText::FromString(ExcerptStack.Top())))
1176   Записывает в bCriticalError значение true
1179 Если ( bCriticalError && GetDefault<UEditorPerProjectUserSettings>()->bDisplayDocumentationLink )
1181   Вызывает UDNParserLog.Open()
1184 Если ( bCriticalError )
1186   Возвращает SNew( STextBlock ).Text( LOCTEXT("ExcerptContentLoadingError", "Excerpt {0} could not be loaded.  :(") )
1189 Возвращает Box.ToSharedRef()
```

<a id="sym-1030509"></a>

## FUDNParser::ParseSymbols

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1192 · function

```
bool FUDNParser::ParseSymbols(const FString & Link,const TArray<FString> & ContentLines,const FString & FullPath,TArray<FExcerpt> & OutExcerpts,FUDNPageMetadata & OutMetadata)
```

AST · строки 1192–1374

```
1194 Объявляет — FMessageLog UDNParserLog(UDNParseErrorLog);
1196 Объявляет — bool bCriticalError = false;
1197 Объявляет — FString CurrentStringContent;
1198 Объявляет — TArray<FString> ExcerptStack;
1199 Объявляет — int32 ExcerptStartingLineNumber = 0;
1201 Объявляет — FString VariableName;
1202 Объявляет — FString VariableValue;
1203 Объявляет — TMap< FString, FString > Variables;
1204 Цикл — for (int32 CurrentLineNumber = 0; CurrentLineNumber < ContentLines.Num(); ++CurrentLineNumber)
1206   Объявляет — const FString& CurrentLine = ContentLines[ CurrentLineNumber ];
1208   Объявляет — const FUDNLine& Line = ParseLineIntoUDNContent(CurrentLineNumber, CurrentLine);
1210   Объявляет — bool bIsReadingContent = ExcerptStack.Num() > 0;
1212   Если (Line.ContentType == FUDNLine::ExcerptOpen)
1214     Если ( ExcerptStack.Num() == 0 )
1216       Записывает в ExcerptStartingLineNumber значение CurrentLineNumber
1219     Вызывает ExcerptStack.Push(Line.AdditionalContent[0])
1221   Иначе
1221     Если (Line.ContentType == FUDNLine::ExcerptClose)
1223       Если (ExcerptStack.Num() == 0 || Line.AdditionalContent[0] != ExcerptStack.Top())
1225         Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1226         Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("ExcerptCloseError", "Line {0}: Excerpt {1} improperly closed."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
1227         Записывает в bCriticalError значение true
1228         Выходит из ближайшего цикла или switch — break;
1231       Объявляет — FString ExcerptName = ExcerptStack.Pop();
1233       Если (ExcerptStack.Num() == 0)
1235         Если (!OutMetadata.BaseUrl.IsEmpty() && !Variables.Contains("BaseUrl"))
1237           Вызывает Variables.Add("BaseUrl", OutMetadata.BaseUrl)
1239         Если (Variables.Contains("ExcerptAlias") && !Variables.Find("ExcerptAlias")->IsEmpty())
1241           Вызывает OutMetadata.ExcerptAliases.Add(ExcerptName, *Variables.Find("ExcerptAlias"))
1243         Вызывает OutExcerpts.Add(FExcerpt(ExcerptName, NULL, Variables, ExcerptStartingLineNumber, Link))
1244         Вызывает OutMetadata.ExcerptNames.Add( ExcerptName )
1245         Вызывает Variables.Empty()
1246         Записывает в ExcerptStartingLineNumber значение 0
1249     Иначе
1249       Если ( Line.ContentType == FUDNLine::VariableOpen )
1251         Если ( !VariableName.IsEmpty() )
1253           Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1254           Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableOpenError", "Line {0}: Excerpt {1} improperly attempting to define a variable within a variable."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
1255           Записывает в bCriticalError значение true
1256           Выходит из ближайшего цикла или switch — break;
1259         Записывает в VariableName значение Line.AdditionalContent[0]
1261         Если ( VariableName.IsEmpty() )
1263           Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1264           Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableWithOutName", "Line {0}: Excerpt {1} improperly attempted to define a variable with no name."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
1265           Записывает в bCriticalError значение true
1266           Выходит из ближайшего цикла или switch — break;
1269       Иначе
1269         Если ( Line.ContentType == FUDNLine::VariableClose )
1271           Если ( VariableName.IsEmpty() )
1273             Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1274             Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableCloseError", "Line {0}: Excerpt {1} improperly attempting to close a variable tag it never opened."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
1275             Записывает в bCriticalError значение true
1276             Выходит из ближайшего цикла или switch — break;
1279           Вызывает Variables.Add( VariableName, VariableValue.TrimStartAndEnd())
1281           Вызывает VariableName.Empty()
1282           Вызывает VariableValue.Empty()
1284         Иначе
1284           Если ( Line.ContentType == FUDNLine::Variable )
1286             Если ( Line.AdditionalContent.Num() != 2 )
1288               Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1289               Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("Variable", "Line {0}: Excerpt {1} improperly attempted to define a variable with no name."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
1290               Записывает в bCriticalError значение true
1291               Выходит из ближайшего цикла или switch — break;
1294             Записывает в VariableName значение Line.AdditionalContent[0]
1295             Записывает в VariableValue значение Line.AdditionalContent[1]
1297             Если ( VariableName.IsEmpty() )
1299               Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1300               Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("VariableWithOutName", "Line {0}: Excerpt {1} improperly attempted to define a variable with no name."), FText::AsNumber(CurrentLineNumber), FText::FromString(Line.AdditionalContent[0])))
1301               Записывает в bCriticalError значение true
1302               Выходит из ближайшего цикла или switch — break;
1305             Вызывает Variables.Add( VariableName, VariableValue.TrimStartAndEnd())
1307             Вызывает VariableName.Empty()
1308             Вызывает VariableValue.Empty()
1311   Если (!bIsReadingContent)
1313     Выбор ветви — switch (Line.ContentType)
1315       Ветка FUDNLine::MetadataAvailability
1315         Записывает в OutMetadata.Availability значение Line.AdditionalContent[0]
1315         Выходит из ближайшего цикла или switch — break;
1316       Ветка FUDNLine::MetadataTitle
1316         Записывает в OutMetadata.Title значение FText::FromString(Line.AdditionalContent[0])
1316         Выходит из ближайшего цикла или switch — break;
1317       Ветка FUDNLine::MetadataCrumbs
1317         Записывает в OutMetadata.Crumbs значение FText::FromString(Line.AdditionalContent[0])
1317         Выходит из ближайшего цикла или switch — break;
1318       Ветка FUDNLine::MetadataDescription
1318         Записывает в OutMetadata.Description значение FText::FromString(Line.AdditionalContent[0])
1318         Выходит из ближайшего цикла или switch — break;
1319       Ветка FUDNLine::MetadataBaseUrl
1319         Записывает в OutMetadata.BaseUrl значение Line.AdditionalContent[0]
1319         Выходит из ближайшего цикла или switch — break;
1322   Иначе
1324     Выбор ветви — switch (Line.ContentType)
1326       Ветка FUDNLine::Content
1327       Ветка FUDNLine::NumberedContent
1328       Ветка FUDNLine::BulletContent
1329       Ветка FUDNLine::Header1
1330       Ветка FUDNLine::Header2
1331       Ветка FUDNLine::Image
1332       Ветка FUDNLine::Link
1333       Ветка FUDNLine::ImageLink
1335         Если ( !VariableName.IsEmpty() )
1337           Если (!VariableValue.IsEmpty())
1339             Обновляет VariableValue операцией += с '\n'
1341           Обновляет VariableValue операцией += с Line.AdditionalContent[0]
1344         Выходит из ближайшего цикла или switch — break;
1345       Ветка FUDNLine::Whitespace
1347         Если (!VariableName.IsEmpty())
1349           Если (!VariableValue.IsEmpty())
1351             Обновляет VariableValue операцией += с '\n'
1359 Если ( ExcerptStack.Num() > 0 )
1361   Если ( !bCriticalError )
1363     Вызывает UDNParserLog.NewPage( FText::FromString( Link ) )
1366   Цикл — for (int32 i = 0; i < ExcerptStack.Num(); ++i)
1368     Вызывает UDNParserLog.Error(FText::Format(LOCTEXT("ExcerptMismatchError", "Excerpt {0} was never closed."), FText::FromString(ExcerptStack.Top())))
1370   Записывает в bCriticalError значение true
1373 Возвращает !bCriticalError
```

<a id="sym-1030510"></a>

## FUDNParser::OnImageLinkClicked

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1376 · function

```
FReply FUDNParser::OnImageLinkClicked(FString AdditionalContent)
```

AST · строки 1376–1381

```
1378 Вызывает NavigateToLink( AdditionalContent )
1380 Возвращает FReply::Handled()
```

<a id="sym-1030511"></a>

## FUDNParser::HandleHyperlinkNavigate

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1383 · function

```
void FUDNParser::HandleHyperlinkNavigate(FString AdditionalContent)
```

Передаёт управление NavigateToLink с аргументами  AdditionalContent . Сам вызов записан как отдельная инструкция.

AST · строки 1383–1386

```
1385 Вызывает NavigateToLink( AdditionalContent )
```

<a id="sym-1030512"></a>

## FUDNParser::NavigateToLink

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1388 · function

```
void FUDNParser::NavigateToLink(FString AdditionalContent)
```

AST · строки 1388–1423

```
1390 Объявляет — static const FString DocLinkSpecifier( TEXT( "DOCLINK:" ) );
1391 Объявляет — static const FString HttpLinkSPecifier( TEXT( "http://" ) );
1392 Объявляет — static const FString HttpsLinkSPecifier( TEXT( "https://" ) );
1394 Объявляет — static const FString CodeLinkSpecifier(TEXT("CODELINK:"));
1395 Объявляет — static const FString AssetLinkSpecifier(TEXT("ASSETLINK:"));
1397 Если (AdditionalContent.StartsWith(DocLinkSpecifier))
1400   Объявляет — FString DocLink = AdditionalContent.RightChop(DocLinkSpecifier.Len());
1401   Вызывает IDocumentation::Get()->Open(DocLink, FDocumentationSourceInfo(TEXT("udn_parser")))
1403 Иначе
1403   Если ( AdditionalContent.StartsWith( HttpLinkSPecifier ) || AdditionalContent.StartsWith( HttpsLinkSPecifier ) )
1406     Вызывает FPlatformProcess::LaunchURL( *AdditionalContent, nullptr, nullptr)
1408   Иначе
1408     Если (AdditionalContent.StartsWith(CodeLinkSpecifier))
1410       Объявляет — FString InternalLink = AdditionalContent.RightChop(CodeLinkSpecifier.Len());
1411       Вызывает ParseCodeLink(InternalLink)
1413     Иначе
1413       Если (AdditionalContent.StartsWith(AssetLinkSpecifier))
1415         Объявляет — FString InternalLink = AdditionalContent.RightChop(AssetLinkSpecifier.Len());
1416         Вызывает ParseAssetLink(InternalLink)
1418       Иначе
1421         Вызывает Configuration->OnNavigate.ExecuteIfBound( AdditionalContent )
```

<a id="sym-1030513"></a>

## FUDNParser::ParseCodeLink

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1425 · function

```
bool FUDNParser::ParseCodeLink(FString & InternalLink)
```

AST · строки 1425–1479

```
1428 Объявляет — static const FString ProjectSpecifier(TEXT("[PROJECT]"));
1429 Объявляет — static const FString ProjectRoot(TEXT("[PROJECT]/Source/[PROJECT]/"));
1430 Объявляет — static const FString ProjectSuffix(TEXT(".uproject"));
1432 Объявляет — bool bLinkParsedOK = false;
1433 Объявляет — FString Path;
1434 Объявляет — int32 Line = 0;
1435 Объявляет — int32 Col = 0;
1437 Объявляет — TArray<FString> Tokens;
1438 Вызывает InternalLink.ParseIntoArray(Tokens, TEXT(","), 0)
1439 Объявляет — int32 TokenStringsCount = Tokens.Num();
1440 Если (TokenStringsCount > 0)
1442   Записывает в Path значение Tokens[0]
1444 Если (TokenStringsCount > 1)
1446   Вызывает TTypeFromString<int32>::FromString(Line, *Tokens[1])
1448 Если (TokenStringsCount > 2)
1450   Вызывает TTypeFromString<int32>::FromString(Col, *Tokens[2])
1453 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1454 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1457 Если (InternalLink.Contains(ProjectSpecifier) == true)
1459   Объявляет — FString ProjectName = TEXT("Marble");
1461   Объявляет — FString ProjectPath = FPaths::GetProjectFilePath();
1462   Если (ProjectPath.EndsWith(ProjectSuffix))
1464     Объявляет — int32 ProjectPathEndIndex;
1465     Если (ProjectPath.FindLastChar(TEXT('/'), ProjectPathEndIndex) == true)
1467       Записывает в ProjectName значение ProjectPath.RightChop(ProjectPathEndIndex + 1)
1468       Вызывает ProjectName.RemoveFromEnd(*ProjectSuffix)
1472   Объявляет — FString RebuiltPath = ProjectRoot + Path;
1473   Вызывает RebuiltPath.ReplaceInline(*ProjectSpecifier, *ProjectName)
1474   Записывает в Path значение RebuiltPath
1478 Возвращает SourceCodeAccessor.OpenFileAtLine(FPaths::RootDir() + Path, Line, Col)
```

<a id="sym-1030514"></a>

## FUDNParser::ParseAssetLink

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1481 · function

```
bool FUDNParser::ParseAssetLink(FString & InternalLink)
```

AST · строки 1481–1509

```
1483 Объявляет — TArray<FString> Token;
1484 Вызывает InternalLink.ParseIntoArray(Token, TEXT(","), 0)
1486 Если (Token.Num() >= 2)
1488   Объявляет — FString Action = Token[0];
1489   Объявляет — FString AssetName = Token[1];
1491   Объявляет — UObject* RequiredObject = FindFirstObject<UObject>(*AssetName, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous);
1492   Если (RequiredObject != nullptr)
1494     Если (Action == TEXT("EDIT"))
1496       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RequiredObject)
1498     Иначе
1500       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1501       Объявляет — TArray<UObject*> AssetToBrowse;
1502       Вызывает AssetToBrowse.Add(RequiredObject)
1503       Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(AssetToBrowse)
1508 Возвращает false
```

<a id="sym-1030515"></a>

## FUDNParser::GetImageDesiredSize

Source/Editor/Documentation/Private/UDNParser.cpp, строка 1511 · function

```
TOptional<FVector2D> FUDNParser::GetImageDesiredSize(TSharedPtr<FSlateDynamicImageBrush> DynamicBrush,float MaxWidth)
```

AST · строки 1511–1519

```
1513 Если (MaxWidth && DynamicBrush->GetImageSize().X > MaxWidth)
1515   Объявляет — float ratio = MaxWidth / DynamicBrush->GetImageSize().X;
1516   Возвращает FVector2D(MaxWidth, ratio * DynamicBrush->GetImageSize().Y)
1518 Возвращает FVector2D(DynamicBrush->GetImageSize())
```

<a id="sym-1030516"></a>

## FUDNPageMetadata::FUDNPageMetadata

Source/Editor/Documentation/Private/UDNParser.h, строка 24 · function

```
FUDNPageMetadata::FUDNPageMetadata()
```

AST · строки 24–32

```
25 Инициализирует — : Availability() , Title() , Crumbs() , Description() , ExcerptNames() , ExcerptAliases() , BaseUrl()
32 Пустое тело функции.
```

<a id="sym-1030517"></a>

## FUDNToken::FUDNToken

Source/Editor/Documentation/Private/UDNParser.h, строка 74 · function

```
FUDNToken::FUDNToken(EUDNToken::Type InTokenType,const FString & InContent=FString ())
```

AST · строки 74–76

```
75 Инициализирует — : TokenType(InTokenType) , Content(InContent)
76 Пустое тело функции.
```

<a id="sym-1030518"></a>

## FUDNLine::FUDNLine

Source/Editor/Documentation/Private/UDNParser.h, строка 119 · function

```
FUDNLine::FUDNLine()
```

AST · строки 119–120

```
120 Инициализирует — : ContentType(FUDNLine::Ignored)
120 Пустое тело функции.
```

<a id="sym-1030519"></a>

## FUDNLine::FUDNLine

Source/Editor/Documentation/Private/UDNParser.h, строка 122 · function

```
FUDNLine::FUDNLine(FUDNLine::Type InLineType,const FString & InStringContent=FString (),const FString & InPathContent=FString ())
```

AST · строки 122–123

```
123 Инициализирует — : ContentType(InLineType)
123 Пустое тело функции.
```

<a id="sym-1030520"></a>

## FUDNParser::Create

Source/Editor/Documentation/Private/UDNParser.h, строка 144 · prototype

```
TSharedRef<FUDNParser> FUDNParser::Create(const TSharedPtr<FParserConfiguration> & ParserConfig,const FDocumentationStyle & Style)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030486)

<a id="sym-1030521"></a>

## FUDNParser::~FUDNParser

Source/Editor/Documentation/Private/UDNParser.h, строка 147 · prototype

```
FUDNParser::~FUDNParser()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030490)

<a id="sym-1030522"></a>

## FUDNParser::Parse

Source/Editor/Documentation/Private/UDNParser.h, строка 154 · prototype

```
bool FUDNParser::Parse(const FString & Link,TArray<FExcerpt> & OutContentSections,FUDNPageMetadata & OutMetadata)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030492)

Комментарий исходника

```
Parses the UDN page specified by the Path, returning true if successful,
and giving back a list of widgets created by the parsing, split
based on the beginning and ending of excerpts
```

<a id="sym-1030523"></a>

## FUDNParser::GetExcerptContent

Source/Editor/Documentation/Private/UDNParser.h, строка 156 · prototype

```
bool FUDNParser::GetExcerptContent(const FString & Link,FExcerpt & Excerpt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030493)

<a id="sym-1030524"></a>

## FUDNParser::SetWrapAt

Source/Editor/Documentation/Private/UDNParser.h, строка 159 · prototype

```
void FUDNParser::SetWrapAt(TAttribute<float> InWrapAt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030494)

Комментарий исходника

```
Allows a TAttribute to be set to control excerpt wrapat values from outside the parser.
```

<a id="sym-1030525"></a>

## FUDNParser::OnImageLinkClicked

Source/Editor/Documentation/Private/UDNParser.h, строка 163 · prototype

```
FReply FUDNParser::OnImageLinkClicked(FString Payload)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030510)

Комментарий исходника

```
UI Callbacks for the widgets
```

<a id="sym-1030526"></a>

## FUDNParser::AddContentToExcerpt

Source/Editor/Documentation/Private/UDNParser.h, строка 166 · prototype

```
void FUDNParser::AddContentToExcerpt(TSharedPtr<SVerticalBox> Box,const FString & ContentSource,FExcerpt & Excerpt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030505)

Комментарий исходника

```
Adds the content text source to the scrollbox
```

<a id="sym-1030527"></a>

## FUDNParser::AddCaptionToExcerpt

Source/Editor/Documentation/Private/UDNParser.h, строка 169 · prototype

```
void FUDNParser::AddCaptionToExcerpt(TSharedPtr<SVerticalBox> Box,const FString & ContentSource,FExcerpt & Excerpt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030506)

Комментарий исходника

```
Adds the content text source to the scrollbox as a caption for an image
```

<a id="sym-1030528"></a>

## FUDNParser::AddListItemToExcerpt

Source/Editor/Documentation/Private/UDNParser.h, строка 172 · prototype

```
void FUDNParser::AddListItemToExcerpt(TSharedPtr<SVerticalBox> Box,const FString & LeftContentSource,const FString & RightContentSource,FExcerpt & Excerpt)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030507)

Комментарий исходника

```
Adds the content text sources to the scrollbox in two columns, emulating a list item with hanging indent
```

<a id="sym-1030529"></a>

## FUDNParser::GetDynamicBrushFromImagePath

Source/Editor/Documentation/Private/UDNParser.h, строка 175 · prototype

```
TSharedPtr<FSlateDynamicImageBrush> FUDNParser::GetDynamicBrushFromImagePath(FString Filename)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030496)

Комментарий исходника

```
Gets the dynamic brush for the given filename
```

<a id="sym-1030530"></a>

## FUDNParser::AppendExcerpt

Source/Editor/Documentation/Private/UDNParser.h, строка 178 · prototype

```
void FUDNParser::AppendExcerpt(TSharedPtr<SVerticalBox> Box,TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030503)

Комментарий исходника

```
Helper function which appends a content section to the scrollbox
```

<a id="sym-1030531"></a>

## FUDNParser::ConvertSymbolIntoAString

Source/Editor/Documentation/Private/UDNParser.h, строка 181 · prototype

```
FString FUDNParser::ConvertSymbolIntoAString(const FUDNToken & Token)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030497)

Комментарий исходника

```
Turns a series of symbols (or a single symbol) back to string format
```

<a id="sym-1030532"></a>

## FUDNParser::ConvertSymbolsIntoAString

Source/Editor/Documentation/Private/UDNParser.h, строка 182 · prototype

```
FString FUDNParser::ConvertSymbolsIntoAString(const TArray<FUDNToken> & TokenList,int32 StartingAfterIndex=0)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030498)

<a id="sym-1030533"></a>

## FUDNParser::ParseLineIntoSymbols

Source/Editor/Documentation/Private/UDNParser.h, строка 185 · prototype

```
bool FUDNParser::ParseLineIntoSymbols(int32 LineNumber,const FString & Line,TArray<FUDNToken> & SymbolList)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030499)

Комментарий исходника

```
Given a line, converts it into UDN tokens, returning true if successful
```

<a id="sym-1030534"></a>

## FUDNParser::ParseLineIntoUDNContent

Source/Editor/Documentation/Private/UDNParser.h, строка 188 · prototype

```
FUDNLine FUDNParser::ParseLineIntoUDNContent(int32 LineNumber,const FString & Line)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030502)

Комментарий исходника

```
Given a line, convert it into an FUDNLine which can be used by Slate
```

<a id="sym-1030535"></a>

## FUDNParser::LoadLink

Source/Editor/Documentation/Private/UDNParser.h, строка 190 · prototype

```
bool FUDNParser::LoadLink(const FString & Link,TArray<FString> & ContentLines)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030491)

<a id="sym-1030536"></a>

## FUDNParser::GenerateExcerptContent

Source/Editor/Documentation/Private/UDNParser.h, строка 192 · prototype

```
TSharedRef<SWidget> FUDNParser::GenerateExcerptContent(const FString & Link,FExcerpt & Excerpt,const TArray<FString> & ContentLines,int32 StartingLineIndex)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030508)

<a id="sym-1030537"></a>

## FUDNParser::ParseSymbols

Source/Editor/Documentation/Private/UDNParser.h, строка 194 · prototype

```
bool FUDNParser::ParseSymbols(const FString & Link,const TArray<FString> & ContentLines,const FString & FullPath,TArray<FExcerpt> & OutExcerpts,FUDNPageMetadata & OutMetadata)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030509)

<a id="sym-1030538"></a>

## FUDNParser::HandleHyperlinkNavigate

Source/Editor/Documentation/Private/UDNParser.h, строка 196 · prototype

```
void FUDNParser::HandleHyperlinkNavigate(FString AdditionalContent)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030511)

<a id="sym-1030539"></a>

## FUDNParser::NavigateToLink

Source/Editor/Documentation/Private/UDNParser.h, строка 198 · prototype

```
void FUDNParser::NavigateToLink(FString AdditionalContent)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030512)

<a id="sym-1030540"></a>

## FUDNParser::ParseCodeLink

Source/Editor/Documentation/Private/UDNParser.h, строка 211 · prototype

```
bool FUDNParser::ParseCodeLink(FString & InternalLink)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030513)

Комментарий исходника

```
Parses a code link embedded in the doc.
Allows us to specify files in code to link to in one of 2 ways. In both cases the last 2 parameters are line and column.
[Project based link](CODELINK:Private/[PROJECT]File.cpp, 29, 5)
This will attempt to parse the active solution name and replace instances of [PROJECT] within this so
(CODELINK:Private/[PROJECT]Ball.cpp, 29, 5) will in a project called marble will equate to
<UE4ROOT>Marble/Source/Marble/Private/MarbleBall.cpp
[Explicit link](CODELINK:Templates/TP_Rolling/Source/TP_Rolling/Private/TP_Rolling.cpp will equate to
<UE4ROOT>Templates/TP_Rolling/Source/TP_Rolling/Private/TP_Rolling.cpp
```

<a id="sym-1030541"></a>

## FUDNParser::ParseAssetLink

Source/Editor/Documentation/Private/UDNParser.h, строка 221 · prototype

```
bool FUDNParser::ParseAssetLink(FString & InternalLink)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030514)

Комментарий исходника

```
Parses an asset link embedded in the doc.
Allows us to specify assets to either highlight or edit in the editor
(ASSETLINK:SELECT,MyCharacter)
This will highlight the MyCharacter asset in the content browser
(ASSETLINK:EDIT,MyCharacter)
This will edit the given asset in the appropriate editor window type.
```

<a id="sym-1030542"></a>

## FUDNParser::FUDNParser

Source/Editor/Documentation/Private/UDNParser.h, строка 223 · prototype

```
FUDNParser::FUDNParser(const TSharedRef<FParserConfiguration> & InConfiguration,const FDocumentationStyle & InStyle)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030488)

<a id="sym-1030543"></a>

## FUDNParser::Initialize

Source/Editor/Documentation/Private/UDNParser.h, строка 224 · prototype

```
void FUDNParser::Initialize()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030489)

<a id="sym-1030544"></a>

## FUDNParser::GetImageDesiredSize

Source/Editor/Documentation/Private/UDNParser.h, строка 226 · prototype

```
TOptional<FVector2D> FUDNParser::GetImageDesiredSize(TSharedPtr<FSlateDynamicImageBrush> DynamicBrush,float MaxWidth)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030515)

<a id="sym-1030545"></a>

## FUDNParser::FTokenPair::FTokenPair

Source/Editor/Documentation/Private/UDNParser.h, строка 240 · function

```
FUDNParser::FTokenPair::FTokenPair(FString InParseText,EUDNToken::Type InTokenType)
```

AST · строки 240–242

```
241 Инициализирует — : ParseText(InParseText) , TokenType(InTokenType)
242 Пустое тело функции.
```

<a id="sym-1030546"></a>

## FUDNParser::FTokenConfiguration::FTokenConfiguration

Source/Editor/Documentation/Private/UDNParser.h, строка 252 · function

```
FUDNParser::FTokenConfiguration::FTokenConfiguration(const TArray<EUDNToken::Type> & InTokenTypes,FUDNLine::Type InOutputLineType,bool bInAcceptTrailingContent=false)
```

AST · строки 252–255

```
253 Инициализирует — : TokensAccepted(InTokenTypes) , OutputLineType(InOutputLineType) , bAcceptTrailingSymbolDumpAsContent(bInAcceptTrailingContent)
255 Пустое тело функции.
```

<a id="sym-1030547"></a>

## FUDNParser::FTokenConfiguration::CalculatedExpectedContentStrings

Source/Editor/Documentation/Private/UDNParser.h, строка 258 · prototype

```
int32 FUDNParser::FTokenConfiguration::CalculatedExpectedContentStrings()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030495)

Комментарий исходника

```
Tallies the total number of content tokens in this config
```

<a id="sym-1030548"></a>

## FDocumentationBaseUrl::GENERATED_USTRUCT_BODY

Source/Editor/Documentation/Public/DocumentationSettings.h, строка 14 · prototype

```
FDocumentationBaseUrl::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1030549"></a>

## FDocumentationBaseUrl::FDocumentationBaseUrl

Source/Editor/Documentation/Public/DocumentationSettings.h, строка 23 · function

```
FDocumentationBaseUrl::FDocumentationBaseUrl()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1030550"></a>

## FDocumentationBaseUrl::FDocumentationBaseUrl

Source/Editor/Documentation/Public/DocumentationSettings.h, строка 25 · function

```
FDocumentationBaseUrl::FDocumentationBaseUrl(FString const & InId,FString const & InUrl)
```

AST · строки 25–27

```
26 Инициализирует — : Id(InId), Url(InUrl)
27 Пустое тело функции.
```

<a id="sym-1030551"></a>

## FDocumentationBaseUrl::IsEmpty

Source/Editor/Documentation/Public/DocumentationSettings.h, строка 30 · function

```
bool FDocumentationBaseUrl::IsEmpty() const
```

AST · строки 30–33

```
32 Возвращает Id.IsEmpty() || Url.IsEmpty()
```

<a id="sym-1030552"></a>

## FDocumentationUrl::FDocumentationUrl

Source/Editor/Documentation/Public/DocumentationUrl.h, строка 14 · prototype

```
FDocumentationUrl::FDocumentationUrl()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1030553"></a>

## FDocumentationUrl::FDocumentationUrl

Source/Editor/Documentation/Public/DocumentationUrl.h, строка 15 · function

```
FDocumentationUrl::FDocumentationUrl(const FString & Link)
```

AST · строки 15–15

```
15 Инициализирует — : Link(Link)
15 Пустое тело функции.
```

<a id="sym-1030554"></a>

## FDocumentationUrl::FDocumentationUrl

Source/Editor/Documentation/Public/DocumentationUrl.h, строка 16 · function

```
FDocumentationUrl::FDocumentationUrl(const FString & Link,const FString & BaseUrlId)
```

AST · строки 16–16

```
16 Инициализирует — : Link(Link), BaseUrlId(BaseUrlId)
16 Пустое тело функции.
```

<a id="sym-1030555"></a>

## FDocumentationUrl::IsValid

Source/Editor/Documentation/Public/DocumentationUrl.h, строка 25 · function

```
bool FDocumentationUrl::IsValid() const
```

AST · строки 25–25

```
25 Возвращает !Link.IsEmpty() || !BaseUrlId.IsEmpty()
```

<a id="sym-1030556"></a>

## FDocumentationUrl::ToString

Source/Editor/Documentation/Public/DocumentationUrl.h, строка 27 · function

```
FString FDocumentationUrl::ToString() const
```

AST · строки 27–27

```
27 Возвращает !BaseUrlId.IsEmpty() ? (BaseUrlId + ":" + Link) : Link
```

<a id="sym-1030557"></a>

## FDocumentationStyle::FDocumentationStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 20 · function

```
FDocumentationStyle::FDocumentationStyle()
```

AST · строки 20–33

```
21 Инициализирует — : ContentStyleName(TEXT("Documentation.Content")) , BoldContentStyleName(TEXT("Documentation.BoldContent")) , ItalicContentStyleName(TEXT("Documentation.ItalicContent")) , NumberedContentStyleName(TEXT("Documentation.NumberedContent")) , Header1StyleName(TEXT("Documentation.Header1")) , Header2StyleName(TEXT("Documentation.Header2")) , Header3StyleName(TEXT("Documentation.Header3")) , HyperlinkStyleName(TEXT("Documentation.Hyperlink")) , HyperlinkButtonStyleName(TEXT("Documentation.Hyperlink.Button")) , HyperlinkTextStyleName(TEXT("Documentation.Hyperlink.Text")) , SeparatorStyleName(TEXT("Documentation.Separator"))
32 Пустое тело функции.
```

<a id="sym-1030558"></a>

## FDocumentationStyle::ContentStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 36 · function

```
FDocumentationStyle & FDocumentationStyle::ContentStyle(const FName & InName)
```

Границы Ctags · строки 36–40

```
38 Записывает в ContentStyleName значение InName
39 Возвращает *this
```

<a id="sym-1030559"></a>

## FDocumentationStyle::BoldContentStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 43 · function

```
FDocumentationStyle & FDocumentationStyle::BoldContentStyle(const FName & InName)
```

Границы Ctags · строки 43–47

```
45 Записывает в BoldContentStyleName значение InName
46 Возвращает *this
```

<a id="sym-1030560"></a>

## FDocumentationStyle::ItalicContentStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 50 · function

```
FDocumentationStyle & FDocumentationStyle::ItalicContentStyle(const FName & InName)
```

Границы Ctags · строки 50–54

```
52 Записывает в ItalicContentStyleName значение InName
53 Возвращает *this
```

<a id="sym-1030561"></a>

## FDocumentationStyle::NumberedContentStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 57 · function

```
FDocumentationStyle & FDocumentationStyle::NumberedContentStyle(const FName & InName)
```

Границы Ctags · строки 57–61

```
59 Записывает в NumberedContentStyleName значение InName
60 Возвращает *this
```

<a id="sym-1030562"></a>

## FDocumentationStyle::Header1Style

Source/Editor/Documentation/Public/IDocumentation.h, строка 64 · function

```
FDocumentationStyle & FDocumentationStyle::Header1Style(const FName & InName)
```

Границы Ctags · строки 64–68

```
66 Записывает в Header1StyleName значение InName
67 Возвращает *this
```

<a id="sym-1030563"></a>

## FDocumentationStyle::Header2Style

Source/Editor/Documentation/Public/IDocumentation.h, строка 71 · function

```
FDocumentationStyle & FDocumentationStyle::Header2Style(const FName & InName)
```

Границы Ctags · строки 71–75

```
73 Записывает в Header2StyleName значение InName
74 Возвращает *this
```

<a id="sym-1030564"></a>

## FDocumentationStyle::Header3Style

Source/Editor/Documentation/Public/IDocumentation.h, строка 78 · function

```
FDocumentationStyle & FDocumentationStyle::Header3Style(const FName & InName)
```

Границы Ctags · строки 78–82

```
80 Записывает в Header3StyleName значение InName
81 Возвращает *this
```

<a id="sym-1030565"></a>

## FDocumentationStyle::HyperlinkStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 85 · function

```
FDocumentationStyle & FDocumentationStyle::HyperlinkStyle(const FName & InName)
```

Границы Ctags · строки 85–89

```
87 Записывает в HyperlinkStyleName значение InName
88 Возвращает *this
```

<a id="sym-1030566"></a>

## FDocumentationStyle::HyperlinkButtonStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 92 · function

```
FDocumentationStyle & FDocumentationStyle::HyperlinkButtonStyle(const FName & InName)
```

Границы Ctags · строки 92–96

```
94 Записывает в HyperlinkButtonStyleName значение InName
95 Возвращает *this
```

<a id="sym-1030567"></a>

## FDocumentationStyle::HyperlinkTextStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 99 · function

```
FDocumentationStyle & FDocumentationStyle::HyperlinkTextStyle(const FName & InName)
```

Границы Ctags · строки 99–103

```
101 Записывает в HyperlinkTextStyleName значение InName
102 Возвращает *this
```

<a id="sym-1030568"></a>

## FDocumentationStyle::SeparatorStyle

Source/Editor/Documentation/Public/IDocumentation.h, строка 106 · function

```
FDocumentationStyle & FDocumentationStyle::SeparatorStyle(const FName & InName)
```

Границы Ctags · строки 106–110

```
108 Записывает в SeparatorStyleName значение InName
109 Возвращает *this
```

<a id="sym-1030569"></a>

## FParserConfiguration::Create

Source/Editor/Documentation/Public/IDocumentation.h, строка 149 · function

```
TSharedRef<FParserConfiguration> FParserConfiguration::Create()
```

AST · строки 149–152

```
151 Возвращает MakeShareable( new FParserConfiguration() )
```

<a id="sym-1030570"></a>

## FParserConfiguration::~FParserConfiguration

Source/Editor/Documentation/Public/IDocumentation.h, строка 155 · prototype

```
FParserConfiguration::~FParserConfiguration()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1030571"></a>

## FParserConfiguration::FParserConfiguration

Source/Editor/Documentation/Public/IDocumentation.h, строка 160 · function

```
FParserConfiguration::FParserConfiguration()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1030572"></a>

## FDocumentationSourceInfo::FDocumentationSourceInfo

Source/Editor/Documentation/Public/IDocumentation.h, строка 171 · function

```
FDocumentationSourceInfo::FDocumentationSourceInfo()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1030573"></a>

## FDocumentationSourceInfo::FDocumentationSourceInfo

Source/Editor/Documentation/Public/IDocumentation.h, строка 172 · function

```
FDocumentationSourceInfo::FDocumentationSourceInfo(FString const & InCampaign)
```

AST · строки 172–174

```
173 Инициализирует — : Source(TEXT("editor")), Medium(TEXT("docs")), Campaign(InCampaign)
174 Пустое тело функции.
```

<a id="sym-1030574"></a>

## FDocumentationSourceInfo::FDocumentationSourceInfo

Source/Editor/Documentation/Public/IDocumentation.h, строка 175 · function

```
FDocumentationSourceInfo::FDocumentationSourceInfo(FString const & InSource,FString const & InMedium,FString const & InCampaign)
```

AST · строки 175–177

```
176 Инициализирует — : Source(InSource), Medium(InMedium), Campaign(InCampaign)
177 Пустое тело функции.
```

<a id="sym-1030575"></a>

## FDocumentationSourceInfo::IsEmpty

Source/Editor/Documentation/Public/IDocumentation.h, строка 180 · function

```
bool FDocumentationSourceInfo::IsEmpty() const
```

AST · строки 180–183

```
182 Возвращает Campaign.IsEmpty() && Source.IsEmpty() && Medium.IsEmpty()
```

<a id="sym-1030576"></a>

## IDocumentation::Get

Source/Editor/Documentation/Public/IDocumentation.h, строка 191 · function

```
TSharedRef<IDocumentation> IDocumentation::Get()
```

AST · строки 191–195

```
193 Объявляет — IDocumentationModule& Module = FModuleManager::LoadModuleChecked< IDocumentationModule >( "Documentation" );
194 Возвращает Module.GetDocumentation()
```

<a id="sym-1030577"></a>

## IDocumentation::IsAvailable

Source/Editor/Documentation/Public/IDocumentation.h, строка 197 · function

```
bool IDocumentation::IsAvailable()
```

AST · строки 197–200

```
199 Возвращает FModuleManager::Get().IsModuleLoaded( "Documentation" )
```

<a id="sym-1030578"></a>

## IDocumentation::OpenHome

Source/Editor/Documentation/Public/IDocumentation.h, строка 204 · prototype

```
bool IDocumentation::OpenHome(FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030579"></a>

## IDocumentation::OpenHome

Source/Editor/Documentation/Public/IDocumentation.h, строка 206 · prototype

```
bool IDocumentation::OpenHome(const FCultureRef & Culture,FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030580"></a>

## IDocumentation::OpenAPIHome

Source/Editor/Documentation/Public/IDocumentation.h, строка 208 · prototype

```
bool IDocumentation::OpenAPIHome(FDocumentationSourceInfo Source=FDocumentationSourceInfo ()) const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030581"></a>

## IDocumentation::Open

Source/Editor/Documentation/Public/IDocumentation.h, строка 210 · prototype

```
bool IDocumentation::Open(const FString & Link,FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030582"></a>

## IDocumentation::Open

Source/Editor/Documentation/Public/IDocumentation.h, строка 212 · prototype

```
bool IDocumentation::Open(const FString & Link,const FCultureRef & Culture,FDocumentationSourceInfo Source=FDocumentationSourceInfo (),const FString & BaseUrlId=FString ()) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030583"></a>

## IDocumentation::CreateAnchor

Source/Editor/Documentation/Public/IDocumentation.h, строка 214 · prototype

```
TSharedRef<class SWidget> IDocumentation::CreateAnchor(const TAttribute<FString> & Link,const FString & PreviewLink=FString (),const FString & PreviewExcerptName=FString (),const TAttribute<FString> & BaseUrlId=FString ()) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030584"></a>

## IDocumentation::GetPage

Source/Editor/Documentation/Public/IDocumentation.h, строка 216 · prototype

```
TSharedRef<class IDocumentationPage> IDocumentation::GetPage(const FString & Link,const TSharedPtr<FParserConfiguration> & Config,const FDocumentationStyle & Style=FDocumentationStyle ())
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030585"></a>

## IDocumentation::PageExists

Source/Editor/Documentation/Public/IDocumentation.h, строка 218 · prototype

```
bool IDocumentation::PageExists(const FString & Link) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030586"></a>

## IDocumentation::PageExists

Source/Editor/Documentation/Public/IDocumentation.h, строка 220 · prototype

```
bool IDocumentation::PageExists(const FString & Link,const FCultureRef & Culture) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030587"></a>

## IDocumentation::GetSourcePaths

Source/Editor/Documentation/Public/IDocumentation.h, строка 222 · prototype

```
const TArray<FString> & IDocumentation::GetSourcePaths() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030588"></a>

## IDocumentation::CreateToolTip

Source/Editor/Documentation/Public/IDocumentation.h, строка 224 · prototype

```
TSharedRef<class SToolTip> IDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedPtr<SWidget> & OverrideContent,const FString & Link,const FString & ExcerptName) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030589"></a>

## IDocumentation::CreateToolTip

Source/Editor/Documentation/Public/IDocumentation.h, строка 226 · prototype

```
TSharedRef<class SToolTip> IDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedPtr<SWidget> & OverrideContent,const FString & Link,const FString & ExcerptName,const TAttribute<FText> & Shortcut) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030590"></a>

## IDocumentation::CreateToolTip

Source/Editor/Documentation/Public/IDocumentation.h, строка 228 · prototype

```
TSharedRef<class SToolTip> IDocumentation::CreateToolTip(const TAttribute<FText> & Text,const TSharedRef<SWidget> & OverrideContent,const TSharedPtr<class SVerticalBox> & DocVerticalBox,const FString & Link,const FString & ExcerptName) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030591"></a>

## IDocumentation::RegisterBaseUrl

Source/Editor/Documentation/Public/IDocumentation.h, строка 230 · prototype

```
bool IDocumentation::RegisterBaseUrl(const FString & Id,const FString & Url)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030592"></a>

## IDocumentation::GetBaseUrl

Source/Editor/Documentation/Public/IDocumentation.h, строка 232 · prototype

```
FString IDocumentation::GetBaseUrl(const FString & Id) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030593"></a>

## IDocumentation::RegisterRedirect

Source/Editor/Documentation/Public/IDocumentation.h, строка 240 · prototype

```
bool IDocumentation::RegisterRedirect(const FName & Owner,const FDocumentationRedirect & Redirect)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030594"></a>

## IDocumentation::UnregisterRedirects

Source/Editor/Documentation/Public/IDocumentation.h, строка 246 · prototype

```
void IDocumentation::UnregisterRedirects(const FName & Owner)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030595"></a>

## IDocumentationModule::Get

Source/Editor/Documentation/Public/IDocumentationModule.h, строка 23 · function

```
IDocumentationModule & IDocumentationModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IDocumentationModule >( "Documentation" )
```

<a id="sym-1030596"></a>

## IDocumentationModule::IsAvailable

Source/Editor/Documentation/Public/IDocumentationModule.h, строка 33 · function

```
bool IDocumentationModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded( "Documentation" )
```

<a id="sym-1030597"></a>

## IDocumentationModule::GetDocumentation

Source/Editor/Documentation/Public/IDocumentationModule.h, строка 40 · prototype

```
class:TSharedRef IDocumentationModule::GetDocumentation() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030598"></a>

## FExcerpt::FExcerpt

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 12 · function

```
FExcerpt::FExcerpt()
```

AST · строки 12–14

```
13 Инициализирует — : LineNumber( INDEX_NONE )
14 Пустое тело функции.
```

<a id="sym-1030599"></a>

## FExcerpt::FExcerpt

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 17 · function

```
FExcerpt::FExcerpt(const FString & InName,const TSharedPtr<SWidget> & InContent,const TMap<FString,FString> & InVariables,int32 InLineNumber)
```

AST · строки 17–22

```
18 Инициализирует — : Name( InName ) , Content( InContent ) , Variables( InVariables ) , LineNumber( InLineNumber )
22 Пустое тело функции.
```

<a id="sym-1030600"></a>

## FExcerpt::FExcerpt

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 24 · function

```
FExcerpt::FExcerpt(const FString & InName,const TSharedPtr<SWidget> & InContent,const TMap<FString,FString> & InVariables,int32 InLineNumber,const FString & InSourcePath)
```

AST · строки 24–30

```
25 Инициализирует — : Name(InName) , Content(InContent) , Variables(InVariables) , LineNumber(InLineNumber) , SourcePath(InSourcePath)
30 Пустое тело функции.
```

<a id="sym-1030601"></a>

## IDocumentationPage::HasExcerpt

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 52 · prototype

```
bool IDocumentationPage::HasExcerpt(const FString & ExcerptName)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030602"></a>

## IDocumentationPage::GetNumExcerpts

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 54 · prototype

```
int32 IDocumentationPage::GetNumExcerpts() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030603"></a>

## IDocumentationPage::GetExcerpt

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 56 · prototype

```
bool IDocumentationPage::GetExcerpt(const FString & ExcerptName,FExcerpt & Excerpt)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030604"></a>

## IDocumentationPage::GetExcerpts

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 58 · prototype

```
void IDocumentationPage::GetExcerpts(TArray<FExcerpt> & Excerpts)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030605"></a>

## IDocumentationPage::GetExcerptContent

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 60 · prototype

```
bool IDocumentationPage::GetExcerptContent(FExcerpt & Excerpt)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030606"></a>

## IDocumentationPage::GetTitle

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 63 · prototype

```
FText IDocumentationPage::GetTitle()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030607"></a>

## IDocumentationPage::Reload

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 66 · prototype

```
void IDocumentationPage::Reload()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030608"></a>

## IDocumentationPage::SetTextWrapAt

Source/Editor/Documentation/Public/IDocumentationPage.h, строка 69 · prototype

```
void IDocumentationPage::SetTextWrapAt(TAttribute<float> WrapAt)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1030609"></a>

## SDocumentationToolTip::SLATE_BEGIN_ARGS

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 33 · function

```
SDocumentationToolTip::SLATE_BEGIN_ARGS(SDocumentationToolTip)
```

AST · строки 33–47

```
34 Инициализирует — : _Text() , _Shortcut() , _Style( TEXT("Documentation.SDocumentationTooltip") ) , _SubduedStyle( TEXT("Documentation.SDocumentationTooltipSubdued") ) , _HyperlinkTextStyle( TEXT("Documentation.SDocumentationTooltipHyperlinkText") ) , _HyperlinkButtonStyle( TEXT("Documentation.SDocumentationTooltipHyperlinkButton") ) , _ColorAndOpacity( FLinearColor::Black ) , _AddDocumentation( true ) , _DocumentationMargin(0) , _OverrideExtendedToolTipContent(nullptr) , _OverridePromptContent(nullptr) , _AlwaysExpandTooltip(false) , _Content()
47 Пустое тело функции.
```

<a id="sym-1030610"></a>

## SDocumentationToolTip::SLATE_ATTRIBUTE

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 50 · prototype

```
SDocumentationToolTip::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this tool tip
```

<a id="sym-1030611"></a>

## SDocumentationToolTip::Tick

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 102 · prototype

```
UE_API void SDocumentationToolTip::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030476)

<a id="sym-1030612"></a>

## SDocumentationToolTip::IsInteractive

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 104 · prototype

```
UE_API bool SDocumentationToolTip::IsInteractive() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030477)

<a id="sym-1030613"></a>

## SDocumentationToolTip::GetTextTooltip

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 106 · function

```
const FText & SDocumentationToolTip::GetTextTooltip() const
```

Возвращает результат TextContent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–109

```
108 Возвращает TextContent.Get()
```

<a id="sym-1030614"></a>

## SDocumentationToolTip::AddDocumentation

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 117 · prototype

```
UE_API void SDocumentationToolTip::AddDocumentation(TSharedPtr<SVerticalBox> VerticalBox)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030470)

Комментарий исходника

```
Adds slots to the provided Vertical Box containing the documentation information.
If you specify not to add it (AddDocumentation = false) you may call this externally to do custom tooltip layout

@param	VerticalBox	The vertical box to add it to
```

<a id="sym-1030615"></a>

## SDocumentationToolTip::ComputeDesiredSize

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 119 · prototype

```
UE_API FVector2D SDocumentationToolTip::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030478)

<a id="sym-1030616"></a>

## SDocumentationToolTip::GetOverriddenFullToolTipVisibility

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 123 · prototype

```
UE_API EVisibility SDocumentationToolTip::GetOverriddenFullToolTipVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030479)

<a id="sym-1030617"></a>

## SDocumentationToolTip::ConstructSimpleTipContent

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 125 · prototype

```
UE_API void SDocumentationToolTip::ConstructSimpleTipContent()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030469)

<a id="sym-1030618"></a>

## SDocumentationToolTip::ConstructFullTipContent

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 127 · prototype

```
UE_API void SDocumentationToolTip::ConstructFullTipContent()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030472)

<a id="sym-1030619"></a>

## SDocumentationToolTip::ReloadDocumentation

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 129 · prototype

```
UE_API FReply SDocumentationToolTip::ReloadDocumentation()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030475)

<a id="sym-1030620"></a>

## SDocumentationToolTip::CreateExcerpt

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 131 · prototype

```
UE_API void SDocumentationToolTip::CreateExcerpt(FString FileSource,FString ExcerptName)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030471)

<a id="sym-1030621"></a>

## SDocumentationToolTip::GetPromptVisibility

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 133 · prototype

```
UE_API EVisibility SDocumentationToolTip::GetPromptVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030480)

<a id="sym-1030622"></a>

## SDocumentationToolTip::GetFullTipVisibility

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 134 · prototype

```
UE_API EVisibility SDocumentationToolTip::GetFullTipVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030481)

<a id="sym-1030623"></a>

## SDocumentationToolTip::GetPromptHeight

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 135 · prototype

```
UE_API FOptionalSize SDocumentationToolTip::GetPromptHeight() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030485)

<a id="sym-1030624"></a>

## SDocumentationToolTip::GetControlVisibility

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 136 · prototype

```
UE_API EVisibility SDocumentationToolTip::GetControlVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030482)

<a id="sym-1030625"></a>

## SDocumentationToolTip::GetShortcutVisibility

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 137 · prototype

```
UE_API EVisibility SDocumentationToolTip::GetShortcutVisibility() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030483)

<a id="sym-1030626"></a>

## SDocumentationToolTip::ShouldAlwaysExpand

Source/Editor/Documentation/Public/SDocumentationToolTip.h, строка 139 · prototype

```
UE_API bool SDocumentationToolTip::ShouldAlwaysExpand() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030484)

<a id="sym-1030627"></a>

## FTutorialMetaData::SLATE_METADATA_TYPE

Source/Editor/Documentation/Public/TutorialMetaData.h, строка 12 · function

```
FTutorialMetaData::SLATE_METADATA_TYPE(FTutorialMetaData,FTagMetaData)
```

Границы Ctags · строки 12–19

```
18 Пустое тело функции.
```

<a id="sym-1030628"></a>

## FTutorialMetaData::FTutorialMetaData

Source/Editor/Documentation/Public/TutorialMetaData.h, строка 21 · function

```
FTutorialMetaData::FTutorialMetaData(FName InTag)
```

AST · строки 21–24

```
22 Инициализирует — : FTagMetaData(InTag)
23 Пустое тело функции.
```

<a id="sym-1030629"></a>

## FGraphNodeMetaData::SLATE_METADATA_TYPE

Source/Editor/Documentation/Public/TutorialMetaData.h, строка 35 · function

```
FGraphNodeMetaData::SLATE_METADATA_TYPE(FGraphNodeMetaData,FTutorialMetaData)
```

Границы Ctags · строки 35–41

```
40 Пустое тело функции.
```

<a id="sym-1030630"></a>

## FEditorConfig::FEditorConfig

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 23 · function

```
FEditorConfig::FEditorConfig()
```

AST · строки 23–26

```
25 Записывает в JsonConfig значение MakeShared<UE::FJsonConfig>()
```

<a id="sym-1030631"></a>

## FEditorConfig::SetParent

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 28 · function

```
void FEditorConfig::SetParent(TSharedPtr<FEditorConfig> InConfig)
```

AST · строки 28–40

```
30 Записывает в ParentConfig значение InConfig
32 Если (ParentConfig.IsValid())
34   Вызывает JsonConfig->SetParent(ParentConfig->JsonConfig)
36 Иначе
38   Вызывает JsonConfig->SetParent(TSharedPtr<UE::FJsonConfig>())
```

<a id="sym-1030632"></a>

## FEditorConfig::LoadFromFile

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 42 · function

```
bool FEditorConfig::LoadFromFile(FStringView FilePath)
```

AST · строки 42–56

```
44 Записывает в JsonConfig значение MakeShared<UE::FJsonConfig>()
45 Если (!JsonConfig->LoadFromFile(FilePath))
47   Возвращает false
50 Если (ParentConfig.IsValid())
52   Вызывает JsonConfig->SetParent(ParentConfig->JsonConfig)
55 Возвращает true
```

<a id="sym-1030633"></a>

## FEditorConfig::LoadFromString

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 58 · function

```
bool FEditorConfig::LoadFromString(FStringView Content)
```

AST · строки 58–72

```
60 Записывает в JsonConfig значение MakeShared<UE::FJsonConfig>()
61 Если (!JsonConfig->LoadFromString(Content))
63   Возвращает false
66 Если (ParentConfig.IsValid())
68   Вызывает JsonConfig->SetParent(ParentConfig->JsonConfig)
71 Возвращает true
```

<a id="sym-1030634"></a>

## FEditorConfig::SaveToString

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 74 · function

```
bool FEditorConfig::SaveToString(FString & OutResult) const
```

AST · строки 74–82

```
76 Если (!IsValid())
78   Возвращает false
81 Возвращает JsonConfig->SaveToString(OutResult)
```

<a id="sym-1030635"></a>

## FEditorConfig::SaveToFile

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 84 · function

```
bool FEditorConfig::SaveToFile(FStringView FilePath) const
```

AST · строки 84–92

```
86 Если (!IsValid())
88   Возвращает false
91 Возвращает JsonConfig->SaveToFile(FilePath)
```

<a id="sym-1030636"></a>

## FEditorConfig::HasOverride

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 94 · function

```
bool FEditorConfig::HasOverride(FStringView Key) const
```

AST · строки 94–97

```
96 Возвращает JsonConfig->HasOverride(UE::FJsonPath(Key))
```

<a id="sym-1030637"></a>

## FEditorConfig::TryGetRootUObject

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 99 · function

```
bool FEditorConfig::TryGetRootUObject(const UClass * Class,UObject * OutValue,EPropertyFilter Filter) const
```

AST · строки 99–110

```
101 Если (!IsValid())
103   Возвращает false
106 Объявляет — TSharedPtr<FJsonObject> UObjectData = JsonConfig->GetRootObject();
107 Вызывает ReadUObject(UObjectData, Class, OutValue, Filter)
109 Возвращает true
```

<a id="sym-1030638"></a>

## FEditorConfig::TryGetRootStruct

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 112 · function

```
bool FEditorConfig::TryGetRootStruct(const UStruct * Struct,void * OutValue,EPropertyFilter Filter) const
```

AST · строки 112–123

```
114 Если (!IsValid())
116   Возвращает false
119 Объявляет — TSharedPtr<FJsonObject> StructData = JsonConfig->GetRootObject();
120 Вызывает ReadStruct(StructData, Struct, OutValue, nullptr, Filter)
122 Возвращает true
```

<a id="sym-1030639"></a>

## FEditorConfig::SetRootUObject

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 125 · function

```
void FEditorConfig::SetRootUObject(const UClass * Class,const UObject * Instance,EPropertyFilter Filter)
```

AST · строки 125–136

```
127 Если (!IsValid())
129   Завершает вызов без значения
132 Объявляет — TSharedPtr<FJsonObject> JsonObject = WriteUObject(Class, Instance, Filter);
133 Вызывает JsonConfig->SetRootObject(JsonObject)
135 Вызывает SetDirty()
```

<a id="sym-1030640"></a>

## FEditorConfig::SetRootStruct

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 138 · function

```
void FEditorConfig::SetRootStruct(const UStruct * Struct,const void * Instance,EPropertyFilter Filter)
```

AST · строки 138–149

```
140 Если (!IsValid())
142   Завершает вызов без значения
145 Объявляет — TSharedPtr<FJsonObject> JsonObject = WriteStruct(Struct, Instance, nullptr, Filter);
146 Вызывает JsonConfig->SetRootObject(JsonObject)
148 Вызывает SetDirty()
```

<a id="sym-1030641"></a>

## FEditorConfig::ReadStruct

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 151 · function

```
void FEditorConfig::ReadStruct(const TSharedPtr<FJsonObject> & JsonObject,const UStruct * Struct,void * Instance,UObject * Owner,EPropertyFilter Filter)
```

AST · строки 151–178

```
153 Объявляет — FString TypeName;
154 Вызывает JsonObject->TryGetStringField(TEXT("$type"), TypeName)
156 Если (!TypeName.IsEmpty() && !ensureAlwaysMsgf(Struct->GetName().Equals(TypeName), TEXT("Type name mismatch in FEditorConfig::ReadUObject. Expected: %s, Actual: %s"), *Struct->GetName(), *TypeName))
158   Завершает вызов без значения
161 Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
163   Объявляет — const FProperty* Property = *It;
165   Если (Filter == EPropertyFilter::MetadataOnly && !Property->HasMetaData("EditorConfig"))
167     Переходит к следующей итерации — continue;
170   Объявляет — void* DataPtr = Property->ContainerPtrToValuePtr<void>(Instance);
172   Объявляет — TSharedPtr<FJsonValue> Value = JsonObject->TryGetField(Property->GetName());
173   Если (Value.IsValid())
175     Вызывает ReadValue(Value, Property, DataPtr, Owner)
```

<a id="sym-1030642"></a>

## FEditorConfig::ReadUObject

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 180 · function

```
void FEditorConfig::ReadUObject(const TSharedPtr<FJsonObject> & JsonObject,const UClass * Class,UObject * Instance,EPropertyFilter Filter)
```

AST · строки 180–207

```
182 Объявляет — FString TypeName;
183 Вызывает JsonObject->TryGetStringField(TEXT("$type"), TypeName)
185 Если (!TypeName.IsEmpty() && !ensureAlwaysMsgf(Class->GetName().Equals(TypeName), TEXT("Type name mismatch in FEditorConfig::ReadUObject. Expected: %s, Actual: %s"), *Class->GetName(), *TypeName))
187   Завершает вызов без значения
190 Цикл — for (TFieldIterator<FProperty> It(Class); It; ++It)
192   Объявляет — const FProperty* Property = *It;
194   Если (Filter == EPropertyFilter::MetadataOnly && !Property->HasMetaData("EditorConfig"))
196     Переходит к следующей итерации — continue;
199   Объявляет — void* DataPtr = Property->ContainerPtrToValuePtr<void>(Instance);
201   Объявляет — TSharedPtr<FJsonValue> Value = JsonObject->TryGetField(Property->GetName());
202   Если (Value.IsValid())
204     Вызывает ReadValue(Value, Property, DataPtr, Instance)
```

<a id="sym-1030643"></a>

## FEditorConfig::ReadValue

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 209 · function

```
void FEditorConfig::ReadValue(const TSharedPtr<FJsonValue> & JsonValue,const FProperty * Property,void * DataPtr,UObject * Owner)
```

AST · строки 209–468

```
211 Если (const FStrProperty* StrProperty = CastField<FStrProperty>(Property))
213   Объявляет — FString* Value = (FString*) DataPtr;
214   Вызывает JsonValue->TryGetString(*Value)
215   Завершает вызов без значения
217 Иначе
217   Если (const FNameProperty* NameProperty = CastField<FNameProperty>(Property))
219     Объявляет — FString TempValue;
220     Вызывает JsonValue->TryGetString(TempValue)
222     Записывает в *(FName*) DataPtr значение *TempValue
223     Завершает вызов без значения
225   Иначе
225     Если (const FTextProperty* TextProperty = CastField<FTextProperty>(Property))
227       Объявляет — FString TempValue;
228       Вызывает JsonValue->TryGetString(TempValue)
230       Записывает в *(FText*) DataPtr значение FText::FromString(TempValue)
231       Завершает вызов без значения
233     Иначе
233       Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
235         Объявляет — bool Value = BoolProperty->GetDefaultPropertyValue();
236         Если (JsonValue->TryGetBool(Value))
238           Вызывает BoolProperty->SetPropertyValue(DataPtr, Value)
240         Завершает вызов без значения
242       Иначе
242         Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
244           Объявляет — float* Value = (float*) DataPtr;
245           Вызывает JsonValue->TryGetNumber(*Value)
246           Завершает вызов без значения
248         Иначе
248           Если (const FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
250             Объявляет — double* Value = (double*) DataPtr;
251             Вызывает JsonValue->TryGetNumber(*Value)
252             Завершает вызов без значения
254           Иначе
254             Если (const FInt8Property* Int8Property = CastField<FInt8Property>(Property))
256               Объявляет — int8* Value = (int8*) DataPtr;
257               Вызывает JsonValue->TryGetNumber(*Value)
258               Завершает вызов без значения
260             Иначе
260               Если (const FInt16Property* Int16Property = CastField<FInt16Property>(Property))
262                 Объявляет — int16* Value = (int16*) DataPtr;
263                 Вызывает JsonValue->TryGetNumber(*Value)
264                 Завершает вызов без значения
266               Иначе
266                 Если (const FIntProperty* Int32Property = CastField<FIntProperty>(Property))
268                   Объявляет — int32* Value = (int32*) DataPtr;
269                   Вызывает JsonValue->TryGetNumber(*Value)
270                   Завершает вызов без значения
272                 Иначе
272                   Если (const FInt64Property* Int64Property = CastField<FInt64Property>(Property))
274                     Объявляет — int64* Value = (int64*) DataPtr;
275                     Вызывает JsonValue->TryGetNumber(*Value)
276                     Завершает вызов без значения
278                   Иначе
278                     Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
280                       Объявляет — uint8* Value = (uint8*) DataPtr;
281                       Вызывает JsonValue->TryGetNumber(*Value)
282                       Завершает вызов без значения
284                     Иначе
284                       Если (const FUInt16Property* Uint16Property = CastField<FUInt16Property>(Property))
286                         Объявляет — uint16* Value = (uint16*) DataPtr;
287                         Вызывает JsonValue->TryGetNumber(*Value)
288                         Завершает вызов без значения
290                       Иначе
290                         Если (const FUInt32Property* Uint32Property = CastField<FUInt32Property>(Property))
292                           Объявляет — uint32* Value = (uint32*) DataPtr;
293                           Вызывает JsonValue->TryGetNumber(*Value)
294                           Завершает вызов без значения
296                         Иначе
296                           Если (const FUInt64Property* Uint64Property = CastField<FUInt64Property>(Property))
298                             Объявляет — uint64* Value = (uint64*) DataPtr;
299                             Вызывает JsonValue->TryGetNumber(*Value)
300                             Завершает вызов без значения
302                           Иначе
302                             Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
304                               Объявляет — UEnum* Enum = EnumProperty->GetEnum();
305                               Объявляет — FString ValueString;
306                               Если (JsonValue->TryGetString(ValueString))
308                                 Объявляет — int32 Index = Enum->GetIndexByNameString(ValueString);
309                                 Если (Index != INDEX_NONE)
311                                   Объявляет — int64 Value = Enum->GetValueByIndex(Index);
312                                   Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(DataPtr, Value)
315                               Завершает вызов без значения
317                             Иначе
317                               Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
319                                 Объявляет — FString PathString;
320                                 Если (JsonValue->TryGetString(PathString))
322                                   Вызывает Property->ImportText_Direct(*PathString, DataPtr, Owner, 0)
324                                 Завершает вызов без значения
326                               Иначе
326                                 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
328                                   Объявляет — const TSharedPtr<FJsonObject>* ObjectJsonValue;
329                                   Если (JsonValue->TryGetObject(ObjectJsonValue))
331                                     Вызывает ReadStruct(*ObjectJsonValue, StructProperty->Struct, DataPtr, Owner, EPropertyFilter::All)
333                                   Иначе
333                                     Если (JsonValue->Type == EJson::String)
335                                       Объявляет — FString ImportTextString;
336                                       Если (JsonValue->TryGetString(ImportTextString))
338                                         Вызывает Property->ImportText_Direct(*ImportTextString, DataPtr, Owner, 0)
341                                   Завершает вызов без значения
343                                 Иначе
343                                   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
345                                     Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArrayJsonValue;
346                                     Если (JsonValue->TryGetArray(ArrayJsonValue))
348                                       Объявляет — FProperty* InnerProperty = ArrayProperty->Inner;
349                                       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, DataPtr);
351                                       Вызывает ArrayHelper.EmptyAndAddValues(ArrayJsonValue->Num())
353                                       Цикл — for (int32 Idx = 0; Idx < ArrayHelper.Num(); ++Idx)
355                                         Объявляет — TSharedPtr<FJsonValue> Value = (*ArrayJsonValue)[Idx];
356                                         Вызывает ReadValue(Value, InnerProperty, ArrayHelper.GetRawPtr(Idx), Owner)
359                                     Завершает вызов без значения
361                                   Иначе
361                                     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
363                                       Объявляет — const TArray<TSharedPtr<FJsonValue>>* SetJsonValue;
364                                       Если (JsonValue->TryGetArray(SetJsonValue))
366                                         Объявляет — const FProperty* InnerProperty = SetProperty->ElementProp;
367                                         Объявляет — FScriptSetHelper SetHelper(SetProperty, DataPtr);
368                                         Вызывает SetHelper.EmptyElements(SetJsonValue->Num())
371                                         Объявляет — TArray<uint8> TempBuffer;
372                                         Вызывает TempBuffer.AddUninitialized(InnerProperty->GetElementSize())
374                                         Цикл — for (int32 Idx = 0; Idx < SetJsonValue->Num(); ++Idx)
376                                           Вызывает InnerProperty->InitializeValue(TempBuffer.GetData())
378                                           Объявляет — TSharedPtr<FJsonValue> Value = (*SetJsonValue)[Idx];
379                                           Вызывает ReadValue(Value, InnerProperty, TempBuffer.GetData(), Owner)
381                                           Вызывает SetHelper.AddElement(TempBuffer.GetData())
383                                           Вызывает InnerProperty->DestroyValue(TempBuffer.GetData())
386                                       Завершает вызов без значения
388                                     Иначе
388                                       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
390                                         Объявляет — const FProperty* KeyProperty = MapProperty->KeyProp;
391                                         Объявляет — const FProperty* ValueProperty = MapProperty->ValueProp;
393                                         Объявляет — FScriptMapHelper MapHelper(MapProperty, DataPtr);
397                                         Объявляет — const TSharedPtr<FJsonObject>* JsonObjectValue;
398                                         Если (JsonValue->TryGetObject(JsonObjectValue))
400                                           Вызывает MapHelper.EmptyValues((*JsonObjectValue)->Values.Num())
403                                           Объявляет — TArray<uint8> TempKey;
404                                           Вызывает TempKey.AddZeroed(KeyProperty->GetElementSize())
406                                           Объявляет — TArray<uint8> TempValue;
407                                           Вызывает TempValue.AddZeroed(ValueProperty->GetElementSize())
409                                           Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonPair : (*JsonObjectValue)->Values)
411                                             Вызывает KeyProperty->InitializeValue(TempKey.GetData())
412                                             Вызывает KeyProperty->ImportText_Direct(*JsonPair.Key, TempKey.GetData(), Owner, 0)
414                                             Вызывает ValueProperty->InitializeValue(TempValue.GetData())
415                                             Вызывает ReadValue(JsonPair.Value, ValueProperty, TempValue.GetData(), Owner)
417                                             Вызывает MapHelper.AddPair(TempKey.GetData(), TempValue.GetData())
419                                             Вызывает KeyProperty->DestroyValue(TempKey.GetData())
420                                             Вызывает ValueProperty->DestroyValue(TempValue.GetData())
423                                           Завершает вызов без значения
427                                         Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArrayPtr = nullptr;
428                                         Если (JsonValue->TryGetArray(JsonArrayPtr))
430                                           Вызывает MapHelper.EmptyValues(JsonArrayPtr->Num())
433                                           Объявляет — TArray<uint8> TempKey;
434                                           Вызывает TempKey.AddUninitialized(KeyProperty->GetElementSize())
436                                           Объявляет — TArray<uint8> TempValue;
437                                           Вызывает TempValue.AddUninitialized(ValueProperty->GetElementSize())
439                                           Перебор — for (const TSharedPtr<FJsonValue>& JsonElement : *JsonArrayPtr)
441                                             Объявляет — TSharedPtr<FJsonObject>* JsonObject = nullptr;
442                                             Если (JsonElement->TryGetObject(JsonObject))
444                                               Объявляет — TSharedPtr<FJsonValue> JsonKeyField = (*JsonObject)->TryGetField(TEXT("$key"));
445                                               Объявляет — TSharedPtr<FJsonValue> JsonValueField = (*JsonObject)->TryGetField(TEXT("$value"));
447                                               Если (JsonKeyField.IsValid() && JsonValueField.IsValid())
449                                                 Вызывает KeyProperty->InitializeValue(TempKey.GetData())
450                                                 Вызывает ReadValue(JsonKeyField, KeyProperty, TempKey.GetData(), Owner)
452                                                 Вызывает ValueProperty->InitializeValue(TempValue.GetData())
453                                                 Вызывает ReadValue(JsonValueField, ValueProperty, TempValue.GetData(), Owner)
455                                                 Вызывает MapHelper.AddPair(TempKey.GetData(), TempValue.GetData())
457                                                 Вызывает KeyProperty->DestroyValue(TempKey.GetData())
458                                                 Вызывает ValueProperty->DestroyValue(TempValue.GetData())
463                                           Завершает вызов без значения
467 Вызывает ensureAlwaysMsgf(false, TEXT("Property type is unsupported: %s, type: %s"), *Property->GetPathName(), *Property->GetClass()->GetName())
```

<a id="sym-1030644"></a>

## FEditorConfig::WriteArray

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 470 · function

```
TSharedPtr<FJsonValue> FEditorConfig::WriteArray(const FArrayProperty * ArrayProperty,const void * DataPtr)
```

AST · строки 470–489

```
472 Объявляет — FProperty* InnerProperty = ArrayProperty->Inner;
473 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, DataPtr);
475 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValuesArray;
476 Вызывает JsonValuesArray.Reserve(ArrayHelper.Num())
478 Цикл — for (int32 Idx = 0; Idx < ArrayHelper.Num(); ++Idx)
480   Если (ArrayHelper.IsValidIndex(Idx))
482     Объявляет — TSharedPtr<FJsonValue> ElementValue = WriteValue(InnerProperty, ArrayHelper.GetRawPtr(Idx), nullptr);
483     Вызывает check(ElementValue.IsValid())
484     Вызывает JsonValuesArray.Add(ElementValue)
488 Возвращает MakeShared<FJsonValueArray>(JsonValuesArray)
```

<a id="sym-1030645"></a>

## FEditorConfig::WriteSet

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 491 · function

```
TSharedPtr<FJsonValue> FEditorConfig::WriteSet(const FSetProperty * SetProperty,const void * DataPtr)
```

AST · строки 491–507

```
493 Объявляет — FProperty* InnerProperty = SetProperty->ElementProp;
494 Объявляет — FScriptSetHelper SetHelper(SetProperty, DataPtr);
496 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValuesArray;
497 Вызывает JsonValuesArray.Reserve(SetHelper.Num())
499 Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
501   Объявляет — TSharedPtr<FJsonValue> ElementValue = WriteValue(InnerProperty, SetHelper.GetElementPtr(It), nullptr);
502   Вызывает check(ElementValue.IsValid())
503   Вызывает JsonValuesArray.Add(ElementValue)
506 Возвращает MakeShared<FJsonValueArray>(JsonValuesArray)
```

<a id="sym-1030646"></a>

## FEditorConfig::WriteMap

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 509 · function

```
TSharedPtr<FJsonValue> FEditorConfig::WriteMap(const FMapProperty * MapProperty,const void * DataPtr)
```

AST · строки 509–588

```
511 Объявляет — TSharedPtr<FJsonValue> ResultValue;
513 Объявляет — FProperty* KeyProperty = MapProperty->KeyProp;
514 Объявляет — FProperty* ValueProperty = MapProperty->ValueProp;
516 Объявляет — FScriptMapHelper MapHelper(MapProperty, DataPtr);
518 Если (MapHelper.Num() == 0)
520   Записывает в ResultValue значение MakeShared<FJsonValueObject>(MakeShared<FJsonObject>())
522 Иначе
524   Объявляет — TArray<TSharedPtr<FJsonValue>> JsonKeysArray;
525   Вызывает JsonKeysArray.Reserve(MapHelper.Num())
527   Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValuesArray;
528   Вызывает JsonValuesArray.Reserve(MapHelper.Num())
530   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
532     Объявляет — TSharedPtr<FJsonValue> JsonKey = WriteValue(KeyProperty, MapHelper.GetKeyPtr(It), nullptr);
533     Вызывает check(JsonKey.IsValid())
534     Вызывает JsonKeysArray.Add(JsonKey)
536     Объявляет — TSharedPtr<FJsonValue> JsonValue = WriteValue(ValueProperty, MapHelper.GetValuePtr(It), nullptr);
537     Вызывает check(JsonValue.IsValid())
538     Вызывает JsonValuesArray.Add(JsonValue)
543   Объявляет — EJson KeyType = JsonKeysArray[0]->Type;
544   Если (KeyType == EJson::Object)
546     Объявляет — TArray<TSharedPtr<FJsonValue>> ResultArray;
547     Вызывает ResultArray.Reserve(MapHelper.Num())
549     Цикл — for (int32 Idx = 0; Idx < MapHelper.Num(); ++Idx)
551       Если (MapHelper.IsValidIndex(Idx))
553         Объявляет — TSharedPtr<FJsonObject> ElementObject = MakeShared<FJsonObject>();
554         Вызывает ElementObject->SetField(TEXT("$key"), JsonKeysArray[Idx])
555         Вызывает ElementObject->SetField(TEXT("$value"), JsonValuesArray[Idx])
557         Вызывает ResultArray.Add(MakeShared<FJsonValueObject>(ElementObject))
561     Записывает в ResultValue значение MakeShared<FJsonValueArray>(ResultArray)
563   Иначе
563     Если (KeyType == EJson::Boolean || KeyType == EJson::Number || KeyType == EJson::String)
567       Объявляет — TSharedPtr<FJsonObject> ResultObject = MakeShared<FJsonObject>();
569       Цикл — for (int32 Idx = 0; Idx < MapHelper.Num(); ++Idx)
571         Если (MapHelper.IsValidIndex(Idx))
573           Объявляет — FString KeyString;
574           Объявляет — const bool bGetStringSuccess = JsonKeysArray[Idx]->TryGetString(KeyString);
575           Вызывает check(bGetStringSuccess)
577           Вызывает ResultObject->SetField(KeyString, JsonValuesArray[Idx])
581       Записывает в ResultValue значение MakeShared<FJsonValueObject>(ResultObject)
584   Вызывает ensureMsgf(ResultValue.IsValid(), TEXT("Map key type is invalid."))
587 Возвращает ResultValue
```

<a id="sym-1030647"></a>

## FEditorConfig::WriteValue

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 590 · function

```
TSharedPtr<FJsonValue> FEditorConfig::WriteValue(const FProperty * Property,const void * DataPtr,const void * DefaultPtr)
```

AST · строки 590–700

```
592 Объявляет — TSharedPtr<FJsonValue> ResultValue;
593 Если (DefaultPtr != nullptr && Property->Identical(DataPtr, DefaultPtr))
595   Возвращает ResultValue
598 Если (const FStrProperty* StrProperty = CastField<FStrProperty>(Property))
600   Объявляет — FString* Value = (FString*) DataPtr;
601   Записывает в ResultValue значение MakeShared<FJsonValueString>(*Value)
603 Иначе
603   Если (const FNameProperty* NameProperty = CastField<FNameProperty>(Property))
605     Объявляет — FName* Value = (FName*) DataPtr;
606     Записывает в ResultValue значение MakeShared<FJsonValueString>(Value->ToString())
608   Иначе
608     Если (const FTextProperty* TextProperty = CastField<FTextProperty>(Property))
610       Объявляет — FText* Value = (FText*) DataPtr;
611       Записывает в ResultValue значение MakeShared<FJsonValueString>(Value->ToString())
613     Иначе
613       Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
615         Объявляет — bool Value = BoolProperty->GetPropertyValue(DataPtr);
616         Записывает в ResultValue значение MakeShared<FJsonValueBoolean>(Value)
618       Иначе
618         Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
620           Объявляет — float* Value = (float*) DataPtr;
621           Записывает в ResultValue значение MakeShared<FJsonValueNumber>(*Value)
623         Иначе
623           Если (const FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
625             Объявляет — double* Value = (double*) DataPtr;
626             Записывает в ResultValue значение MakeShared<FJsonValueNumber>(*Value)
628           Иначе
628             Если (const FInt8Property* Int8Property = CastField<FInt8Property>(Property))
630               Объявляет — int8* Value = (int8*) DataPtr;
631               Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
633             Иначе
633               Если (const FInt16Property* Int16Property = CastField<FInt16Property>(Property))
635                 Объявляет — int16* Value = (int16*) DataPtr;
636                 Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
638               Иначе
638                 Если (const FIntProperty* Int32Property = CastField<FIntProperty>(Property))
640                   Объявляет — int32* Value = (int32*) DataPtr;
641                   Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
643                 Иначе
643                   Если (const FInt64Property* Int64Property = CastField<FInt64Property>(Property))
645                     Объявляет — int64* Value = (int64*) DataPtr;
646                     Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
648                   Иначе
648                     Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
650                       Объявляет — uint8* Value = (uint8*) DataPtr;
651                       Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
653                     Иначе
653                       Если (const FUInt16Property* Uint16Property = CastField<FUInt16Property>(Property))
655                         Объявляет — uint16* Value = (uint16*) DataPtr;
656                         Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
658                       Иначе
658                         Если (const FUInt32Property* Uint32Property = CastField<FUInt32Property>(Property))
660                           Объявляет — uint32* Value = (uint32*) DataPtr;
661                           Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
663                         Иначе
663                           Если (const FUInt64Property* Uint64Property = CastField<FUInt64Property>(Property))
665                             Объявляет — uint64* Value = (uint64*) DataPtr;
666                             Записывает в ResultValue значение MakeShared<FJsonValueNumber>(static_cast<double>(*Value))
668                           Иначе
668                             Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
670                               Объявляет — UEnum* Enum = EnumProperty->GetEnum();
671                               Объявляет — int64 Value = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(DataPtr);
672                               Объявляет — FName ValueName = Enum->GetNameByValue(Value);
673                               Записывает в ResultValue значение MakeShared<FJsonValueString>(ValueName.ToString())
675                             Иначе
675                               Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
677                                 Объявляет — FString ObjectPath;
678                                 Вызывает ObjectProperty->ExportTextItem_Direct(ObjectPath, DataPtr, nullptr, nullptr, PPF_None, nullptr)
679                                 Записывает в ResultValue значение MakeShared<FJsonValueString>(ObjectPath)
681                               Иначе
681                                 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
683                                   Записывает в ResultValue значение MakeShared<FJsonValueObject>(WriteStruct(StructProperty->Struct, DataPtr, DefaultPtr, EPropertyFilter::All))
685                                 Иначе
685                                   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
687                                     Записывает в ResultValue значение WriteArray(ArrayProperty, DataPtr)
689                                   Иначе
689                                     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
691                                       Записывает в ResultValue значение WriteSet(SetProperty, DataPtr)
693                                     Иначе
693                                       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
695                                         Записывает в ResultValue значение WriteMap(MapProperty, DataPtr)
698 Вызывает ensureAlwaysMsgf(ResultValue.IsValid(), TEXT("Property type is unsupported: %s, type: %s"), *Property->GetPathName(), *Property->GetClass()->GetName())
699 Возвращает ResultValue
```

<a id="sym-1030648"></a>

## FEditorConfig::WriteStruct

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 702 · function

```
TSharedPtr<FJsonObject> FEditorConfig::WriteStruct(const UStruct * Struct,const void * Instance,const void * Defaults,EPropertyFilter Filter)
```

AST · строки 702–747

```
704 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
705 Вызывает JsonObject->SetStringField(TEXT("$type"), Struct->GetName())
711 Объявляет — TArray<uint8> TempDefaults;
713 Если (Defaults == nullptr)
715   Вызывает TempDefaults.AddZeroed(Struct->GetStructureSize())
716   Вызывает Struct->InitializeStruct(TempDefaults.GetData())
718   Записывает в Defaults значение TempDefaults.GetData()
721 Объявляет — bool bAnyWritten = false;
723 Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
725   Объявляет — const FProperty* Property = *It;
727   Если (Filter == EPropertyFilter::MetadataOnly && !Property->HasMetaData("EditorConfig"))
729     Переходит к следующей итерации — continue;
732   Записывает в bAnyWritten значение true
734   Объявляет — const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(Instance);
735   Объявляет — const void* PropertyDefaultPtr = Property->ContainerPtrToValuePtr<void>(Defaults);
737   Объявляет — TSharedPtr<FJsonValue> PropertyValue = WriteValue(Property, ValuePtr, PropertyDefaultPtr);
738   Если (PropertyValue.IsValid())
740     Вызывает JsonObject->SetField(Property->GetName(), PropertyValue)
744 Вызывает ensureAlwaysMsgf(bAnyWritten, TEXT("Struct type has no properties to serialize: %s"), *Struct->GetName())
746 Возвращает JsonObject
```

<a id="sym-1030649"></a>

## FEditorConfig::WriteUObject

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 752 · function

```
TSharedPtr<FJsonObject> FEditorConfig::WriteUObject(const UClass * Class,const UObject * Instance,EPropertyFilter Filter)
```

AST · строки 752–785

```
754 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
755 Вызывает JsonObject->SetStringField(TEXT("$type"), Class->GetName())
757 Объявляет — const UObject* Defaults = Class->GetDefaultObject();
759 Объявляет — bool bAnyWritten = false;
761 Цикл — for (TFieldIterator<FProperty> It(Class); It; ++It)
763   Объявляет — const FProperty* Property = *It;
765   Если (Filter == EPropertyFilter::MetadataOnly && !Property->HasMetaData("EditorConfig"))
767     Переходит к следующей итерации — continue;
770   Записывает в bAnyWritten значение true
772   Объявляет — const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(Instance);
773   Объявляет — const void* PropertyDefaultPtr = Property->ContainerPtrToValuePtr<void>(Defaults);
775   Объявляет — TSharedPtr<FJsonValue> PropertyValue = WriteValue(Property, ValuePtr, PropertyDefaultPtr);
776   Если (PropertyValue.IsValid())
778     Вызывает JsonObject->SetField(Property->GetName(), PropertyValue)
782 Вызывает ensureAlwaysMsgf(bAnyWritten, TEXT("UObject type has no properties to serialize: %s"), *Class->GetName())
784 Возвращает JsonObject
```

<a id="sym-1030650"></a>

## FEditorConfig::SetDirty

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 787 · function

```
void FEditorConfig::SetDirty()
```

AST · строки 787–794

```
789 Если (!Dirty)
791   Записывает в Dirty значение true
792   Вызывает EditorConfigDirtiedEvent.Broadcast(*this)
```

<a id="sym-1030651"></a>

## FEditorConfig::OnSaved

Source/Editor/EditorConfig/Private/EditorConfig.cpp, строка 796 · function

```
void FEditorConfig::OnSaved()
```

Выполняет присваивание Dirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 796–799

```
798 Записывает в Dirty значение false
```

<a id="sym-1030652"></a>

## UEditorConfigBase::LoadEditorConfig

Source/Editor/EditorConfig/Private/EditorConfigBase.cpp, строка 11 · function

```
bool UEditorConfigBase::LoadEditorConfig()
```

AST · строки 11–22

```
13 Если (GEditor)
15   Объявляет — UEditorConfigSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorConfigSubsystem>();
16   Если (Subsystem)
18     Возвращает Subsystem->LoadConfigObject(this->GetClass(), this)
21 Возвращает false
```

<a id="sym-1030653"></a>

## UEditorConfigBase::SaveEditorConfig

Source/Editor/EditorConfig/Private/EditorConfigBase.cpp, строка 24 · function

```
bool UEditorConfigBase::SaveEditorConfig() const
```

AST · строки 24–35

```
26 Если (GEditor)
28   Объявляет — UEditorConfigSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorConfigSubsystem>();
29   Если (Subsystem)
31     Возвращает Subsystem->SaveConfigObject(this->GetClass(), this)
34 Возвращает false
```

<a id="sym-1030654"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/EditorConfig/Private/EditorConfigModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1030655"></a>

## IMPLEMENT_MODULE

Source/Editor/EditorConfig/Private/EditorConfigModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FEditorConfigModule,EditorConfig)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1030656"></a>

## UEditorConfigSubsystem::UEditorConfigSubsystem

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 13 · function

```
UEditorConfigSubsystem::UEditorConfigSubsystem()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-1030657"></a>

## UEditorConfigSubsystem::Initialize

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 18 · function

```
void UEditorConfigSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 18–36

```
20 Вызывает SearchDirectories.Reserve(4 + EarlyRegistredSearchDirectories.Num())
22 Вызывает AddSearchDirectory(ESearchDirectoryType::Engine, FPaths::Combine(FPaths::EngineConfigDir(), TEXT("Editor")))
23 Вызывает AddSearchDirectory(ESearchDirectoryType::Project, FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("Editor")))
24 Ветка препроцессора — #ifdef UE_SAVED_DIR_OVERRIDE
25   Вызывает AddSearchDirectory(ESearchDirectoryType::User, FPaths::Combine(FPlatformProcess::UserSettingsDir(), TEXT(UE_STRINGIZE(UE_SAVED_DIR_OVERRIDE)), TEXT("Editor")))
26   Ветка препроцессора — #else
27     Вызывает AddSearchDirectory(ESearchDirectoryType::User, FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("Editor")))
30 Перебор — for (const TPair<ESearchDirectoryType, FString>& Pair : EarlyRegistredSearchDirectories)
32   Вызывает AddSearchDirectory(Pair.Key, Pair.Value)
35 Вызывает EarlyRegistredSearchDirectories.Empty()
```

<a id="sym-1030658"></a>

## UEditorConfigSubsystem::Deinitialize

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 38 · function

```
void UEditorConfigSubsystem::Deinitialize()
```

AST · строки 38–51

```
40 Объявляет — FScopeLock Lock(&SaveLock);
43 Перебор — for (FPendingSave& Save : PendingSaves)
45   Объявляет — const FString* FilePath = LoadedConfigs.FindKey(Save.Config);
46   Вызывает check(FilePath != nullptr)
48   Вызывает Save.Config->SaveToFile(*FilePath)
49   Вызывает Save.Config->OnSaved()
```

<a id="sym-1030659"></a>

## UEditorConfigSubsystem::Tick

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 53 · function

```
void UEditorConfigSubsystem::Tick(float DeltaTime)
```

AST · строки 53–92

```
55 Объявляет — FScopeLock Lock(&SaveLock);
60 Цикл — for (int32 Index = 0; Index < PendingSaves.Num(); ++Index)
62   Объявляет — FPendingSave& Save = PendingSaves[Index];
63   Обновляет Save.TimeSinceQueued операцией += с DeltaTime
65   Объявляет — const float SaveDelaySeconds = 3.0f;
66   Если (Save.TimeSinceQueued > SaveDelaySeconds && !Save.WasSuccess.IsValid())
69     Объявляет — const FString* FilePath = LoadedConfigs.FindKey(Save.Config);
70     Вызывает check(FilePath != nullptr)
72     Записывает в Save.WasSuccess значение Async(EAsyncExecution::TaskGraph, [Config = Save.Config, File = *FilePath]() { return Config->SaveToFile(File); }, [this, Config = Save.Config]() { OnSaveCompleted(Config); })
84 Цикл — for (int32 Index = 0; Index < PendingSaves.Num(); ++Index)
86   Если (PendingSaves[Index].WasSuccess.IsReady())
88     Вызывает PendingSaves.RemoveAt(Index)
89     Операция — --Index
```

<a id="sym-1030660"></a>

## UEditorConfigSubsystem::Tick::__anon733ad2bb0102

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 74 · function

```
UEditorConfigSubsystem::Tick::__anon733ad2bb0102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [Config = Save.Config, File = *FilePath]
75 Возвращает Config->SaveToFile(File)
```

<a id="sym-1030661"></a>

## UEditorConfigSubsystem::Tick::__anon733ad2bb0202

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 78 · function

```
UEditorConfigSubsystem::Tick::__anon733ad2bb0202()
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this, Config = Save.Config]
79 Вызывает OnSaveCompleted(Config)
```

<a id="sym-1030662"></a>

## UEditorConfigSubsystem::GetStatId

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 94 · function

```
TStatId UEditorConfigSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UEditorConfigSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UEditorConfigSubsystem, STATGROUP_Tickables)
```

<a id="sym-1030663"></a>

## UEditorConfigSubsystem::LoadConfigObject

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 99 · function

```
bool UEditorConfigSubsystem::LoadConfigObject(const UClass * Class,UObject * Object,FEditorConfig::EPropertyFilter Filter)
```

AST · строки 99–109

```
101 Объявляет — const FString& EditorConfigName = Class->GetMetaData("EditorConfig");
102 Если (!ensureMsgf(!EditorConfigName.IsEmpty(), TEXT("UEditorConfigSubsystem::LoadConfigObject - EditorConfig name is not set on class %s."), *Class->GetName()))
104   Возвращает false
107 Объявляет — TSharedRef<FEditorConfig> EditorConfig = FindOrLoadConfig(EditorConfigName);
108 Возвращает EditorConfig->TryGetRootUObject(Class, Object, Filter)
```

<a id="sym-1030664"></a>

## UEditorConfigSubsystem::SaveConfigObject

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 111 · function

```
bool UEditorConfigSubsystem::SaveConfigObject(const UClass * Class,const UObject * Object,FEditorConfig::EPropertyFilter Filter)
```

AST · строки 111–123

```
113 Объявляет — const FString& EditorConfigName = Class->GetMetaData("EditorConfig");
114 Если (!ensureMsgf(!EditorConfigName.IsEmpty(), TEXT("UEditorConfigSubsystem::SaveConfigObject - EditorConfig name is not set on class %s."), *Class->GetName()))
116   Возвращает false
119 Объявляет — TSharedRef<FEditorConfig> EditorConfig = FindOrLoadConfig(EditorConfigName);
120 Вызывает EditorConfig->SetRootUObject(Class, Object, Filter)
121 Вызывает SaveConfig(EditorConfig)
122 Возвращает true
```

<a id="sym-1030665"></a>

## UEditorConfigSubsystem::ReloadConfig

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 125 · function

```
bool UEditorConfigSubsystem::ReloadConfig(TSharedRef<FEditorConfig> Config)
```

AST · строки 125–163

```
127 Объявляет — const FString* FilePath = LoadedConfigs.FindKey(Config);
128 Если (!ensureMsgf(FilePath != nullptr, TEXT("Could not find filename for given config in UEditorConfigSubsystem::ReloadConfig().")))
130   Возвращает false
133 Объявляет — const FString ConfigName = FPaths::GetBaseFilename(*FilePath);
135 Объявляет — TSharedPtr<FEditorConfig> Parent;
137 Перебор — for (const TPair<ESearchDirectoryType, FString>& Dir : SearchDirectories)
139   Объявляет — const FString FullPath = FPaths::Combine(Dir.Value, ConfigName) + TEXT(".json");
142   Объявляет — const TSharedPtr<FEditorConfig>* Existing = LoadedConfigs.Find(FullPath);
143   Если (Existing == nullptr)
145     Записывает в Existing значение &LoadedConfigs.Add(FullPath, MakeShared<FEditorConfig>())
148   Если (!(*Existing)->LoadFromFile(FullPath))
150     Вызывает ensureMsgf(false, TEXT("Failed to load editor config from file %s"), *FullPath)
151     Возвращает false
154   Если (Parent.IsValid())
156     Вызывает (*Existing)->SetParent(Parent)
159   Записывает в Parent значение (*Existing)
162 Возвращает true
```

<a id="sym-1030666"></a>

## UEditorConfigSubsystem::FindOrLoadConfig

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 165 · function

```
TSharedRef<FEditorConfig> UEditorConfigSubsystem::FindOrLoadConfig(FStringView ConfigName,ESearchDirectoryType IncludedTypes)
```

AST · строки 165–247

```
167 Вызывает checkf(!ConfigName.IsEmpty(), TEXT("Config name cannot be empty!"))
169 Объявляет — FString ConfigNameString(ConfigName);
172 Объявляет — TArrayView<TPair<ESearchDirectoryType, FString>> IncludedSearchDirectories = SearchDirectories;
173 Объявляет — int32 LastSearchDirectoryIndex = SearchDirectories.Num() - 1;
174 Цикл — for (; LastSearchDirectoryIndex >= 0; --LastSearchDirectoryIndex)
176   Если (SearchDirectories[LastSearchDirectoryIndex].Key <= IncludedTypes)
178     Выходит из ближайшего цикла или switch — break;
181 Вызывает checkf(LastSearchDirectoryIndex > 0, TEXT("No valid search directories found for IncludedTypes = %i"), (int32)IncludedTypes)
182 Вызывает IncludedSearchDirectories.LeftInline(LastSearchDirectoryIndex + 1)
187 Объявляет — const FString FinalPath = FPaths::Combine(IncludedSearchDirectories.Last().Value, ConfigNameString) + TEXT(".json");
189 Объявляет — const TSharedPtr<FEditorConfig>* FinalConfig = LoadedConfigs.Find(FinalPath);
190 Если (FinalConfig != nullptr)
192   Возвращает FinalConfig->ToSharedRef()
196 Объявляет — TSharedPtr<FEditorConfig> Parent;
198 Перебор — for (const TPair<ESearchDirectoryType, FString>& Dir : IncludedSearchDirectories)
200   Объявляет — const FString FullPath = FPaths::Combine(Dir.Value, ConfigNameString) + TEXT(".json");
202   Объявляет — const TSharedPtr<FEditorConfig>* Existing = LoadedConfigs.Find(FullPath);
203   Если (Existing != nullptr && Existing->IsValid())
205     Записывает в Parent значение *Existing
207   Иначе
210     Объявляет — TSharedRef<FEditorConfig> NewConfig = MakeShared<FEditorConfig>();
211     Если (NewConfig->LoadFromFile(FullPath))
213       Вызывает NewConfig->OnEditorConfigDirtied().AddUObject(this, &UEditorConfigSubsystem::OnEditorConfigDirtied)
215       Если (Parent.IsValid())
217         Вызывает NewConfig->SetParent(Parent)
220       Вызывает LoadedConfigs.Add(FullPath, NewConfig)
222       Записывает в Parent значение NewConfig
227 Записывает в FinalConfig значение LoadedConfigs.Find(FinalPath)
228 Если (FinalConfig != nullptr)
230   Возвращает FinalConfig->ToSharedRef()
235 Объявляет — TSharedRef<FEditorConfig> NewConfig = MakeShared<FEditorConfig>();
236 Вызывает NewConfig->OnEditorConfigDirtied().AddUObject(this, &UEditorConfigSubsystem::OnEditorConfigDirtied)
238 Если (Parent.IsValid())
241   Вызывает NewConfig->SetParent(Parent)
244 Вызывает LoadedConfigs.Add(FinalPath, NewConfig)
246 Возвращает NewConfig
```

<a id="sym-1030667"></a>

## UEditorConfigSubsystem::OnEditorConfigDirtied

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 249 · function

```
void UEditorConfigSubsystem::OnEditorConfigDirtied(const FEditorConfig & Config)
```

AST · строки 249–258

```
251 Перебор — for (const TPair<FString, TSharedPtr<FEditorConfig>>& Pair : LoadedConfigs)
253   Если (Pair.Value.Get() == &Config)
255     Вызывает SaveConfig(Pair.Value.ToSharedRef())
```

<a id="sym-1030668"></a>

## UEditorConfigSubsystem::SaveConfig

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 260 · function

```
void UEditorConfigSubsystem::SaveConfig(TSharedRef<FEditorConfig> Config)
```

AST · строки 260–290

```
262 Объявляет — const FString* FilePath = LoadedConfigs.FindKey(Config);
263 Если (!ensureMsgf(FilePath != nullptr, TEXT("Saving config that was not loaded through FEditorConfigSubsystem::FindOrLoadConfig. System does not know filepath to save to.")))
265   Завершает вызов без значения
268 Объявляет — FScopeLock Lock(&SaveLock);
270 Объявляет — FPendingSave* Existing = PendingSaves.FindByPredicate([Config](const FPendingSave& Element) { return Element.Config == Config; });
275 Если (Existing != nullptr)
278   Если (!Existing->WasSuccess.IsValid())
280     Записывает в Existing->TimeSinceQueued значение 0
283 Иначе
285   Объявляет — FPendingSave& NewSave = PendingSaves.AddDefaulted_GetRef();
286   Записывает в NewSave.Config значение Config
287   Записывает в NewSave.FileName значение *FilePath
288   Записывает в NewSave.TimeSinceQueued значение 0
```

<a id="sym-1030669"></a>

## UEditorConfigSubsystem::SaveConfig::__anon733ad2bb0302

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 271 · function

```
UEditorConfigSubsystem::SaveConfig::__anon733ad2bb0302(const FPendingSave& Element)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [Config]
272 Возвращает Element.Config == Config
```

<a id="sym-1030670"></a>

## UEditorConfigSubsystem::OnSaveCompleted

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 292 · function

```
void UEditorConfigSubsystem::OnSaveCompleted(TSharedPtr<FEditorConfig> Config)
```

AST · строки 292–306

```
294 Объявляет — FScopeLock Lock(&SaveLock);
296 Объявляет — const int32 Index = PendingSaves.IndexOfByPredicate([Config](const FPendingSave& Element) { return Element.Config == Config; });
301 Если (Index != INDEX_NONE)
303   Объявляет — const FPendingSave& PendingSave = PendingSaves[Index];
304   Вызывает PendingSave.Config->OnSaved()
```

<a id="sym-1030671"></a>

## UEditorConfigSubsystem::OnSaveCompleted::__anon733ad2bb0402

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 297 · function

```
UEditorConfigSubsystem::OnSaveCompleted::__anon733ad2bb0402(const FPendingSave& Element)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [Config]
298 Возвращает Element.Config == Config
```

<a id="sym-1030672"></a>

## UEditorConfigSubsystem::AddSearchDirectory

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 308 · function

```
void UEditorConfigSubsystem::AddSearchDirectory(ESearchDirectoryType Type,FStringView SearchDir)
```

AST · строки 308–323

```
310 Объявляет — TPair<ESearchDirectoryType, FString> NewEntry(Type, SearchDir);
311 Если (!SearchDirectories.Contains(NewEntry))
313   Цикл — for (int32 i = 0; i < SearchDirectories.Num(); ++i)
315     Если (SearchDirectories[i].Key > Type)
317       Вызывает SearchDirectories.Insert(NewEntry, i)
318       Завершает вызов без значения
321   Вызывает SearchDirectories.Add(NewEntry)
```

<a id="sym-1030673"></a>

## UEditorConfigSubsystem::EarlyAddSearchDirectory

Source/Editor/EditorConfig/Private/EditorConfigSubystem.cpp, строка 325 · function

```
void UEditorConfigSubsystem::EarlyAddSearchDirectory(ESearchDirectoryType Type,FStringView SearchDir)
```

AST · строки 325–330

```
327 Вызывает EarlyRegistredSearchDirectories.Emplace(Type, SearchDir)
329 Вызывает check(!GEditor || !GEditor->IsInitialized())
```

<a id="sym-1030674"></a>

## UEditorMetadataOverrides::UEditorMetadataOverrides

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 17 · function

```
UEditorMetadataOverrides::UEditorMetadataOverrides()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1030675"></a>

## UEditorMetadataOverrides::Initialize

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 21 · function

```
void UEditorMetadataOverrides::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 21–27

```
23 Объявляет — UEditorConfigSubsystem* EditorConfig = Collection.InitializeDependency<UEditorConfigSubsystem>();
25 Объявляет — TSharedPtr<FEditorConfig> MetadataOverrideConfig = EditorConfig->FindOrLoadConfig(TEXT("MetadataOverrides"));
26 Вызывает LoadFromConfig(MetadataOverrideConfig)
```

<a id="sym-1030676"></a>

## UEditorMetadataOverrides::LoadFromConfig

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 29 · function

```
bool UEditorMetadataOverrides::LoadFromConfig(TSharedPtr<FEditorConfig> Config)
```

AST · строки 29–40

```
31 Записывает в SourceConfig значение Config
32 Вызывает LoadedMetadata.Classes.Reset()
34 Если (!SourceConfig.IsValid())
36   Возвращает false
39 Возвращает SourceConfig->TryGetStruct(TEXT("Metadata"), LoadedMetadata, FEditorConfig::EPropertyFilter::All)
```

<a id="sym-1030677"></a>

## UEditorMetadataOverrides::Save

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 42 · function

```
void UEditorMetadataOverrides::Save()
```

AST · строки 42–58

```
44 Если (!SourceConfig.IsValid())
46   Завершает вызов без значения
49 Вызывает SourceConfig->SetStruct(TEXT("Metadata"), LoadedMetadata, FEditorConfig::EPropertyFilter::All)
51 Объявляет — UEditorConfigSubsystem* EditorConfigSubsystem = GEditor->GetEditorSubsystem<UEditorConfigSubsystem>();
52 Если (EditorConfigSubsystem == nullptr)
54   Завершает вызов без значения
57 Вызывает EditorConfigSubsystem->SaveConfig(SourceConfig.ToSharedRef())
```

<a id="sym-1030678"></a>

## UEditorMetadataOverrides::FindFieldMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 60 · function

```
const FMetadataSet * UEditorMetadataOverrides::FindFieldMetadata(const FField * Field) const
```

AST · строки 60–83

```
62 Вызывает check(Field != nullptr)
64 Если (!SourceConfig.IsValid())
66   Возвращает nullptr
69 Объявляет — const UStruct* OwnerStruct = Field->GetOwnerStruct();
70 Если (OwnerStruct == nullptr)
72   Возвращает nullptr
75 Объявляет — const FStructMetadata* StructMetadata = LoadedMetadata.Classes.Find(OwnerStruct->GetFName());
76 Если (StructMetadata == nullptr)
78   Возвращает nullptr
81 Объявляет — const FMetadataSet* FieldMetadata = StructMetadata->Fields.Find(Field->GetFName());
82 Возвращает FieldMetadata
```

<a id="sym-1030679"></a>

## UEditorMetadataOverrides::FindFieldMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 85 · function

```
FMetadataSet * UEditorMetadataOverrides::FindFieldMetadata(const FField * Field)
```

AST · строки 85–108

```
87 Вызывает check(Field != nullptr)
89 Если (!SourceConfig.IsValid())
91   Возвращает nullptr
94 Объявляет — const UStruct* OwnerStruct = Field->GetOwnerStruct();
95 Если (OwnerStruct == nullptr)
97   Возвращает nullptr
100 Объявляет — FStructMetadata* StructMetadata = LoadedMetadata.Classes.Find(OwnerStruct->GetFName());
101 Если (StructMetadata == nullptr)
103   Возвращает nullptr
106 Объявляет — FMetadataSet* FieldMetadata = StructMetadata->Fields.Find(Field->GetFName());
107 Возвращает FieldMetadata
```

<a id="sym-1030680"></a>

## UEditorMetadataOverrides::FindOrAddFieldMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 110 · function

```
FMetadataSet * UEditorMetadataOverrides::FindOrAddFieldMetadata(const FField * Field)
```

AST · строки 110–129

```
112 Вызывает check(Field != nullptr)
114 Если (!SourceConfig.IsValid())
116   Возвращает nullptr
119 Объявляет — const UStruct* OwnerStruct = Field->GetOwnerStruct();
120 Если (OwnerStruct == nullptr)
122   Возвращает nullptr
125 Объявляет — FStructMetadata& StructMetadata = LoadedMetadata.Classes.FindOrAdd(OwnerStruct->GetFName());
127 Объявляет — FMetadataSet& FieldMetadata = StructMetadata.Fields.FindOrAdd(Field->GetFName());
128 Возвращает &FieldMetadata
```

<a id="sym-1030681"></a>

## UEditorMetadataOverrides::GetMetadataType

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 131 · function

```
EMetadataType UEditorMetadataOverrides::GetMetadataType(const FField * Field,FName Key) const
```

AST · строки 131–159

```
133 Вызывает check(Field != nullptr)
135 Объявляет — const FMetadataSet* MetadataSet = FindFieldMetadata(Field);
136 Если (MetadataSet == nullptr)
138   Возвращает EMetadataType::None
141 Если (MetadataSet->Bools.Contains(Key))
143   Возвращает EMetadataType::Bool
145 Если (MetadataSet->Ints.Contains(Key))
147   Возвращает EMetadataType::Int
149 Если (MetadataSet->Floats.Contains(Key))
151   Возвращает EMetadataType::Float
153 Если (MetadataSet->Strings.Contains(Key))
155   Возвращает EMetadataType::String
158 Возвращает EMetadataType::None
```

<a id="sym-1030682"></a>

## UEditorMetadataOverrides::GetMetadataType

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 161 · function

```
EMetadataType UEditorMetadataOverrides::GetMetadataType(const UStruct * Struct,FName Key) const
```

AST · строки 161–189

```
163 Вызывает check(Struct != nullptr)
165 Объявляет — const FMetadataSet* MetadataSet = FindStructMetadata(Struct);
166 Если (MetadataSet == nullptr)
168   Возвращает EMetadataType::None
171 Если (MetadataSet->Bools.Contains(Key))
173   Возвращает EMetadataType::Bool
175 Если (MetadataSet->Ints.Contains(Key))
177   Возвращает EMetadataType::Int
179 Если (MetadataSet->Floats.Contains(Key))
181   Возвращает EMetadataType::Float
183 Если (MetadataSet->Strings.Contains(Key))
185   Возвращает EMetadataType::String
188 Возвращает EMetadataType::None
```

<a id="sym-1030683"></a>

## UEditorMetadataOverrides::GetStringMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 191 · function

```
bool UEditorMetadataOverrides::GetStringMetadata(const FField * Field,FName Key,FString & OutValue) const
```

AST · строки 191–213

```
193 Объявляет — const FMetadataSet* FieldMetadata = FindFieldMetadata(Field);
194 Если (FieldMetadata == nullptr)
196   Возвращает false
199 Объявляет — const FString* MetaValue = FieldMetadata->Strings.Find(Key);
200 Если (MetaValue == nullptr)
202   Если (!Field->HasMetaData(Key))
204     Возвращает false
207   Записывает в OutValue значение Field->GetMetaData(Key)
208   Возвращает true
211 Записывает в OutValue значение *MetaValue
212 Возвращает true
```

<a id="sym-1030684"></a>

## UEditorMetadataOverrides::SetStringMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 215 · function

```
void UEditorMetadataOverrides::SetStringMetadata(const FField * Field,FName Key,FStringView Value)
```

AST · строки 215–224

```
217 Объявляет — FMetadataSet* FieldMetadata = FindOrAddFieldMetadata(Field);
218 Если (FieldMetadata == nullptr)
220   Завершает вызов без значения
223 Вызывает FieldMetadata->Strings.Add(Key, FString(Value))
```

<a id="sym-1030685"></a>

## UEditorMetadataOverrides::GetFloatMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 226 · function

```
bool UEditorMetadataOverrides::GetFloatMetadata(const FField * Field,FName Key,float & OutValue) const
```

AST · строки 226–248

```
228 Объявляет — const FMetadataSet* FieldMetadata = FindFieldMetadata(Field);
229 Если (FieldMetadata == nullptr)
231   Возвращает false
234 Объявляет — const float* MetaValue = FieldMetadata->Floats.Find(Key);
235 Если (MetaValue == nullptr)
237   Если (!Field->HasMetaData(Key))
239     Возвращает false
242   Записывает в OutValue значение Field->GetFloatMetaData(Key)
243   Возвращает true
246 Записывает в OutValue значение *MetaValue
247 Возвращает true
```

<a id="sym-1030686"></a>

## UEditorMetadataOverrides::SetFloatMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 250 · function

```
void UEditorMetadataOverrides::SetFloatMetadata(const FField * Field,FName Key,float Value)
```

AST · строки 250–260

```
252 Объявляет — FMetadataSet* FieldMetadata = FindOrAddFieldMetadata(Field);
253 Если (FieldMetadata == nullptr)
255   Завершает вызов без значения
258 Вызывает FieldMetadata->Floats.Add(Key, Value)
259 Вызывает Save()
```

<a id="sym-1030687"></a>

## UEditorMetadataOverrides::GetIntMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 262 · function

```
bool UEditorMetadataOverrides::GetIntMetadata(const FField * Field,FName Key,int32 & OutValue) const
```

AST · строки 262–284

```
264 Объявляет — const FMetadataSet* FieldMetadata = FindFieldMetadata(Field);
265 Если (FieldMetadata == nullptr)
267   Возвращает false
270 Объявляет — const int32* MetaValue = FieldMetadata->Ints.Find(Key);
271 Если (MetaValue == nullptr)
273   Если (!Field->HasMetaData(Key))
275     Возвращает false
278   Записывает в OutValue значение Field->GetIntMetaData(Key)
279   Возвращает true
282 Записывает в OutValue значение *MetaValue
283 Возвращает true
```

<a id="sym-1030688"></a>

## UEditorMetadataOverrides::SetIntMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 286 · function

```
void UEditorMetadataOverrides::SetIntMetadata(const FField * Field,FName Key,int32 Value)
```

AST · строки 286–296

```
288 Объявляет — FMetadataSet* FieldMetadata = FindOrAddFieldMetadata(Field);
289 Если (FieldMetadata == nullptr)
291   Завершает вызов без значения
294 Вызывает FieldMetadata->Ints.Add(Key, Value)
295 Вызывает Save()
```

<a id="sym-1030689"></a>

## UEditorMetadataOverrides::GetBoolMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 298 · function

```
bool UEditorMetadataOverrides::GetBoolMetadata(const FField * Field,FName Key,bool & OutValue) const
```

AST · строки 298–320

```
300 Объявляет — const FMetadataSet* FieldMetadata = FindFieldMetadata(Field);
301 Если (FieldMetadata == nullptr)
303   Возвращает false
306 Объявляет — const bool* MetaValue = FieldMetadata->Bools.Find(Key);
307 Если (MetaValue == nullptr)
309   Если (!Field->HasMetaData(Key))
311     Возвращает false
314   Записывает в OutValue значение Field->GetBoolMetaData(Key)
315   Возвращает true
318 Записывает в OutValue значение *MetaValue
319 Возвращает true
```

<a id="sym-1030690"></a>

## UEditorMetadataOverrides::SetBoolMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 322 · function

```
void UEditorMetadataOverrides::SetBoolMetadata(const FField * Field,FName Key,bool Value)
```

AST · строки 322–332

```
324 Объявляет — FMetadataSet* FieldMetadata = FindOrAddFieldMetadata(Field);
325 Если (FieldMetadata == nullptr)
327   Завершает вызов без значения
330 Вызывает FieldMetadata->Bools.Add(Key, Value)
331 Вызывает Save()
```

<a id="sym-1030691"></a>

## UEditorMetadataOverrides::GetClassMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 334 · function

```
bool UEditorMetadataOverrides::GetClassMetadata(const FField * Field,FName Key,UClass * & OutValue) const
```

AST · строки 334–344

```
336 Объявляет — FString ClassName;
337 Если (!GetStringMetadata(Field, Key, ClassName))
339   Возвращает false
342 Записывает в OutValue значение UClass::TryFindTypeSlow<UClass>(ClassName)
343 Возвращает true
```

<a id="sym-1030692"></a>

## UEditorMetadataOverrides::SetClassMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 346 · function

```
void UEditorMetadataOverrides::SetClassMetadata(const FField * Field,FName Key,UClass * Value)
```

AST · строки 346–356

```
348 Объявляет — FString ClassName;
349 Если (Value != nullptr)
351   Записывает в ClassName значение Value->GetName()
354 Вызывает SetStringMetadata(Field, Key, ClassName)
355 Вызывает Save()
```

<a id="sym-1030693"></a>

## UEditorMetadataOverrides::GetArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 358 · function

```
bool UEditorMetadataOverrides::GetArrayMetadata(const FField * Field,FName Key,TArray<FString> & OutValue) const
```

AST · строки 358–382

```
360 Объявляет — const FMetadataSet* FieldMetadata = FindFieldMetadata(Field);
361 Если (FieldMetadata == nullptr)
363   Возвращает false
366 Объявляет — const FString* MetaValue = FieldMetadata->Strings.Find(Key);
367 Если (MetaValue != nullptr)
369   Вызывает MetaValue->ParseIntoArray(OutValue, TEXT(","))
370   Возвращает true
374 Если (!Field->HasMetaData(Key))
376   Возвращает false
379 Объявляет — const FString ArrayString = Field->GetMetaData(Key);
380 Вызывает ArrayString.ParseIntoArray(OutValue, TEXT(","))
381 Возвращает true
```

<a id="sym-1030694"></a>

## UEditorMetadataOverrides::SetArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 384 · function

```
void UEditorMetadataOverrides::SetArrayMetadata(const FField * Field,FName Key,const TArray<FString> & Value)
```

AST · строки 384–395

```
386 Объявляет — FMetadataSet* FieldMetadata = FindOrAddFieldMetadata(Field);
387 Если (FieldMetadata == nullptr)
389   Завершает вызов без значения
392 Объявляет — const FString ValueString = FString::Join(Value, TEXT(","));
393 Вызывает FieldMetadata->Strings.Add(Key, ValueString)
394 Вызывает Save()
```

<a id="sym-1030695"></a>

## UEditorMetadataOverrides::AddToArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 397 · function

```
void UEditorMetadataOverrides::AddToArrayMetadata(const FField * Field,FName Key,const FString & Value)
```

AST · строки 397–416

```
399 Объявляет — FMetadataSet* FieldMetadata = FindOrAddFieldMetadata(Field);
400 Если (FieldMetadata == nullptr)
402   Завершает вызов без значения
405 Объявляет — FString& CurrentValue = FieldMetadata->Strings.FindOrAdd(Key);
406 Если (CurrentValue.IsEmpty())
408   Записывает в CurrentValue значение Value
410 Иначе
412   Вызывает CurrentValue.Append(TEXT(","))
413   Вызывает CurrentValue.Append(Value)
415 Вызывает Save()
```

<a id="sym-1030696"></a>

## UEditorMetadataOverrides::RemoveFromArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 418 · function

```
void UEditorMetadataOverrides::RemoveFromArrayMetadata(const FField * Field,FName Key,const FString & Value)
```

AST · строки 418–448

```
420 Объявляет — FMetadataSet* FieldMetadata = FindFieldMetadata(Field);
421 Если (FieldMetadata == nullptr)
423   Завершает вызов без значения
426 Объявляет — FString* CurrentValue = FieldMetadata->Strings.Find(Key);
427 Если (CurrentValue == nullptr)
429   Завершает вызов без значения
432 Объявляет — TArray<FString> ArrayValue;
433 Вызывает CurrentValue->ParseIntoArray(ArrayValue, TEXT(","))
435 Вызывает ArrayValue.Remove(Value)
437 Если (ArrayValue.IsEmpty())
439   Вызывает FieldMetadata->Strings.Remove(Key)
441 Иначе
443   Объявляет — const FString ValueString = FString::Join(ArrayValue, TEXT(","));
444   Вызывает FieldMetadata->Strings.Add(Key, ValueString)
447 Вызывает Save()
```

<a id="sym-1030697"></a>

## UEditorMetadataOverrides::RemoveMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 450 · function

```
void UEditorMetadataOverrides::RemoveMetadata(const FField * Field,FName Key)
```

AST · строки 450–481

```
452 Если (!SourceConfig.IsValid())
454   Завершает вызов без значения
457 Объявляет — const UStruct* OwnerStruct = Field->GetOwnerStruct();
458 Если (OwnerStruct == nullptr)
460   Завершает вызов без значения
463 Объявляет — FStructMetadata* StructMetadata = LoadedMetadata.Classes.Find(OwnerStruct->GetFName());
464 Если (StructMetadata == nullptr)
466   Завершает вызов без значения
469 Объявляет — FMetadataSet* FieldMetadata = StructMetadata->Fields.Find(Field->GetFName());
470 Если (FieldMetadata == nullptr)
472   Завершает вызов без значения
475 Вызывает FieldMetadata->Ints.Remove(Key)
476 Вызывает FieldMetadata->Bools.Remove(Key)
477 Вызывает FieldMetadata->Floats.Remove(Key)
478 Вызывает FieldMetadata->Strings.Remove(Key)
480 Вызывает Save()
```

<a id="sym-1030698"></a>

## UEditorMetadataOverrides::FindStructMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 483 · function

```
const FMetadataSet * UEditorMetadataOverrides::FindStructMetadata(const UStruct * Struct) const
```

AST · строки 483–494

```
485 Вызывает check(Struct != nullptr)
487 Если (!SourceConfig.IsValid())
489   Возвращает nullptr
492 Объявляет — const FStructMetadata* StructMetadata = LoadedMetadata.Classes.Find(Struct->GetFName());
493 Возвращает StructMetadata != nullptr ? &StructMetadata->StructMetadata : nullptr
```

<a id="sym-1030699"></a>

## UEditorMetadataOverrides::FindStructMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 496 · function

```
FMetadataSet * UEditorMetadataOverrides::FindStructMetadata(const UStruct * Struct)
```

AST · строки 496–507

```
498 Вызывает check(Struct != nullptr)
500 Если (!SourceConfig.IsValid())
502   Возвращает nullptr
505 Объявляет — FStructMetadata* StructMetadata = LoadedMetadata.Classes.Find(Struct->GetFName());
506 Возвращает StructMetadata != nullptr ? &StructMetadata->StructMetadata : nullptr
```

<a id="sym-1030700"></a>

## UEditorMetadataOverrides::FindOrAddStructMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 509 · function

```
FMetadataSet * UEditorMetadataOverrides::FindOrAddStructMetadata(const UStruct * Struct)
```

AST · строки 509–520

```
511 Вызывает check(Struct != nullptr)
513 Если (!SourceConfig.IsValid())
515   Возвращает nullptr
518 Объявляет — FStructMetadata& StructMetadata = LoadedMetadata.Classes.FindOrAdd(Struct->GetFName());
519 Возвращает &StructMetadata.StructMetadata
```

<a id="sym-1030701"></a>

## UEditorMetadataOverrides::GetStringMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 522 · function

```
bool UEditorMetadataOverrides::GetStringMetadata(const UStruct * Struct,FName Key,FString & OutValue) const
```

AST · строки 522–544

```
524 Объявляет — const FMetadataSet* StructMetadata = FindStructMetadata(Struct);
525 Если (StructMetadata == nullptr)
527   Возвращает false
530 Объявляет — const FString* MetaValue = StructMetadata->Strings.Find(Key);
531 Если (MetaValue == nullptr)
533   Если (!Struct->HasMetaData(Key))
535     Возвращает false
538   Записывает в OutValue значение Struct->GetMetaData(Key)
539   Возвращает true
542 Записывает в OutValue значение *MetaValue
543 Возвращает true
```

<a id="sym-1030702"></a>

## UEditorMetadataOverrides::SetStringMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 546 · function

```
void UEditorMetadataOverrides::SetStringMetadata(const UStruct * Struct,FName Key,FStringView Value)
```

AST · строки 546–556

```
548 Объявляет — FMetadataSet* StructMetadata = FindOrAddStructMetadata(Struct);
549 Если (StructMetadata == nullptr)
551   Завершает вызов без значения
554 Вызывает StructMetadata->Strings.Add(Key, FString(Value))
555 Вызывает Save()
```

<a id="sym-1030703"></a>

## UEditorMetadataOverrides::GetFloatMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 558 · function

```
bool UEditorMetadataOverrides::GetFloatMetadata(const UStruct * Struct,FName Key,float & OutValue) const
```

AST · строки 558–580

```
560 Объявляет — const FMetadataSet* StructMetadata = FindStructMetadata(Struct);
561 Если (StructMetadata == nullptr)
563   Возвращает false
566 Объявляет — const float* MetaValue = StructMetadata->Floats.Find(Key);
567 Если (MetaValue == nullptr)
569   Если (!Struct->HasMetaData(Key))
571     Возвращает false
574   Записывает в OutValue значение Struct->GetFloatMetaData(Key)
575   Возвращает true
578 Записывает в OutValue значение *MetaValue
579 Возвращает true
```

<a id="sym-1030704"></a>

## UEditorMetadataOverrides::SetFloatMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 582 · function

```
void UEditorMetadataOverrides::SetFloatMetadata(const UStruct * Struct,FName Key,float Value)
```

AST · строки 582–592

```
584 Объявляет — FMetadataSet* StructMetadata = FindOrAddStructMetadata(Struct);
585 Если (StructMetadata == nullptr)
587   Завершает вызов без значения
590 Вызывает StructMetadata->Floats.Add(Key, Value)
591 Вызывает Save()
```

<a id="sym-1030705"></a>

## UEditorMetadataOverrides::GetIntMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 594 · function

```
bool UEditorMetadataOverrides::GetIntMetadata(const UStruct * Struct,FName Key,int32 & OutValue) const
```

AST · строки 594–616

```
596 Объявляет — const FMetadataSet* StructMetadata = FindStructMetadata(Struct);
597 Если (StructMetadata == nullptr)
599   Возвращает false
602 Объявляет — const int32* MetaValue = StructMetadata->Ints.Find(Key);
603 Если (MetaValue == nullptr)
605   Если (!Struct->HasMetaData(Key))
607     Возвращает false
610   Записывает в OutValue значение Struct->GetIntMetaData(Key)
611   Возвращает true
614 Записывает в OutValue значение *MetaValue
615 Возвращает true
```

<a id="sym-1030706"></a>

## UEditorMetadataOverrides::SetIntMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 618 · function

```
void UEditorMetadataOverrides::SetIntMetadata(const UStruct * Struct,FName Key,int32 Value)
```

AST · строки 618–628

```
620 Объявляет — FMetadataSet* StructMetadata = FindOrAddStructMetadata(Struct);
621 Если (StructMetadata == nullptr)
623   Завершает вызов без значения
626 Вызывает StructMetadata->Ints.Add(Key, Value)
627 Вызывает Save()
```

<a id="sym-1030707"></a>

## UEditorMetadataOverrides::GetBoolMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 630 · function

```
bool UEditorMetadataOverrides::GetBoolMetadata(const UStruct * Struct,FName Key,bool & OutValue) const
```

AST · строки 630–652

```
632 Объявляет — const FMetadataSet* StructMetadata = FindStructMetadata(Struct);
633 Если (StructMetadata == nullptr)
635   Возвращает false
638 Объявляет — const bool* MetaValue = StructMetadata->Bools.Find(Key);
639 Если (MetaValue == nullptr)
641   Если (!Struct->HasMetaData(Key))
643     Возвращает false
646   Записывает в OutValue значение Struct->GetBoolMetaData(Key)
647   Возвращает true
650 Записывает в OutValue значение *MetaValue
651 Возвращает true
```

<a id="sym-1030708"></a>

## UEditorMetadataOverrides::SetBoolMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 654 · function

```
void UEditorMetadataOverrides::SetBoolMetadata(const UStruct * Struct,FName Key,bool Value)
```

AST · строки 654–664

```
656 Объявляет — FMetadataSet* StructMetadata = FindOrAddStructMetadata(Struct);
657 Если (StructMetadata == nullptr)
659   Завершает вызов без значения
662 Вызывает StructMetadata->Bools.Add(Key, Value)
663 Вызывает Save()
```

<a id="sym-1030709"></a>

## UEditorMetadataOverrides::GetClassMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 666 · function

```
bool UEditorMetadataOverrides::GetClassMetadata(const UStruct * Struct,FName Key,UClass * & OutValue) const
```

AST · строки 666–676

```
668 Объявляет — FString ClassName;
669 Если (!GetStringMetadata(Struct, Key, ClassName))
671   Возвращает false
674 Записывает в OutValue значение UClass::TryFindTypeSlow<UClass>(ClassName)
675 Возвращает true
```

<a id="sym-1030710"></a>

## UEditorMetadataOverrides::SetClassMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 678 · function

```
void UEditorMetadataOverrides::SetClassMetadata(const UStruct * Struct,FName Key,UClass * Value)
```

AST · строки 678–688

```
680 Объявляет — FString ClassName;
681 Если (Value != nullptr)
683   Записывает в ClassName значение Value->GetName()
686 Вызывает SetStringMetadata(Struct, Key, ClassName)
687 Вызывает Save()
```

<a id="sym-1030711"></a>

## UEditorMetadataOverrides::GetArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 690 · function

```
bool UEditorMetadataOverrides::GetArrayMetadata(const UStruct * Struct,FName Key,TArray<FString> & OutValue) const
```

AST · строки 690–713

```
692 Объявляет — const FMetadataSet* StructMetadata = FindStructMetadata(Struct);
693 Если (StructMetadata == nullptr)
695   Возвращает false
698 Объявляет — const FString* MetaValue = StructMetadata->Strings.Find(Key);
699 Если (MetaValue != nullptr)
701   Вызывает MetaValue->ParseIntoArray(OutValue, TEXT(","))
702   Возвращает true
705 Если (!Struct->HasMetaData(Key))
707   Возвращает false
710 Объявляет — const FString ArrayString = Struct->GetMetaData(Key);
711 Вызывает ArrayString.ParseIntoArray(OutValue, TEXT(","))
712 Возвращает true
```

<a id="sym-1030712"></a>

## UEditorMetadataOverrides::SetArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 715 · function

```
void UEditorMetadataOverrides::SetArrayMetadata(const UStruct * Struct,FName Key,const TArray<FString> & Value)
```

AST · строки 715–727

```
717 Объявляет — FMetadataSet* StructMetadata = FindOrAddStructMetadata(Struct);
718 Если (StructMetadata == nullptr)
720   Завершает вызов без значения
723 Объявляет — const FString ValueString = FString::Join(Value, TEXT(","));
725 Вызывает StructMetadata->Strings.Add(Key, ValueString)
726 Вызывает Save()
```

<a id="sym-1030713"></a>

## UEditorMetadataOverrides::AddToArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 729 · function

```
void UEditorMetadataOverrides::AddToArrayMetadata(const UStruct * Struct,FName Key,const FString & Value)
```

AST · строки 729–749

```
731 Объявляет — FMetadataSet* StructMetadata = FindOrAddStructMetadata(Struct);
732 Если (StructMetadata == nullptr)
734   Завершает вызов без значения
737 Объявляет — FString& CurrentValue = StructMetadata->Strings.FindOrAdd(Key);
738 Если (CurrentValue.IsEmpty())
740   Записывает в CurrentValue значение Value
742 Иначе
744   Вызывает CurrentValue.Append(TEXT(","))
745   Вызывает CurrentValue.Append(Value)
748 Вызывает Save()
```

<a id="sym-1030714"></a>

## UEditorMetadataOverrides::RemoveFromArrayMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 751 · function

```
void UEditorMetadataOverrides::RemoveFromArrayMetadata(const UStruct * Struct,FName Key,const FString & Value)
```

AST · строки 751–781

```
753 Объявляет — FMetadataSet* StructMetadata = FindStructMetadata(Struct);
754 Если (StructMetadata == nullptr)
756   Завершает вызов без значения
759 Объявляет — FString* CurrentValue = StructMetadata->Strings.Find(Key);
760 Если (CurrentValue == nullptr)
762   Завершает вызов без значения
765 Объявляет — TArray<FString> ArrayValue;
766 Вызывает CurrentValue->ParseIntoArray(ArrayValue, TEXT(","))
768 Вызывает ArrayValue.Remove(Value)
770 Если (ArrayValue.IsEmpty())
772   Вызывает StructMetadata->Strings.Remove(Key)
774 Иначе
776   Объявляет — const FString ValueString = FString::Join(ArrayValue, TEXT(","));
777   Вызывает StructMetadata->Strings.Add(Key, ValueString)
780 Вызывает Save()
```

<a id="sym-1030715"></a>

## UEditorMetadataOverrides::RemoveMetadata

Source/Editor/EditorConfig/Private/EditorMetadataOverrides.cpp, строка 783 · function

```
void UEditorMetadataOverrides::RemoveMetadata(const UStruct * Struct,FName Key)
```

AST · строки 783–802

```
785 Если (!SourceConfig.IsValid())
787   Завершает вызов без значения
790 Объявляет — FStructMetadata* StructMetadata = LoadedMetadata.Classes.Find(Struct->GetFName());
791 Если (StructMetadata == nullptr)
793   Завершает вызов без значения
796 Вызывает StructMetadata->StructMetadata.Ints.Remove(Key)
797 Вызывает StructMetadata->StructMetadata.Bools.Remove(Key)
798 Вызывает StructMetadata->StructMetadata.Floats.Remove(Key)
799 Вызывает StructMetadata->StructMetadata.Strings.Remove(Key)
801 Вызывает Save()
```

<a id="sym-1030716"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogJsonConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1030717"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 29 · function

```
UE::FJsonPath::FJsonPath()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1030718"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 33 · function

```
UE::FJsonPath::FJsonPath(const TCHAR * InPath)
```

Передаёт управление ParsePath с аргументами InPath. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает ParsePath(InPath)
```

<a id="sym-1030719"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 38 · function

```
UE::FJsonPath::FJsonPath(FStringView InPath)
```

AST · строки 38–41

```
40 Вызывает ParsePath(FString(InPath))
```

<a id="sym-1030720"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 43 · function

```
UE::FJsonPath::FJsonPath(const FJsonPath & Other)
```

AST · строки 43–46

```
43 Инициализирует — : PathParts(Other.PathParts)
45 Пустое тело функции.
```

<a id="sym-1030721"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 48 · function

```
UE::FJsonPath::FJsonPath(FJsonPath && Other)
```

AST · строки 48–51

```
48 Инициализирует — : PathParts(MoveTemp(Other.PathParts))
50 Пустое тело функции.
```

<a id="sym-1030722"></a>

## UE::FJsonPath::ParsePath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 53 · function

```
void UE::FJsonPath::ParsePath(const FString & InPath)
```

AST · строки 53–113

```
55 Объявляет — TArray<FString> PathStrings;
56 Вызывает InPath.ParseIntoArray(PathStrings, TEXT("."), false)
59 Если (PathStrings.Num() > 0 && PathStrings[0] == TEXT("$"))
61   Вызывает PathStrings.RemoveAt(0)
64 Перебор — for (const FString& Part : PathStrings)
66   Если (Part.IsEmpty())
68     Вызывает PathParts.Empty()
69     Вызывает UE_LOGF(LogJsonConfig, Warning, "Path part was empty in JSON path \"%ls\"", *InPath)
70     Завершает вызов без значения
74   Объявляет — int32 OpenBracket, CloseBracket;
75   Если (Part.FindChar('[', OpenBracket))
77     Если (Part.FindChar(']', CloseBracket) && CloseBracket > OpenBracket && CloseBracket == Part.Len() - 1)
81       Объявляет — FString Index = Part.Mid(OpenBracket + 1, (CloseBracket - OpenBracket) - 1);
82       Если (Index.IsNumeric())
84         Объявляет — FPart NewPart;
85         Записывает в NewPart.Name значение *Part.Left(OpenBracket)
86         Записывает в NewPart.Index значение FCString::Atoi(*Index)
88         Вызывает PathParts.Add(NewPart)
90       Иначе
92         Вызывает PathParts.Empty()
93         Вызывает UE_LOGF(LogJsonConfig, Warning, "Path part \"%ls\" looked to be index into array but was malformed in JSON path \"%ls\"", *Part, *InPath)
94         Завершает вызов без значения
97     Иначе
99       Вызывает PathParts.Empty()
100       Вызывает UE_LOGF(LogJsonConfig, Warning, "Path part \"%ls\" looked to be index into array but was malformed in JSON path \"%ls\"", *Part, *InPath)
101       Завершает вызов без значения
104   Иначе
106     Объявляет — FPart NewPart;
107     Записывает в NewPart.Name значение *Part
110     Вызывает PathParts.Add(NewPart)
```

<a id="sym-1030723"></a>

## UE::FJsonPath::Append

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 115 · function

```
void UE::FJsonPath::Append(FStringView Name)
```

AST · строки 115–120

```
117 Объявляет — FPart NewPart;
118 Записывает в NewPart.Name значение Name
119 Вызывает PathParts.Add(NewPart)
```

<a id="sym-1030724"></a>

## UE::FJsonPath::SetArrayIndex

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 122 · function

```
void UE::FJsonPath::SetArrayIndex(int32 Index)
```

AST · строки 122–127

```
124 Вызывает check(PathParts.Num() > 0)
126 Записывает в PathParts.Last().Index значение Index
```

<a id="sym-1030725"></a>

## UE::FJsonPath::GetSubPath

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 129 · function

```
FJsonPath UE::FJsonPath::GetSubPath(int32 NumParts) const
```

AST · строки 129–140

```
131 Объявляет — FJsonPath SubPath;
132 Вызывает SubPath.PathParts.Reserve(NumParts)
134 Цикл — for (int32 Idx = 0; Idx < NumParts; ++Idx)
136   Вызывает SubPath.PathParts.Add(PathParts[Idx])
139 Возвращает MoveTemp(SubPath)
```

<a id="sym-1030726"></a>

## UE::FJsonPath::ToString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 142 · function

```
FString UE::FJsonPath::ToString() const
```

AST · строки 142–158

```
144 Объявляет — TStringBuilder<256> StringBuilder;
145 Перебор — for (const FPart& Part : PathParts)
147   Вызывает StringBuilder.Append(Part.Name)
149   Если (Part.Index != INDEX_NONE)
151     Вызывает StringBuilder.Append(TEXT("["))
152     Вызывает StringBuilder.Append(LexToString(Part.Index))
153     Вызывает StringBuilder.Append(TEXT("]"))
157 Возвращает StringBuilder.ToString()
```

<a id="sym-1030727"></a>

## UE::FJsonConfig::FJsonConfig

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 163 · function

```
UE::FJsonConfig::FJsonConfig()
```

AST · строки 163–167

```
165 Записывает в OverrideObject значение MakeShared<FJsonObject>()
166 Записывает в MergedObject значение MakeShared<FJsonObject>()
```

<a id="sym-1030728"></a>

## UE::FJsonConfig::SetParent

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 169 · function

```
void UE::FJsonConfig::SetParent(const TSharedPtr<FJsonConfig> & Parent)
```

AST · строки 169–186

```
171 Если (ParentConfig.IsValid())
173   Вызывает ParentConfig->OnConfigChanged.Unbind()
176 Записывает в ParentConfig значение Parent
178 Вызывает MergeThisWithParent()
180 Если (ParentConfig.IsValid())
182   Вызывает ParentConfig->OnConfigChanged.BindRaw(this, &FJsonConfig::OnParentConfigChanged)
185 Вызывает OnConfigChanged.ExecuteIfBound()
```

<a id="sym-1030729"></a>

## UE::FJsonConfig::OnParentConfigChanged

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 188 · function

```
void UE::FJsonConfig::OnParentConfigChanged()
```

Передаёт управление MergeThisWithParent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает MergeThisWithParent()
```

<a id="sym-1030730"></a>

## UE::FJsonConfig::LoadFromFile

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 193 · function

```
bool UE::FJsonConfig::LoadFromFile(FStringView FilePath)
```

AST · строки 193–207

```
195 Объявляет — FString Contents;
196 Если (!FFileHelper::LoadFileToString(Contents, FilePath.GetData()))
198   Возвращает false
201 Если (!LoadFromString(Contents))
203   Вызывает UE_LOGF(LogEditorConfig, Error, "Failed to load JSON file into JsonConfig %ls", FilePath.GetData())
204   Возвращает false
206 Возвращает true
```

<a id="sym-1030731"></a>

## UE::FJsonConfig::LoadFromString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 209 · function

```
bool UE::FJsonConfig::LoadFromString(FStringView Content)
```

AST · строки 209–226

```
211 Объявляет — TSharedRef<FJsonStringReader> JsonReader = FJsonStringReader::Create(FString(Content));
212 Если (!FJsonSerializer::Deserialize(JsonReader.Get(), OverrideObject))
214   Вызывает UE_LOGF(LogEditorConfig, Error, "Failed to deserialize JSON string: %ls", *JsonReader->GetErrorMessage())
215   Возвращает false
218 Если (!OverrideObject.IsValid())
220   Возвращает false
223 Вызывает OnConfigChanged.ExecuteIfBound()
225 Возвращает MergeThisWithParent()
```

<a id="sym-1030732"></a>

## UE::FJsonConfig::SaveToFile

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 228 · function

```
bool UE::FJsonConfig::SaveToFile(FStringView FilePath) const
```

AST · строки 228–237

```
230 Объявляет — FString Contents;
231 Если (!SaveToString(Contents))
233   Возвращает false
236 Возвращает FFileHelper::SaveStringToFile(Contents, FilePath.GetData())
```

<a id="sym-1030733"></a>

## UE::FJsonConfig::SaveToString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 239 · function

```
bool UE::FJsonConfig::SaveToString(FString & OutResult) const
```

AST · строки 239–253

```
241 Если (!OverrideObject.IsValid())
243   Возвращает false
246 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutResult);
247 Если (!FJsonSerializer::Serialize(OverrideObject.ToSharedRef(), Writer.Get()))
249   Возвращает false
252 Возвращает true
```

<a id="sym-1030734"></a>

## UE::GetKeyField

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 255 · function

```
TSharedPtr<FJsonValue> UE::GetKeyField(const TSharedPtr<FJsonValue> & Value)
```

AST · строки 255–263

```
257 Если (Value->Type == EJson::Object)
259   Возвращает Value->AsObject()->TryGetField(TEXT("$key"))
262 Возвращает TSharedPtr<FJsonValue>()
```

<a id="sym-1030735"></a>

## UE::GetValueField

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 265 · function

```
TSharedPtr<FJsonValue> UE::GetValueField(const TSharedPtr<FJsonValue> & Value)
```

AST · строки 265–273

```
267 Если (Value->Type == EJson::Object)
269   Возвращает Value->AsObject()->TryGetField(TEXT("$value"))
272 Возвращает TSharedPtr<FJsonValue>()
```

<a id="sym-1030736"></a>

## UE::FindValueInArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 275 · function

```
TSharedPtr<FJsonValue> UE::FindValueInArray(const TArray<TSharedPtr<FJsonValue>> & Array,const TSharedPtr<FJsonValue> & Find)
```

AST · строки 275–314

```
277 Если (Find->Type == EJson::Object)
279   Объявляет — TSharedPtr<FJsonValue> FindKey = GetKeyField(Find);
280   Если (FindKey.IsValid())
282     Объявляет — const TSharedPtr<FJsonValue>* ExistingField = Array.FindByPredicate( [FindKey](const TSharedPtr<FJsonValue>& Value) { TSharedPtr<FJsonValue> ValueKey = GetKeyField(Value); if (ValueKey.IsValid()) { return FJsonValue::CompareEqual(*FindKey.Get(), *ValueKey.Get()); } return false; });
293     Если (ExistingField != nullptr)
295       Возвращает *ExistingField
299 Иначе
301   Объявляет — const TSharedPtr<FJsonValue>* ExistingField = Array.FindByPredicate( [Find](const TSharedPtr<FJsonValue>& Value) { return FJsonValue::CompareEqual(*Find.Get(), *Value.Get()); });
307   Если (ExistingField != nullptr)
309     Возвращает *ExistingField
313 Возвращает TSharedPtr<FJsonValue>()
```

<a id="sym-1030737"></a>

## UE::FindValueInArray::__anond79ed2320102

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 284 · function

```
UE::FindValueInArray::__anond79ed2320102(const TSharedPtr<FJsonValue>& Value)
```

Лямбда AST · строки 284–291

```
283 Захват лямбды — [FindKey]
285 Объявляет — TSharedPtr<FJsonValue> ValueKey = GetKeyField(Value);
286 Если (ValueKey.IsValid())
288   Возвращает FJsonValue::CompareEqual(*FindKey.Get(), *ValueKey.Get())
290 Возвращает false
```

<a id="sym-1030738"></a>

## UE::FindValueInArray::__anond79ed2320202

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 303 · function

```
UE::FindValueInArray::__anond79ed2320202(const TSharedPtr<FJsonValue>& Value)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [Find]
304 Возвращает FJsonValue::CompareEqual(*Find.Get(), *Value.Get())
```

<a id="sym-1030739"></a>

## UE::RemoveValueFromArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 316 · function

```
bool UE::RemoveValueFromArray(TArray<TSharedPtr<FJsonValue>> & Array,const TSharedPtr<FJsonValue> & Find)
```

AST · строки 316–341

```
318 Если (Find->Type == EJson::Object)
320   Объявляет — TSharedPtr<FJsonValue> FindKey = GetKeyField(Find);
321   Если (FindKey.IsValid())
323     Возвращает Array.RemoveAll( [FindKey](const TSharedPtr<FJsonValue>& Value) { TSharedPtr<FJsonValue> ValueKey = GetKeyField(Value); if (ValueKey.IsValid()) { return FJsonValue::CompareEqual(*FindKey.Get(), *ValueKey.Get()); } return false; }) > 0
336 Возвращает Array.RemoveAll( [Find](const TSharedPtr<FJsonValue>& Value) { return FJsonValue::CompareEqual(*Find.Get(), *Value.Get()); }) > 0
```

<a id="sym-1030740"></a>

## UE::RemoveValueFromArray::__anond79ed2320302

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 325 · function

```
UE::RemoveValueFromArray::__anond79ed2320302(const TSharedPtr<FJsonValue>& Value)
```

Лямбда AST · строки 325–332

```
324 Захват лямбды — [FindKey]
326 Объявляет — TSharedPtr<FJsonValue> ValueKey = GetKeyField(Value);
327 Если (ValueKey.IsValid())
329   Возвращает FJsonValue::CompareEqual(*FindKey.Get(), *ValueKey.Get())
331 Возвращает false
```

<a id="sym-1030741"></a>

## UE::RemoveValueFromArray::__anond79ed2320402

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 338 · function

```
UE::RemoveValueFromArray::__anond79ed2320402(const TSharedPtr<FJsonValue>& Value)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [Find]
339 Возвращает FJsonValue::CompareEqual(*Find.Get(), *Value.Get())
```

<a id="sym-1030742"></a>

## UE::ApplyDeltaOperationsToArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 343 · function

```
bool UE::ApplyDeltaOperationsToArray(const TSharedPtr<FJsonObject> & OverrideObject,TArray<TSharedPtr<FJsonValue>> & DestArray)
```

AST · строки 343–437

```
345 Объявляет — const TArray<TSharedPtr<FJsonValue>>* OverrideSet = nullptr;
346 Если (OverrideObject->TryGetArrayField(TEXT("="), OverrideSet) && OverrideSet)
348   Объявляет — const TArray<TSharedPtr<FJsonValue>>& OverrideSetRef = *OverrideSet;
350   Вызывает DestArray.Reset()
351   Вызывает DestArray.Reserve(OverrideSetRef.Num())
352   Перебор — for (const TSharedPtr<FJsonValue>& SetValue : OverrideSetRef)
354     Вызывает DestArray.Add(FJsonValue::Duplicate(SetValue))
358 Объявляет — const TArray<TSharedPtr<FJsonValue>>* OverrideAdd = nullptr;
359 Если (OverrideObject->TryGetArrayField(TEXT("+"), OverrideAdd) && OverrideAdd)
361   Объявляет — const TArray<TSharedPtr<FJsonValue>>& OverrideAddRef = *OverrideAdd;
363   Вызывает DestArray.Reserve(DestArray.Num() + OverrideAddRef.Num())
364   Перебор — for (const TSharedPtr<FJsonValue>& AddValue : OverrideAddRef)
367     Если (AddValue->Type == EJson::Object)
369       Объявляет — TSharedPtr<FJsonValue> AddKey = GetKeyField(AddValue);
370       Если (AddKey.IsValid())
372         Объявляет — TSharedPtr<FJsonValue>* ExistingField = DestArray.FindByPredicate( [AddKey](const TSharedPtr<FJsonValue>& Value) { TSharedPtr<FJsonValue> ValueKey = GetKeyField(Value); if (ValueKey.IsValid()) { return FJsonValue::CompareEqual(*ValueKey.Get(), *AddKey.Get()); } return false; });
383         Если (ExistingField != nullptr)
386           Объявляет — TSharedPtr<FJsonValue> AddValueField = GetValueField(AddValue);
387           Вызывает ensureAlways(AddValueField.IsValid())
389           Объявляет — TSharedPtr<FJsonObject> ExistingObject = (*ExistingField)->AsObject();
390           Вызывает ExistingObject->SetField(TEXT("$value"), FJsonValue::Duplicate(AddValueField))
391           Переходит к следующей итерации — continue;
396     Вызывает DestArray.Add(FJsonValue::Duplicate(AddValue))
400 Объявляет — const TArray<TSharedPtr<FJsonValue>>* OverrideRemove = nullptr;
401 Если (OverrideObject->TryGetArrayField(TEXT("-"), OverrideRemove) && OverrideRemove)
403   Объявляет — const TArray<TSharedPtr<FJsonValue>>& OverrideRemoveRef = *OverrideRemove;
404   Перебор — for (const TSharedPtr<FJsonValue>& RemoveValue : OverrideRemoveRef)
406     Вызывает DestArray.RemoveAll( [RemoveValue](const TSharedPtr<FJsonValue>& Value) { TSharedPtr<FJsonValue> RemoveKey = GetKeyField(RemoveValue); TSharedPtr<FJsonValue> ExistingKey = GetKeyField(Value); if (RemoveKey.IsValid() && ExistingKey.IsValid()) { // the existing and remove values have $key fields, compare those return FJsonValue::CompareEqual(*RemoveKey.Get(), *ExistingKey.Get()); } if (ExistingKey.IsValid()) { // the existing value has a $key field, compare it with the remove value, // because we want to support the short-hand of "-": [ "Foo" ] instead of "-": [ { "$key": "Foo" } ] return FJsonValue::CompareEqual(*RemoveValue.Get(), *ExistingKey.Get()); } // just compare values directly return FJsonValue::CompareEqual(*RemoveValue.Get(), *Value.Get()); })
430 Если (OverrideSet != nullptr && (OverrideAdd != nullptr || OverrideRemove != nullptr))
433   Вызывает UE_LOGF(LogJsonConfig, Warning, "JSON container is malformed and contains both set and add/remove values.")
436 Возвращает OverrideSet != nullptr || OverrideAdd != nullptr || OverrideRemove != nullptr
```

<a id="sym-1030743"></a>

## UE::ApplyDeltaOperationsToArray::__anond79ed2320502

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 374 · function

```
UE::ApplyDeltaOperationsToArray::__anond79ed2320502(const TSharedPtr<FJsonValue>& Value)
```

Лямбда AST · строки 374–381

```
373 Захват лямбды — [AddKey]
375 Объявляет — TSharedPtr<FJsonValue> ValueKey = GetKeyField(Value);
376 Если (ValueKey.IsValid())
378   Возвращает FJsonValue::CompareEqual(*ValueKey.Get(), *AddKey.Get())
380 Возвращает false
```

<a id="sym-1030744"></a>

## UE::ApplyDeltaOperationsToArray::__anond79ed2320602

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 408 · function

```
UE::ApplyDeltaOperationsToArray::__anond79ed2320602(const TSharedPtr<FJsonValue>& Value)
```

Лямбда AST · строки 408–426

```
407 Захват лямбды — [RemoveValue]
409 Объявляет — TSharedPtr<FJsonValue> RemoveKey = GetKeyField(RemoveValue);
410 Объявляет — TSharedPtr<FJsonValue> ExistingKey = GetKeyField(Value);
411 Если (RemoveKey.IsValid() && ExistingKey.IsValid())
414   Возвращает FJsonValue::CompareEqual(*RemoveKey.Get(), *ExistingKey.Get())
417 Если (ExistingKey.IsValid())
421   Возвращает FJsonValue::CompareEqual(*RemoveValue.Get(), *ExistingKey.Get())
425 Возвращает FJsonValue::CompareEqual(*RemoveValue.Get(), *Value.Get())
```

<a id="sym-1030745"></a>

## UE::ApplyOverridesToObject

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 439 · function

```
bool UE::ApplyOverridesToObject(const TSharedPtr<FJsonObject> & Overrides,TSharedPtr<FJsonObject> & Dest)
```

AST · строки 439–538

```
441 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Override : Overrides->Values)
443   Объявляет — TSharedPtr<FJsonValue> DestValue = Dest->TryGetField(Override.Key);
444   Если (!DestValue.IsValid())
446     Объявляет — const TSharedPtr<FJsonObject>* OverrideObject = nullptr;
447     Если (Override.Value->TryGetObject(OverrideObject) && OverrideObject)
449       Объявляет — TArray<TSharedPtr<FJsonValue>> DestArray;
450       Если (ApplyDeltaOperationsToArray(*OverrideObject, DestArray))
453         Вызывает Dest->SetArrayField(FString(Override.Key), DestArray)
455       Иначе
457         Объявляет — TSharedPtr<FJsonObject> DestObject = MakeShared<FJsonObject>();
458         Вызывает ApplyOverridesToObject(*OverrideObject, DestObject)
459         Вызывает Dest->SetObjectField(FString(Override.Key), DestObject)
462     Иначе
464       Вызывает Dest->SetField(Override.Key, FJsonValue::Duplicate(Override.Value))
467   Иначе
469     Выбор ветви — switch (Override.Value->Type)
471       Ветка EJson::Boolean
473         Объявляет — bool OverrideBool, DestBool;
474         Если (Override.Value->TryGetBool(OverrideBool) && DestValue->TryGetBool(DestBool))
477           Вызывает Dest->SetBoolField(FString(Override.Key), OverrideBool)
479         Переходит к следующей итерации — continue;
481       Ветка EJson::Number
483         Объявляет — double OverrideNumber, DestNumber;
484         Если (Override.Value->TryGetNumber(OverrideNumber) && DestValue->TryGetNumber(DestNumber))
487           Вызывает Dest->SetNumberField(FString(Override.Key), OverrideNumber)
489         Переходит к следующей итерации — continue;
491       Ветка EJson::String
493         Объявляет — FString OverrideString, DestString;
494         Если (Override.Value->TryGetString(OverrideString) && DestValue->TryGetString(DestString))
497           Вызывает Dest->SetStringField(FString(Override.Key), OverrideString)
499         Переходит к следующей итерации — continue;
501       Ветка EJson::Array
503         Если (Override.Value->Type == EJson::Array && DestValue->Type == EJson::Array)
507           Вызывает Dest->SetField(Override.Key, FJsonValue::Duplicate(Override.Value))
509         Переходит к следующей итерации — continue;
511       Ветка EJson::Object
513         Объявляет — const TSharedPtr<FJsonObject>* OverrideObject = nullptr;
514         Если (Override.Value->TryGetObject(OverrideObject))
516           Вызывает check(OverrideObject)
517           Объявляет — TArray<TSharedPtr<FJsonValue>>* DestArray = nullptr;
518           Объявляет — TSharedPtr<FJsonObject>* DestObject = nullptr;
519           Если (DestValue->TryGetObject(DestObject) && DestObject)
521             Вызывает ApplyOverridesToObject(*OverrideObject, *DestObject)
523           Иначе
523             Если (DestValue->TryGetArray(DestArray) && DestArray)
525               Вызывает ApplyDeltaOperationsToArray(*OverrideObject, *DestArray)
528         Переходит к следующей итерации — continue;
530       Ветка default
531         Вызывает ensureAlways(false)
532         Возвращает false
537 Возвращает true
```

<a id="sym-1030746"></a>

## UE::FJsonConfig::MergeThisWithParent

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 540 · function

```
bool UE::FJsonConfig::MergeThisWithParent()
```

AST · строки 540–557

```
542 Вызывает MergedObject->Values.Reset()
545 Если (ParentConfig.IsValid())
547   Вызывает FJsonObject::Duplicate(ParentConfig->MergedObject, MergedObject)
551 Если (OverrideObject.IsValid())
553   Возвращает ApplyOverridesToObject(OverrideObject, MergedObject)
556 Возвращает true
```

<a id="sym-1030747"></a>

## UE::FJsonConfig::TryGetBool

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 559 · function

```
bool UE::FJsonConfig::TryGetBool(const FJsonPath & Path,bool & OutValue) const
```

AST · строки 559–568

```
561 Объявляет — TSharedPtr<FJsonValue> JsonValue;
562 Если (!TryGetJsonValue(Path, JsonValue))
564   Возвращает false
567 Возвращает JsonValue->TryGetBool(OutValue)
```

<a id="sym-1030748"></a>

## UE::FJsonConfig::TryGetString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 570 · function

```
bool UE::FJsonConfig::TryGetString(const FJsonPath & Path,FString & OutValue) const
```

AST · строки 570–579

```
572 Объявляет — TSharedPtr<FJsonValue> JsonValue;
573 Если (!TryGetJsonValue(Path, JsonValue))
575   Возвращает false
578 Возвращает JsonValue->TryGetString(OutValue)
```

<a id="sym-1030749"></a>

## UE::FJsonConfig::TryGetString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 581 · function

```
bool UE::FJsonConfig::TryGetString(const FJsonPath & Path,FName & OutValue) const
```

AST · строки 581–597

```
583 Объявляет — TSharedPtr<FJsonValue> JsonValue;
584 Если (!TryGetJsonValue(Path, JsonValue))
586   Возвращает false
589 Объявляет — FString TempString;
590 Если (!JsonValue->TryGetString(TempString))
592   Возвращает false
595 Записывает в OutValue значение *TempString
596 Возвращает true
```

<a id="sym-1030750"></a>

## UE::FJsonConfig::TryGetString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 599 · function

```
bool UE::FJsonConfig::TryGetString(const FJsonPath & Path,FText & OutValue) const
```

AST · строки 599–615

```
601 Объявляет — TSharedPtr<FJsonValue> JsonValue;
602 Если (!TryGetJsonValue(Path, JsonValue))
604   Возвращает false
607 Объявляет — FString TempString;
608 Если (!JsonValue->TryGetString(TempString))
610   Возвращает false
613 Записывает в OutValue значение FText::FromString(TempString)
614 Возвращает true
```

<a id="sym-1030751"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 617 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<bool> & OutArray) const
```

AST · строки 617–624

```
619 Возвращает TryGetArrayHelper(Path, OutArray, [](const TSharedPtr<FJsonValue>& JsonValue, bool& OutBool) { return JsonValue->TryGetBool(OutBool); })
```

<a id="sym-1030752"></a>

## UE::FJsonConfig::TryGetArray::__anond79ed2320702

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 621 · function

```
UE::FJsonConfig::TryGetArray::__anond79ed2320702(const TSharedPtr<FJsonValue>& JsonValue, bool& OutBool)
```

Лямбда AST · строки 621–623

```
620 Захват лямбды — []
622 Возвращает JsonValue->TryGetBool(OutBool)
```

<a id="sym-1030753"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 626 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int8> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030754"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 631 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int16> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030755"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 636 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int32> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030756"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 641 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int64> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030757"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 646 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint8> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030758"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 651 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint16> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030759"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 656 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint32> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030760"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 661 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint64> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030761"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 666 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<float> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030762"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 671 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<double> & OutArray) const
```

Возвращает результат TryGetNumericArrayHelper с аргументами Path, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает TryGetNumericArrayHelper(Path, OutArray)
```

<a id="sym-1030763"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 676 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<FString> & OutArray) const
```

AST · строки 676–683

```
678 Возвращает TryGetArrayHelper(Path, OutArray, [](const TSharedPtr<FJsonValue>& JsonValue, FString& OutString) { return JsonValue->TryGetString(OutString); })
```

<a id="sym-1030764"></a>

## UE::FJsonConfig::TryGetArray::__anond79ed2320802

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 680 · function

```
UE::FJsonConfig::TryGetArray::__anond79ed2320802(const TSharedPtr<FJsonValue>& JsonValue, FString& OutString)
```

Лямбда AST · строки 680–682

```
679 Захват лямбды — []
681 Возвращает JsonValue->TryGetString(OutString)
```

<a id="sym-1030765"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 685 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<FText> & OutArray) const
```

AST · строки 685–698

```
687 Возвращает TryGetArrayHelper(Path, OutArray, [](const TSharedPtr<FJsonValue>& JsonValue, FText& OutText) { FString StringValue; if (JsonValue->TryGetString(StringValue)) { OutText = FText::FromString(StringValue); return true; } return false; })
```

<a id="sym-1030766"></a>

## UE::FJsonConfig::TryGetArray::__anond79ed2320902

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 689 · function

```
UE::FJsonConfig::TryGetArray::__anond79ed2320902(const TSharedPtr<FJsonValue>& JsonValue, FText& OutText)
```

Лямбда AST · строки 689–697

```
688 Захват лямбды — []
690 Объявляет — FString StringValue;
691 Если (JsonValue->TryGetString(StringValue))
693   Записывает в OutText значение FText::FromString(StringValue)
694   Возвращает true
696 Возвращает false
```

<a id="sym-1030767"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 700 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<FName> & OutArray) const
```

AST · строки 700–713

```
702 Возвращает TryGetArrayHelper(Path, OutArray, [](const TSharedPtr<FJsonValue>& JsonValue, FName& OutName) { FString StringValue; if (JsonValue->TryGetString(StringValue)) { OutName = *StringValue; return true; } return false; })
```

<a id="sym-1030768"></a>

## UE::FJsonConfig::TryGetArray::__anond79ed2320a02

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 704 · function

```
UE::FJsonConfig::TryGetArray::__anond79ed2320a02(const TSharedPtr<FJsonValue>& JsonValue, FName& OutName)
```

Лямбда AST · строки 704–712

```
703 Захват лямбды — []
705 Объявляет — FString StringValue;
706 Если (JsonValue->TryGetString(StringValue))
708   Записывает в OutName значение *StringValue
709   Возвращает true
711 Возвращает false
```

<a id="sym-1030769"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 715 · function

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<TSharedPtr<FJsonValue>> & OutValue) const
```

AST · строки 715–731

```
717 Объявляет — TSharedPtr<FJsonValue> JsonValue;
718 Если (!TryGetJsonValue(Path, JsonValue))
720   Возвращает false
723 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ValuePtr;
724 Если (!JsonValue->TryGetArray(ValuePtr))
726   Возвращает false
729 Записывает в OutValue значение *ValuePtr
730 Возвращает true
```

<a id="sym-1030770"></a>

## UE::FJsonConfig::TryGetMap

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 733 · function

```
bool UE::FJsonConfig::TryGetMap(const FJsonPath & Path,TArray<FJsonValuePair> & OutMap) const
```

AST · строки 733–765

```
735 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
736 Если (!TryGetArray(Path, Array))
738   Возвращает false
741 Вызывает OutMap.Reset()
742 Вызывает OutMap.Reserve(Array.Num())
744 Перебор — for (const TSharedPtr<FJsonValue>& Value : Array)
746   Если (Value->Type != EJson::Object)
748     Возвращает false
751   Объявляет — const TSharedPtr<FJsonObject>& Object = Value->AsObject();
753   Объявляет — TSharedPtr<FJsonValue> KeyField = Object->TryGetField(TEXT("$key"));
754   Объявляет — TSharedPtr<FJsonValue> ValueField = Object->TryGetField(TEXT("$value"));
756   Если (!KeyField.IsValid() || !ValueField.IsValid())
758     Возвращает false
761   Вызывает OutMap.Add(FJsonValuePair(KeyField, ValueField))
764 Возвращает true
```

<a id="sym-1030771"></a>

## UE::FJsonConfig::TryGetJsonObject

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 767 · function

```
bool UE::FJsonConfig::TryGetJsonObject(const FJsonPath & Path,TSharedPtr<FJsonObject> & OutValue) const
```

AST · строки 767–782

```
769 Объявляет — TSharedPtr<FJsonValue> JsonValue;
770 Если (!TryGetJsonValue(Path, JsonValue))
772   Возвращает false
775 Объявляет — const TSharedPtr<FJsonObject>* ValuePtr;
776 Если (JsonValue->TryGetObject(ValuePtr))
778   Записывает в OutValue значение *ValuePtr
779   Возвращает true
781 Возвращает false
```

<a id="sym-1030772"></a>

## UE::FJsonConfig::GetRootObject

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 784 · function

```
TSharedPtr<FJsonObject> UE::FJsonConfig::GetRootObject() const
```

AST · строки 784–787

```
786 Возвращает MergedObject
```

<a id="sym-1030773"></a>

## UE::FindPartInObject

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 789 · function

```
TSharedPtr<FJsonValue> UE::FindPartInObject(const TSharedPtr<FJsonObject> & Object,const FJsonPath::FPart & PathPart)
```

AST · строки 789–814

```
791 Объявляет — TSharedPtr<FJsonValue> NextValue = Object->GetFieldUntyped(FStringView(PathPart.Name));
792 Если (!NextValue.IsValid())
795   Возвращает {}
798 Если (PathPart.Index != INDEX_NONE)
800   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArrayPtr = nullptr;
801   Если (NextValue->TryGetArray(ArrayPtr))
803     Если (!ArrayPtr->IsValidIndex(PathPart.Index))
806       Возвращает {}
809     Записывает в NextValue значение (*ArrayPtr)[PathPart.Index]
813 Возвращает NextValue
```

<a id="sym-1030774"></a>

## UE::FJsonConfig::TryGetJsonValue

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 816 · function

```
bool UE::FJsonConfig::TryGetJsonValue(const FJsonPath & Path,TSharedPtr<FJsonValue> & OutValue) const
```

AST · строки 816–842

```
818 Если (!IsValid())
820   Возвращает false
823 Объявляет — const TSharedPtr<FJsonObject>* CurrentObject = &MergedObject;
825 Цикл — for (int32 Idx = 0; Idx < Path.Length() - 1; ++Idx)
827   Объявляет — const TSharedPtr<FJsonValue> NextValue = FindPartInObject(*CurrentObject, Path[Idx]);
828   Если (!NextValue.IsValid() || !NextValue->TryGetObject(CurrentObject))
830     Возвращает false
834 Объявляет — const TSharedPtr<FJsonValue> LastValue = FindPartInObject(*CurrentObject, Path[Path.Length() - 1]);
835 Если (!LastValue.IsValid())
837   Возвращает false
840 Записывает в OutValue значение LastValue
841 Возвращает true
```

<a id="sym-1030775"></a>

## UE::SetValueHelper

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 844 · prototype

```
bool UE::SetValueHelper(TSharedPtr<FJsonValue> & CurrentValue,const TSharedPtr<FJsonValue> & NewValue,const TSharedPtr<FJsonValue> & ParentValue)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030778)

<a id="sym-1030776"></a>

## UE::SetArrayValueHelper

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 846 · function

```
bool UE::SetArrayValueHelper(const TSharedPtr<FJsonValue> & CurrentValue,const TArray<TSharedPtr<FJsonValue>> & NewArray,const TSharedPtr<FJsonValue> & ParentValue)
```

AST · строки 846–958

```
848 Объявляет — TArray<TSharedPtr<FJsonValue>>* CurrentArray = nullptr;
849 Если (CurrentValue->TryGetArray(CurrentArray))
852   Записывает в (*CurrentArray) значение NewArray
853   Возвращает true
856 Объявляет — TSharedPtr<FJsonObject>* CurrentObject = nullptr;
857 Если (!CurrentValue->TryGetObject(CurrentObject))
859   Возвращает false
863 Объявляет — TSharedPtr<FJsonValue> SetField = (*CurrentObject)->TryGetField(TEXT("="));
864 Объявляет — TArray<TSharedPtr<FJsonValue>>* SetArray = nullptr;
865 Если (SetField.IsValid() && SetField->TryGetArray(SetArray))
867   Записывает в (*SetArray) значение NewArray
870   Вызывает (*CurrentObject)->RemoveField(TEXT("+"))
871   Вызывает (*CurrentObject)->RemoveField(TEXT("-"))
872   Возвращает true
876 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ParentArray = nullptr;
877 Если (ParentValue.IsValid())
879   Вызывает ParentValue->TryGetArray(ParentArray)
882 Объявляет — TArray<TSharedPtr<FJsonValue>> AddedValues;
883 Объявляет — TArray<TSharedPtr<FJsonValue>> RemovedValues;
885 Если (ParentArray != nullptr)
888   Объявляет — TArray<TSharedPtr<FJsonValue>> SharedValues;
889   Вызывает SharedValues.Reserve(NewArray.Num())
891   Перебор — for (const TSharedPtr<FJsonValue>& NewElement : NewArray)
893     Объявляет — TSharedPtr<FJsonValue> ExistingElement = FindValueInArray(*ParentArray, NewElement);
894     Если (ExistingElement.IsValid())
896       Вызывает SharedValues.Add(NewElement)
901   Вызывает AddedValues.Reserve(NewArray.Num() - SharedValues.Num())
903   Перебор — for (const TSharedPtr<FJsonValue>& NewElement : NewArray)
905     Объявляет — TSharedPtr<FJsonValue> ExistingElement = FindValueInArray(SharedValues, NewElement);
906     Если (!ExistingElement.IsValid())
908       Вызывает AddedValues.Add(NewElement)
913   Вызывает RemovedValues.Reserve(ParentArray->Num() - SharedValues.Num())
915   Перебор — for (const TSharedPtr<FJsonValue>& ParentElement : *ParentArray)
917     Объявляет — TSharedPtr<FJsonValue> ExistingElement = FindValueInArray(SharedValues, ParentElement);
918     Если (!ExistingElement.IsValid())
920       Вызывает RemovedValues.Add(ParentElement)
924 Иначе
926   Записывает в AddedValues значение NewArray
929 Объявляет — TSharedPtr<FJsonValue> AddField = (*CurrentObject)->TryGetField(TEXT("+"));
930 Если (AddField.IsValid())
932   Объявляет — TArray<TSharedPtr<FJsonValue>>* AddArray = nullptr;
933   Если (ensureAlwaysMsgf(AddField->TryGetArray(AddArray), TEXT("Invalid JSON config: \"+\" field in JSON config was not an array.")))
935     Записывает в (*AddArray) значение AddedValues
938 Иначе
938   Если (AddedValues.Num() > 0)
940     Вызывает (*CurrentObject)->SetArrayField(TEXT("+"), AddedValues)
943 Объявляет — TSharedPtr<FJsonValue> RemoveField = (*CurrentObject)->TryGetField(TEXT("-"));
944 Если (RemoveField.IsValid())
946   Объявляет — TArray<TSharedPtr<FJsonValue>>* RemoveArray = nullptr;
947   Если (ensureAlwaysMsgf(RemoveField->TryGetArray(RemoveArray), TEXT("Invalid JSON config: \"-\" field in JSON config was not an array.")))
949     Записывает в (*RemoveArray) значение RemovedValues
952 Иначе
952   Если (RemovedValues.Num() > 0)
954     Вызывает (*CurrentObject)->SetArrayField(TEXT("-"), RemovedValues)
957 Возвращает true
```

<a id="sym-1030777"></a>

## UE::SetObjectValueHelper

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 960 · function

```
bool UE::SetObjectValueHelper(const TSharedPtr<FJsonObject> & CurrentObject,const TSharedPtr<FJsonObject> & NewObject,const TSharedPtr<FJsonValue> & ParentValue)
```

AST · строки 960–1010

```
962 Объявляет — TSharedPtr<FJsonObject>* ParentObject = nullptr;
963 Если (ParentValue.IsValid())
965   Вызывает ParentValue->TryGetObject(ParentObject)
968 Если (ParentObject == nullptr)
971   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& NewValuePair : NewObject->Values)
973     Вызывает CurrentObject->SetField(NewValuePair.Key, NewValuePair.Value)
976 Иначе
978   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& NewValuePair : NewObject->Values)
980     Объявляет — TSharedPtr<FJsonValue> ParentField = (*ParentObject)->TryGetField(NewValuePair.Key);
981     Если (!ParentField.IsValid())
984       Вызывает CurrentObject->SetField(NewValuePair.Key, NewValuePair.Value)
986     Иначе
989       Если (FJsonValue::CompareEqual(*ParentField.Get(), *NewValuePair.Value.Get()))
991         Вызывает CurrentObject->RemoveField(NewValuePair.Key)
993       Иначе
995         Объявляет — TSharedPtr<FJsonValue> CurrentField = CurrentObject->TryGetField(NewValuePair.Key);
996         Если (!CurrentField.IsValid())
998           Вызывает CurrentObject->SetField(NewValuePair.Key, NewValuePair.Value)
1000         Иначе
1002           Вызывает SetValueHelper(CurrentField, NewValuePair.Value, ParentField)
1009 Возвращает true
```

<a id="sym-1030778"></a>

## UE::SetValueHelper

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1012 · function

```
bool UE::SetValueHelper(TSharedPtr<FJsonValue> & CurrentValue,const TSharedPtr<FJsonValue> & NewValue,const TSharedPtr<FJsonValue> & ParentValue)
```

AST · строки 1012–1050

```
1014 Вызывает check(CurrentValue.IsValid())
1015 Вызывает check(NewValue.IsValid())
1017 Объявляет — EJson ValueType = NewValue->Type;
1019 Выбор ветви — switch (ValueType)
1021   Ветка EJson::Number
1022   Ветка EJson::Boolean
1023   Ветка EJson::String
1024     Если (CurrentValue->Type != ValueType)
1026       Возвращает false
1029     Записывает в CurrentValue значение NewValue
1030     Возвращает true
1032   Ветка EJson::Array
1033     Если (CurrentValue->Type != EJson::Object && CurrentValue->Type != EJson::Array)
1035       Возвращает false
1038     Возвращает SetArrayValueHelper(CurrentValue, NewValue->AsArray(), ParentValue)
1040   Ветка EJson::Object
1041     Если (CurrentValue->Type != EJson::Object)
1043       Возвращает false
1046     Возвращает SetObjectValueHelper(CurrentValue->AsObject(), NewValue->AsObject(), ParentValue)
1049 Возвращает false
```

<a id="sym-1030779"></a>

## UE::FJsonConfig::SetJsonValueInMerged

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1052 · function

```
bool UE::FJsonConfig::SetJsonValueInMerged(const FJsonPath & Path,const TSharedPtr<FJsonValue> & NewValue)
```

AST · строки 1052–1095

```
1054 Объявляет — TSharedPtr<FJsonObject>* CurrentObject = &MergedObject;
1056 Цикл — for (int32 Idx = 0; Idx < Path.Length() - 1; ++Idx)
1058   Объявляет — const FJsonPath::FPart& CurrentPart = Path[Idx];
1059   Объявляет — const TSharedPtr<FJsonValue> NextValue = FindPartInObject(*CurrentObject, CurrentPart);
1060   Если (!NextValue.IsValid() || !NextValue->TryGetObject(CurrentObject))
1063     Если (CurrentPart.Index == INDEX_NONE)
1066       Вызывает (*CurrentObject)->SetObjectField(Path[Idx].Name, MakeShared<FJsonObject>())
1068     Иначе
1071       Возвращает false
1076 Объявляет — const FJsonPath::FPart& LastPart = Path[Path.Length() - 1];
1078 Объявляет — TSharedPtr<FJsonValue> LastValue = FindPartInObject(*CurrentObject, LastPart);
1079 Если (!LastValue.IsValid())
1081   Если (LastPart.Index == INDEX_NONE)
1084     Вызывает (*CurrentObject)->SetField(LastPart.Name, NewValue)
1085     Возвращает true
1087   Иначе
1090     Возвращает false
1094 Возвращает SetValueHelper(LastValue, NewValue, TSharedPtr<FJsonValue>())
```

<a id="sym-1030780"></a>

## UE::FJsonConfig::SetJsonValueInOverride

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1097 · function

```
bool UE::FJsonConfig::SetJsonValueInOverride(const FJsonPath & Path,const TSharedPtr<FJsonValue> & NewValue,const TSharedPtr<FJsonValue> & PreviousValue,const TSharedPtr<FJsonValue> & ParentValue)
```

AST · строки 1097–1259

```
1099 Объявляет — TSharedPtr<FJsonObject>* CurrentObject = &OverrideObject;
1101 Цикл — for (int32 Idx = 0; Idx < Path.Length() - 1; ++Idx)
1103   Объявляет — const FJsonPath::FPart& CurrentPart = Path[Idx];
1104   Объявляет — const TSharedPtr<FJsonValue> NextValue = FindPartInObject(*CurrentObject, CurrentPart);
1105   Если (!NextValue.IsValid())
1108     Вызывает (*CurrentObject)->SetObjectField(CurrentPart.Name, MakeShared<FJsonObject>())
1110     Объявляет — TSharedPtr<FJsonValue> CreatedValue = (*CurrentObject)->TryGetField(CurrentPart.Name);
1111     Вызывает CreatedValue->TryGetObject(CurrentObject)
1113   Иначе
1113     Если (!NextValue->TryGetObject(CurrentObject))
1115       Объявляет — FString SubPath = Path.GetSubPath(Idx + 1).ToString();
1116       Вызывает ensureMsgf(false, TEXT("JSON value at \"%s\" not a JSON object in path: %s"), *SubPath, *Path.ToString())
1119   Если (CurrentPart.Index != INDEX_NONE)
1122     Вызывает ensureAlwaysMsgf(false, TEXT("The array in the middle of a path needs to be figured out..."))
1126 Объявляет — const FJsonPath::FPart& LastPart = Path[Path.Length() - 1];
1128 Объявляет — TSharedPtr<FJsonValue> LastValue = FindPartInObject(*CurrentObject, LastPart);
1129 Если (!LastValue.IsValid())
1133   Если (LastPart.Index == INDEX_NONE)
1136     Если (NewValue->Type == EJson::Object || NewValue->Type == EJson::Array)
1139       Объявляет — TSharedPtr<FJsonValue> CreatedValue = MakeShared<FJsonValueObject>(MakeShared<FJsonObject>());
1140       Вызывает (*CurrentObject)->SetField(LastPart.Name, CreatedValue)
1141       Вызывает SetValueHelper(CreatedValue, NewValue, ParentValue)
1143     Иначе
1145       Вызывает (*CurrentObject)->SetField(LastPart.Name, NewValue)
1148     Возвращает true
1150   Иначе
1150     Если (!PreviousValue.IsValid())
1153       Возвращает false
1155     Иначе
1158       Вызывает (*CurrentObject)->SetObjectField(LastPart.Name, MakeShared<FJsonObject>())
1162 Если (LastPart.Index != INDEX_NONE)
1165   Объявляет — TSharedPtr<FJsonValue> ArrayField = (*CurrentObject)->TryGetField(LastPart.Name);
1166   Вызывает check(ArrayField.IsValid())
1168   Объявляет — TArray<TSharedPtr<FJsonValue>>* ArrayValue = nullptr;
1169   Если (ArrayField->TryGetArray(ArrayValue))
1173     Если (ArrayValue->IsValidIndex(LastPart.Index))
1175       Записывает в (*ArrayValue)[LastPart.Index] значение NewValue
1176       Возвращает true
1180     Возвращает false
1183   Объявляет — TSharedPtr<FJsonObject>* ArrayObject = nullptr;
1184   Если (ArrayField->TryGetObject(ArrayObject))
1189     Объявляет — TSharedPtr<FJsonValue> SetField = (*ArrayObject)->TryGetField(TEXT("="));
1190     Объявляет — TArray<TSharedPtr<FJsonValue>>* SetContents = nullptr;
1191     Если (SetField.IsValid() && SetField->TryGetArray(SetContents))
1193       Если (SetContents->IsValidIndex(LastPart.Index))
1195         Записывает в (*SetContents)[LastPart.Index] значение NewValue
1196         Возвращает true
1200       Возвращает false
1204     Вызывает check(PreviousValue.IsValid())
1206     Объявляет — TSharedPtr<FJsonValue> RemoveField = (*ArrayObject)->TryGetField(TEXT("-"));
1207     Объявляет — TArray<TSharedPtr<FJsonValue>>* RemoveContents = nullptr;
1208     Если (RemoveField.IsValid() && RemoveField->TryGetArray(RemoveContents))
1210       Объявляет — TSharedPtr<FJsonValue> ExistingRemove = FindValueInArray(*RemoveContents, PreviousValue);
1211       Если (!ExistingRemove.IsValid())
1214         Вызывает RemoveContents->Add(PreviousValue)
1218       Вызывает RemoveValueFromArray(*RemoveContents, NewValue)
1220     Иначе
1223       Объявляет — TArray<TSharedPtr<FJsonValue>> NewRemoveContents;
1224       Вызывает NewRemoveContents.Add(PreviousValue)
1226       Вызывает (*ArrayObject)->SetArrayField(TEXT("-"), NewRemoveContents)
1230     Объявляет — TSharedPtr<FJsonValue> AddField = (*ArrayObject)->TryGetField(TEXT("+"));
1231     Объявляет — TArray<TSharedPtr<FJsonValue>>* AddContents = nullptr;
1232     Если (AddField.IsValid() && AddField->TryGetArray(AddContents))
1234       Объявляет — TSharedPtr<FJsonValue> ExistingAdd = FindValueInArray(*AddContents, NewValue);
1235       Если (!ExistingAdd.IsValid())
1238         Вызывает AddContents->Add(NewValue)
1242       Вызывает RemoveValueFromArray(*AddContents, PreviousValue)
1244     Иначе
1247       Объявляет — TArray<TSharedPtr<FJsonValue>> NewAddContents;
1248       Вызывает NewAddContents.Add(NewValue)
1250       Вызывает (*ArrayObject)->SetArrayField(TEXT("+"), NewAddContents)
1254   Возвращает true
1257 Вызывает check(LastValue)
1258 Возвращает SetValueHelper(LastValue, NewValue, ParentValue)
```

<a id="sym-1030781"></a>

## UE::FJsonConfig::RemoveJsonValueFromOverride

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1261 · function

```
bool UE::FJsonConfig::RemoveJsonValueFromOverride(const FJsonPath & Path,const TSharedPtr<FJsonValue> & CurrentValue)
```

AST · строки 1261–1348

```
1263 Объявляет — TSharedPtr<FJsonObject>* CurrentObject = &OverrideObject;
1265 Цикл — for (int32 Idx = 0; Idx < Path.Length() - 1; ++Idx)
1267   Объявляет — const TSharedPtr<FJsonValue> NextValue = FindPartInObject(*CurrentObject, Path[Idx]);
1268   Если (!NextValue.IsValid() || !NextValue->TryGetObject(CurrentObject))
1270     Возвращает false
1274 Объявляет — const FJsonPath::FPart& LastPart = Path[Path.Length() - 1];
1276 Если (LastPart.Index != INDEX_NONE)
1278   Объявляет — TSharedPtr<FJsonValue> ArrayField = (*CurrentObject)->TryGetField(LastPart.Name);
1279   Если (!ArrayField.IsValid())
1281     Возвращает false
1284   Объявляет — TArray<TSharedPtr<FJsonValue>>* ArrayPtr = nullptr;
1285   Если (ArrayField->TryGetArray(ArrayPtr))
1288     Вызывает RemoveValueFromArray(*ArrayPtr, CurrentValue)
1289     Возвращает true
1292   Объявляет — TSharedPtr<FJsonObject>* ArrayObject = nullptr;
1293   Если (ArrayField->TryGetObject(ArrayObject))
1296     Объявляет — TSharedPtr<FJsonValue> SetField = (*ArrayObject)->TryGetField(TEXT("="));
1297     Объявляет — TArray<TSharedPtr<FJsonValue>>* SetContents = nullptr;
1298     Если (SetField.IsValid() && SetField->TryGetArray(SetContents))
1300       Вызывает RemoveValueFromArray(*SetContents, CurrentValue)
1301       Возвращает true
1306     Объявляет — TSharedPtr<FJsonValue> AddField = (*ArrayObject)->TryGetField(TEXT("+"));
1307     Объявляет — TArray<TSharedPtr<FJsonValue>>* AddContents = nullptr;
1308     Если (AddField.IsValid() && AddField->TryGetArray(AddContents))
1310       Вызывает RemoveValueFromArray(*AddContents, CurrentValue)
1313       Если (AddContents->Num() == 0)
1315         Вызывает (*ArrayObject)->RemoveField(TEXT("+"))
1321     Объявляет — TSharedPtr<FJsonValue> ParentValue;
1322     Если (ParentConfig.IsValid())
1324       Если (ParentConfig->TryGetJsonValue(Path, ParentValue))
1326         Объявляет — TSharedPtr<FJsonValue> RemoveField = (*ArrayObject)->TryGetField(TEXT("-"));
1327         Объявляет — TArray<TSharedPtr<FJsonValue>>* RemoveContents = nullptr;
1328         Если (RemoveField.IsValid() && RemoveField->TryGetArray(RemoveContents))
1330           Вызывает RemoveValueFromArray(*RemoveContents, ParentValue)
1333           Если (RemoveContents->Num() == 0)
1335             Вызывает (*ArrayObject)->RemoveField(TEXT("-"))
1342   Возвращает true
1345 Вызывает (*CurrentObject)->RemoveField(LastPart.Name)
1347 Возвращает true
```

<a id="sym-1030782"></a>

## UE::ShouldAlwaysKeep

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1350 · function

```
bool UE::ShouldAlwaysKeep(const FJsonPath & Path)
```

AST · строки 1350–1370

```
1352 Объявляет — static const TCHAR* AlwaysKeep[] = { TEXT("$type") };
1357 Если (Path.Length() > 0)
1359   Объявляет — const FJsonPath::FPart& LastPart = Path[Path.Length() - 1];
1360   Перебор — for (const TCHAR* Key : AlwaysKeep)
1362     Если (LastPart.Name == Key)
1364       Возвращает true
1369 Возвращает false
```

<a id="sym-1030783"></a>

## UE::FJsonConfig::SetJsonValue

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1372 · function

```
bool UE::FJsonConfig::SetJsonValue(const FJsonPath & Path,const TSharedPtr<FJsonValue> & NewValue)
```

AST · строки 1372–1416

```
1374 Объявляет — TSharedPtr<FJsonValue> PreviousValue;
1375 Вызывает TryGetJsonValue(Path, PreviousValue)
1377 Объявляет — TSharedPtr<FJsonValue> MergedValue = FJsonValue::Duplicate(NewValue);
1378 Если (!SetJsonValueInMerged(Path, MergedValue))
1380   Возвращает false
1383 Объявляет — TSharedPtr<FJsonValue> ParentValue;
1387 Объявляет — bool bShouldRemove = false;
1388 Если (!ShouldAlwaysKeep(Path))
1390   Если (ParentConfig.IsValid())
1392     Если (ParentConfig->TryGetJsonValue(Path, ParentValue))
1394       Если (FJsonValue::CompareEqual(*ParentValue.Get(), *NewValue.Get()))
1397         Записывает в bShouldRemove значение true
1403 Если (bShouldRemove)
1405   Возвращает RemoveJsonValueFromOverride(Path, PreviousValue)
1408 Объявляет — TSharedPtr<FJsonValue> OverrideValue = FJsonValue::Duplicate(NewValue);
1409 Если (!SetJsonValueInOverride(Path, OverrideValue, PreviousValue, ParentValue))
1411   Возвращает false
1414 Вызывает OnConfigChanged.ExecuteIfBound()
1415 Возвращает true
```

<a id="sym-1030784"></a>

## UE::FJsonConfig::SetString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1418 · function

```
bool UE::FJsonConfig::SetString(const FJsonPath & Path,const FText & Value)
```

AST · строки 1418–1422

```
1420 Объявляет — TSharedPtr<FJsonValue> JsonValue = MakeShared<FJsonValueString>(Value.ToString());
1421 Возвращает SetJsonValue(Path, JsonValue)
```

<a id="sym-1030785"></a>

## UE::FJsonConfig::SetString

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1424 · function

```
bool UE::FJsonConfig::SetString(const FJsonPath & Path,FStringView Value)
```

AST · строки 1424–1428

```
1426 Объявляет — TSharedPtr<FJsonValue> JsonValue = MakeShared<FJsonValueString>(FString(Value));
1427 Возвращает SetJsonValue(Path, JsonValue)
```

<a id="sym-1030786"></a>

## UE::FJsonConfig::SetBool

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1430 · function

```
bool UE::FJsonConfig::SetBool(const FJsonPath & Path,bool Value)
```

AST · строки 1430–1434

```
1432 Объявляет — TSharedPtr<FJsonValue> JsonValue = MakeShared<FJsonValueBoolean>(Value);
1433 Возвращает SetJsonValue(Path, JsonValue)
```

<a id="sym-1030787"></a>

## UE::FJsonConfig::SetJsonObject

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1436 · function

```
bool UE::FJsonConfig::SetJsonObject(const FJsonPath & Path,const TSharedPtr<FJsonObject> & Object)
```

AST · строки 1436–1440

```
1438 Объявляет — TSharedPtr<FJsonValue> JsonValue = MakeShared<FJsonValueObject>(Object);
1439 Возвращает SetJsonValue(Path, JsonValue)
```

<a id="sym-1030788"></a>

## UE::FJsonConfig::SetJsonArray

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1442 · function

```
bool UE::FJsonConfig::SetJsonArray(const FJsonPath & Path,const TArray<TSharedPtr<FJsonValue>> & Array)
```

AST · строки 1442–1446

```
1444 Объявляет — TSharedPtr<FJsonValue> JsonValue = MakeShared<FJsonValueArray>(Array);
1445 Возвращает SetJsonValue(Path, JsonValue)
```

<a id="sym-1030789"></a>

## UE::FJsonConfig::HasOverride

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1448 · function

```
bool UE::FJsonConfig::HasOverride(const FJsonPath & Path) const
```

AST · строки 1448–1478

```
1450 Если (!IsValid())
1452   Возвращает false
1455 Если (!Path.IsValid())
1457   Возвращает false
1460 Объявляет — const TSharedPtr<FJsonObject>* CurrentObject = &OverrideObject;
1462 Цикл — for (int32 Idx = 0; Idx < Path.Length() - 1; ++Idx)
1464   Объявляет — const TSharedPtr<FJsonValue> NextValue = FindPartInObject(*CurrentObject, Path[Idx]);
1465   Если (!NextValue.IsValid() || !NextValue->TryGetObject(CurrentObject))
1467     Возвращает false
1471 Объявляет — const TSharedPtr<FJsonValue> LastValue = FindPartInObject(*CurrentObject, Path[Path.Length() - 1]);
1472 Если (!LastValue.IsValid())
1474   Возвращает false
1477 Возвращает true
```

<a id="sym-1030790"></a>

## UE::FJsonConfig::SetRootObject

Source/Editor/EditorConfig/Private/JsonConfig.cpp, строка 1480 · function

```
bool UE::FJsonConfig::SetRootObject(const TSharedPtr<FJsonObject> & Object)
```

AST · строки 1480–1512

```
1482 Если (!Object.IsValid())
1484   Возвращает false
1487 Объявляет — TArray<FJsonObject::FStringType> NewKeys;
1488 Вызывает Object->Values.GenerateKeyArray(NewKeys)
1490 Объявляет — TArray<FJsonObject::FStringType> ExistingKeys;
1491 Вызывает OverrideObject->Values.GenerateKeyArray(ExistingKeys)
1493 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : Object->Values)
1495   Объявляет — FJsonPath Path(Pair.Key);
1496   Вызывает SetJsonValue(Path, Pair.Value)
1500 Перебор — for (const FJsonObject::FStringType& Key : ExistingKeys)
1502   Если (!NewKeys.Contains(Key))
1504     Вызывает OverrideObject->RemoveField(FStringView(Key))
1508 Вызывает MergeThisWithParent()
1509 Вызывает OnConfigChanged.ExecuteIfBound()
1511 Возвращает true
```

<a id="sym-1030791"></a>

## FEditorConfigTestHelpers::AreJsonStringsEquivalent

Source/Editor/EditorConfig/Private/Tests/EditorConfigTestHelpers.cpp, строка 13 · function

```
bool FEditorConfigTestHelpers::AreJsonStringsEquivalent(const FString & Actual,const FString & Expected)
```

AST · строки 13–30

```
15 Объявляет — TSharedPtr<FJsonObject> ActualObject = MakeShared<FJsonObject>();
16 Объявляет — TSharedRef<FJsonStringReader> ActualReader = FJsonStringReader::Create(Actual);
17 Если (!FJsonSerializer::Deserialize(ActualReader.Get(), ActualObject))
19   Возвращает false
22 Объявляет — TSharedPtr<FJsonObject> ExpectedObject = MakeShared<FJsonObject>();
23 Объявляет — TSharedRef<FJsonStringReader> ExpectedReader = FJsonStringReader::Create(Expected);
24 Если (!FJsonSerializer::Deserialize(ExpectedReader.Get(), ExpectedObject))
26   Возвращает false
29 Возвращает FJsonValue::CompareEqual(FJsonValueObject(ActualObject), FJsonValueObject(ExpectedObject))
```

<a id="sym-1030792"></a>

## FEditorConfigTestHelpers::AreJsonStringsEquivalent

Source/Editor/EditorConfig/Private/Tests/EditorConfigTestHelpers.h, строка 10 · prototype

```
bool FEditorConfigTestHelpers::AreJsonStringsEquivalent(const FString & Actual,const FString & Expected)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030791)

Комментарий исходника

```
check that two serialized JSON objects are equivalent
```

<a id="sym-1030793"></a>

## FEditorConfigTestSimpleStruct::operator ==

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 13 · function

```
bool FEditorConfigTestSimpleStruct::operator ==(const FEditorConfigTestSimpleStruct & Other) const
```

AST · строки 13–20

```
15 Возвращает Bool == Other.Bool && Int == Other.Int && String == Other.String && Float == Other.Float && Array == Other.Array
```

<a id="sym-1030794"></a>

## FEditorConfigTestSimpleStruct::operator !=

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 22 · function

```
bool FEditorConfigTestSimpleStruct::operator !=(const FEditorConfigTestSimpleStruct & Other) const
```

AST · строки 22–25

```
24 Возвращает !(*this == Other)
```

<a id="sym-1030795"></a>

## FEditorConfigTestKey::operator ==

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 27 · function

```
bool FEditorConfigTestKey::operator ==(const FEditorConfigTestKey & Other) const
```

AST · строки 27–31

```
29 Возвращает Name == Other.Name && Number == Other.Number
```

<a id="sym-1030796"></a>

## FEditorConfigTestKey::operator !=

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 33 · function

```
bool FEditorConfigTestKey::operator !=(const FEditorConfigTestKey & Other) const
```

AST · строки 33–36

```
35 Возвращает !(*this == Other)
```

<a id="sym-1030797"></a>

## FEditorConfigTests_Save_EnumStruct::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 40 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Save_EnumStruct,"EditorConfig.Save.EnumStruct",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Save_EnumStruct::RunTest(const FString & Parameters)
```

AST · строки 40–72

```
42 Объявляет — FEditorConfigTestEnumStruct Actual;
43 Записывает в Actual.Before значение -1
44 Записывает в Actual.Enum значение EEditorConfigTestEnum::One
45 Записывает в Actual.After значение -1
47 Объявляет — FEditorConfig Config;
48 Вызывает Config.SetRootStruct(Actual, FEditorConfig::EPropertyFilter::All)
50 Объявляет — FString ActualString;
51 Если (!Config.SaveToString(ActualString))
53   Вызывает AddError("Failed to save to string.")
54   Возвращает false
57 Объявляет — const FString Expected = R"_JSON({ 
	"$type": "EditorConfigTestEnumStruct",
	"Before": -1,
	"Enum": "EEditorConfigTestEnum::One",
	"After": -1
})_JSON";
65 Если (!FEditorConfigTestHelpers::AreJsonStringsEquivalent(ActualString, Expected))
67   Вызывает AddError(FString::Printf(TEXT("Contents does not match. Expected:\n%s\n\nActual:\n%s"), *Expected, *ActualString))
68   Возвращает false
71 Возвращает true
```

<a id="sym-1030798"></a>

## FEditorConfigTests_Load_EnumStruct::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 76 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_EnumStruct,"EditorConfig.Load.EnumStruct",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_EnumStruct::RunTest(const FString & Parameters)
```

AST · строки 76–113

```
81 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestEnumStruct",
	"Before": -1,
	"Enum": "EEditorConfigTestEnum::One",
	"After": -1
})_JSON";
89 Объявляет — FEditorConfig Config;
90 Если (!Config.LoadFromString(Contents))
92   Вызывает AddError("Failed to load from string.")
93   Возвращает false
96 Объявляет — FEditorConfigTestEnumStruct Struct;
97 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
99   Вызывает AddError("Failed to load into struct.")
100   Возвращает false
103 Объявляет — FEditorConfigTestEnumStruct Comparison;
104 Записывает в Comparison.Before значение -1
105 Записывает в Comparison.Enum значение EEditorConfigTestEnum::One
106 Записывает в Comparison.After значение -1
108 Объявляет — bool bResult = true;
109 Обновляет bResult операцией &= с TestEqual(TEXT("SimpleStruct"), Struct.Before, Comparison.Before)
110 Обновляет bResult операцией &= с TestEqual(TEXT("SimpleStruct"), Struct.Enum, Comparison.Enum)
111 Обновляет bResult операцией &= с TestEqual(TEXT("SimpleStruct"), Struct.After, Comparison.After)
112 Возвращает bResult
```

<a id="sym-1030799"></a>

## FEditorConfigTests_Load_SimpleStruct_Empty::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 117 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_SimpleStruct_Empty,"EditorConfig.Load.SimpleStruct.Empty",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_SimpleStruct_Empty::RunTest(const FString & Parameters)
```

AST · строки 117–143

```
119 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleStruct"
})_JSON";
124 Объявляет — FEditorConfig Config;
125 Если (!Config.LoadFromString(Contents))
127   Вызывает AddError("Failed to load from string.")
128   Возвращает false
131 Объявляет — FEditorConfigTestSimpleStruct Struct;
132 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
134   Вызывает AddError("Failed to load into struct.")
135   Возвращает false
138 Объявляет — FEditorConfigTestSimpleStruct Comparison;
140 Объявляет — bool bResult = true;
141 Обновляет bResult операцией &= с TestEqual(TEXT("SimpleStruct"), Struct, Comparison)
142 Возвращает bResult
```

<a id="sym-1030800"></a>

## FEditorConfigTests_Load_SimpleStruct_All::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 147 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_SimpleStruct_All,"EditorConfig.Load.SimpleStruct.All",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_SimpleStruct_All::RunTest(const FString & Parameters)
```

AST · строки 147–180

```
149 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleStruct",
	"Bool": false,
	"Int": 42,
	"String": "foo",
	"Float": 21.0,
	"Array": [ "foo", "bar" ]
})_JSON";
159 Объявляет — FEditorConfig Config;
160 Если (!Config.LoadFromString(Contents))
162   Вызывает AddError("Failed to load from string.")
163   Возвращает false
166 Объявляет — FEditorConfigTestSimpleStruct Struct;
167 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
169   Вызывает AddError("Failed to load into struct.")
170   Возвращает false
173 Объявляет — bool bResult = true;
174 Обновляет bResult операцией &= с TestEqual(TEXT("Bool"), Struct.Bool, false)
175 Обновляет bResult операцией &= с TestEqual(TEXT("Int"), Struct.Int, 42)
176 Обновляет bResult операцией &= с TestEqual(TEXT("String"), Struct.String, TEXT("foo"))
177 Обновляет bResult операцией &= с TestEqual(TEXT("Float"), Struct.Float, 21.0f)
178 Обновляет bResult операцией &= с TestEqual(TEXT("Array"), Struct.Array, TArray<FString> { "foo", "bar"})
179 Возвращает bResult
```

<a id="sym-1030801"></a>

## FEditorConfigTests_Load_SimpleStruct_Partial::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 184 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_SimpleStruct_Partial,"EditorConfig.Load.SimpleStruct.All",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_SimpleStruct_Partial::RunTest(const FString & Parameters)
```

AST · строки 184–214

```
186 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleStruct",
	"String": "foo",
	"Array": [ "foo", "bar" ]
})_JSON";
193 Объявляет — FEditorConfig Config;
194 Если (!Config.LoadFromString(Contents))
196   Вызывает AddError("Failed to load from string.")
197   Возвращает false
200 Объявляет — FEditorConfigTestSimpleStruct Struct;
201 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
203   Вызывает AddError("Failed to load into struct.")
204   Возвращает false
207 Объявляет — bool bResult = true;
208 Обновляет bResult операцией &= с TestEqual(TEXT("Bool"), Struct.Bool, true)
209 Обновляет bResult операцией &= с TestEqual(TEXT("Int"), Struct.Int, 5)
210 Обновляет bResult операцией &= с TestEqual(TEXT("String"), Struct.String, TEXT("foo"))
211 Обновляет bResult операцией &= с TestEqual(TEXT("Float"), Struct.Float, 5.0f)
212 Обновляет bResult операцией &= с TestEqual(TEXT("Array"), Struct.Array, TArray<FString> { "foo", "bar"})
213 Возвращает bResult
```

<a id="sym-1030802"></a>

## FEditorConfigTests_Load_SimpleStruct_Filtered::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 218 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_SimpleStruct_Filtered,"EditorConfig.Load.SimpleStruct.All",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_SimpleStruct_Filtered::RunTest(const FString & Parameters)
```

AST · строки 218–251

```
220 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleStruct",
	"Bool": false,
	"Int": 42,
	"Float": 42,
	"String": "foo",
	"Array": [ "foo", "bar" ]
})_JSON";
230 Объявляет — FEditorConfig Config;
231 Если (!Config.LoadFromString(Contents))
233   Вызывает AddError("Failed to load from string.")
234   Возвращает false
237 Объявляет — FEditorConfigTestSimpleStruct Struct;
238 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::MetadataOnly))
240   Вызывает AddError("Failed to load into struct.")
241   Возвращает false
244 Объявляет — bool bResult = true;
245 Обновляет bResult операцией &= с TestEqual(TEXT("Bool"), Struct.Bool, true)
246 Обновляет bResult операцией &= с TestEqual(TEXT("Int"), Struct.Int, 5)
247 Обновляет bResult операцией &= с TestEqual(TEXT("String"), Struct.String, TEXT("foo"))
248 Обновляет bResult операцией &= с TestEqual(TEXT("Float"), Struct.Float, 5.0f)
249 Обновляет bResult операцией &= с TestEqual(TEXT("Array"), Struct.Array, TArray<FString> { "foo", "bar"})
250 Возвращает bResult
```

<a id="sym-1030803"></a>

## FEditorConfigTests_Load_ComplexArrayStruct::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 256 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_ComplexArrayStruct,"EditorConfig.Load.ComplexArray",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_ComplexArrayStruct::RunTest(const FString & Parameters)
```

AST · строки 256–295

```
258 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestComplexArray",
	"Array":
	[ 
		{
			"$type": "EditorConfigTestKey",
			"Name": "foo", 
			"Number": 42.0
		},
		{
			"$type": "EditorConfigTestKey"
		}
	]
})_JSON";
274 Объявляет — FEditorConfig Config;
275 Если (!Config.LoadFromString(Contents))
277   Вызывает AddError("Failed to load from string.")
278   Возвращает false
281 Объявляет — FEditorConfigTestComplexArray Struct;
282 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
284   Вызывает AddError("Failed to load into struct.")
285   Возвращает false
288 Объявляет — bool bResult = true;
289 Обновляет bResult операцией &= с TestEqual(TEXT("Count"), Struct.Array.Num(), 2)
290 Обновляет bResult операцией &= с TestEqual(TEXT("First.Name"), Struct.Array[0].Name, TEXT("foo"))
291 Обновляет bResult операцией &= с TestEqual(TEXT("First.Number"), Struct.Array[0].Number, 42.0)
292 Обновляет bResult операцией &= с TestEqual(TEXT("Second.Name"), Struct.Array[1].Name, TEXT(""))
293 Обновляет bResult операцией &= с TestEqual(TEXT("Second.Number"), Struct.Array[1].Number, 5.0)
294 Возвращает bResult
```

<a id="sym-1030804"></a>

## FEditorConfigTests_Load_SimpleSet::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 299 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_SimpleSet,"EditorConfig.Load.SimpleSet",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_SimpleSet::RunTest(const FString & Parameters)
```

AST · строки 299–326

```
301 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleSet",
	"Set": [ "foo", "bar", "foo" ]
})_JSON";
307 Объявляет — FEditorConfig Config;
308 Если (!Config.LoadFromString(Contents))
310   Вызывает AddError("Failed to load from string.")
311   Возвращает false
314 Объявляет — FEditorConfigTestSimpleSet Struct;
315 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
317   Вызывает AddError("Failed to load into struct.")
318   Возвращает false
321 Объявляет — bool bResult = true;
322 Обновляет bResult операцией &= с TestEqual(TEXT("Count"), Struct.Set.Num(), 2)
323 Обновляет bResult операцией &= с TestTrue(TEXT("First"), Struct.Set.Contains("foo"))
324 Обновляет bResult операцией &= с TestTrue(TEXT("Second"), Struct.Set.Contains("bar"))
325 Возвращает bResult
```

<a id="sym-1030805"></a>

## FEditorConfigTests_Load_ComplexSet::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 330 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_ComplexSet,"EditorConfig.Load.ComplexSet",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_ComplexSet::RunTest(const FString & Parameters)
```

AST · строки 330–383

```
332 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestComplexSet",
	"Set":
	[ 
		{
			"$type": "EditorConfigTestKey",
			"Name": "foo", 
			"Number": 42.0
		},
		{
			"$type": "EditorConfigTestKey"
		}
	]
})_JSON";
348 Объявляет — FEditorConfig Config;
349 Если (!Config.LoadFromString(Contents))
351   Вызывает AddError("Failed to load from string.")
352   Возвращает false
355 Объявляет — FEditorConfigTestComplexSet Struct;
356 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
358   Вызывает AddError("Failed to load into struct.")
359   Возвращает false
362 Объявляет — bool bResult = true;
363 Обновляет bResult операцией &= с TestEqual(TEXT("Count"), Struct.Set.Num(), 2)
365 Объявляет — int32 Index = 0;
366 Перебор — for (const FEditorConfigTestKey& Key : Struct.Set)
368   Если (Index == 0)
370     Обновляет bResult операцией &= с TestEqual(TEXT("First.Name"), Key.Name, TEXT("foo"))
371     Обновляет bResult операцией &= с TestEqual(TEXT("First.Number"), Key.Number, 42.0)
373   Иначе
373     Если (Index == 1)
375       Обновляет bResult операцией &= с TestEqual(TEXT("Second.Name"), Key.Name, TEXT(""))
376       Обновляет bResult операцией &= с TestEqual(TEXT("Second.Number"), Key.Number, 5.0)
379   Операция — ++Index
382 Возвращает bResult
```

<a id="sym-1030806"></a>

## FEditorConfigTests_Load_SimpleMap::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 388 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_SimpleMap,"EditorConfig.Load.SimpleMap",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_SimpleMap::RunTest(const FString & Parameters)
```

AST · строки 388–419

```
390 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleMap",
	"Map":
	{
		"foo": "one",
		"bar": "two"	
	}
})_JSON";
400 Объявляет — FEditorConfig Config;
401 Если (!Config.LoadFromString(Contents))
403   Вызывает AddError("Failed to load from string.")
404   Возвращает false
407 Объявляет — FEditorConfigTestSimpleMap Struct;
408 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
410   Вызывает AddError("Failed to load into struct.")
411   Возвращает false
414 Объявляет — bool bResult = true;
415 Обновляет bResult операцией &= с TestEqual(TEXT("Count"), Struct.Map.Num(), 2)
416 Обновляет bResult операцией &= с TestEqual(TEXT("First"), Struct.Map[TEXT("foo")], FString(TEXT("one")))
417 Обновляет bResult операцией &= с TestEqual(TEXT("Second"), Struct.Map[TEXT("bar")], FString(TEXT("two")))
418 Возвращает bResult
```

<a id="sym-1030807"></a>

## FEditorConfigTests_Load_ComplexMap::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 423 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_ComplexMap,"EditorConfig.Load.ComplexMap",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_ComplexMap::RunTest(const FString & Parameters)
```

AST · строки 423–500

```
425 Объявляет — const FString Contents = R"_JSON({ 
	"$type": "EditorConfigTestComplexMap",
	"Map":
	[
		{
			"$key":
			{
				"$type": "EditorConfigTestKey",
				"Name": "foo", 
				"Number": 42.0
			},
			"$value":
			{
				"$type": "EditorConfigTestKey",
				"Name": "one", 
				"Number": 1
			}
		},
		{
			"$key":
			{
				"$type": "EditorConfigTestKey",
				"Name": "bar"
			},
			"$value":
			{
				"$type": "EditorConfigTestKey",
				"Number": 2
			}
		}
	]
})_JSON";
459 Объявляет — FEditorConfig Config;
460 Если (!Config.LoadFromString(Contents))
462   Вызывает AddError("Failed to load from string.")
463   Возвращает false
466 Объявляет — FEditorConfigTestComplexMap Struct;
467 Если (!Config.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
469   Вызывает AddError("Failed to load into struct.")
470   Возвращает false
473 Объявляет — bool bResult = true;
474 Обновляет bResult операцией &= с TestEqual(TEXT("Count"), Struct.Map.Num(), 2)
476 Объявляет — int32 Index = 0;
477 Перебор — for (const TPair<FEditorConfigTestKey, FEditorConfigTestKey>& Pair : Struct.Map)
479   Если (Index == 0)
481     Обновляет bResult операцией &= с TestEqual(TEXT("First.Key.Name"), Pair.Key.Name, TEXT("foo"))
482     Обновляет bResult операцией &= с TestEqual(TEXT("First.Key.Number"), Pair.Key.Number, 42.0)
484     Обновляет bResult операцией &= с TestEqual(TEXT("First.Value.Name"), Pair.Value.Name, TEXT("one"))
485     Обновляет bResult операцией &= с TestEqual(TEXT("First.Value.Number"), Pair.Value.Number, 1.0)
487   Иначе
487     Если (Index == 1)
489       Обновляет bResult операцией &= с TestEqual(TEXT("Second.Key.Name"), Pair.Key.Name, TEXT("bar"))
490       Обновляет bResult операцией &= с TestEqual(TEXT("Second.Key.Number"), Pair.Key.Number, 5.0)
492       Обновляет bResult операцией &= с TestEqual(TEXT("Second.Value.Name"), Pair.Value.Name, TEXT(""))
493       Обновляет bResult операцией &= с TestEqual(TEXT("Second.Value.Number"), Pair.Value.Number, 2.0)
496   Операция — ++Index
499 Возвращает bResult
```

<a id="sym-1030808"></a>

## FEditorConfigTests_Load_MapWithOverride::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 504 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_MapWithOverride,"EditorConfig.Load.MapWithOverride",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_MapWithOverride::RunTest(const FString & Parameters)
```

AST · строки 504–574

```
506 Объявляет — const FString ParentContents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleKeyComplexValueMap",
	"Map":
	{
		"foo":
		{
			"$type": "EditorConfigTestKey",
			"Name": "one", 
			"Number": 1
		}
	}
})_JSON";
520 Объявляет — const FString ChildContents = R"_JSON({ 
	"$type": "EditorConfigTestSimpleKeyComplexValueMap",
	"Map":
	{
		"foo":
		{
			"Number": 42
		}
	}
})_JSON";
532 Объявляет — TSharedRef<FEditorConfig> ParentConfig = MakeShared<FEditorConfig>();
533 Если (!ParentConfig->LoadFromString(ParentContents))
535   Вызывает AddError("Failed to load from string.")
536   Возвращает false
539 Объявляет — FEditorConfig ChildConfig;
540 Если (!ChildConfig.LoadFromString(ChildContents))
542   Вызывает AddError("Failed to load from string.")
543   Возвращает false
546 Вызывает ChildConfig.SetParent(ParentConfig)
548 Объявляет — FEditorConfigTestSimpleKeyComplexValueMap Struct;
549 Если (!ChildConfig.TryGetRootStruct(Struct, FEditorConfig::EPropertyFilter::All))
551   Вызывает AddError("Failed to load into struct.")
552   Возвращает false
555 Объявляет — bool bResult = true;
556 Обновляет bResult операцией &= с TestEqual(TEXT("Count"), Struct.Map.Num(), 1)
558 Объявляет — FEditorConfigTestKey Value = Struct.Map[TEXT("foo")];
559 Обновляет bResult операцией &= с TestEqual(TEXT("Name"), Value.Name, TEXT("one"))
560 Обновляет bResult операцией &= с TestEqual(TEXT("Number"), Value.Number, 42.0)
562 Вызывает ChildConfig.SetRootStruct(Struct, FEditorConfig::EPropertyFilter::All)
564 Объявляет — FString Result;
565 Обновляет bResult операцией &= с ChildConfig.SaveToString(Result)
567 Если (!FEditorConfigTestHelpers::AreJsonStringsEquivalent(Result, ChildContents))
569   Вызывает AddError(FString::Printf(TEXT("Contents does not match. Expected:\n%s\n\nActual:\n%s"), *ChildContents, *Result))
570   Возвращает false
573 Возвращает bResult
```

<a id="sym-1030809"></a>

## FEditorConfigTests_Load_Object::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 578 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Load_Object,"EditorConfig.Load.Object",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Load_Object::RunTest(const FString & Parameters)
```

AST · строки 578–620

```
580 Объявляет — const FString Contents = R"_JSON({
	"$type": "EditorConfigTestObject",
	"Object": "StaticMesh'/Engine/BasicShapes/Cube.Cube'",
	"Struct": 
	{
		"$type": "EditorConfigTestSimpleStruct",
		"Bool": false,
		"Int": 42,
		"String": "foo",
		"Float": 21.0,
		"Array": [ "foo", "bar" ]
	},
	"Number": 42
})_JSON";
597 Объявляет — FEditorConfig Config;
598 Если (!Config.LoadFromString(Contents))
600   Вызывает AddError("Failed to load from string.")
601   Возвращает false
604 Объявляет — UEditorConfigTestObject* Object = NewObject<UEditorConfigTestObject>();
605 Если (!Config.TryGetRootUObject(Object, FEditorConfig::EPropertyFilter::All))
607   Вызывает AddError("Failed to load into object.")
608   Возвращает false
611 Объявляет — bool bResult = true;
612 Обновляет bResult операцией &= с TestTrue(TEXT("Object"), Object->Object != nullptr)
613 Обновляет bResult операцией &= с TestEqual(TEXT("Bool"), Object->Struct.Bool, false)
614 Обновляет bResult операцией &= с TestEqual(TEXT("Int"), Object->Struct.Int, 42)
615 Обновляет bResult операцией &= с TestEqual(TEXT("String"), Object->Struct.String, TEXT("foo"))
616 Обновляет bResult операцией &= с TestEqual(TEXT("Float"), Object->Struct.Float, 21.0f)
617 Обновляет bResult операцией &= с TestEqual(TEXT("Array"), Object->Struct.Array, TArray<FString> { "foo", "bar"})
618 Обновляет bResult операцией &= с TestEqual(TEXT("Number"), Object->Number, 42)
619 Возвращает bResult
```

<a id="sym-1030810"></a>

## FEditorConfigTests_Save_SimpleStruct_Empty::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 624 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Save_SimpleStruct_Empty,"EditorConfig.Save.SimpleStruct.Empty",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Save_SimpleStruct_Empty::RunTest(const FString & Parameters)
```

AST · строки 624–650

```
626 Объявляет — FEditorConfigTestSimpleStruct Struct;
628 Объявляет — FEditorConfig Config;
629 Вызывает Config.SetRootStruct(Struct, FEditorConfig::EPropertyFilter::All)
631 Объявляет — FString Result;
632 Если (!Config.SaveToString(Result))
634   Вызывает AddError("Failed to save config.")
635   Возвращает false
638 Объявляет — const FString Expected = R"_JSON({ 
	"$type": "EditorConfigTestSimpleStruct"
})_JSON";
643 Если (!FEditorConfigTestHelpers::AreJsonStringsEquivalent(Result, Expected))
645   Вызывает AddError(FString::Printf(TEXT("Contents does not match. Expected:\n%s\n\nActual:\n%s"), *Expected, *Result))
646   Возвращает false
649 Возвращает true
```

<a id="sym-1030811"></a>

## FEditorConfigTests_Save_SimpleStruct_Full::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 654 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Save_SimpleStruct_Full,"EditorConfig.Save.SimpleStruct.Full",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Save_SimpleStruct_Full::RunTest(const FString & Parameters)
```

AST · строки 654–696

```
656 Объявляет — FEditorConfigTestSimpleStruct Struct;
657 Записывает в Struct.Bool значение false
658 Записывает в Struct.Int значение 42
659 Записывает в Struct.String значение "foo"
660 Записывает в Struct.Float значение 21.0f
661 Записывает в Struct.Array значение TArray<FString>{ TEXT("foo"), TEXT("bar") }
663 Объявляет — FEditorConfig Config;
664 Вызывает Config.SetRootStruct(Struct, FEditorConfig::EPropertyFilter::All)
666 Объявляет — FString Result;
667 Если (!Config.SaveToString(Result))
669   Вызывает AddError("Failed to save config.")
670   Возвращает false
673 Объявляет — const FString Expected = R"_JSON({ 
	"$type": "EditorConfigTestSimpleStruct",
	"Bool": false,
	"Int": 42,
	"String": "foo",
	"Float": 21.0,
	"Array": 
	{
		"+": [
			"foo",
			"bar"
		]
	}
})_JSON";
689 Если (!FEditorConfigTestHelpers::AreJsonStringsEquivalent(Result, Expected))
691   Вызывает AddError(FString::Printf(TEXT("Contents does not match. Expected:\n%s\n\nActual:\n%s"), *Expected, *Result))
692   Возвращает false
695 Возвращает true
```

<a id="sym-1030812"></a>

## FEditorConfigTests_Save_Object_Full::RunTest

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.cpp, строка 700 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditorConfigTests_Save_Object_Full,"EditorConfig.Save.Object.Full",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditorConfigTests_Save_Object_Full::RunTest(const FString & Parameters)
```

AST · строки 700–756

```
702 Объявляет — UEditorConfigTestObject* Object = NewObject<UEditorConfigTestObject>();
703 Вызывает Object->AddToRoot()
705 Объявляет — UObject* Cube = StaticLoadObject(UStaticMesh::StaticClass(), nullptr, TEXT("StaticMesh'/Engine/BasicShapes/Cube.Cube'"));
706 Если (Cube == nullptr)
708   Вызывает AddError("Unable to find /Engine/BasicShapes/Cube.Cube")
709   Возвращает false
712 Записывает в Object->Object значение Cube
713 Записывает в Object->Number значение 42
714 Записывает в Object->Struct.Array значение TArray<FString>{ TEXT("foo"), TEXT("bar") }
715 Записывает в Object->Struct.Bool значение false
716 Записывает в Object->Struct.String значение TEXT("foo")
717 Записывает в Object->Struct.Int значение 42
718 Записывает в Object->Struct.Float значение 21
721 Объявляет — FEditorConfig Config;
722 Вызывает Config.SetRootUObject(Object, FEditorConfig::EPropertyFilter::All)
724 Объявляет — FString Result;
725 Если (!Config.SaveToString(Result))
727   Вызывает AddError("Failed to save config.")
728   Возвращает false
731 Объявляет — const FString Expected = R"_JSON({
	"$type": "EditorConfigTestObject",
	"Object": "/Script/Engine.StaticMesh'/Engine/BasicShapes/Cube.Cube'",
	"Struct": 
	{
		"$type": "EditorConfigTestSimpleStruct",
		"Bool": false,
		"Int": 42,
		"String": "foo",
		"Float": 21.0,
		"Array": [ "foo", "bar" ]
	},
	"Number": 42
})_JSON";
747 Если (!FEditorConfigTestHelpers::AreJsonStringsEquivalent(Result, Expected))
749   Вызывает AddError(FString::Printf(TEXT("Contents does not match. Expected:\n%s\n\nActual:\n%s"), *Expected, *Result))
750   Возвращает false
753 Вызывает Object->RemoveFromRoot()
755 Возвращает true
```

<a id="sym-1030813"></a>

## FEditorConfigTestSimpleStruct::operator ==

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.h, строка 63 · prototype

```
bool FEditorConfigTestSimpleStruct::operator ==(const FEditorConfigTestSimpleStruct & Other) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030793)

<a id="sym-1030814"></a>

## FEditorConfigTestSimpleStruct::operator !=

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.h, строка 64 · prototype

```
bool FEditorConfigTestSimpleStruct::operator !=(const FEditorConfigTestSimpleStruct & Other) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030794)

<a id="sym-1030815"></a>

## FEditorConfigTestKey::operator ==

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.h, строка 78 · prototype

```
bool FEditorConfigTestKey::operator ==(const FEditorConfigTestKey & Other) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030795)

<a id="sym-1030816"></a>

## FEditorConfigTestKey::operator !=

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.h, строка 79 · prototype

```
bool FEditorConfigTestKey::operator !=(const FEditorConfigTestKey & Other) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030796)

<a id="sym-1030817"></a>

## GetTypeHash

Source/Editor/EditorConfig/Private/Tests/EditorConfigTests.h, строка 82 · function

```
uint32 GetTypeHash(const FEditorConfigTestKey & Struct)
```

AST · строки 82–85

```
84 Возвращает HashCombine(GetTypeHash(Struct.Name), GetTypeHash(Struct.Number))
```

<a id="sym-1030818"></a>

## FJsonConfigTests_LoadBool::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadBool,"JsonConfig.Load.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadBool::RunTest(const FString & Parameters)
```

AST · строки 13–36

```
15 Объявляет — const FString Contents = R"_JSON({ 
	"Bool": true
}
)_JSON";
21 Объявляет — FJsonConfig Config;
22 Если (!Config.LoadFromString(Contents))
24   Возвращает false
27 Объявляет — bool Bool = false;
28 Если (!Config.TryGetBool(TEXT("Bool"), Bool))
30   Возвращает false
33 Вызывает TestEqual(TEXT("Bool"), Bool, true)
35 Возвращает true
```

<a id="sym-1030819"></a>

## FJsonConfigTests_LoadString::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 40 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadString,"JsonConfig.Load.String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadString::RunTest(const FString & Parameters)
```

AST · строки 40–66

```
42 Объявляет — const FString Contents = R"_JSON({ 
	"Foo": "Foo",
	"Bar": "Bar"
}
)_JSON";
49 Объявляет — FJsonConfig Config;
50 Если (!Config.LoadFromString(Contents))
52   Возвращает false
55 Объявляет — FString Foo, Bar;
56 Если (!Config.TryGetString(TEXT("Foo"), Foo) || !Config.TryGetString(TEXT("Bar"), Bar))
59   Возвращает false
62 Вызывает TestEqual(TEXT("Foo"), Foo, TEXT("Foo"))
63 Вызывает TestEqual(TEXT("Bar"), Bar, TEXT("Bar"))
65 Возвращает true
```

<a id="sym-1030820"></a>

## FJsonConfigTests_LoadNumber::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadNumber,"JsonConfig.Load.Number",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadNumber::RunTest(const FString & Parameters)
```

AST · строки 70–159

```
72 Объявляет — const FString Contents = R"_JSON({ 
	"Positive": 63,
	"Negative": -63,
	"PositiveFloat": 12.5,
	"NegativeFloat": -12.5
}
)_JSON";
81 Объявляет — FJsonConfig Config;
82 Если (!Config.LoadFromString(Contents))
84   Возвращает false
87 Объявляет — uint8 U8;
88 Объявляет — uint16 U16;
89 Объявляет — uint32 U32;
90 Объявляет — uint64 U64;
91 Объявляет — int8 I8;
92 Объявляет — int16 I16;
93 Объявляет — int32 I32;
94 Объявляет — int64 I64;
95 Объявляет — float Float = 0;
96 Объявляет — double Double = 0;
98 Если (!Config.TryGetNumber(TEXT("Positive"), U8) || !Config.TryGetNumber(TEXT("Positive"), U16) || !Config.TryGetNumber(TEXT("Positive"), U32) || !Config.TryGetNumber(TEXT("Positive"), U64) || !Config.TryGetNumber(TEXT("Positive"), I8) || !Config.TryGetNumber(TEXT("Positive"), I16) || !Config.TryGetNumber(TEXT("Positive"), I32) || !Config.TryGetNumber(TEXT("Positive"), I64) || !Config.TryGetNumber(TEXT("Positive"), Float) || !Config.TryGetNumber(TEXT("Positive"), Double))
109   Возвращает false
112 Вызывает TestEqual<uint8>(TEXT("U8"), U8, 63)
113 Вызывает TestEqual<uint16>(TEXT("U16"), U16, 63)
114 Вызывает TestEqual<uint32>(TEXT("U32"), U32, 63)
115 Вызывает TestEqual<uint64>(TEXT("U64"), U64, 63)
116 Вызывает TestEqual<int8>(TEXT("I8"), I8, 63)
117 Вызывает TestEqual<int16>(TEXT("I16"), I16, 63)
118 Вызывает TestEqual<int32>(TEXT("I32"), I32, 63)
119 Вызывает TestEqual<int64>(TEXT("I64"), I64, 63)
120 Вызывает TestEqual(TEXT("Float"), Float, 63.f)
121 Вызывает TestEqual(TEXT("Double"), Double, 63.0)
123 Если (!Config.TryGetNumber(TEXT("Negative"), I8) || !Config.TryGetNumber(TEXT("Negative"), I16) || !Config.TryGetNumber(TEXT("Negative"), I32) || !Config.TryGetNumber(TEXT("Negative"), I64) || !Config.TryGetNumber(TEXT("Negative"), Float) || !Config.TryGetNumber(TEXT("Negative"), Double))
130   Возвращает false
133 Вызывает TestEqual<int8>(TEXT("I8"), I8, -63)
134 Вызывает TestEqual<int16>(TEXT("I16"), I16, -63)
135 Вызывает TestEqual<int32>(TEXT("I32"), I32, -63)
136 Вызывает TestEqual<int64>(TEXT("I64"), I64, -63)
137 Вызывает TestEqual(TEXT("Float"), Float, -63.f)
138 Вызывает TestEqual(TEXT("Double"), Double, -63.0)
140 Если (!Config.TryGetNumber(TEXT("PositiveFloat"), Float) || !Config.TryGetNumber(TEXT("PositiveFloat"), Double))
143   Возвращает false
146 Вызывает TestEqual(TEXT("Float"), Float, 12.5f)
147 Вызывает TestEqual(TEXT("Double"), Double, 12.5)
149 Если (!Config.TryGetNumber(TEXT("NegativeFloat"), Float) || !Config.TryGetNumber(TEXT("NegativeFloat"), Double))
152   Возвращает false
155 Вызывает TestEqual(TEXT("Float"), Float, -12.5f)
156 Вызывает TestEqual(TEXT("Double"), Double, -12.5)
158 Возвращает true
```

<a id="sym-1030821"></a>

## FJsonConfigTests_LoadArrayBool::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 163 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadArrayBool,"JsonConfig.Load.Array.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadArrayBool::RunTest(const FString & Parameters)
```

AST · строки 163–195

```
165 Объявляет — const FString Contents = R"_JSON({ 
	"Array": [true, false, true]
}
)_JSON";
171 Объявляет — FJsonConfig Config;
172 Если (!Config.LoadFromString(Contents))
174   Возвращает false
177 Объявляет — TArray<bool> Array;
178 Если (!Config.TryGetArray(TEXT("Array"), Array))
180   Возвращает false
183 Вызывает TestEqual(TEXT("Size"), Array.Num(), 3)
184 Вызывает TestEqual(TEXT("Contents"), Array, TArray<bool> { true, false, true })
186 Объявляет — bool At1;
187 Если (!Config.TryGetBool(TEXT("Array[1]"), At1))
189   Возвращает false
192 Вызывает TestFalse(TEXT("Indexed"), At1)
194 Возвращает true
```

<a id="sym-1030822"></a>

## FJsonConfigTests_LoadArraySetBool::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 199 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadArraySetBool,"JsonConfig.Load.Array.Set.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadArraySetBool::RunTest(const FString & Parameters)
```

AST · строки 199–226

```
201 Объявляет — const FString Contents = R"_JSON({ 
	"Array": 
	{
		"=": [true, false, true]
	}
}
)_JSON";
210 Объявляет — FJsonConfig Config;
211 Если (!Config.LoadFromString(Contents))
213   Возвращает false
216 Объявляет — TArray<bool> Array;
217 Если (!Config.TryGetArray(TEXT("Array"), Array))
219   Возвращает false
222 Вызывает TestEqual(TEXT("Size"), Array.Num(), 3)
223 Вызывает TestEqual(TEXT("Contents"), Array, TArray<bool> { true, false, true })
225 Возвращает true
```

<a id="sym-1030823"></a>

## FJsonConfigTests_LoadArrayAddBool::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadArrayAddBool,"JsonConfig.Load.Array.Add.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadArrayAddBool::RunTest(const FString & Parameters)
```

AST · строки 230–256

```
232 Объявляет — const FString Contents = R"_JSON({ 
	"Array": 
	{
		"+": [true, false, true]
	}
}
)_JSON";
241 Объявляет — FJsonConfig Config;
242 Если (!Config.LoadFromString(Contents))
244   Возвращает false
247 Объявляет — TArray<bool> Array;
248 Если (!Config.TryGetArray(TEXT("Array"), Array))
250   Возвращает false
253 Вызывает TestEqual(TEXT("Size"), Array.Num(), 3)
254 Вызывает TestEqual(TEXT("Contents"), Array, TArray<bool> { true, false, true })
255 Возвращает true
```

<a id="sym-1030824"></a>

## FJsonConfigTests_LoadNestedObjects::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 260 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadNestedObjects,"JsonConfig.Load.Objects.Nested",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadNestedObjects::RunTest(const FString & Parameters)
```

AST · строки 260–305

```
262 Объявляет — const FString Contents = R"_JSON({ 
	"Top": 
	{
		"Nested":
		{
			"Property": "Foo"
		}
	}
}
)_JSON";
274 Объявляет — FJsonConfig Config;
275 Если (!Config.LoadFromString(Contents))
277   Возвращает false
280 Объявляет — TSharedPtr<FJsonObject> Top;
281 Если (!Config.TryGetJsonObject(TEXT("Top"), Top))
283   Возвращает false
286 Вызывает TestEqual("Top", Top->Values.Num(), 1)
288 Объявляет — TSharedPtr<FJsonObject> Nested;
289 Если (!Config.TryGetJsonObject(TEXT("Top.Nested"), Nested))
291   Возвращает false
294 Вызывает TestEqual(TEXT("Nested"), Top->Values[FJsonObject::FStringType(TEXT("Nested"))]->AsObject(), Nested)
296 Объявляет — FString Property;
297 Если (!Config.TryGetString(TEXT("Top.Nested.Property"), Property))
299   Возвращает false
302 Вызывает TestEqual(TEXT("Property"), Property, TEXT("Foo"))
304 Возвращает true
```

<a id="sym-1030825"></a>

## FJsonConfigTests_LoadMapNumericKey::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 309 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadMapNumericKey,"JsonConfig.Load.Map.NumericKey",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadMapNumericKey::RunTest(const FString & Parameters)
```

AST · строки 309–340

```
311 Объявляет — const FString Contents = R"_JSON({ 
	"Map":
	[
		{
			"$key": 5,
			"$value": "Foo"
		},
		{
			"$key": 10,
			"$value": "Bar"
		}
	]
}
)_JSON";
327 Объявляет — FJsonConfig Config;
328 Если (!Config.LoadFromString(Contents))
330   Возвращает false
333 Объявляет — TArray<FJsonValuePair> Map;
334 Если (!Config.TryGetMap(TEXT("Map"), Map))
336   Возвращает false
339 Возвращает true
```

<a id="sym-1030826"></a>

## FJsonConfigTests_LoadHierarchicalBool::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 344 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalBool,"JsonConfig.Load.Hierarchical.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalBool::RunTest(const FString & Parameters)
```

AST · строки 344–405

```
346 Объявляет — const FString ParentContents = R"_JSON({ 
	"Bool": true
}
)_JSON";
352 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
353 Если (!ParentConfig->LoadFromString(ParentContents))
355   Возвращает false
358 Объявляет — bool Value;
359 Если (!ParentConfig->TryGetBool(TEXT("Bool"), Value))
361   Возвращает false
364 Вызывает TestEqual("Parent Value", Value, true)
366 Объявляет — const FString ChildContents = R"_JSON({ 
	"Bool": false
}
)_JSON";
372 Объявляет — FJsonConfig ChildConfig;
373 Вызывает ChildConfig.SetParent(ParentConfig)
375 Если (!ChildConfig.TryGetBool(TEXT("Bool"), Value))
377   Возвращает false
380 Вызывает TestEqual("Inherited Value", Value, true)
382 Если (!ChildConfig.LoadFromString(ChildContents))
384   Возвращает false
387 Если (!ChildConfig.TryGetBool(TEXT("Bool"), Value))
389   Возвращает false
392 Вызывает TestEqual("Child Value", Value, false)
395 Вызывает ChildConfig.SetParent(ParentConfig)
397 Если (!ChildConfig.TryGetBool(TEXT("Bool"), Value))
399   Возвращает false
402 Вызывает TestEqual("Reparented Value", Value, false)
404 Возвращает true
```

<a id="sym-1030827"></a>

## FJsonConfigTests_LoadHierarchicalString::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 409 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalString,"JsonConfig.Load.Hierarchical.String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalString::RunTest(const FString & Parameters)
```

AST · строки 409–460

```
411 Объявляет — const FString ParentContents = R"_JSON({ 
	"String": "Foo"
}
)_JSON";
417 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
418 Если (!ParentConfig->LoadFromString(ParentContents))
420   Возвращает false
423 Объявляет — FString String;
424 Если (!ParentConfig->TryGetString(TEXT("String"), String))
426   Возвращает false
429 Вызывает TestEqual("Parent Value", String, TEXT("Foo"))
431 Объявляет — const FString ChildContents = R"_JSON({ 
	"String": "Bar"
}
)_JSON";
437 Объявляет — FJsonConfig ChildConfig;
438 Вызывает ChildConfig.SetParent(ParentConfig)
440 Если (!ChildConfig.TryGetString(TEXT("String"), String))
442   Возвращает false
445 Вызывает TestEqual("Inherited Value", String, TEXT("Foo"))
447 Если (!ChildConfig.LoadFromString(ChildContents))
449   Возвращает false
452 Если (!ChildConfig.TryGetString(TEXT("String"), String))
454   Возвращает false
457 Вызывает TestEqual("Child Value", String, TEXT("Bar"))
459 Возвращает true
```

<a id="sym-1030828"></a>

## FJsonConfigTests_LoadHierarchicalObject::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 464 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalObject,"JsonConfig.Load.Hierarchical.Object",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalObject::RunTest(const FString & Parameters)
```

AST · строки 464–552

```
466 Объявляет — const FString ParentContents = R"_JSON({ 
	"Object":
	{
		"Number": 1,
		"OldString": "Foo"
	}
}
)_JSON";
476 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
477 Если (!ParentConfig->LoadFromString(ParentContents))
479   Возвращает false
482 Объявляет — int32 Int;
483 Если (!ParentConfig->TryGetNumber(TEXT("Object.Number"), Int))
485   Возвращает false
488 Вызывает TestEqual("Parent Number", Int, 1)
490 Объявляет — FString OldString;
491 Если (!ParentConfig->TryGetString(TEXT("Object.OldString"), OldString))
493   Возвращает false
497 Объявляет — FString NewString;
498 Если (ParentConfig->TryGetString(TEXT("Object.NewString"), NewString))
500   Возвращает false
503 Вызывает TestEqual("Parent Old String", OldString, TEXT("Foo"))
505 Объявляет — const FString ChildContents = R"_JSON({ 
	"Object":
	{
		"Number": 5,
		"NewString": "Bar"
	}
}
)_JSON";
515 Объявляет — FJsonConfig ChildConfig;
516 Вызывает ChildConfig.SetParent(ParentConfig)
518 Если (!ChildConfig.TryGetNumber(TEXT("Object.Number"), Int))
520   Возвращает false
523 Вызывает TestEqual("Inherited Int", Int, 1)
525 Если (!ChildConfig.LoadFromString(ChildContents))
527   Возвращает false
530 Если (!ChildConfig.TryGetNumber(TEXT("Object.Number"), Int))
532   Возвращает false
535 Вызывает TestEqual("Child Int", Int, 5)
537 Если (!ChildConfig.TryGetString(TEXT("Object.OldString"), OldString))
539   Возвращает false
542 Вызывает TestEqual("Child Old String", OldString, TEXT("Foo"))
544 Если (!ChildConfig.TryGetString(TEXT("Object.NewString"), NewString))
546   Возвращает false
549 Вызывает TestEqual("Child New String", NewString, TEXT("Bar"))
551 Возвращает true
```

<a id="sym-1030829"></a>

## FJsonConfigTests_LoadHierarchicalMapStringKeyRemove::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 557 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalMapStringKeyRemove,"JsonConfig.Load.Hierarchical.Map.StringKey.Remove",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalMapStringKeyRemove::RunTest(const FString & Parameters)
```

AST · строки 557–639

```
559 Объявляет — const FString ParentContents = R"_JSON({ 
	"Map":
	[
		{
			"$key": "Foo",
			"$value": true
		},
		{
			"$key": "Bar",
			"$value": true
		}
	]
}
)_JSON";
575 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
576 Если (!ParentConfig->LoadFromString(ParentContents))
578   Возвращает false
581 Объявляет — TArray<FJsonValuePair> Map;
582 Если (!ParentConfig->TryGetMap(TEXT("Map"), Map))
584   Возвращает false
587 Вызывает TestEqual(TEXT("Parent Map Size"), Map.Num(), 2)
589 Объявляет — FString Key = Map[0].Key->AsString();
590 Вызывает TestEqual(TEXT("Parent Map Key"), Key, TEXT("Foo"))
592 Объявляет — bool Value = Map[0].Value->AsBool();
593 Вызывает TestEqual(TEXT("Parent Map Value"), Value, true)
595 Записывает в Key значение Map[1].Key->AsString()
596 Вызывает TestEqual(TEXT("Parent Map Key"), Key, TEXT("Bar"))
598 Записывает в Value значение Map[1].Value->AsBool()
599 Вызывает TestEqual(TEXT("Parent Map Value"), Value, true)
601 Объявляет — const FString ChildContents = R"_JSON({ 
	"Map":
	{
		"-":
		[
			"Foo"
		]
	}
}
)_JSON";
613 Объявляет — FJsonConfig ChildConfig;
614 Если (!ChildConfig.LoadFromString(ChildContents))
616   Возвращает false
619 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
621   Возвращает false
624 Вызывает TestEqual(TEXT("Child Map Size"), Map.Num(), 0)
626 Вызывает ChildConfig.SetParent(ParentConfig)
628 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
630   Возвращает false
633 Вызывает TestEqual(TEXT("Inherited Map Size"), Map.Num(), 1)
635 Вызывает TestEqual(TEXT("Inherited Map Key"), Map[0].Key->AsString(), TEXT("Bar"))
636 Вызывает TestEqual(TEXT("Inherited Map Value"), Map[0].Value->AsBool(), true)
638 Возвращает true
```

<a id="sym-1030830"></a>

## FJsonConfigTests_LoadHierarchicalMapNumericKeyAdd::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 643 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalMapNumericKeyAdd,"JsonConfig.Load.Hierarchical.Map.NumericKey.Add",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalMapNumericKeyAdd::RunTest(const FString & Parameters)
```

AST · строки 643–752

```
645 Объявляет — const FString ParentContents = R"_JSON({ 
	"Map":
	[
		{
			"$key": 5,
			"$value": "Foo"
		},
		{
			"$key": 20,
			"$value": "Removed"
		}
	]
}
)_JSON";
661 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
662 Если (!ParentConfig->LoadFromString(ParentContents))
664   Возвращает false
667 Объявляет — TArray<FJsonValuePair> Map;
668 Если (!ParentConfig->TryGetMap(TEXT("Map"), Map))
670   Возвращает false
673 Вызывает TestEqual("Parent Map Size", Map.Num(), 2)
675 Объявляет — double Key = Map[0].Key->AsNumber();
676 Вызывает TestEqual("Parent Map Key", Key, 5.0)
678 Объявляет — FString Value = Map[0].Value->AsString();
679 Вызывает TestEqual("Parent Map Value", Value, TEXT("Foo"))
681 Записывает в Key значение Map[1].Key->AsNumber()
682 Вызывает TestEqual("Parent Map Key", Key, 20.0)
684 Записывает в Value значение Map[1].Value->AsString()
685 Вызывает TestEqual("Parent Map Value", Value, TEXT("Removed"))
687 Объявляет — const FString ChildContents = R"_JSON({ 
	"Map":
	{
		"+":
		[
			{
				"$key": 10,
				"$value": "Bar"
			}
		],
		"-":
		[
			{
				"$key": 20
			}
		]
	}
}
)_JSON";
708 Объявляет — FJsonConfig ChildConfig;
709 Если (!ChildConfig.LoadFromString(ChildContents))
711   Возвращает false
714 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
716   Возвращает false
719 Вызывает TestEqual("Child Map Size", Map.Num(), 1)
721 Вызывает ChildConfig.SetParent(ParentConfig)
723 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
725   Возвращает false
728 Вызывает TestEqual("Inherited Map Size", Map.Num(), 2)
730 Перебор — for (const FJsonValuePair& Pair : Map)
732   Записывает в Key значение Pair.Key->AsNumber()
733   Объявляет — FString Expected;
734   Если (Key == 5.0)
736     Записывает в Expected значение TEXT("Foo")
738   Иначе
738     Если (Key == 10.0)
740       Записывает в Expected значение TEXT("Bar")
742     Иначе
744       Вызывает checkf(false, TEXT("Invalid key found in JSON map."))
747   Записывает в Value значение Pair.Value->AsString()
748   Вызывает TestEqual("Inherited Map Value", Value, Expected)
751 Возвращает true
```

<a id="sym-1030831"></a>

## FJsonConfigTests_LoadHierarchicalMapObjectKeyAdd::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 756 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalMapObjectKeyAdd,"JsonConfig.Load.Hierarchical.Map.ObjectKey.Add",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalMapObjectKeyAdd::RunTest(const FString & Parameters)
```

AST · строки 756–889

```
758 Объявляет — const FString ParentContents = R"_JSON({ 
	"Map":
	[
		{
			"$key": 
			{
				"Key": "Foo"
			},
			"$value": "Foo"
		}
	]
}
)_JSON";
773 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
774 Если (!ParentConfig->LoadFromString(ParentContents))
776   Возвращает false
779 Объявляет — TArray<FJsonValuePair> Map;
780 Если (!ParentConfig->TryGetMap(TEXT("Map"), Map))
782   Возвращает false
785 Вызывает TestEqual("Parent Map Size", Map.Num(), 1)
787 Объявляет — TSharedPtr<FJsonObject> KeyObject = Map[0].Key->AsObject();
788 Объявляет — FString KeyString = KeyObject->GetStringField(TEXT("Key"));
789 Вызывает TestEqual("Parent Map Key", KeyString, TEXT("Foo"))
791 Вызывает TestEqual("Parent Map Value", Map[0].Value->AsString(), TEXT("Foo"))
793 Объявляет — const FString ChildContents = R"_JSON({ 
	"Map":
	{
		"+":
		[
			{
				"$key": 
				{
					"Key": "Bar"
				},
				"$value": "Bar"
			}
		]
	}
}
)_JSON";
811 Объявляет — FJsonConfig ChildConfig;
812 Если (!ChildConfig.LoadFromString(ChildContents))
814   Возвращает false
817 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
819   Возвращает false
822 Вызывает TestEqual("Child Map Size", Map.Num(), 1)
824 Вызывает ChildConfig.SetParent(ParentConfig)
826 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
828   Возвращает false
831 Вызывает TestEqual("Inherited Map Size", Map.Num(), 2)
833 Записывает в KeyObject значение Map[0].Key->AsObject()
834 Записывает в KeyString значение KeyObject->GetStringField(TEXT("Key"))
835 Вызывает TestEqual("Inherited Map Key", KeyString, TEXT("Foo"))
836 Вызывает TestEqual("Inherited Map Value", Map[0].Value->AsString(), TEXT("Foo"))
838 Записывает в KeyObject значение Map[1].Key->AsObject()
839 Записывает в KeyString значение KeyObject->GetStringField(TEXT("Key"))
840 Вызывает TestEqual("Inherited Map Key", KeyString, TEXT("Bar"))
841 Вызывает TestEqual("Inherited Map Value", Map[1].Value->AsString(), TEXT("Bar"))
844 Объявляет — const FString OverrideContents = R"_JSON({ 
	"Map":
	{
		"+":
		[
			{
				"$key": 
				{
					"Key": "Foo"
				},
				"$value": "Overridden"
			}
		]
	}
}
)_JSON";
862 Если (!ChildConfig.LoadFromString(OverrideContents))
864   Возвращает false
867 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
869   Возвращает false
872 Вызывает TestEqual("Child Map Size", Map.Num(), 1)
874 Вызывает ChildConfig.SetParent(ParentConfig)
876 Если (!ChildConfig.TryGetMap(TEXT("Map"), Map))
878   Возвращает false
881 Вызывает TestEqual("Inherited Map Size", Map.Num(), 1)
883 Записывает в KeyObject значение Map[0].Key->AsObject()
884 Записывает в KeyString значение KeyObject->GetStringField(TEXT("Key"))
885 Вызывает TestEqual("Inherited Map Key", KeyString, TEXT("Foo"))
886 Вызывает TestEqual("Inherited Map Value", Map[0].Value->AsString(), TEXT("Overridden"))
888 Возвращает true
```

<a id="sym-1030832"></a>

## FJsonConfigTests_LoadHierarchicalMapObjectKeyRemove::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 894 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_LoadHierarchicalMapObjectKeyRemove,"JsonConfig.Load.Hierarchical.Map.ObjectKey.Remove",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_LoadHierarchicalMapObjectKeyRemove::RunTest(const FString & Parameters)
```

AST · строки 894–969

```
896 Объявляет — const FString ParentContents = R"_JSON({ 
	"Map":
	[
		{
			"$key": 
			{
				"Key": "Foo"
			},
			"$value": "Foo"
		},
		{
			"$key": 
			{
				"Key": "Bar"
			},
			"$value": "Bar"
		}
	]
}
)_JSON";
918 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
919 Если (!ParentConfig->LoadFromString(ParentContents))
921   Возвращает false
924 Объявляет — TArray<FJsonValuePair> Map;
925 Если (!ParentConfig->TryGetMap(TEXT("Map"), Map))
927   Возвращает false
930 Вызывает TestEqual("Parent Map Size", Map.Num(), 2)
932 Объявляет — const FString ChildContents = R"_JSON({ 
	"Map":
	{
		"-":
		[
			{
				"$key": 
				{
					"Key": "Bar"
				}
			}
		]
	}
}
)_JSON";
949 Объявляет — TSharedRef<FJsonConfig> ChildConfig = MakeShared<FJsonConfig>();
950 Если (!ChildConfig->LoadFromString(ChildContents))
952   Возвращает false
955 Вызывает ChildConfig->SetParent(ParentConfig)
957 Если (!ChildConfig->TryGetMap(TEXT("Map"), Map))
959   Возвращает false
962 Вызывает TestEqual("Child Map Size", Map.Num(), 1)
964 Объявляет — TSharedPtr<FJsonObject> KeyObject = Map[0].Key->AsObject();
965 Объявляет — FString KeyString = KeyObject->GetStringField(TEXT("Key"));
966 Вызывает TestEqual("Child Map Key", KeyString, TEXT("Foo"))
968 Возвращает true
```

<a id="sym-1030833"></a>

## SetAndCheckNumber

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 974 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_SetNumber,"JsonConfig.Set.Number.Simple",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void SetAndCheckNumber(FJsonConfig & Config,T Value)
```

AST · строки 974–981

```
976 Вызывает Config.SetNumber(TEXT("Foo"), Value)
978 Объявляет — T Actual;
979 Вызывает ensureAlways(Config.TryGetNumber(TEXT("Foo"), Actual))
980 Вызывает ensureAlways(Value == Actual)
```

<a id="sym-1030834"></a>

## FJsonConfigTests_SetNumber::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 983 · function

```
bool FJsonConfigTests_SetNumber::RunTest(const FString & Parameters)
```

AST · строки 983–1003

```
985 Объявляет — FJsonConfig Config;
988 Вызывает SetAndCheckNumber(Config, (uint8) 1)
989 Вызывает SetAndCheckNumber(Config, (uint16) 2)
990 Вызывает SetAndCheckNumber(Config, (uint32) 3)
991 Вызывает SetAndCheckNumber(Config, (uint64) 4)
992 Вызывает SetAndCheckNumber(Config, (int8) 5)
993 Вызывает SetAndCheckNumber(Config, (int16) 6)
994 Вызывает SetAndCheckNumber(Config, (int32) 7)
995 Вызывает SetAndCheckNumber(Config, (int64) 8)
996 Вызывает SetAndCheckNumber(Config, (float) 9)
997 Вызывает SetAndCheckNumber(Config, (double) 10)
1002 Возвращает true
```

<a id="sym-1030835"></a>

## FJsonConfigTests_SetNumberInArray::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 1007 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_SetNumberInArray,"JsonConfig.Set.Number.InArray",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_SetNumberInArray::RunTest(const FString & Parameters)
```

AST · строки 1007–1119

```
1009 Объявляет — const FString ParentContents = R"_JSON({
	"Array": [ 1, 2, 3 ]
})_JSON";
1014 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
1015 Если (!ParentConfig->LoadFromString(ParentContents))
1017   Возвращает false
1020 Объявляет — FJsonConfig ChildConfig;
1021 Вызывает ChildConfig.SetParent(ParentConfig)
1023 Объявляет — TArray<int32> Array;
1024 Если (!ChildConfig.TryGetArray(TEXT("Array"), Array))
1026   Возвращает false
1029 Вызывает TestEqual(TEXT("Before Set"), Array[0], 1)
1030 Вызывает TestEqual(TEXT("Before Set"), Array[1], 2)
1031 Вызывает TestEqual(TEXT("Before Set"), Array[2], 3)
1033 Вызывает ChildConfig.SetNumber(TEXT("Array[0]"), 4)
1035 Если (!ChildConfig.TryGetArray(TEXT("Array"), Array))
1037   Возвращает false
1041 Вызывает TestEqual(TEXT("After Set"), Array[0], 4)
1042 Вызывает TestEqual(TEXT("After Set"), Array[1], 2)
1043 Вызывает TestEqual(TEXT("After Set"), Array[2], 3)
1045 Объявляет — FString OverrideString;
1046 Вызывает ChildConfig.SaveToString(OverrideString)
1048 Объявляет — const FString ExpectedOverrideString1 = R"_JSON({
	"Array":
	{
		"+": [ 4 ],
		"-": [ 1 ]
	}
})_JSON";
1057 Если (!TestTrue(TEXT("Serialized"), FEditorConfigTestHelpers::AreJsonStringsEquivalent(OverrideString, ExpectedOverrideString1)))
1059   Возвращает false
1064 Вызывает ChildConfig.SetNumber(TEXT("Array[1]"), 5)
1066 Если (!ChildConfig.TryGetArray(TEXT("Array"), Array))
1068   Возвращает false
1071 Вызывает TestEqual(TEXT("After Set"), Array[0], 4)
1072 Вызывает TestEqual(TEXT("After Set"), Array[1], 5)
1073 Вызывает TestEqual(TEXT("After Set"), Array[2], 3)
1075 Вызывает ChildConfig.SaveToString(OverrideString)
1077 Объявляет — const FString ExpectedOverrideString2 = R"_JSON({
	"Array":
	{
		"+": [ 4, 5 ],
		"-": [ 1, 2 ]
	}
})_JSON";
1086 Если (!TestTrue(TEXT("Serialized"), FEditorConfigTestHelpers::AreJsonStringsEquivalent(OverrideString, ExpectedOverrideString2)))
1088   Возвращает false
1091 Вызывает ChildConfig.SetNumber(TEXT("Array[0]"), 1)
1093 Если (!ChildConfig.TryGetArray(TEXT("Array"), Array))
1095   Возвращает false
1098 Вызывает TestEqual(TEXT("After Set"), Array[0], 1)
1099 Вызывает TestEqual(TEXT("After Set"), Array[1], 5)
1100 Вызывает TestEqual(TEXT("After Set"), Array[2], 3)
1102 Вызывает ChildConfig.SaveToString(OverrideString)
1104 Объявляет — const FString ExpectedOverrideString3 = R"_JSON({
	"Array":
	{
		"+": [ 5 ],
		"-": [ 2 ]
	}
})_JSON";
1113 Если (!TestTrue(TEXT("Serialized"), FEditorConfigTestHelpers::AreJsonStringsEquivalent(OverrideString, ExpectedOverrideString3)))
1115   Возвращает false
1118 Возвращает true
```

<a id="sym-1030836"></a>

## FJsonConfigTests_SetObjectSimple::RunTest

Source/Editor/EditorConfig/Private/Tests/JsonConfigTests.cpp, строка 1123 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJsonConfigTests_SetObjectSimple,"JsonConfig.Set.Object.Simple",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FJsonConfigTests_SetObjectSimple::RunTest(const FString & Parameters)
```

AST · строки 1123–1208

```
1125 Объявляет — const FString ParentContents = R"_JSON({
	"Object":
	{
		"Foo": 1,
		"Bar": false
	}
})_JSON";
1134 Объявляет — TSharedRef<FJsonConfig> ParentConfig = MakeShared<FJsonConfig>();
1135 Если (!ParentConfig->LoadFromString(ParentContents))
1137   Возвращает false
1140 Объявляет — FJsonConfig ChildConfig;
1141 Вызывает ChildConfig.SetParent(ParentConfig)
1143 Объявляет — TSharedPtr<FJsonObject> Object;
1144 Если (!ChildConfig.TryGetJsonObject(TEXT("Object"), Object))
1146   Возвращает false
1149 Объявляет — TSharedPtr<FJsonValue> FooValue, BarValue;
1151 Записывает в FooValue значение Object->Values[FJsonObject::FStringType(TEXT("Foo"))]
1152 Вызывает TestEqual(TEXT("Before Set"), FooValue->AsNumber(), 1.0)
1154 Записывает в BarValue значение Object->Values[FJsonObject::FStringType(TEXT("Bar"))]
1155 Вызывает TestEqual(TEXT("Before Set"), BarValue->AsBool(), false)
1157 Объявляет — TSharedPtr<FJsonObject> NewObject = MakeShared<FJsonObject>();
1158 Вызывает NewObject->SetNumberField(TEXT("Foo"), 2)
1160 Вызывает ChildConfig.SetJsonObject(TEXT("Object"), NewObject)
1162 Если (!ChildConfig.TryGetJsonObject(TEXT("Object"), Object))
1164   Возвращает false
1167 Записывает в FooValue значение Object->Values[FJsonObject::FStringType(TEXT("Foo"))]
1168 Вызывает TestEqual(TEXT("After Set"), FooValue->AsNumber(), 2.0)
1170 Записывает в BarValue значение Object->Values[FJsonObject::FStringType(TEXT("Bar"))]
1171 Вызывает TestEqual(TEXT("After Set"), BarValue->AsBool(), false)
1173 Объявляет — const FString ExpectedOverrideString1 = R"_JSON({
	"Object":
	{
		"Foo": 2.0
	}
})_JSON";
1181 Объявляет — FString OverrideString;
1182 Вызывает ChildConfig.SaveToString(OverrideString)
1183 Вызывает TestTrue(TEXT("Serialized"), FEditorConfigTestHelpers::AreJsonStringsEquivalent(OverrideString, ExpectedOverrideString1))
1185 Вызывает NewObject->SetNumberField(TEXT("Foo"), 1.0)
1186 Вызывает NewObject->SetBoolField(TEXT("Bar"), true)
1188 Вызывает ChildConfig.SetJsonObject(TEXT("Object"), NewObject)
1190 Записывает в FooValue значение Object->Values[FJsonObject::FStringType(TEXT("Foo"))]
1191 Вызывает TestEqual(TEXT("After Set"), FooValue->AsNumber(), 1.0)
1193 Записывает в BarValue значение Object->Values[FJsonObject::FStringType(TEXT("Bar"))]
1194 Вызывает TestEqual(TEXT("After Set"), BarValue->AsBool(), true)
1196 Объявляет — const FString ExpectedOverrideString2 = R"_JSON({
	"Object":
	{
		"Bar": true
	}
})_JSON";
1204 Вызывает ChildConfig.SaveToString(OverrideString)
1205 Вызывает TestTrue(TEXT("Serialized"), FEditorConfigTestHelpers::AreJsonStringsEquivalent(OverrideString, ExpectedOverrideString2))
1207 Возвращает true
```

<a id="sym-1030837"></a>

## FEditorConfig::FEditorConfig

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 41 · prototype

```
UE_API FEditorConfig::FEditorConfig()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030630)

<a id="sym-1030838"></a>

## FEditorConfig::SetParent

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 43 · prototype

```
UE_API void FEditorConfig::SetParent(TSharedPtr<FEditorConfig> InConfig)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030631)

<a id="sym-1030839"></a>

## FEditorConfig::LoadFromString

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 45 · prototype

```
UE_API bool FEditorConfig::LoadFromString(FStringView Content)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030633)

<a id="sym-1030840"></a>

## FEditorConfig::LoadFromFile

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 46 · prototype

```
UE_API bool FEditorConfig::LoadFromFile(FStringView FilePath)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030632)

<a id="sym-1030841"></a>

## FEditorConfig::SaveToString

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 47 · prototype

```
UE_API bool FEditorConfig::SaveToString(FString & OutResult) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030634)

<a id="sym-1030842"></a>

## FEditorConfig::IsValid

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 49 · function

```
bool FEditorConfig::IsValid() const
```

AST · строки 49–49

```
49 Возвращает JsonConfig.IsValid() && JsonConfig->IsValid()
```

<a id="sym-1030843"></a>

## FEditorConfig::TryGetStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 53 · prototype

```
bool FEditorConfig::TryGetStruct(FStringView Key,T & OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030871)

Комментарий исходника

```
UStruct & UObject
```

<a id="sym-1030844"></a>

## FEditorConfig::TryGetUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 55 · prototype

```
bool FEditorConfig::TryGetUObject(FStringView Key,T & OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030872)

<a id="sym-1030845"></a>

## FEditorConfig::TryGetRootStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 58 · prototype

```
bool FEditorConfig::TryGetRootStruct(T & OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030873)

<a id="sym-1030846"></a>

## FEditorConfig::TryGetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 60 · prototype

```
bool FEditorConfig::TryGetRootUObject(T & OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030874)

<a id="sym-1030847"></a>

## FEditorConfig::TryGetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 62 · prototype

```
bool FEditorConfig::TryGetRootUObject(T * OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030875)

<a id="sym-1030848"></a>

## FEditorConfig::TryGetRootStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 64 · prototype

```
UE_API bool FEditorConfig::TryGetRootStruct(const UStruct * Class,void * OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030638)

<a id="sym-1030849"></a>

## FEditorConfig::TryGetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 65 · prototype

```
UE_API bool FEditorConfig::TryGetRootUObject(const UClass * Class,UObject * OutValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030637)

<a id="sym-1030850"></a>

## FEditorConfig::SetStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 68 · prototype

```
void FEditorConfig::SetStruct(FStringView Key,const T & InValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030876)

<a id="sym-1030851"></a>

## FEditorConfig::SetUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 70 · prototype

```
void FEditorConfig::SetUObject(FStringView Key,const T & InValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030877)

<a id="sym-1030852"></a>

## FEditorConfig::SetRootStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 73 · prototype

```
void FEditorConfig::SetRootStruct(const T & InValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030878)

<a id="sym-1030853"></a>

## FEditorConfig::SetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 75 · prototype

```
void FEditorConfig::SetRootUObject(const T & InValue,EPropertyFilter Filter=EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030879)

<a id="sym-1030854"></a>

## FEditorConfig::SetRootStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 77 · prototype

```
UE_API void FEditorConfig::SetRootStruct(const UStruct * Class,const void * Instance,EPropertyFilter Filter=EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030640)

<a id="sym-1030855"></a>

## FEditorConfig::SetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 78 · prototype

```
UE_API void FEditorConfig::SetRootUObject(const UClass * Class,const UObject * Instance,EPropertyFilter Filter=EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030639)

<a id="sym-1030856"></a>

## FEditorConfig::HasOverride

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 80 · prototype

```
UE_API bool FEditorConfig::HasOverride(FStringView Key) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030636)

<a id="sym-1030857"></a>

## FEditorConfig::OnSaved

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 82 · prototype

```
UE_API void FEditorConfig::OnSaved()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030651)

<a id="sym-1030858"></a>

## FEditorConfig::DECLARE_EVENT_OneParam

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 84 · prototype

```
FEditorConfig::DECLARE_EVENT_OneParam(FEditorConfig,FOnEditorConfigDirtied,const FEditorConfig &)
```

Явное объявление · строки 84–84

```
Объявляет событие. Аргументы объявления — (FEditorConfig,FOnEditorConfigDirtied,const FEditorConfig &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1030859"></a>

## FEditorConfig::OnEditorConfigDirtied

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 85 · function

```
FOnEditorConfigDirtied & FEditorConfig::OnEditorConfigDirtied()
```

Границы Ctags · строки 85–85

```
85 Возвращает EditorConfigDirtiedEvent
```

<a id="sym-1030860"></a>

## FEditorConfig::ReadUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 91 · prototype

```
UE_API void FEditorConfig::ReadUObject(const TSharedPtr<FJsonObject> & JsonObject,const UClass * Class,UObject * Instance,EPropertyFilter Filter)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030642)

<a id="sym-1030861"></a>

## FEditorConfig::ReadStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 92 · prototype

```
UE_API void FEditorConfig::ReadStruct(const TSharedPtr<FJsonObject> & JsonObject,const UStruct * Struct,void * Instance,UObject * Owner,EPropertyFilter Filter)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030641)

<a id="sym-1030862"></a>

## FEditorConfig::ReadValue

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 93 · prototype

```
UE_API void FEditorConfig::ReadValue(const TSharedPtr<FJsonValue> & JsonValue,const FProperty * Property,void * DataPtr,UObject * Owner)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030643)

<a id="sym-1030863"></a>

## FEditorConfig::WriteStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 95 · prototype

```
UE_API TSharedPtr<FJsonObject> FEditorConfig::WriteStruct(const UStruct * Struct,const void * Instance,const void * Defaults,EPropertyFilter Filter)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030648)

<a id="sym-1030864"></a>

## FEditorConfig::WriteUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 96 · prototype

```
UE_API TSharedPtr<FJsonObject> FEditorConfig::WriteUObject(const UClass * Class,const UObject * Instance,EPropertyFilter Filter)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030649)

<a id="sym-1030865"></a>

## FEditorConfig::WriteArray

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 97 · prototype

```
UE_API TSharedPtr<FJsonValue> FEditorConfig::WriteArray(const FArrayProperty * ArrayProperty,const void * DataPtr)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030644)

<a id="sym-1030866"></a>

## FEditorConfig::WriteSet

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 98 · prototype

```
UE_API TSharedPtr<FJsonValue> FEditorConfig::WriteSet(const FSetProperty * Property,const void * DataPtr)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030645)

<a id="sym-1030867"></a>

## FEditorConfig::WriteMap

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 99 · prototype

```
UE_API TSharedPtr<FJsonValue> FEditorConfig::WriteMap(const FMapProperty * Property,const void * DataPtr)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030646)

<a id="sym-1030868"></a>

## FEditorConfig::WriteValue

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 100 · prototype

```
UE_API TSharedPtr<FJsonValue> FEditorConfig::WriteValue(const FProperty * Property,const void * DataPtr,const void * Defaults)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030647)

<a id="sym-1030869"></a>

## FEditorConfig::SaveToFile

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 102 · prototype

```
UE_API bool FEditorConfig::SaveToFile(FStringView FilePath) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030635)

<a id="sym-1030870"></a>

## FEditorConfig::SetDirty

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 104 · prototype

```
UE_API void FEditorConfig::SetDirty()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030650)

<a id="sym-1030871"></a>

## FEditorConfig::TryGetStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 115 · function

```
bool FEditorConfig::TryGetStruct(FStringView Key,T & OutValue,EPropertyFilter Filter) const
```

AST · строки 115–138

```
117 Если (!IsValid())
119   Возвращает false
122 Объявляет — TSharedPtr<FJsonObject> StructData;
123 Объявляет — UE::FJsonPath Path(Key);
124 Если (!JsonConfig->TryGetJsonObject(Path, StructData))
126   Возвращает false
129 Если (!StructData.IsValid())
131   Возвращает false
134 Объявляет — const UStruct* Struct = T::StaticStruct();
135 Вызывает ReadStruct(StructData, Struct, &OutValue, nullptr, Filter)
137 Возвращает true
```

<a id="sym-1030872"></a>

## FEditorConfig::TryGetUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 141 · function

```
bool FEditorConfig::TryGetUObject(FStringView Key,T & OutValue,EPropertyFilter Filter) const
```

AST · строки 141–166

```
143 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Type is not derived from UObject.");
145 Если (!IsValid())
147   Возвращает false
150 Объявляет — TSharedPtr<FJsonObject> UObjectData;
151 Объявляет — UE::FJsonPath Path(Key);
152 Если (!JsonConfig->TryGetJsonObject(Path, UObjectData))
154   Возвращает false
157 Если (!UObjectData.IsValid())
159   Возвращает false
162 Объявляет — const UClass* Class = T::StaticClass();
163 Вызывает ReadUObject(UObjectData, Class, &OutValue, Filter)
165 Возвращает true
```

<a id="sym-1030873"></a>

## FEditorConfig::TryGetRootStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 169 · function

```
bool FEditorConfig::TryGetRootStruct(T & OutValue,EPropertyFilter Filter) const
```

AST · строки 169–172

```
171 Возвращает TryGetRootStruct(T::StaticStruct(), &OutValue, Filter)
```

<a id="sym-1030874"></a>

## FEditorConfig::TryGetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 175 · function

```
bool FEditorConfig::TryGetRootUObject(T & OutValue,EPropertyFilter Filter) const
```

AST · строки 175–180

```
177 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Type is not derived from UObject.");
179 Возвращает TryGetRootUObject(T::StaticClass(), &OutValue, Filter)
```

<a id="sym-1030875"></a>

## FEditorConfig::TryGetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 183 · function

```
bool FEditorConfig::TryGetRootUObject(T * OutValue,EPropertyFilter Filter) const
```

AST · строки 183–189

```
185 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Type is not derived from UObject.");
186 Вызывает checkf(OutValue != nullptr, TEXT("Output value was null."))
188 Возвращает TryGetRootUObject(T::StaticClass(), OutValue, Filter)
```

<a id="sym-1030876"></a>

## FEditorConfig::SetStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 192 · function

```
void FEditorConfig::SetStruct(FStringView Key,const T & InValue,EPropertyFilter Filter)
```

AST · строки 192–203

```
194 Если (!IsValid())
196   Завершает вызов без значения
199 Объявляет — TSharedPtr<FJsonObject> JsonObject = WriteStruct(T::StaticStruct(), &InValue, nullptr, Filter);
200 Вызывает JsonConfig->SetJsonObject(UE::FJsonPath(Key), JsonObject)
202 Вызывает SetDirty()
```

<a id="sym-1030877"></a>

## FEditorConfig::SetUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 206 · function

```
void FEditorConfig::SetUObject(FStringView Key,const T & InValue,EPropertyFilter Filter)
```

AST · строки 206–219

```
208 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Type is not derived from UObject.");
210 Если (!IsValid())
212   Завершает вызов без значения
215 Объявляет — TSharedPtr<FJsonObject> JsonObject = WriteUObject(T::StaticClass(), &InValue);
216 Вызывает JsonConfig->SetJsonObject(UE::FJsonPath(Key), JsonObject)
218 Вызывает SetDirty()
```

<a id="sym-1030878"></a>

## FEditorConfig::SetRootStruct

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 222 · function

```
void FEditorConfig::SetRootStruct(const T & InValue,EPropertyFilter Filter)
```

AST · строки 222–225

```
224 Вызывает SetRootStruct(T::StaticStruct(), &InValue, Filter)
```

<a id="sym-1030879"></a>

## FEditorConfig::SetRootUObject

Source/Editor/EditorConfig/Public/EditorConfig.h, строка 228 · function

```
void FEditorConfig::SetRootUObject(const T & InValue,EPropertyFilter Filter)
```

AST · строки 228–243

```
230 Если (TIsPointer<T>::Value)
232   Операция — static_assert(TIsDerivedFrom<typename TRemovePointer<T>::Type, UObject>::Value, "Type is not derived from UObject.");
233   Вызывает checkf(InValue != nullptr, TEXT("Object value was null."))
235   Вызывает SetRootUObject(TRemovePointer<T>::Type::StaticClass(), InValue, Filter)
237 Иначе
239   Операция — static_assert(TIsDerivedFrom<typename TRemovePointer<T>::Type, UObject>::Value, "Type is not derived from UObject.");
241   Вызывает SetRootUObject(T::StaticClass(), &InValue, Filter)
```

<a id="sym-1030880"></a>

## UEditorConfigBase::LoadEditorConfig

Source/Editor/EditorConfig/Public/EditorConfigBase.h, строка 22 · prototype

```
UE_API bool UEditorConfigBase::LoadEditorConfig()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030652)

Комментарий исходника

```
Load any properties of this class into properties marked with metadata tag "EditorConfig" from the class's EditorConfig
```

<a id="sym-1030881"></a>

## UEditorConfigBase::SaveEditorConfig

Source/Editor/EditorConfig/Public/EditorConfigBase.h, строка 25 · prototype

```
UE_API bool UEditorConfigBase::SaveEditorConfig() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030653)

Комментарий исходника

```
Save any properties of this class in properties marked with metadata tag "EditorConfig" into the class's EditorConfig.
```

<a id="sym-1030882"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/EditorConfig/Public/EditorConfigModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1030883"></a>

## UEditorConfigSubsystem::UEditorConfigSubsystem

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 22 · prototype

```
UE_API UEditorConfigSubsystem::UEditorConfigSubsystem()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030656)

<a id="sym-1030884"></a>

## UEditorConfigSubsystem::LoadConfigObject

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 31 · prototype

```
bool UEditorConfigSubsystem::LoadConfigObject(TObject * Object,FEditorConfig::EPropertyFilter Filter=FEditorConfig::EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030899)

Комментарий исходника

```
Load a config from the root of the JSON file into a given UObject.
This loads the config from the UCLASS's EditorConfig="ConfigName" metadata.
@param Object The object to load into.
@param Filter Whether to load all properties, or only ones marked with the EditorConfig metadata.
```

<a id="sym-1030885"></a>

## UEditorConfigSubsystem::SaveConfigObject

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 40 · prototype

```
bool UEditorConfigSubsystem::SaveConfigObject(const TObject * Object,FEditorConfig::EPropertyFilter Filter=FEditorConfig::EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030900)

Комментарий исходника

```
Save the given UObject to the root of the JSON config.
This saves the config to the UCLASS's EditorConfig="ConfigName" metadata.
@param Object The object to save.
@param Filter Whether to save all properties, or only ones marked with the EditorConfig metadata.
```

<a id="sym-1030886"></a>

## UEditorConfigSubsystem::LoadConfigObject

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 49 · prototype

```
UE_API bool UEditorConfigSubsystem::LoadConfigObject(const UClass * Class,UObject * Object,FEditorConfig::EPropertyFilter=FEditorConfig::EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030663)

Комментарий исходника

```
Load a config from the root of the JSON file into a given UObject.
This loads the config from the UCLASS's EditorConfig="ConfigName" metadata.
@param Class The UClass of the object. 
@param Object The UObject instance to load into.
@param Filter Whether to load all properties, or only ones marked with the EditorConfig metadata.
```

<a id="sym-1030887"></a>

## UEditorConfigSubsystem::SaveConfigObject

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 58 · prototype

```
UE_API bool UEditorConfigSubsystem::SaveConfigObject(const UClass * Class,const UObject * Object,FEditorConfig::EPropertyFilter=FEditorConfig::EPropertyFilter::MetadataOnly)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030664)

Комментарий исходника

```
Save the given UObject of the given class to the root of the JSON config.
This saves the config to the UCLASS's EditorConfig="ConfigName" metadata.
@param Class The UClass of the object. 
@param Object The UObject instance to save.
@param Filter Whether to save all properties, or only ones marked with the EditorConfig metadata.
```

<a id="sym-1030888"></a>

## UEditorConfigSubsystem::FindOrLoadConfig

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 73 · prototype

```
UE_API TSharedRef<FEditorConfig> UEditorConfigSubsystem::FindOrLoadConfig(FStringView ConfigName,ESearchDirectoryType IncludedTypes=ESearchDirectoryType::User)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030666)

Комментарий исходника

```
Find a config with the given name that has already been loaded, load it if it hasn't been, or create one with the given name.

@param IncludedTypes The "lowest" level of search directory types to include, ex. If IncludedTypes is set to Project, only Engine and Project paths will be loaded
```

<a id="sym-1030889"></a>

## UEditorConfigSubsystem::SaveConfig

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 78 · prototype

```
UE_API void UEditorConfigSubsystem::SaveConfig(TSharedRef<FEditorConfig> Config)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030668)

Комментарий исходника

```
Save the given config to the location it was loaded.
```

<a id="sym-1030890"></a>

## UEditorConfigSubsystem::ReloadConfig

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 81 · prototype

```
UE_API bool UEditorConfigSubsystem::ReloadConfig(TSharedRef<FEditorConfig> Config)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030665)

Комментарий исходника

```
Force reload the given config and all its (current and potential) parents from disk.
```

<a id="sym-1030891"></a>

## UEditorConfigSubsystem::AddSearchDirectory

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 87 · prototype

```
UE_API void UEditorConfigSubsystem::AddSearchDirectory(ESearchDirectoryType Type,FStringView SearchDir)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030672)

Комментарий исходника

```
Append a new config search directory to the given type.
Engine directories are searched first, then Project, then ProjectOverrides, then User.
```

<a id="sym-1030892"></a>

## UEditorConfigSubsystem::EarlyAddSearchDirectory

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 96 · prototype

```
UE_API void UEditorConfigSubsystem::EarlyAddSearchDirectory(ESearchDirectoryType Type,FStringView SearchDir)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030673)

Комментарий исходника

```
Append a new config search directory to the given type early.
Engine directories are searched first, then Project, then ProjectOverrides, then User.

Note: this function can only be called before the UEditorConfigSubsystem is initialized otherwise it will assert. 
This function is useful if there is a need to register a layer of config before any config read could happen.
```

<a id="sym-1030893"></a>

## UEditorConfigSubsystem::Initialize

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 99 · prototype

```
UE_API void UEditorConfigSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030657)

<a id="sym-1030894"></a>

## UEditorConfigSubsystem::Deinitialize

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 100 · prototype

```
UE_API void UEditorConfigSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030658)

<a id="sym-1030895"></a>

## UEditorConfigSubsystem::OnSaveCompleted

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 101 · prototype

```
UE_API void UEditorConfigSubsystem::OnSaveCompleted(TSharedPtr<FEditorConfig> Config)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030670)

<a id="sym-1030896"></a>

## UEditorConfigSubsystem::OnEditorConfigDirtied

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 102 · prototype

```
UE_API void UEditorConfigSubsystem::OnEditorConfigDirtied(const FEditorConfig & Config)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030667)

<a id="sym-1030897"></a>

## UEditorConfigSubsystem::Tick

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 105 · prototype

```
UE_API void UEditorConfigSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030659)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-1030898"></a>

## UEditorConfigSubsystem::GetStatId

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 106 · prototype

```
UE_API TStatId UEditorConfigSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030662)

<a id="sym-1030899"></a>

## UEditorConfigSubsystem::LoadConfigObject

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 126 · function

```
bool UEditorConfigSubsystem::LoadConfigObject(TObject * Object,FEditorConfig::EPropertyFilter Filter)
```

AST · строки 126–133

```
128 Операция — static_assert(TIsDerivedFrom<TObject, UObject>::Value, "Type is not derived from UObject.");
129 Вызывает check(Object != nullptr)
131 Объявляет — const UClass* Class = TObject::StaticClass();
132 Возвращает LoadConfigObject(Class, Object, Filter)
```

<a id="sym-1030900"></a>

## UEditorConfigSubsystem::SaveConfigObject

Source/Editor/EditorConfig/Public/EditorConfigSubsystem.h, строка 136 · function

```
bool UEditorConfigSubsystem::SaveConfigObject(const TObject * Object,FEditorConfig::EPropertyFilter Filter)
```

AST · строки 136–143

```
138 Операция — static_assert(TIsDerivedFrom<TObject, UObject>::Value, "Type is not derived from UObject.");
139 Вызывает check(Object != nullptr)
141 Объявляет — const UClass* Class = TObject::StaticClass();
142 Возвращает SaveConfigObject(Class, Object)
```

<a id="sym-1030901"></a>

## UEditorMetadataOverrides::UEditorMetadataOverrides

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 89 · prototype

```
UE_API UEditorMetadataOverrides::UEditorMetadataOverrides()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030674)

<a id="sym-1030902"></a>

## UEditorMetadataOverrides::~UEditorMetadataOverrides

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 90 · prototype

```
UEditorMetadataOverrides::~UEditorMetadataOverrides()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1030903"></a>

## UEditorMetadataOverrides::Initialize

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 92 · prototype

```
UE_API void UEditorMetadataOverrides::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030675)

<a id="sym-1030904"></a>

## UEditorMetadataOverrides::LoadFromConfig

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 94 · prototype

```
UE_API bool UEditorMetadataOverrides::LoadFromConfig(TSharedPtr<FEditorConfig> Config)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030676)

<a id="sym-1030905"></a>

## UEditorMetadataOverrides::Save

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 95 · prototype

```
UE_API void UEditorMetadataOverrides::Save()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030677)

<a id="sym-1030906"></a>

## UEditorMetadataOverrides::GetMetadataType

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 97 · prototype

```
UE_API EMetadataType UEditorMetadataOverrides::GetMetadataType(const FField * Field,FName Key) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030681)

<a id="sym-1030907"></a>

## UEditorMetadataOverrides::GetMetadataType

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 98 · prototype

```
UE_API EMetadataType UEditorMetadataOverrides::GetMetadataType(const UStruct * Struct,FName Key) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030682)

<a id="sym-1030908"></a>

## UEditorMetadataOverrides::GetStringMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 100 · prototype

```
UE_API bool UEditorMetadataOverrides::GetStringMetadata(const FField * Field,FName Key,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030683)

<a id="sym-1030909"></a>

## UEditorMetadataOverrides::SetStringMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 101 · prototype

```
UE_API void UEditorMetadataOverrides::SetStringMetadata(const FField * Field,FName Key,FStringView Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030684)

<a id="sym-1030910"></a>

## UEditorMetadataOverrides::GetFloatMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 103 · prototype

```
UE_API bool UEditorMetadataOverrides::GetFloatMetadata(const FField * Field,FName Key,float & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030685)

<a id="sym-1030911"></a>

## UEditorMetadataOverrides::SetFloatMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 104 · prototype

```
UE_API void UEditorMetadataOverrides::SetFloatMetadata(const FField * Field,FName Key,float Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030686)

<a id="sym-1030912"></a>

## UEditorMetadataOverrides::GetIntMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 106 · prototype

```
UE_API bool UEditorMetadataOverrides::GetIntMetadata(const FField * Field,FName Key,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030687)

<a id="sym-1030913"></a>

## UEditorMetadataOverrides::SetIntMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 107 · prototype

```
UE_API void UEditorMetadataOverrides::SetIntMetadata(const FField * Field,FName Key,int32 Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030688)

<a id="sym-1030914"></a>

## UEditorMetadataOverrides::GetBoolMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 109 · prototype

```
UE_API bool UEditorMetadataOverrides::GetBoolMetadata(const FField * Field,FName Key,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030689)

<a id="sym-1030915"></a>

## UEditorMetadataOverrides::SetBoolMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 110 · prototype

```
UE_API void UEditorMetadataOverrides::SetBoolMetadata(const FField * Field,FName Key,bool Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030690)

<a id="sym-1030916"></a>

## UEditorMetadataOverrides::GetClassMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 112 · prototype

```
UE_API bool UEditorMetadataOverrides::GetClassMetadata(const FField * Field,FName Key,UClass * & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030691)

<a id="sym-1030917"></a>

## UEditorMetadataOverrides::SetClassMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 113 · prototype

```
UE_API void UEditorMetadataOverrides::SetClassMetadata(const FField * Field,FName Key,UClass * Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030692)

<a id="sym-1030918"></a>

## UEditorMetadataOverrides::GetArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 115 · prototype

```
UE_API bool UEditorMetadataOverrides::GetArrayMetadata(const FField * Field,FName Key,TArray<FString> & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030693)

<a id="sym-1030919"></a>

## UEditorMetadataOverrides::SetArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 116 · prototype

```
UE_API void UEditorMetadataOverrides::SetArrayMetadata(const FField * Field,FName Key,const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030694)

<a id="sym-1030920"></a>

## UEditorMetadataOverrides::AddToArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 118 · prototype

```
UE_API void UEditorMetadataOverrides::AddToArrayMetadata(const FField * Field,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030695)

<a id="sym-1030921"></a>

## UEditorMetadataOverrides::RemoveFromArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 119 · prototype

```
UE_API void UEditorMetadataOverrides::RemoveFromArrayMetadata(const FField * Field,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030696)

<a id="sym-1030922"></a>

## UEditorMetadataOverrides::RemoveMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 121 · prototype

```
UE_API void UEditorMetadataOverrides::RemoveMetadata(const FField * Field,FName Key)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030697)

<a id="sym-1030923"></a>

## UEditorMetadataOverrides::GetStringMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 123 · prototype

```
UE_API bool UEditorMetadataOverrides::GetStringMetadata(const UStruct * Struct,FName Key,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030701)

<a id="sym-1030924"></a>

## UEditorMetadataOverrides::SetStringMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 124 · prototype

```
UE_API void UEditorMetadataOverrides::SetStringMetadata(const UStruct * Struct,FName Key,FStringView Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030702)

<a id="sym-1030925"></a>

## UEditorMetadataOverrides::GetFloatMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 126 · prototype

```
UE_API bool UEditorMetadataOverrides::GetFloatMetadata(const UStruct * Struct,FName Key,float & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030703)

<a id="sym-1030926"></a>

## UEditorMetadataOverrides::SetFloatMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 127 · prototype

```
UE_API void UEditorMetadataOverrides::SetFloatMetadata(const UStruct * Struct,FName Key,float Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030704)

<a id="sym-1030927"></a>

## UEditorMetadataOverrides::GetIntMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 129 · prototype

```
UE_API bool UEditorMetadataOverrides::GetIntMetadata(const UStruct * Struct,FName Key,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030705)

<a id="sym-1030928"></a>

## UEditorMetadataOverrides::SetIntMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 130 · prototype

```
UE_API void UEditorMetadataOverrides::SetIntMetadata(const UStruct * Struct,FName Key,int32 Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030706)

<a id="sym-1030929"></a>

## UEditorMetadataOverrides::GetBoolMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 132 · prototype

```
UE_API bool UEditorMetadataOverrides::GetBoolMetadata(const UStruct * Struct,FName Key,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030707)

<a id="sym-1030930"></a>

## UEditorMetadataOverrides::SetBoolMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 133 · prototype

```
UE_API void UEditorMetadataOverrides::SetBoolMetadata(const UStruct * Struct,FName Key,bool Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030708)

<a id="sym-1030931"></a>

## UEditorMetadataOverrides::GetClassMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 135 · prototype

```
UE_API bool UEditorMetadataOverrides::GetClassMetadata(const UStruct * Struct,FName Key,UClass * & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030709)

<a id="sym-1030932"></a>

## UEditorMetadataOverrides::SetClassMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 136 · prototype

```
UE_API void UEditorMetadataOverrides::SetClassMetadata(const UStruct * Struct,FName Key,UClass * Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030710)

<a id="sym-1030933"></a>

## UEditorMetadataOverrides::GetArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 138 · prototype

```
UE_API bool UEditorMetadataOverrides::GetArrayMetadata(const UStruct * Struct,FName Key,TArray<FString> & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030711)

<a id="sym-1030934"></a>

## UEditorMetadataOverrides::SetArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 139 · prototype

```
UE_API void UEditorMetadataOverrides::SetArrayMetadata(const UStruct * Struct,FName Key,const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030712)

<a id="sym-1030935"></a>

## UEditorMetadataOverrides::AddToArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 141 · prototype

```
UE_API void UEditorMetadataOverrides::AddToArrayMetadata(const UStruct * Struct,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030713)

<a id="sym-1030936"></a>

## UEditorMetadataOverrides::RemoveFromArrayMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 142 · prototype

```
UE_API void UEditorMetadataOverrides::RemoveFromArrayMetadata(const UStruct * Struct,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030714)

<a id="sym-1030937"></a>

## UEditorMetadataOverrides::RemoveMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 144 · prototype

```
UE_API void UEditorMetadataOverrides::RemoveMetadata(const UStruct * Struct,FName Key)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030715)

<a id="sym-1030938"></a>

## UEditorMetadataOverrides::FindFieldMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 147 · prototype

```
UE_API const FMetadataSet * UEditorMetadataOverrides::FindFieldMetadata(const FField * Field) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030678)

<a id="sym-1030939"></a>

## UEditorMetadataOverrides::FindFieldMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 148 · prototype

```
UE_API FMetadataSet * UEditorMetadataOverrides::FindFieldMetadata(const FField * Field)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030679)

<a id="sym-1030940"></a>

## UEditorMetadataOverrides::FindOrAddFieldMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 149 · prototype

```
UE_API FMetadataSet * UEditorMetadataOverrides::FindOrAddFieldMetadata(const FField * Field)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030680)

<a id="sym-1030941"></a>

## UEditorMetadataOverrides::FindStructMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 151 · prototype

```
UE_API const FMetadataSet * UEditorMetadataOverrides::FindStructMetadata(const UStruct * Struct) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030698)

<a id="sym-1030942"></a>

## UEditorMetadataOverrides::FindStructMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 152 · prototype

```
UE_API FMetadataSet * UEditorMetadataOverrides::FindStructMetadata(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030699)

<a id="sym-1030943"></a>

## UEditorMetadataOverrides::FindOrAddStructMetadata

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 153 · prototype

```
UE_API FMetadataSet * UEditorMetadataOverrides::FindOrAddStructMetadata(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030700)

<a id="sym-1030944"></a>

## UEditorMetadataOverrides::OnCompleted

Source/Editor/EditorConfig/Public/EditorMetadataOverrides.h, строка 155 · prototype

```
UE_API void UEditorMetadataOverrides::OnCompleted(bool bSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1030945"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 35 · prototype

```
UE::FJsonPath::FJsonPath()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030717)

<a id="sym-1030946"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 36 · prototype

```
UE::FJsonPath::FJsonPath(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030718)

<a id="sym-1030947"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 37 · prototype

```
UE::FJsonPath::FJsonPath(FStringView Path)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030719)

<a id="sym-1030948"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 38 · prototype

```
UE::FJsonPath::FJsonPath(const FJsonPath & Other)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030720)

<a id="sym-1030949"></a>

## UE::FJsonPath::FJsonPath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 39 · prototype

```
UE::FJsonPath::FJsonPath(FJsonPath && Other)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030721)

<a id="sym-1030950"></a>

## UE::FJsonPath::IsValid

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 41 · function

```
bool UE::FJsonPath::IsValid() const
```

AST · строки 41–41

```
41 Возвращает Length() > 0
```

<a id="sym-1030951"></a>

## UE::FJsonPath::Length

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 42 · function

```
const int32 UE::FJsonPath::Length() const
```

Возвращает результат PathParts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает PathParts.Num()
```

<a id="sym-1030952"></a>

## UE::FJsonPath::Append

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 44 · prototype

```
void UE::FJsonPath::Append(FStringView Name)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030723)

<a id="sym-1030953"></a>

## UE::FJsonPath::SetArrayIndex

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 45 · prototype

```
void UE::FJsonPath::SetArrayIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030724)

<a id="sym-1030954"></a>

## UE::FJsonPath::GetSubPath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 47 · prototype

```
FJsonPath UE::FJsonPath::GetSubPath(int32 NumParts) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030725)

<a id="sym-1030955"></a>

## UE::FJsonPath::ToString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 49 · prototype

```
FString UE::FJsonPath::ToString() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030726)

<a id="sym-1030956"></a>

## UE::FJsonPath::operator []

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 51 · function

```
const FPart & UE::FJsonPath::operator [](int32 Idx) const
```

Возвращает результат индексирования PathParts значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа PathParts.

Границы Ctags · строки 51–51

```
51 Возвращает PathParts[Idx]
```

<a id="sym-1030957"></a>

## UE::FJsonPath::GetAll

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 52 · function

```
const TArray<FPart> & UE::FJsonPath::GetAll() const
```

Границы Ctags · строки 52–52

```
52 Возвращает PathParts
```

<a id="sym-1030958"></a>

## UE::FJsonPath::ParsePath

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 55 · prototype

```
void UE::FJsonPath::ParsePath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030722)

<a id="sym-1030959"></a>

## UE::FJsonConfig::FJsonConfig

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 66 · prototype

```
UE::FJsonConfig::FJsonConfig()
```

[Разбор связанной реализации](symbols-1031.md#sym-1030727)

<a id="sym-1030960"></a>

## UE::FJsonConfig::SetParent

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 68 · prototype

```
void UE::FJsonConfig::SetParent(const TSharedPtr<FJsonConfig> & Parent)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030728)

<a id="sym-1030961"></a>

## UE::FJsonConfig::LoadFromFile

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 70 · prototype

```
bool UE::FJsonConfig::LoadFromFile(FStringView FilePath)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030730)

<a id="sym-1030962"></a>

## UE::FJsonConfig::LoadFromString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 71 · prototype

```
bool UE::FJsonConfig::LoadFromString(FStringView Content)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030731)

<a id="sym-1030963"></a>

## UE::FJsonConfig::SaveToFile

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 73 · prototype

```
bool UE::FJsonConfig::SaveToFile(FStringView FilePath) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030732)

<a id="sym-1030964"></a>

## UE::FJsonConfig::SaveToString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 74 · prototype

```
bool UE::FJsonConfig::SaveToString(FString & OutResult) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030733)

<a id="sym-1030965"></a>

## UE::FJsonConfig::IsValid

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 76 · function

```
bool UE::FJsonConfig::IsValid() const
```

Возвращает результат MergedObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает MergedObject.IsValid()
```

<a id="sym-1030966"></a>

## UE::FJsonConfig::GetParentConfig

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 78 · prototype

```
const FJsonConfig * UE::FJsonConfig::GetParentConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1030967"></a>

## UE::FJsonConfig::TryGetNumber

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 81 · prototype

```
bool UE::FJsonConfig::TryGetNumber(const FJsonPath & Path,T & OutValue) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031009)

<a id="sym-1030968"></a>

## UE::FJsonConfig::TryGetBool

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 82 · prototype

```
bool UE::FJsonConfig::TryGetBool(const FJsonPath & Path,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030747)

<a id="sym-1030969"></a>

## UE::FJsonConfig::TryGetString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 83 · prototype

```
bool UE::FJsonConfig::TryGetString(const FJsonPath & Path,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030748)

<a id="sym-1030970"></a>

## UE::FJsonConfig::TryGetString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 84 · prototype

```
bool UE::FJsonConfig::TryGetString(const FJsonPath & Path,FName & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030749)

<a id="sym-1030971"></a>

## UE::FJsonConfig::TryGetString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 85 · prototype

```
bool UE::FJsonConfig::TryGetString(const FJsonPath & Path,FText & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030750)

<a id="sym-1030972"></a>

## UE::FJsonConfig::TryGetJsonValue

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 86 · prototype

```
bool UE::FJsonConfig::TryGetJsonValue(const FJsonPath & Path,TSharedPtr<FJsonValue> & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030774)

<a id="sym-1030973"></a>

## UE::FJsonConfig::TryGetJsonObject

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 87 · prototype

```
bool UE::FJsonConfig::TryGetJsonObject(const FJsonPath & Path,TSharedPtr<FJsonObject> & OutValue) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030771)

<a id="sym-1030974"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 88 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<TSharedPtr<FJsonValue>> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030769)

<a id="sym-1030975"></a>

## UE::FJsonConfig::GetRootObject

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 90 · prototype

```
TSharedPtr<FJsonObject> UE::FJsonConfig::GetRootObject() const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030772)

<a id="sym-1030976"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 95 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<bool> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030751)

Комментарий исходника

```
these are specializations for arithmetic and string arrays
these could be templated with enable-ifs,
but it ended up being more lines of incomprehensible template SFINAE than this clear list of types is
```

<a id="sym-1030977"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 96 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int8> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030753)

<a id="sym-1030978"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 97 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int16> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030754)

<a id="sym-1030979"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 98 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int32> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030755)

<a id="sym-1030980"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 99 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<int64> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030756)

<a id="sym-1030981"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 100 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint8> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030757)

<a id="sym-1030982"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 101 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint16> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030758)

<a id="sym-1030983"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 102 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint32> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030759)

<a id="sym-1030984"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 103 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<uint64> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030760)

<a id="sym-1030985"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 104 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<float> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030761)

<a id="sym-1030986"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 105 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<double> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030762)

<a id="sym-1030987"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 106 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<FString> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030763)

<a id="sym-1030988"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 107 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<FText> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030765)

<a id="sym-1030989"></a>

## UE::FJsonConfig::TryGetArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 108 · prototype

```
bool UE::FJsonConfig::TryGetArray(const FJsonPath & Path,TArray<FName> & OutArray) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030767)

<a id="sym-1030990"></a>

## UE::FJsonConfig::TryGetMap

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 110 · prototype

```
bool UE::FJsonConfig::TryGetMap(const FJsonPath & Path,TArray<FJsonValuePair> & OutMap) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030770)

<a id="sym-1030991"></a>

## UE::FJsonConfig::SetNumber

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 116 · prototype

```
bool UE::FJsonConfig::SetNumber(const FJsonPath & Path,T Value)
```

[Разбор связанной реализации](symbols-1032.md#sym-1031013)

Комментарий исходника

```
try to set a number - returns false if:
- the path references an object that doesn't exist
- the path references an index in an array that doesn't exist
```

<a id="sym-1030992"></a>

## UE::FJsonConfig::SetBool

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 117 · prototype

```
bool UE::FJsonConfig::SetBool(const FJsonPath & Path,bool Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030786)

<a id="sym-1030993"></a>

## UE::FJsonConfig::SetString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 118 · prototype

```
bool UE::FJsonConfig::SetString(const FJsonPath & Path,FStringView Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030785)

<a id="sym-1030994"></a>

## UE::FJsonConfig::SetString

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 119 · prototype

```
bool UE::FJsonConfig::SetString(const FJsonPath & Path,const FText & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030784)

<a id="sym-1030995"></a>

## UE::FJsonConfig::SetJsonValue

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 120 · prototype

```
bool UE::FJsonConfig::SetJsonValue(const FJsonPath & Path,const TSharedPtr<FJsonValue> & Value)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030783)

<a id="sym-1030996"></a>

## UE::FJsonConfig::SetJsonObject

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 121 · prototype

```
bool UE::FJsonConfig::SetJsonObject(const FJsonPath & Path,const TSharedPtr<FJsonObject> & Object)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030787)

<a id="sym-1030997"></a>

## UE::FJsonConfig::SetJsonArray

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 122 · prototype

```
bool UE::FJsonConfig::SetJsonArray(const FJsonPath & Path,const TArray<TSharedPtr<FJsonValue>> & Array)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030788)

<a id="sym-1030998"></a>

## UE::FJsonConfig::SetRootObject

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 124 · prototype

```
bool UE::FJsonConfig::SetRootObject(const TSharedPtr<FJsonObject> & Object)
```

[Разбор связанной реализации](symbols-1031.md#sym-1030790)

<a id="sym-1030999"></a>

## UE::FJsonConfig::HasOverride

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 126 · prototype

```
bool UE::FJsonConfig::HasOverride(const FJsonPath & Path) const
```

[Разбор связанной реализации](symbols-1031.md#sym-1030789)

<a id="sym-1031000"></a>

## UE::FJsonConfig::TryGetArrayHelper

Source/Editor/EditorConfig/Public/JsonConfig.h, строка 131 · prototype

```
bool UE::FJsonConfig::TryGetArrayHelper(const FJsonPath & Path,TArray<T> & OutArray,TGetter Getter) const
```

[Разбор связанной реализации](symbols-1032.md#sym-1031010)

