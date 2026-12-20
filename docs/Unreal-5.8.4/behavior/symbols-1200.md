# Записи 1199001–1200000

[По модулям](README.md) · [Предыдущий том](symbols-1199.md) · [Следующий том](symbols-1201.md)

<a id="sym-1199001"></a>

## __anon26b75aa10111::GetStaticKey

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 61 · function

```
int32 __anon26b75aa10111::GetStaticKey(int32 LayerIndex,int32 ExpansionIndex,int32 PlatformIndex,int32 Flags)
```

AST · строки 61–64

```
63 Возвращает (LayerIndex << LayerOffset) + (ExpansionIndex << ExpansionOffset) + (PlatformIndex << PlatformOffset) + (Flags << FlagsOffset)
```

<a id="sym-1199002"></a>

## FConfigContext::FConfigContext

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 68 · function

```
FConfigContext::FConfigContext(FConfigCacheIni * InConfigSystem,bool InIsHierarchicalConfig,const FString & InPlatform,FConfigFile * DestConfigFile)
```

AST · строки 68–108

```
69 Инициализирует — : ConfigSystem(InConfigSystem) , Platform(InPlatform) , bIsHierarchicalConfig(InIsHierarchicalConfig)
73 Если (DestConfigFile != nullptr)
75   Записывает в ExistingFile значение DestConfigFile
76   Записывает в bDoNotResetConfigFile значение true
79 Если (Platform.IsEmpty())
82   Записывает в Platform значение FPlatformProperties::IniPlatformName()
84   Записывает в SavePlatform значение FPlatformProperties::PlatformName()
86 Иначе
86   Если (Platform == FPlatformProperties::IniPlatformName())
89     Записывает в SavePlatform значение FPlatformProperties::PlatformName()
91   Иначе
93     Записывает в SavePlatform значение Platform
97 Записывает в EngineConfigDir значение FPaths::EngineConfigDir()
98 Записывает в ProjectConfigDir значение FPaths::SourceConfigDir()
101 Если (ConfigSystem != nullptr && ConfigSystem == GConfig)
103   Записывает в bWriteDestIni значение true
104   Записывает в bUseHierarchyCache значение true
105   Записывает в bAllowGeneratedIniWhenCooked значение true
106   Записывает в bAllowRemoteConfig значение true
```

<a id="sym-1199003"></a>

## FConfigContext::~FConfigContext

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 110 · function

```
FConfigContext::~FConfigContext()
```

AST · строки 110–113

```
112 Операция — delete TemporaryBranch
```

<a id="sym-1199004"></a>

## FConfigContext::CachePaths

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 115 · function

```
void FConfigContext::CachePaths()
```

AST · строки 115–172

```
118 Если (bIsHierarchicalConfig)
121   Если (ConfigSystem != nullptr)
123     Объявляет — UE::TScopeLock Lock(FConfigCacheIni::RegisteredPluginsLock);
125     Объявляет — FName PluginName = ConfigFileTag == NAME_None ? FName(*BaseIniName) : ConfigFileTag;
126     Объявляет — FConfigCacheIni::FPluginInfo* PluginInfo = ConfigSystem->RegisteredPlugins.FindRef(PluginName);
127     Если (PluginInfo != nullptr)
129       Записывает в bIsForPlugin значение true
130       Записывает в PluginRootDir значение PluginInfo->PluginDir
131       Записывает в ChildPluginBaseDirs значение PluginInfo->ChildPluginDirs
132       Записывает в StagedPluginConfigCache значение ConfigSystem->StagedPluginConfigCache.Find(PluginName)
134     Записывает в StagedGlobalConfigCache значение ConfigSystem->StagedGlobalConfigCache
138   Вызывает check(EngineConfigDir.EndsWith(TEXT("Config/")))
140   Вызывает check(ProjectConfigDir.Len() == 0 || ProjectConfigDir.EndsWith(TEXT("Config/")))
142   Записывает в EngineRootDir значение FPaths::GetPath(FPaths::GetPath(EngineConfigDir))
143   Записывает в ProjectRootDir значение (ProjectConfigDir.Len() > 0) ? FPaths::GetPath(FPaths::GetPath(ProjectConfigDir)) : FString()
145   Если (FPaths::IsUnderDirectory(ProjectRootDir, EngineRootDir))
147     Объявляет — FString RelativeDir = ProjectRootDir;
148     Вызывает FPaths::MakePathRelativeTo(RelativeDir, *(EngineRootDir + TEXT("/")))
149     Записывает в ProjectNotForLicenseesDir значение FPaths::Combine(EngineRootDir, TEXT("Restricted/NotForLicensees"), RelativeDir)
150     Записывает в ProjectNoRedistDir значение FPaths::Combine(EngineRootDir, TEXT("Restricted/NoRedist"), RelativeDir)
151     Записывает в ProjectLimitedAccessDir значение FPaths::Combine(EngineRootDir, TEXT("Restricted/LimitedAccess"), RelativeDir)
153   Иначе
155     Записывает в ProjectNotForLicenseesDir значение FPaths::Combine(ProjectRootDir, TEXT("Restricted/NotForLicensees"))
156     Записывает в ProjectNoRedistDir значение FPaths::Combine(ProjectRootDir, TEXT("Restricted/NoRedist"))
157     Записывает в ProjectLimitedAccessDir значение FPaths::Combine(ProjectRootDir, TEXT("Restricted/LimitedAccess"))
161   Если (ProjectConfigDir.Len() == 0 && OverrideLayers.Num() == 0)
163     Перебор — for (const FConfigLayer& Layer : GConfigLayers)
165       Если (FCString::Strstr(Layer.Path, TEXT("{PROJECT}")) == nullptr)
167         Вызывает OverrideLayers.Add(Layer)
```

<a id="sym-1199005"></a>

## FConfigContext::ResetBaseIni

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 174 · function

```
FConfigContext & FConfigContext::ResetBaseIni(const TCHAR * InBaseIniName)
```

Границы Ctags · строки 174–185

```
177 Записывает в BaseIniName значение InBaseIniName
179 Если (!bDoNotResetConfigFile)
181   Записывает в Branch значение nullptr
184 Возвращает *this
```

<a id="sym-1199006"></a>

## FConfigContext::GetPerPlatformDirs

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 187 · function

```
const FConfigContext::FPerPlatformDirs & FConfigContext::GetPerPlatformDirs(const FString & PlatformName)
```

Границы Ctags · строки 187–217

```
189 Объявляет — FConfigContext::FPerPlatformDirs* Dirs = FConfigContext::PerPlatformDirs.Find(PlatformName);
190 Если (Dirs == nullptr)
192   Объявляет — FString PluginExtDir = "<skip>";
193   Если (bIsForPlugin)
196     Перебор — for (const FString& ChildDir : ChildPluginBaseDirs)
198       Если (ChildDir.Contains(*FString::Printf(TEXT("/%s/"), *PlatformName)))
200         Записывает в PluginExtDir значение ChildDir
201         Выходит из ближайшего цикла или switch — break;
206   Записывает в Dirs значение &PerPlatformDirs.Emplace(PlatformName, FConfigContext::FPerPlatformDirs { // PlatformExtensionEngineDir FPaths::ConvertPath(EngineRootDir, FPaths::EPathConversion::Engine_PlatformExtension, *PlatformName), // PlatformExtensionProjectDir FPaths::ConvertPath(ProjectRootDir, FPaths::EPathConversion::Project_PlatformExtension, *PlatformName, *ProjectRootDir), // PluginExtensionDir PluginExtDir, })
216 Возвращает *Dirs
```

<a id="sym-1199007"></a>

## ActiveFile

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 219 · function

```
FConfigFile & ActiveFile(FConfigContext * Context)
```

Границы Ctags · строки 219–226

```
221 Если (Context->ExistingFile)
221   Возвращает *Context->ExistingFile
222 Если (Context->Branch)
222   Возвращает Context->Branch->InMemoryFile
223 Вызывает unimplemented()
224 Объявляет — static FConfigFile Empty;
225 Возвращает Empty
```

<a id="sym-1199008"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 229 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,FConfigContextLoad,NoSync)
```

Границы Ctags · строки 229–346

```
235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FConfigContext::Load)
236 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
237   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FConfigContextLoad, CpuChannel) << FConfigContextLoad.BaseName(InBaseIniName)
241 Если (Branch != nullptr && Branch->bIsSafeUnloaded)
243   Записывает в Branch->bIsSafeUnloaded значение false
244   Возвращает LoadIniFileHierarchy()
248 Если (ExistingFile != nullptr)
250   Записывает в Branch значение ExistingFile->Branch
253   Если (bIsHierarchicalConfig && Branch == nullptr)
255     Записывает в Branch значение TemporaryBranch = new FConfigBranch
256     Записывает в Branch->ReplayMethod значение EBranchReplayMethod::NoReplay
257     Записывает в TemporaryBranch->bIsHierarchical значение true
262 Если (bCacheOnNextLoad || BaseIniName != InBaseIniName)
264   Если (bIncludeTagNameInBranchName)
267     Вызывает ResetBaseIni(*(ConfigFileTag.ToString() + InBaseIniName))
269   Иначе
271     Вызывает ResetBaseIni(InBaseIniName)
274   Вызывает CachePaths()
275   Записывает в bCacheOnNextLoad значение false
280 Если (!bIsHierarchicalConfig)
282   Возвращает PerformSingleFileLoad()
287 Если (bIsForPluginModification)
289   Записывает в Branch значение ConfigSystem->FindBranch(InBaseIniName, InBaseIniName)
292   Если (Branch == nullptr)
294     Если (DestIniFilename.IsEmpty())
296       Возвращает false
299     Вызывает UE_LOGF(LogConfig, Warning, "Unable to find branch %ls, making a new one to read plugin layers into. This isn't expected, tell JoshA if you see this", InBaseIniName)
300     Записывает в Branch значение &ConfigSystem->AddNewBranch(DestIniFilename)
304 Объявляет — bool bPerformLoad;
305 Если (!PrepareForLoad(bPerformLoad))
307   Возвращает false
311 Если (OutFinalFilename.Len() > 0 && OutFinalFilename == BaseIniName)
315 Иначе
317   Вызывает check(!bWriteDestIni || !DestIniFilename.IsEmpty())
319   Записывает в OutFinalFilename значение DestIniFilename
322 Объявляет — bool bSuccess = true;
324 Если (bPerformLoad)
326   Записывает в bSuccess значение PerformLoad()
327   Если (bSuccess && ExistingFile != nullptr && TemporaryBranch != nullptr && Branch->ReplayMethod != EBranchReplayMethod::NoReplay)
330     Записывает в *ExistingFile значение TemporaryBranch->InMemoryFile
333   Если (!bSuccess && ConfigSystem != nullptr && ExistingFile == nullptr && TemporaryBranch == nullptr)
335     Вызывает ConfigSystem->SafeUnloadBranch(InBaseIniName)
341 Если (ExistingFile && ExistingFile->Branch == TemporaryBranch)
343   Записывает в ExistingFile->Branch значение nullptr
345 Возвращает bSuccess
```

<a id="sym-1199009"></a>

## FConfigContext::Load

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 348 · function

```
bool FConfigContext::Load(const TCHAR * InBaseIniName)
```

AST · строки 348–352

```
350 Объявляет — FString Discard;
351 Возвращает Load(InBaseIniName, Discard)
```

<a id="sym-1199010"></a>

## LoadAnIniFile

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 361 · function

```
bool LoadAnIniFile(const FString & FilenameToLoad,FConfigFile & ConfigFile)
```

AST · строки 361–371

```
363 Если (!IsUsingLocalIniFile(*FilenameToLoad, nullptr) || DoesConfigFileExistWrapper(*FilenameToLoad))
365   Вызывает ProcessIniContents(*FilenameToLoad, *FilenameToLoad, &ConfigFile, false, false)
366   Возвращает true
370 Возвращает false
```

<a id="sym-1199011"></a>

## FConfigContext::PerformSingleFileLoad

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 373 · function

```
bool FConfigContext::PerformSingleFileLoad()
```

AST · строки 373–447

```
376 Если (BaseIniName.EndsWith(TEXT(".ini")))
378   Записывает в DestIniFilename значение BaseIniName
379   Записывает в BaseIniName значение FPaths::GetBaseFilename(BaseIniName)
381 Иначе
384   Записывает в DestIniFilename значение FString::Printf(TEXT("%s/%s.ini"), *ProjectConfigDir, *BaseIniName)
387 Объявляет — FConfigFile* DestFile;
390 Если (ConfigSystem != nullptr)
392   Записывает в Branch значение ConfigSystem->FindBranch(*BaseIniName, DestIniFilename)
395   Если (Branch != nullptr)
397     Если (!bForceReload)
400       Возвращает true
403   Иначе
406     Записывает в Branch значение &ConfigSystem->AddNewBranch(DestIniFilename)
407     Записывает в Branch->bIsHierarchical значение false
409   Записывает в DestFile значение &Branch->InMemoryFile
411 Иначе
413   Записывает в DestFile значение ExistingFile
416 Записывает в DestFile->Name значение FName(*BaseIniName)
417 Вызывает DestFile->PlatformName.Reset()
418 Записывает в DestFile->bHasPlatformName значение false
420 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
421   Объявляет — FConfigFile& File = ActiveFile(this);
422   Если (File.LoadType == UE::ConfigAccessTracking::ELoadType::Uninitialized)
424     Записывает в File.LoadType значение UE::ConfigAccessTracking::ELoadType::LocalSingleIniFile
426   Если (File.LoadType == UE::ConfigAccessTracking::ELoadType::LocalSingleIniFile || File.LoadType == UE::ConfigAccessTracking::ELoadType::ExternalSingleIniFile)
429     Объявляет — UE::ConfigAccessTracking::FFile* FileAccess = File.GetFileAccess();
430     Если (FileAccess)
432       Записывает в FileAccess->OverrideFilenameToLoad значение FName(FStringView(DestIniFilename))
438 Вызывает LoadAnIniFile(*DestIniFilename, *DestFile)
440 Если (ChangeTracker != nullptr && ChangeTracker->bTrackLoadedFiles)
442   Вызывает UE_LOGF(LogConfig, Display, "Tracking dest ini %ls", *DestIniFilename)
443   Вызывает ChangeTracker->LoadedFiles.Add(DestIniFilename)
446 Возвращает DestFile->Num() > 0
```

<a id="sym-1199012"></a>

## FConfigContext::PrepareForLoad

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 449 · function

```
bool FConfigContext::PrepareForLoad(bool & bPerformLoad)
```

AST · строки 449–568

```
451 Ветка препроцессора — #if !UE_BUILD_SHIPPING
452   Если (IsInGameThread())
452     Обновляет GPrepareForLoadTime операцией -= с FPlatformTime::Seconds()
455 Вызывает checkf(ConfigSystem != nullptr || ExistingFile != nullptr, TEXT("Loading config expects to either have a ConfigFile already passed in, or have a ConfigSystem passed in"))
458 Записывает в bPerformLoad значение true
462 Объявляет — static bool bAllowWriteDuringLoad = FParse::Param(FCommandLine::Get(), TEXT("writeIniOnLoad"));
463 Если (!bAllowWriteDuringLoad)
465   Записывает в bWriteDestIni значение false
469 Если (bWriteDestIni || bAllowGeneratedIniWhenCooked || FPlatformProperties::RequiresCookedData())
473   Если (GeneratedConfigDir.IsEmpty())
476     Если (BaseIniName == TEXT("EditorSettings") || BaseIniName == TEXT("EditorKeyBindings") || BaseIniName == TEXT("EditorLayout"))
480       Записывает в GeneratedConfigDir значение FPaths::EngineEditorSettingsDir()
482     Иначе
484       Записывает в GeneratedConfigDir значение FPaths::GeneratedConfigDir()
489   Записывает в DestIniFilename значение FConfigCacheIni::GetDestIniFilename(*BaseIniName, *SavePlatform, *GeneratedConfigDir)
492 Иначе
492   Если (bIsForPlugin && !bIsForPluginModification)
494     Записывает в DestIniFilename значение BaseIniName + TEXT(".ini")
502 Объявляет — const bool bLookForExistingBranch = (Branch == nullptr && !bForceReload && ConfigSystem != nullptr);
503 Если (bLookForExistingBranch)
505   Записывает в Branch значение ConfigSystem->FindBranch(*BaseIniName, DestIniFilename)
506   Если (Branch && Branch->InMemoryFile.Num() > 0)
509     Записывает в bPerformLoad значение false
513 Если (bForceReload)
517   Если (ConfigSystem != nullptr || (Platform == FPlatformProperties::IniPlatformName() && GConfig != nullptr))
519     Объявляет — bool bNeedRecache = false;
520     Объявляет — FConfigCacheIni* SearchSystem = ConfigSystem == nullptr ? GConfig : ConfigSystem;
521     Объявляет — FConfigBranch* ExistingBranch = SearchSystem->FindBranch(*BaseIniName, DestIniFilename);
522     Если (ExistingBranch != nullptr)
524       Если (!ExistingBranch->SourceEngineConfigDir.IsEmpty() && ExistingBranch->SourceEngineConfigDir != EngineConfigDir)
526         Записывает в EngineConfigDir значение ExistingBranch->SourceEngineConfigDir
527         Записывает в bNeedRecache значение true
529       Если (!ExistingBranch->SourceProjectConfigDir.IsEmpty() && ExistingBranch->SourceProjectConfigDir != ProjectConfigDir)
531         Записывает в ProjectConfigDir значение ExistingBranch->SourceProjectConfigDir
532         Записывает в bNeedRecache значение true
534       Если (bNeedRecache)
536         Вызывает CachePaths()
544 Если (Branch == nullptr)
546   Записывает в Branch значение ConfigSystem->FindBranch(*BaseIniName, DestIniFilename)
547   Если (Branch == nullptr)
549     Вызывает check(!DestIniFilename.IsEmpty())
551     Записывает в Branch значение &ConfigSystem->AddNewBranch(DestIniFilename)
556     Если (bIsForPlugin)
558       Объявляет — static bool bRemoveEmptyPluginBranches = !FParse::Param(FCommandLine::Get(), TEXT("NoIniPluginBranchClean"));
559       Записывает в bCanRemoveBranchIfEmpty значение bRemoveEmptyPluginBranches
563 Записывает в Branch->bIsHierarchical значение bIsHierarchicalConfig
565 Если (IsInGameThread())
565   Обновляет GPrepareForLoadTime операцией += с FPlatformTime::Seconds()
567 Возвращает true
```

<a id="sym-1199013"></a>

## FConfigContext::PerformLoad

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 570 · function

```
bool FConfigContext::PerformLoad()
```

AST · строки 570–708

```
572 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
574 Ветка препроцессора — #if !UE_BUILD_SHIPPING
575   Если (IsInGameThread())
575     Обновляет GPerformLoadTime операцией -= с FPlatformTime::Seconds()
578 Ветка препроцессора — #if DISABLE_GENERATED_INI_WHEN_COOKED
579   Если (BaseIniName == TEXT("GameUserSettings"))
581     Записывает в bAllowGeneratedIniWhenCooked значение true
583   Иначе
586     Записывает в bAllowGeneratedIniWhenCooked значение false
587     Если (FPlatformProperties::RequiresCookedData())
589       Записывает в Branch->InMemoryFile.NoSave значение true
594 Объявляет — FConfigFile& FinalFile = ExistingFile ? *ExistingFile : Branch->InMemoryFile;
595 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
598   Если (FinalFile.LoadType == UE::ConfigAccessTracking::ELoadType::Uninitialized)
600     Записывает в FinalFile.LoadType значение UE::ConfigAccessTracking::ELoadType::LocalIniFile
604 Если (bIsForPluginModification)
607   Объявляет — TArray<FString> GatheredFiles;
608   Вызывает AddStaticLayersToHierarchy(&GatheredFiles)
610   Объявляет — TArray<FDynamicLayerInfo> Layers;
611   Перебор — for (FString& File : GatheredFiles)
613     Вызывает Layers.Add({ File, ConfigFileTag, (uint16)PluginModificationPriority })
614     Вызывает UE_LOGF(LogConfig, Verbose, "Loading plugin modification file %ls", *File)
618   Если (HandleLayersFunction != nullptr)
620     Вызывает HandleLayersFunction(Layers)
622   Иначе
625     Вызывает Branch->AddDynamicLayersToHierarchy(Layers, ChangeTracker, ConfigSystem->StagedGlobalConfigCache, ConfigSystem->StagedPluginConfigCache.Find(ConfigFileTag))
627   Если (IsInGameThread())
627     Обновляет GPerformLoadTime операцией += с FPlatformTime::Seconds()
628   Возвращает true
631 Если (!bIsFixingUpAfterBinaryConfig)
634   Вызывает AddStaticLayersToHierarchy(nullptr)
640 Объявляет — bool bGeneratedFile = GenerateDestIniFile();
643 Если (bCanRemoveBranchIfEmpty && !bGeneratedFile)
645   Возвращает false
649 Если (bIsFixingUpAfterBinaryConfig)
651   Возвращает true
655 Записывает в FinalFile.Name значение FName(*BaseIniName)
656 Записывает в FinalFile.PlatformName значение Platform
657 Записывает в FinalFile.bHasPlatformName значение true
660 Объявляет — bool bLocalSaveAllSections = false;
664 Объявляет — const FConfigSection* SectionsToSaveSection = FinalFile.FindSection(SectionsToSaveString);
665 Если (SectionsToSaveSection)
667   Объявляет — const FConfigValue* Value = SectionsToSaveSection->Find(SaveAllSectionsKey);
668   Если (Value)
670     Объявляет — const FString& ValueStr = Value->GetValueForWriting();
671     Записывает в bLocalSaveAllSections значение FCString::ToBool(*ValueStr)
676 Объявляет — bool bIsUserFile = BaseIniName.Contains(TEXT("User"));
677 Объявляет — bool bIsEditorSettingsFile = BaseIniName.Contains(TEXT("Editor")) && BaseIniName != TEXT("Editor");
679 Записывает в FinalFile.bCanSaveAllSections значение bLocalSaveAllSections || bIsUserFile || bIsEditorSettingsFile
687 Если (!GIsInitialLoad && bWriteDestIni && (!FPlatformProperties::RequiresCookedData() || bAllowGeneratedIniWhenCooked) // We shouldn't save config files when in multiprocess mode, // otherwise we get file contention in XGE shader builds. && !FParse::Param(FCommandLine::Get(), TEXT("Multiprocess")))
693   Вызывает Branch->InMemoryFile.ProcessSourceAndCheckAgainstBackup()
696   Если (bGeneratedFile && ExistingFile == nullptr)
699     Вызывает FinalFile.Write(DestIniFilename)
703 Ветка препроцессора — #if !UE_BUILD_SHIPPING
704   Если (IsInGameThread())
704     Обновляет GPerformLoadTime операцией += с FPlatformTime::Seconds()
707 Возвращает bGeneratedFile
```

<a id="sym-1199014"></a>

## ConditionalOverrideIniFilename

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 714 · function

```
void ConditionalOverrideIniFilename(FString & IniFilename,const TCHAR * BaseIniName)
```

AST · строки 714–721

```
716 Ветка препроцессора — #if !UE_BUILD_SHIPPING
718   Объявляет — const FString CommandLineSwitch = FString::Printf(TEXT("DEF%sINI="), BaseIniName);
719   Вызывает FParse::Value(FCommandLine::Get(), *CommandLineSwitch, IniFilename)
```

<a id="sym-1199015"></a>

## PerformBasicReplacements

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 723 · function

```
FString PerformBasicReplacements(const FString & InString,const TCHAR * BaseIniName)
```

AST · строки 723–732

```
725 Объявляет — FString OutString = InString.Replace(TEXT("{TYPE}"), BaseIniName, ESearchCase::CaseSensitive);
726 Записывает в OutString значение OutString.Replace(TEXT("{APPSETTINGS}"), FPlatformProcess::ApplicationSettingsDir(), ESearchCase::CaseSensitive)
727 Записывает в OutString значение OutString.Replace(TEXT("{USERSETTINGS}"), FPlatformProcess::UserSettingsDir(), ESearchCase::CaseSensitive)
728 Записывает в OutString значение OutString.Replace(TEXT("{USER}"), FPlatformProcess::UserDir(), ESearchCase::CaseSensitive)
729 Записывает в OutString значение OutString.Replace(TEXT("{CUSTOMCONFIG}"), *FConfigCacheIni::GetCustomConfigString(), ESearchCase::CaseSensitive)
731 Возвращает OutString
```

<a id="sym-1199016"></a>

## PerformExpansionReplacements

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 735 · function

```
FString PerformExpansionReplacements(const FConfigLayerExpansion & Expansion,const FString & InString)
```

AST · строки 735–756

```
738 Если (Expansion.Before1 == nullptr)
740   Возвращает InString
744 Если (!InString.Contains(Expansion.Before1) && (Expansion.Before2 == nullptr || !InString.Contains(Expansion.Before2)))
746   Возвращает TEXT("")
750 Объявляет — FString OutString = InString.Replace(Expansion.Before1, Expansion.After1, ESearchCase::CaseSensitive);
751 Если (Expansion.Before2 != nullptr)
753   Записывает в OutString значение OutString.Replace(Expansion.Before2, Expansion.After2, ESearchCase::CaseSensitive)
755 Возвращает OutString
```

<a id="sym-1199017"></a>

## FConfigContext::PerformFinalExpansions

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 758 · function

```
FString FConfigContext::PerformFinalExpansions(const FString & InString,const FString & InPlatform)
```

AST · строки 758–813

```
760 Объявляет — FString OutString = InString.Replace(TEXT("{ENGINE}"), *EngineRootDir);
761 Записывает в OutString значение OutString.Replace(TEXT("{PROJECT}"), *ProjectRootDir)
762 Записывает в OutString значение OutString.Replace(TEXT("{RESTRICTEDPROJECT_NFL}"), *ProjectNotForLicenseesDir)
763 Записывает в OutString значение OutString.Replace(TEXT("{RESTRICTEDPROJECT_NR}"), *ProjectNoRedistDir)
764 Записывает в OutString значение OutString.Replace(TEXT("{RESTRICTEDPROJECT_LA}"), *ProjectLimitedAccessDir)
766 Если (FPaths::IsUnderDirectory(ProjectRootDir, ProjectNotForLicenseesDir))
768   Объявляет — FString RelativeDir = ProjectRootDir;
769   Вызывает FPaths::MakePathRelativeTo(RelativeDir, *(ProjectNotForLicenseesDir + TEXT("/")))
771   Записывает в OutString значение OutString.Replace(TEXT("{OPT_SUBDIR}"), *(RelativeDir + TEXT("/")))
773 Иначе
773   Если (FPaths::IsUnderDirectory(ProjectRootDir, ProjectNoRedistDir))
775     Объявляет — FString RelativeDir = ProjectRootDir;
776     Вызывает FPaths::MakePathRelativeTo(RelativeDir, *(ProjectNoRedistDir + TEXT("/")))
778     Записывает в OutString значение OutString.Replace(TEXT("{OPT_SUBDIR}"), *(RelativeDir + TEXT("/")))
780   Иначе
780     Если (FPaths::IsUnderDirectory(ProjectRootDir, ProjectLimitedAccessDir))
782       Объявляет — FString RelativeDir = ProjectRootDir;
783       Вызывает FPaths::MakePathRelativeTo(RelativeDir, *(ProjectLimitedAccessDir + TEXT("/")))
785       Записывает в OutString значение OutString.Replace(TEXT("{OPT_SUBDIR}"), *(RelativeDir + TEXT("/")))
787     Иначе
787       Если (FPaths::IsUnderDirectory(ProjectRootDir, EngineRootDir))
789         Объявляет — FString RelativeDir = ProjectRootDir;
790         Вызывает FPaths::MakePathRelativeTo(RelativeDir, *(EngineRootDir + TEXT("/")))
792         Записывает в OutString значение OutString.Replace(TEXT("{OPT_SUBDIR}"), *(RelativeDir + TEXT("/")))
794       Иначе
796         Записывает в OutString значение OutString.Replace(TEXT("{OPT_SUBDIR}"), TEXT(""))
799 Если (InPlatform.Len() > 0)
801   Записывает в OutString значение OutString.Replace(TEXT("{EXTENGINE}"), *GetPerPlatformDirs(InPlatform).PlatformExtensionEngineDir)
802   Записывает в OutString значение OutString.Replace(TEXT("{EXTPROJECT}"), *GetPerPlatformDirs(InPlatform).PlatformExtensionProjectDir)
803   Записывает в OutString значение OutString.Replace(TEXT("{PLATFORM}"), *InPlatform)
806 Если (bIsForPlugin)
808   Записывает в OutString значение OutString.Replace(TEXT("{PLUGIN}"), *PluginRootDir)
809   Записывает в OutString значение OutString.Replace(TEXT("{EXTPLUGIN}"), *GetPerPlatformDirs(InPlatform).PlatformExtensionPluginDir)
812 Возвращает OutString
```

<a id="sym-1199018"></a>

## FConfigContext::LogVariables

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 815 · function

```
void FConfigContext::LogVariables(const TCHAR * InBaseIniName,const FString & InPlatform)
```

AST · строки 815–843

```
817 Объявляет — static bool bDumpIniLoadInfo = FParse::Param(FCommandLine::Get(), TEXT("dumpiniloads"));
819 Если (!bDumpIniLoadInfo)
821   Завершает вызов без значения
824 Операция — #define BASIC(x) UE_LOGF(LogConfig, Display, "  %s: %ls", #x, *PerformBasicReplacements("{" #x "}", InBaseIniName));
825 Операция — #define EXTRA(x) UE_LOGF(LogConfig, Display, "  %s: %ls", #x, *PerformFinalExpansions("{" #x "}", InPlatform));
827 Вызывает UE_LOGF(LogConfig, Display, "Variables for expansion:")
828 Вызывает BASIC(TYPE)
829 Вызывает BASIC(USERSETTINGS)
830 Вызывает BASIC(USER)
831 Вызывает BASIC(CUSTOMCONFIG)
833 Вызывает EXTRA(ENGINE)
834 Вызывает EXTRA(PROJECT)
835 Вызывает EXTRA(RESTRICTEDPROJECT_NFL)
836 Вызывает EXTRA(RESTRICTEDPROJECT_NR)
837 Вызывает EXTRA(OPT_SUBDIR)
838 Вызывает EXTRA(EXTENGINE)
839 Вызывает EXTRA(EXTPROJECT)
840 Вызывает EXTRA(PLATFORM)
841 Вызывает EXTRA(PLUGIN)
842 Вызывает EXTRA(EXTPLUGIN)
```

<a id="sym-1199019"></a>

## FConfigContext::AddStaticLayersToHierarchy

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 846 · function

```
void FConfigContext::AddStaticLayersToHierarchy(TArray<FString> * GatheredLayerFilenames,bool bIsForLogging)
```

AST · строки 846–1061

```
849 Записывает в Branch->SourceEngineConfigDir значение EngineConfigDir
850 Записывает в Branch->SourceProjectConfigDir значение ProjectConfigDir
853 Объявляет — const FString DedicatedServerString = IsRunningDedicatedServer() ? TEXT("DedicatedServer") : TEXT("");
856 Объявляет — const bool bHasCustomConfig = !FConfigCacheIni::GetCustomConfigString().IsEmpty();
860 Объявляет — EConfigExpansionFlags ExpansionMode = EConfigExpansionFlags::ForUncooked;
861 Объявляет — FConfigLayer* Layers = GConfigLayers;
862 Объявляет — int32 NumLayers = UE_ARRAY_COUNT(GConfigLayers);
863 Если (FPlatformProperties::RequiresCookedData() || bIsMakingBinaryConfig)
865   Записывает в ExpansionMode значение EConfigExpansionFlags::ForCooked
867 Если (bIsForPlugin)
870   Записывает в ExpansionMode значение EConfigExpansionFlags::ForPlugin
871   Если (bIsForPluginModification)
873     Записывает в Layers значение GPluginModificationLayers
874     Записывает в NumLayers значение UE_ARRAY_COUNT(GPluginModificationLayers)
876   Иначе
878     Записывает в Layers значение GPluginLayers
879     Записывает в NumLayers значение UE_ARRAY_COUNT(GPluginLayers)
884 Если (OverrideLayers.Num() > 0)
886   Записывает в Layers значение OverrideLayers.GetData()
887   Записывает в NumLayers значение OverrideLayers.Num()
891 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; LayerIndex++)
893   Объявляет — const FConfigLayer& Layer = Layers[LayerIndex];
896   Если (EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::RequiresCustomConfig) && !bHasCustomConfig)
898     Переходит к следующей итерации — continue;
902   Объявляет — int FlagPartOfKey = 0;
903   Если (EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::UseGlobalConfigCache))
905     Обновляет FlagPartOfKey операцией |= с KeyFlag_UseGlobalCache
907   Иначе
907     Если (EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::UsePluginConfigCache))
909       Обновляет FlagPartOfKey операцией |= с KeyFlag_UsePluginCache
911   Если (Layer.bHasCheckedExist)
913     Если (!Layer.bExists)
915       Переходит к следующей итерации — continue;
917     Обновляет FlagPartOfKey операцией |= с KeyFlag_AssumeExists
919   Если (EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::Deprecated))
921     Если (Layers == GPluginLayers)
923       Обновляет FlagPartOfKey операцией |= с KeyFlag_Deprecated_Plugin
925     Иначе
927       Обновляет FlagPartOfKey операцией |= с KeyFlag_Deprecated_Other
932   Объявляет — FString LayerPath = PerformBasicReplacements(Layer.Path, *BaseIniName);
933   Объявляет — bool bHasPlatformTag = LayerPath.Contains(TEXT("{PLATFORM}"));
934   Объявляет — bool bHasEngineTag = LayerPath.StartsWith(TEXT("{ENGINE}"));
935   Объявляет — bool bHasProjectTag = !bHasEngineTag && LayerPath.StartsWith(TEXT("{PROJECT}"));
936   Объявляет — bool bHasPluginTag = bIsForPlugin && !bHasEngineTag && !bHasProjectTag && LayerPath.StartsWith(TEXT("{PLUGIN}"));
939   Если (!EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::NoExpand))
942     Вызывает checkfSlow(FCString::Strstr(Layer.Path, TEXT("{APPSETTINGS}")) == nullptr && FCString::Strstr(Layer.Path, TEXT("{USERSETTINGS}")) == nullptr && FCString::Strstr(Layer.Path, TEXT("{USER}")) == nullptr, TEXT("Expanded config %s shouldn't have {APPSETTINGS} or {USER*} tags in it"), Layer.Path)
945     Цикл — for (int32 ExpansionIndex = 0; ExpansionIndex < UE_ARRAY_COUNT(GConfigExpansions); ExpansionIndex++)
948       Если ((GConfigExpansions[ExpansionIndex].Flags & ExpansionMode) == EConfigExpansionFlags::None)
950         Переходит к следующей итерации — continue;
953       Объявляет — FString ExpandedPath = PerformExpansionReplacements(GConfigExpansions[ExpansionIndex], LayerPath);
956       Если (ExpandedPath.Len() == 0)
958         Переходит к следующей итерации — continue;
962       Если (EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::AllowCommandLineOverride) && ExpansionIndex == 0)
964         Вызывает checkfSlow(!bHasPlatformTag, TEXT("EConfigLayerFlags::AllowCommandLineOverride config %s shouldn't have a PLATFORM in it"), Layer.Path)
966         Вызывает ConditionalOverrideIniFilename(ExpandedPath, *BaseIniName)
969       Объявляет — const FDataDrivenPlatformInfo& Info = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(Platform);
972       Объявляет — int32 NumPlatforms = bHasPlatformTag ? Info.IniParentChain.Num() + 1 : 1;
973       Объявляет — int32 CurrentPlatformIndex = NumPlatforms - 1;
974       Объявляет — int32 DedicatedServerIndex = -1;
977       Если (bHasPlatformTag && IsRunningDedicatedServer())
979         Операция — NumPlatforms++
980         Записывает в DedicatedServerIndex значение CurrentPlatformIndex + 1
983       Цикл — for (int PlatformIndex = 0; PlatformIndex < NumPlatforms; PlatformIndex++)
985         Объявляет — const FString CurrentPlatform = (PlatformIndex == DedicatedServerIndex) ? DedicatedServerString : (PlatformIndex == CurrentPlatformIndex) ? Platform : Info.IniParentChain[PlatformIndex];
990         Объявляет — FString PlatformPath = PerformFinalExpansions(ExpandedPath, CurrentPlatform);
994         Если (PlatformIndex == DedicatedServerIndex)
996           Вызывает PlatformPath.ReplaceInline(TEXT("Config/DedicatedServer/"), TEXT("Config/"))
1000         Если (PlatformPath == StartSkippingAtFilename)
1002           Завершает вызов без значения
1005         Если (PlatformPath.StartsWith(TEXT("<skip>")))
1007           Переходит к следующей итерации — continue;
1011         Если (GatheredLayerFilenames != nullptr)
1013           Если (bIsForLogging)
1015             Вызывает GatheredLayerFilenames->Add(FString::Printf(TEXT("%s[Exp-%d]: %s"), Layer.EditorName, ExpansionIndex, *PlatformPath))
1017           Иначе
1019             Вызывает GatheredLayerFilenames->Add(PlatformPath)
1022         Иначе
1024           Вызывает Branch->Hierarchy.AddStaticLayer(PlatformPath, LayerIndex, ExpansionIndex, PlatformIndex, FlagPartOfKey)
1030   Иначе
1032     Вызывает checkfSlow(!bHasPlatformTag, TEXT("Non-expanded config %s shouldn't have a PLATFORM in it"), Layer.Path)
1033     Вызывает checkfSlow(!EnumHasAnyFlags(Layer.Flag, EConfigLayerFlags::AllowCommandLineOverride), TEXT("Non-expanded config can't have a EConfigLayerFlags::AllowCommandLineOverride"))
1035     Объявляет — FString FinalPath = PerformFinalExpansions(LayerPath, Platform);
1038     Если (FinalPath == StartSkippingAtFilename)
1040       Завершает вызов без значения
1044     Если (GatheredLayerFilenames != nullptr)
1046       Если (bIsForLogging)
1048         Вызывает GatheredLayerFilenames->Add(FString::Printf(TEXT("%s: %s"), Layer.EditorName, *FinalPath))
1050       Иначе
1052         Вызывает GatheredLayerFilenames->Add(FinalPath)
1055     Иначе
1057       Вызывает Branch->Hierarchy.AddStaticLayer(FinalPath, LayerIndex, 0, 0, FlagPartOfKey)
```

<a id="sym-1199020"></a>

## ProcessDeprecation

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1067 · function

```
void ProcessDeprecation(const FString & File,const FText & MessageText)
```

AST · строки 1067–1098

```
1069 Если (!IsInGameThread())
1071   Вызывает AsyncTask(ENamedThreads::GameThread, [File, MessageText]() { ProcessDeprecation(File, MessageText); })
1072   Завершает вызов без значения
1075 Объявляет — FFormatNamedArguments Arguments;
1076 Вызывает Arguments.Add(TEXT("File"), FText::FromString(File))
1077 Вызывает Arguments.Add(TEXT("Message"), MessageText)
1078 Объявляет — FText Msg = FText::Format(LOCTEXT("DeprecatedConfigFile", "Found a deprecated '{File}' - {Message}"), Arguments);
1096 Вызывает UE_LOGF(LogConfig, Warning, "%ls", *Msg.ToString())
```

<a id="sym-1199021"></a>

## ProcessDeprecation::__anon26b75aa10202

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1071 · function

```
ProcessDeprecation::__anon26b75aa10202()
```

Лямбда AST · строки 1071–1071

```
1071 Захват лямбды — [File, MessageText]
1071 Вызывает ProcessDeprecation(File, MessageText)
```

<a id="sym-1199022"></a>

## FConfigContext::LoadIniFileHierarchy

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1108 · function

```
bool FConfigContext::LoadIniFileHierarchy()
```

AST · строки 1108–1240

```
1110 Объявляет — static bool bDumpIniLoadInfo = FParse::Param(FCommandLine::Get(), TEXT("dumpiniloads"));
1111 Объявляет — static bool bRemoveMissingLayersFromHierarchy = !FParse::Param(FCommandLine::Get(), TEXT("NoIniHierarchyClean"));
1115 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
1118   Вызывает FConfigFile::OverrideFromCommandline(&Branch->CommandLineOverrides, BaseIniName)
1119   Если (Branch->CommandLineOverrides.Num() > 0 && Branch->ReplayMethod == EBranchReplayMethod::NoReplay)
1121     Вызывает UE_LOGF(LogConfig, Display, "Branch %ls had commandline override(s), so override NoReplay mode. This will use a bit more memory, but is needed for plugin/GFP handling.", *BaseIniName)
1122     Записывает в Branch->ReplayMethod значение EBranchReplayMethod::DynamicLayerReplay
1126 Объявляет — bool bReadAnyFile = false;
1127 Объявляет — TSet<int32> KeysToRemove;
1129 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadIniFileHierarchy)
1131 Перебор — for (const TPair<int32, FUtf8String>& HierarchyIt : Branch->Hierarchy)
1133   Объявляет — const int KeyWithoutFlags = HierarchyIt.Key & ~((1 << NumFlagsBits) - 1);
1134   Объявляет — const FString IniFileName = FString(HierarchyIt.Value);
1136   Объявляет — const bool bDoCombine = (KeyWithoutFlags != 0);
1137   Объявляет — const bool bUseStagedGlobalCache = ConfigSystem != nullptr && (HierarchyIt.Key & KeyFlag_UseGlobalCache) != 0;
1138   Объявляет — const bool bUseStagedPluginCache = (HierarchyIt.Key & KeyFlag_UsePluginCache) != 0;
1139   Объявляет — const bool bAssumeExists = (HierarchyIt.Key & KeyFlag_AssumeExists) != 0;
1141   Вызывает UE_CLOGF(bDumpIniLoadInfo, LogConfig, Display, "Looking for file: %ls", *IniFileName)
1144   Если (!bAssumeExists && IsUsingLocalIniFile(*IniFileName, nullptr) && !DoesConfigFileExistWrapper(*IniFileName, IniCacheSet, bUseStagedGlobalCache ? ConfigSystem->StagedGlobalConfigCache : nullptr, bUseStagedPluginCache ? StagedPluginConfigCache : nullptr))
1146     Если (bRemoveMissingLayersFromHierarchy)
1148       Вызывает KeysToRemove.Add(HierarchyIt.Key)
1150     Переходит к следующей итерации — continue;
1153   Если (KeyWithoutFlags != 0)
1155     Записывает в bReadAnyFile значение true
1158   Вызывает UE_CLOGF(bDumpIniLoadInfo, LogConfig, Display, "   Found %ls!", *IniFileName)
1160   Если (HierarchyIt.Key & KeyFlag_Deprecated_Plugin)
1162     Вызывает ProcessDeprecation(IniFileName, LOCTEXT("RenameToDefault", "Rename to Default<PluginName>.ini'"))
1164   Если (HierarchyIt.Key & KeyFlag_Deprecated_Other)
1166     Вызывает ProcessDeprecation(IniFileName, LOCTEXT("UnknownConfigDeprecation", "Unknown reason, check ConfigHierarchy.h for EConfigLayerFlags::Deprecated that might trigger this."))
1169   Объявляет — bool bDoEmptyConfig = false;
1172   Если (Branch->ReplayMethod == EBranchReplayMethod::FullReplay)
1174     Объявляет — FConfigCommandStream& NewFile = Branch->StaticLayers.Add(IniFileName, FConfigCommandStream());
1175     Вызывает NewFile.FillFileFromDisk(IniFileName, bDoCombine)
1178     Вызывает Branch->CombinedStaticLayers.ApplyFile(&NewFile)
1180   Иначе
1180     Если (Branch->ReplayMethod == EBranchReplayMethod::DynamicLayerReplay)
1183       Вызывает Branch->CombinedStaticLayers.FillFileFromDisk(IniFileName, bDoCombine)
1185     Иначе
1188       Если (ExistingFile != nullptr)
1190         Вызывает ExistingFile->FillFileFromDisk(IniFileName, bDoCombine)
1192       Иначе
1194         Вызывает Branch->InMemoryFile.FillFileFromDisk(IniFileName, bDoCombine)
1198   Если (ChangeTracker != nullptr && ChangeTracker->bTrackLoadedFiles)
1200     Вызывает ChangeTracker->LoadedFiles.Add(IniFileName)
1204 Перебор — for (int32 Key : KeysToRemove)
1206   Вызывает Branch->Hierarchy.Remove(Key)
1210 Если (Branch->ReplayMethod != EBranchReplayMethod::NoReplay)
1212   Вызывает Branch->CombinedStaticLayers.Shrink()
1214   Записывает в Branch->InMemoryFile значение Branch->CombinedStaticLayers
1217   Записывает в Branch->InMemoryFile.ChangeTracker значение &Branch->SavedLayer
1219 Иначе
1221   Вызывает Branch->InMemoryFile.Shrink()
1224 Записывает в Branch->FinalCombinedLayers значение Branch->InMemoryFile
1228 Если (!bIsForPlugin && !ProjectConfigDir.IsEmpty() && !bIsSafeReloading)
1230   Объявляет — FString ProjectPluginsOverride = FPaths::Combine(ProjectConfigDir, FString::Printf(TEXT("PluginOverride%s.ini"), *BaseIniName));
1233   Если (Branch->AddDynamicLayersToHierarchy({ { ProjectPluginsOverride, NAME_None, (uint16)DynamicLayerPriority::ProjectPluginOverrides } }, nullptr, StagedGlobalConfigCache, nullptr))
1235     Записывает в bReadAnyFile значение true
1239 Возвращает bReadAnyFile
```

<a id="sym-1199023"></a>

## FConfigContext::GenerateDestIniFile

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1250 · function

```
bool FConfigContext::GenerateDestIniFile()
```

AST с фрагментами · строки 1250–1383

```
1252 Если (!bIsFixingUpAfterBinaryConfig)
1255   Вызывает Branch->InMemoryFile.Cleanup()
1256   Вызывает Branch->CombinedStaticLayers.Cleanup()
1257   Вызывает Branch->SavedLayer.Empty()
1258   Вызывает Branch->CommandLineOverrides.Empty()
1259   Вызывает Branch->StaticLayers.Empty()
1260   Вызывает Branch->DynamicLayers.Empty()
1261   Вызывает Branch->FinalCombinedLayers.Empty()
1264   Если (!LoadIniFileHierarchy())
1266     Если (bCanRemoveBranchIfEmpty)
1268       Вызывает ConfigSystem->Remove(DestIniFilename)
1269       Записывает в Branch значение TemporaryBranch = nullptr
1270       Возвращает false
1275 Ветка препроцессора — #if !IS_PROGRAM
1278   Если (!FPlatformProperties::RequiresCookedData() || bAllowGeneratedIniWhenCooked)
1281     Если (DestIniFilename.Len() > 0)
1283       Объявляет — static bool bDumpIniLoadInfo = FParse::Param(FCommandLine::Get(), TEXT("dumpiniloads"));
1284       Вызывает UE_CLOGF(bDumpIniLoadInfo, LogConfig, Display, "Looking for saved user ini file: %ls", *DestIniFilename)
1285       Если (DoesConfigFileExistWrapper(*DestIniFilename, nullptr))
1287         Вызывает UE_CLOGF(bDumpIniLoadInfo, LogConfig, Display, "   Found!")
1288         Вызывает Branch->SavedLayer.FillFileFromDisk(*DestIniFilename, false)
1289         Записывает в Branch->SavedLayer.bIsSavedConfigFile значение true
1295   Если (ExistingFile == nullptr && Branch->InMemoryFile.Num() > 0)
1297     Объявляет — bool bForceRegenerate = false;
1300     Объявляет — int32 SourceConfigVersionNum = -1;
1301     Объявляет — int32 CurrentIniVersion = -1;
1302     Объявляет — bool bVersionChanged = false;
1305     Если (Branch->SavedLayer.Num() > 0)
1308       Объявляет — FConfigCommandStreamSection* VersionSection = Branch->SavedLayer.Find(CurrentIniVersionString);
1309       Если (VersionSection)
1311         Объявляет — FConfigValue* VersionKey = VersionSection->Find(*VersionName);
1312         Если (VersionKey)
1314           Вызывает TTypeFromString<int32>::FromString(CurrentIniVersion, *VersionKey->GetValue())
1319       Если (Branch->CombinedStaticLayers.GetInt(*CurrentIniVersionString, *VersionName, SourceConfigVersionNum))
1321         Если (SourceConfigVersionNum > CurrentIniVersion)
1323           Вызывает UE_LOGF(LogInit, Log, "%ls version has been updated. It will be regenerated.", *FPaths::ConvertRelativePathToFull(DestIniFilename))
1324           Записывает в bVersionChanged значение true
1326         Иначе
1326           Если (SourceConfigVersionNum < CurrentIniVersion)
1328             Вызывает UE_LOGF(LogInit, Warning, "%ls version is later than the source. Since the versions are out of sync, nothing will be done.", *FPaths::ConvertRelativePathToFull(DestIniFilename))
1333       Если (FParse::Param(FCommandLine::Get(), TEXT("REGENERATEINIS")) == true)
1335         Записывает в bForceRegenerate значение true
1341     Если (bForceRegenerate)
1343       Вызывает Branch->SavedLayer.Empty()
1345     Иначе
1345       Если (bVersionChanged)
1348         Объявляет — TArray<FString> PreservedSections;
1349         Вызывает Branch->InMemoryFile.GetArray(*CurrentIniVersionString, *PreserveName, PreservedSections)
1352         Объявляет — TSet<FString> SavedKeys;
1353         Вызывает Branch->SavedLayer.GetKeys(SavedKeys)
1354         Перебор — for (const FString& SavedSection : SavedKeys)
1356           Если (!PreservedSections.Contains(SavedSection))
1358             Вызывает Branch->SavedLayer.Remove(*SavedSection)
1363         Вызывает Branch->SavedLayer.FindOrAdd(CurrentIniVersionString).Remove(*VersionName)
1364         Вызывает Branch->SavedLayer.FindOrAdd(CurrentIniVersionString).Add(*VersionName, FConfigValue(FString::Printf(TEXT("%d"), SourceConfigVersionNum), FConfigValue::EValueType::Set))
1368     Вызывает Branch->InMemoryFile.ApplyFile(&Branch->SavedLayer)
1370     Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
1372       Вызывает FConfigFile::OverrideFromCommandline(&Branch->CommandLineOverrides, BaseIniName)
1374       Вызывает Branch->FinalCombinedLayers.ApplyFile(&Branch->CommandLineOverrides)
1375       Вызывает Branch->InMemoryFile.ApplyFile(&Branch->CommandLineOverrides)
1382   Возвращает Branch->InMemoryFile.Num() > 0 || (ExistingFile != nullptr && ExistingFile->Num() > 0)
```

<a id="sym-1199024"></a>

## FConfigFileHierarchy::FConfigFileHierarchy

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1393 · function

```
FConfigFileHierarchy::FConfigFileHierarchy()
```

AST · строки 1393–1395

```
1394 Пустое тело функции.
```

<a id="sym-1199025"></a>

## FConfigFileHierarchy::AddStaticLayer

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1398 · function

```
int32 FConfigFileHierarchy::AddStaticLayer(const FString & Filename,int32 LayerIndex,int32 ExpansionIndex,int32 PlatformIndex,int32 Flags)
```

AST · строки 1398–1403

```
1400 Объявляет — int32 Key = GetStaticKey(LayerIndex, ExpansionIndex, PlatformIndex, Flags);
1401 Вызывает Emplace(Key, FUtf8String(Filename))
1402 Возвращает Key
```

<a id="sym-1199026"></a>

## FConfigContext::EnsureRequiredGlobalPathsHaveBeenInitialized

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1405 · function

```
void FConfigContext::EnsureRequiredGlobalPathsHaveBeenInitialized()
```

AST · строки 1405–1408

```
1407 Вызывает PerformBasicReplacements(TEXT(""), TEXT(""))
```

<a id="sym-1199027"></a>

## FConfigContext::VisualizeHierarchy

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1411 · function

```
void FConfigContext::VisualizeHierarchy(FOutputDevice & Ar,const TCHAR * IniName,const TCHAR * OverridePlatform,const TCHAR * OverrideProjectOrProgramDataDir,const TCHAR * OverridePluginDir,const TArray<FString> * ChildPluginBaseDirs)
```

AST · строки 1411–1432

```
1413 Объявляет — FConfigFile Test;
1414 Объявляет — FConfigContext Context(nullptr, true, OverridePlatform ? FString(OverridePlatform) : FString(), &Test);
1415 Если (OverridePluginDir != nullptr)
1417   Записывает в Context.bIsForPlugin значение true
1418   Записывает в Context.PluginRootDir значение OverridePluginDir
1419   Если (ChildPluginBaseDirs != nullptr)
1421     Записывает в Context.ChildPluginBaseDirs значение *ChildPluginBaseDirs
1425 Если (OverrideProjectOrProgramDataDir != nullptr)
1427   Записывает в Context.ProjectConfigDir значение FPaths::Combine(OverrideProjectOrProgramDataDir, "Config/")
1431 Вызывает Context.VisualizeHierarchy(Ar, IniName)
```

<a id="sym-1199028"></a>

## FConfigContext::VisualizeHierarchy

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 1434 · function

```
void FConfigContext::VisualizeHierarchy(FOutputDevice & Ar,const TCHAR * IniName)
```

AST · строки 1434–1479

```
1436 Вызывает Ar.Logf(TEXT("======================================================="))
1438 Если (bIncludeTagNameInBranchName)
1440   Вызывает ResetBaseIni(*(ConfigFileTag.ToString() + IniName))
1442 Иначе
1444   Вызывает ResetBaseIni(IniName)
1446 Вызывает CachePaths()
1447 Объявляет — bool _;
1448 Вызывает PrepareForLoad(_)
1450 Вызывает Ar.Logf(TEXT("Config hierarchy:"))
1451 Если (ProjectRootDir.Contains(TEXT("/Programs/")))
1453   Вызывает Ar.Logf(TEXT("  Program Data Dir: %s"), *ProjectRootDir)
1455 Иначе
1457   Вызывает Ar.Logf(TEXT("  Project Dir: %s"), *ProjectRootDir)
1459 Вызывает Ar.Logf(TEXT("  Platform: %s"), *Platform)
1460 Если (bIsForPlugin)
1462   Вызывает Ar.Logf(TEXT("  Plugin Root Dir: %s"), *PluginRootDir)
1463   Перебор — for (FString& Child : ChildPluginBaseDirs)
1465     Вызывает Ar.Logf(TEXT("  Plugin Children Dir: %s"), *Child)
1469 Объявляет — TArray<FString> FileList;
1470 Вызывает AddStaticLayersToHierarchy(&FileList, true)
1472 Вызывает Ar.Logf(TEXT("  Files:"))
1473 Перебор — for (const FString& File : FileList)
1475   Вызывает Ar.Logf(TEXT("    %s"), *File)
1478 Вызывает Ar.Logf(TEXT("======================================================="))
```

<a id="sym-1199029"></a>

## IsDirectoryEmpty

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 33 · function

```
bool IsDirectoryEmpty(const TCHAR * InDirectory)
```

AST · строки 33–56

```
35 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
36 Объявляет — struct FVisitor : IPlatformFile::FDirectoryVisitor { FVisitor() : bHasFiles(false) {} bool bHasFiles; virtual bool Visit(const TCHAR*, bool bIsDir) override { if (!bIsDir) { bHasFiles = true; return false; } return true; } } Visitor;
53 Вызывает PlatformFile.IterateDirectory(InDirectory, Visitor)
55 Возвращает !Visitor.bHasFiles
```

<a id="sym-1199030"></a>

## IsDirectoryEmpty::FVisitor::FVisitor

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 38 · function

```
IsDirectoryEmpty::FVisitor::FVisitor()
```

AST · строки 38–38

```
38 Инициализирует — : bHasFiles(false)
38 Пустое тело функции.
```

<a id="sym-1199031"></a>

## IsDirectoryEmpty::FVisitor::Visit

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 41 · function

```
bool IsDirectoryEmpty::FVisitor::Visit(const TCHAR *,bool bIsDir)
```

AST · строки 41–49

```
43 Если (!bIsDir)
45   Записывает в bHasFiles значение true
46   Возвращает false
48 Возвращает true
```

<a id="sym-1199032"></a>

## ProjectSpecificIniPath

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 58 · function

```
FString ProjectSpecificIniPath(const TCHAR * InLeaf)
```

AST · строки 58–61

```
60 Возвращает FPaths::GeneratedConfigDir() / ANSI_TO_TCHAR(FPlatformProperties::PlatformName()) / InLeaf
```

<a id="sym-1199033"></a>

## ProjectAgnosticIniPath

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 63 · function

```
FString ProjectAgnosticIniPath(const TCHAR * InLeaf)
```

AST · строки 63–66

```
65 Возвращает FPaths::GameAgnosticSavedDir() / TEXT("Config") / ANSI_TO_TCHAR(FPlatformProperties::PlatformName()) / InLeaf
```

<a id="sym-1199034"></a>

## MigratePreviousEngineInis

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 69 · function

```
void MigratePreviousEngineInis()
```

AST · строки 69–97

```
71 Если (!FPaths::ShouldSaveToUserDir() && !FApp::IsEngineInstalled())
74   Завершает вызов без значения
77 Объявляет — int32 MinorVersion = FEngineVersion::Current().GetMinor() - 1;
79 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
80 Цикл с условием — while(MinorVersion >= 0)
82   Объявляет — const FEngineVersion PreviousVersion((uint16)FEngineVersion::Current().GetMajor(), (uint16)(MinorVersion--), 0, 0, FString());
84   Объявляет — const FString Directory = FString(FPlatformProcess::UserSettingsDir()) / VERSION_TEXT(EPIC_PRODUCT_IDENTIFIER) / PreviousVersion.ToString(EVersionComponent::Minor) / TEXT("Saved") / TEXT("Config") / ANSI_TO_TCHAR(FPlatformProperties::PlatformName());
85   Если (FPaths::DirectoryExists(Directory))
87     Объявляет — const FString DestDir = ProjectAgnosticIniPath(TEXT(""));
88     Если (PlatformFile.CreateDirectoryTree(*DestDir))
90       Вызывает PlatformFile.CopyDirectoryTree(*DestDir, *Directory, false)
94     Завершает вызов без значения
```

<a id="sym-1199035"></a>

## FConfigManifest::UpgradeFromPreviousVersions

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 99 · function

```
void FConfigManifest::UpgradeFromPreviousVersions()
```

AST · строки 99–137

```
102 Объявляет — FConfigFile Manifest;
104 Объявляет — const FString ManifestFilename = ProjectAgnosticIniPath(TEXT("Manifest.ini"));
106 Если (!FPaths::FileExists(ManifestFilename) && IsDirectoryEmpty(*FPaths::GetPath(ManifestFilename)))
109   Вызывает MigratePreviousEngineInis()
112 Объявляет — const EConfigManifestVersion LatestVersion = (EConfigManifestVersion)((int32)EConfigManifestVersion::NumOfVersions - 1);
113 Объявляет — EConfigManifestVersion CurrentVersion = EConfigManifestVersion::Initial;
115 Если (FPaths::FileExists(ManifestFilename))
118   Вызывает Manifest.Read(*ManifestFilename)
120   Объявляет — int64 Version = 0;
121   Если (Manifest.GetInt64(TEXT("Manifest"), TEXT("Version"), Version) && Version < (int64)EConfigManifestVersion::NumOfVersions)
123     Записывает в CurrentVersion значение (EConfigManifestVersion)Version
127 Если (CurrentVersion == LatestVersion)
129   Завершает вызов без значения
132 Записывает в CurrentVersion значение UpgradeFromVersion(CurrentVersion)
135 Вызывает Manifest.SetInt64(TEXT("Manifest"), TEXT("Version"), (int64)CurrentVersion)
136 Вызывает Manifest.Write(ManifestFilename)
```

<a id="sym-1199036"></a>

## CombineConfig

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 140 · function

```
void CombineConfig(const TCHAR * Base,const TCHAR * Other,const TCHAR * Output)
```

AST · строки 140–148

```
142 Объявляет — FConfigFile Config;
144 Вызывает Config.Read(Base)
145 Вызывает Config.Combine(Other)
147 Вызывает Config.Write(Output, false /*bDoRemoteWrite*/)
```

<a id="sym-1199037"></a>

## MigrateToAgnosticIni

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 151 · function

```
void MigrateToAgnosticIni(const TCHAR * SrcIniName,const TCHAR * DstIniName)
```

AST · строки 151–167

```
153 Объявляет — const FString OldIni = ProjectSpecificIniPath(SrcIniName);
154 Объявляет — const FString NewIni = ProjectAgnosticIniPath(DstIniName);
156 Если (FPaths::FileExists(OldIni))
158   Если (!FPaths::FileExists(NewIni))
160     Вызывает IFileManager::Get().Move(*NewIni, *OldIni)
162   Иначе
164     Вызывает CombineConfig(*NewIni, *OldIni, *NewIni)
```

<a id="sym-1199038"></a>

## MigrateToAgnosticIni

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 170 · function

```
void MigrateToAgnosticIni(const TCHAR * IniName)
```

Передаёт управление MigrateToAgnosticIni с аргументами IniName, IniName. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает MigrateToAgnosticIni(IniName, IniName)
```

<a id="sym-1199039"></a>

## RenameIni

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 176 · function

```
void RenameIni(const TCHAR * OldIni,const TCHAR * NewIni)
```

AST · строки 176–189

```
178 Если (FPaths::FileExists(OldIni))
180   Если (!FPaths::FileExists(NewIni))
182     Вызывает IFileManager::Get().Move(NewIni, OldIni)
184   Иначе
186     Вызывает CombineConfig(NewIni, OldIni, NewIni)
```

<a id="sym-1199040"></a>

## FConfigManifest::MigrateEditorUserSettings

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 191 · function

```
void FConfigManifest::MigrateEditorUserSettings()
```

AST · строки 191–221

```
193 Объявляет — const FString EditorUserSettingsFilename = ProjectSpecificIniPath(TEXT("EditorUserSettings.ini"));
194 Если (!FPaths::FileExists(EditorUserSettingsFilename))
196   Завершает вызов без значения
200 Объявляет — FConfigFile OldIni;
201 Записывает в OldIni.NoSave значение true
202 Вызывает OldIni.Read(EditorUserSettingsFilename)
204 Если (OldIni.Num() != 0)
207   Вызывает MigrateConfigSection(OldIni, TEXT("/Script/UnrealEd.EditorUserSettings"), TEXT("/Script/UnrealEd.EditorPerProjectUserSettings"))
209   Объявляет — const FString EditorPerProjectUserSettingsFilename = ProjectSpecificIniPath(TEXT("EditorPerProjectUserSettings.ini"));
211   Объявляет — FConfigFile NewIni;
212   Вызывает NewIni.Read(EditorPerProjectUserSettingsFilename)
213   Вызывает NewIni.AddMissingProperties(OldIni)
214   Если (!NewIni.Write(EditorPerProjectUserSettingsFilename, false))
216     Завершает вызов без значения
220 Вызывает IFileManager::Get().Move(*(EditorUserSettingsFilename + TEXT(".bak")), *EditorUserSettingsFilename)
```

<a id="sym-1199041"></a>

## FConfigManifest::UpgradeFromVersion

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 223 · function

```
EConfigManifestVersion FConfigManifest::UpgradeFromVersion(EConfigManifestVersion FromVersion)
```

AST · строки 223–261

```
227 Если (FromVersion < EConfigManifestVersion::RenameEditorAgnosticSettings)
230   Объявляет — auto Path = ProjectAgnosticIniPath(TEXT("EditorSettings.ini"));
231   Вызывает RenameIni(*ProjectAgnosticIniPath(TEXT("EditorGameAgnostic.ini")), *Path)
233   Объявляет — FConfigFile EditorSettings;
234   Вызывает EditorSettings.Read(Path)
235   Вызывает MigrateConfigSection(EditorSettings, TEXT("/Script/UnrealEd.EditorGameAgnosticSettings"), TEXT("/Script/UnrealEd.EditorSettings"))
236   Вызывает EditorSettings.Write(Path, false /*bDoRemoteWrite*/)
238   Записывает в FromVersion значение EConfigManifestVersion::RenameEditorAgnosticSettings
241 Если (FromVersion < EConfigManifestVersion::MigrateProjectSpecificInisToAgnostic)
243   Если (!FApp::HasProjectName())
246     Возвращает FromVersion
254   Вызывает MigrateToAgnosticIni(TEXT("EditorLayout.ini"))
255   Вызывает MigrateToAgnosticIni(TEXT("EditorKeyBindings.ini"))
257   Записывает в FromVersion значение EConfigManifestVersion::MigrateProjectSpecificInisToAgnostic
260 Возвращает FromVersion
```

<a id="sym-1199042"></a>

## FConfigManifest::MigrateConfigSection

Source/Runtime/Core/Private/Misc/ConfigManifest.cpp, строка 263 · function

```
void FConfigManifest::MigrateConfigSection(FConfigFile & ConfigFile,const TCHAR * OldSectionName,const TCHAR * NewSectionName)
```

AST · строки 263–288

```
265 Объявляет — const FConfigSection* OldSection = ConfigFile.FindSection(OldSectionName);
266 Если (OldSection)
268   Объявляет — const FConfigSection* NewSection = ConfigFile.FindSection(NewSectionName);
269   Если (NewSection)
271     Перебор — for (auto& Setting : *OldSection)
273       Если (!NewSection->Contains(Setting.Key))
275         Вызывает ConfigFile.AddToSection(NewSectionName, Setting.Key, Setting.Value.GetSavedValue())
279   Иначе
282     Объявляет — FConfigSection SectionCopy = *OldSection;
283     Вызывает ConfigFile.Add(NewSectionName, MoveTemp(SectionCopy))
284     Вызывает ConfigFile.Remove(OldSectionName)
286   Записывает в ConfigFile.Dirty значение true
```

<a id="sym-1199043"></a>

## FConfigManifest::UpgradeFromPreviousVersions

Source/Runtime/Core/Private/Misc/ConfigManifest.h, строка 18 · prototype

```
void FConfigManifest::UpgradeFromPreviousVersions()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199035)

Комментарий исходника

```
Perform miscellaneous upgrade of config files. Tracked by the version number stored in Manifest.ini.
Should be called before any global config initialization to ensure that the relevant files have been upgraded.
```

<a id="sym-1199044"></a>

## FConfigManifest::MigrateEditorUserSettings

Source/Runtime/Core/Private/Misc/ConfigManifest.h, строка 21 · prototype

```
void FConfigManifest::MigrateEditorUserSettings()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199040)

Комментарий исходника

```
Migrate what was previously EditorUserSettings.ini to EditorPerProjectUserSettings.ini, if the former exists.
```

<a id="sym-1199045"></a>

## FConfigManifest::MigrateConfigSection

Source/Runtime/Core/Private/Misc/ConfigManifest.h, строка 24 · prototype

```
void FConfigManifest::MigrateConfigSection(FConfigFile & ConfigFile,const TCHAR * OldSection,const TCHAR * NewSection)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199042)

Комментарий исходника

```
Migrate a config section to a new section, only overwriting entries that don't exist in the new section.
```

<a id="sym-1199046"></a>

## FConfigManifest::UpgradeFromVersion

Source/Runtime/Core/Private/Misc/ConfigManifest.h, строка 29 · prototype

```
EConfigManifestVersion FConfigManifest::UpgradeFromVersion(EConfigManifestVersion FromVersion)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199041)

Комментарий исходника

```
Upgrade the config from the specified version, returning the current version after the upgrade (may be the same as FromVersion if upgrade was not possible).
```

<a id="sym-1199047"></a>

## UE::DynamicConfig::PerformDynamicConfig

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 29 · function

```
void UE::DynamicConfig::PerformDynamicConfig(FName Tag,TFunction<void (class FConfigModificationTracker *)> PerformModification,TFunction<void (class FConfigModificationTracker *)> PostModification)
```

AST · строки 29–119

```
32 Объявляет — FConfigModificationTracker ChangeTracker;
33 Записывает в ChangeTracker.bTrackModifiedSections значение true
36 Вызывает PerformModification(&ChangeTracker)
39 Если (ChangeTracker.ModifiedSectionsPerBranch.Num() > 0)
41   Если (ReloadObjects.IsBound())
44     Перебор — for (const auto& BranchPair : ChangeTracker.ModifiedSectionsPerBranch)
49       Объявляет — FString IniNameString = BranchPair.Key.ToString();
50       Вызывает GConfig->GetArray(TEXT("DynamicLayerClassReloadControl"), TEXT("SkipReloadInstances"), ChangeTracker.ClassesToSkipInstances, IniNameString)
51       Вызывает GConfig->GetArray(TEXT("DynamicLayerClassReloadControl"), TEXT("SkipReloadSubclasses"), ChangeTracker.ClassesToSkipSubclasses, IniNameString)
55     Вызывает ReloadObjects.Broadcast(&ChangeTracker)
59   Вызывает UpdateCVarsAndDeviceProfiles.Broadcast(&ChangeTracker)
62 Если (PostModification != nullptr)
64   Вызывает PostModification(&ChangeTracker)
67 Ветка препроцессора — #if !UE_BUILD_SHIPPING
69   Если (ChangeTracker.bTrackLoadedFiles)
71     Вызывает UE_LOGF(LogConfig, Verbose, "Modified Files:")
72     Перебор — for (FString& File : ChangeTracker.LoadedFiles)
74       Вызывает UE_LOGF(LogConfig, Verbose, "  %ls", *File)
78   Если (ChangeTracker.bTrackModifiedSections)
80     Вызывает UE_LOGF(LogConfig, Verbose, "Modified sections:")
81     Перебор — for (auto Pair : ChangeTracker.ModifiedSectionsPerBranch)
83       Вызывает UE_LOGF(LogConfig, Verbose, "  Branch: %ls", *Pair.Key.ToString())
84       Перебор — for (FString& Section : Pair.Value)
86         Вызывает UE_LOGF(LogConfig, Verbose, "    %ls", *Section)
90     Если (ChangeTracker.CVars.Num() > 0)
92       Вызывает UE_LOGF(LogConfig, Verbose, "Modified Cvars:")
93       Перебор — for (const auto& SectionPair : ChangeTracker.CVars)
95         Объявляет — const FConfigModificationTracker::FCVarTracker& CVars = SectionPair.Value;
97         Вызывает UE_LOGF(LogConfig, Verbose, "  Branch: %ls, SetBy Priority: %d", *SectionPair.Key, CVars.CVarPriority)
100         Перебор — for (const auto& TagPair : CVars.CVarEntriesPerBranchPerTag)
102           Вызывает UE_LOGF(LogConfig, Verbose, "    Tag %ls:", *TagPair.Key.ToString())
103           Перебор — for (const auto& BranchPair : TagPair.Value)
105             Вызывает UE_LOGF(LogConfig, Verbose, "      Section %ls:", *BranchPair.Key.ToString())
106             Объявляет — const FConfigSection& Section = BranchPair.Value;
108             Перебор — for (const auto& CVarPair : Section)
110               Вызывает UE_LOGF(LogConfig, Verbose, "        %ls = %ls", *CVarPair.Key.ToString(), *CVarPair.Value.GetValue())
```

<a id="sym-1199048"></a>

## UE::ConfigUtilities::ConvertValueFromHumanFriendlyValue

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 129 · function

```
const TCHAR * UE::ConfigUtilities::ConvertValueFromHumanFriendlyValue(const TCHAR * Value)
```

AST · строки 129–148

```
131 Объявляет — static const TCHAR* OnValue = TEXT("1");
132 Объявляет — static const TCHAR* OffValue = TEXT("0");
135 Если (FCString::Stricmp(Value, TEXT("True")) == 0 || FCString::Stricmp(Value, TEXT("Yes")) == 0 || FCString::Stricmp(Value, TEXT("On")) == 0)
139   Возвращает OnValue
141 Иначе
141   Если (FCString::Stricmp(Value, TEXT("False")) == 0 || FCString::Stricmp(Value, TEXT("No")) == 0 || FCString::Stricmp(Value, TEXT("Off")) == 0)
145     Возвращает OffValue
147 Возвращает Value
```

<a id="sym-1199049"></a>

## UE::ConfigUtilities::LoadCVarsFromFileForNextBoot

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 153 · function

```
void UE::ConfigUtilities::LoadCVarsFromFileForNextBoot(TMap<FString,FString> & OutCVars)
```

AST · строки 153–200

```
155 Если (!FPaths::HasProjectPersistentDownloadDir())
157   Вызывает UE_LOGF(LogConfig, Log, "No project persistent download dir available for boot hotfix")
158   Завершает вызов без значения
161 Объявляет — IFileManager& FileManager = IFileManager::Get();
163 Объявляет — const FString FullPath = FPaths::ProjectPersistentDownloadDir() / UE_HOTFIX_FOR_NEXT_BOOT_FILENAME;
165 Если (!FileManager.FileExists(*FullPath))
167   Вызывает UE_LOGF(LogConfig, Log, "No local boot hotfix file found at: [%ls]", *FullPath)
168   Завершает вызов без значения
171 Объявляет — FString Content;
172 Если (!FFileHelper::LoadFileToString(Content, *FullPath))
174   Вызывает UE_LOGF(LogConfig, Error, "Failed to load local boot hotfix file: [%ls]", *FullPath)
175   Завершает вызов без значения
181 Если (!FileManager.Delete(*FullPath, true/*RequireExists*/))
183   Вызывает UE_LOGF(LogConfig, Error, "Failed to delete local boot hotfix file [%ls]", *FullPath)
186 Вызывает UE_LOGF(LogConfig, Log, "Local boot hotfix file [%ls] loaded and deleted", *FullPath)
188 Объявляет — TArray<FString> Lines;
189 Вызывает Content.ParseIntoArrayLines(Lines)
191 Перебор — for (const FString& Line : Lines)
193   Объявляет — FString Key;
194   Объявляет — FString Value;
195   Если (ensure(Line.Split(TEXT("="), &Key, &Value)))
197     Записывает в OutCVars.FindOrAdd(Key) значение Value
```

<a id="sym-1199050"></a>

## UE::ConfigUtilities::SaveCVarForNextBoot

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 203 · function

```
void UE::ConfigUtilities::SaveCVarForNextBoot(const TCHAR * Key,const TCHAR * Value)
```

AST · строки 203–257

```
205 Ветка препроцессора — #if !UE_SERVER
206   Если (!FPaths::HasProjectPersistentDownloadDir())
208     Вызывает UE_LOGF(LogConfig, Log, "No persistent download dir, ignoring CVar %ls hotfix for next boot", Key)
209     Завершает вызов без значения
212   Объявляет — FString StrKey(Key);
213   Объявляет — FString StrValue(Value);
215   Ветка препроцессора — #if PLATFORM_WRITES_ARE_SLOW
216     Вызывает AsyncPool(*GIOThreadPool, [StrKey, StrValue] { TMap<FString, FString> CVarsToSave; // Read from file, in case there are more than one cvar hotfix event in same run LoadCVarsFromFileForNextBoot(CVarsToSave); CVarsToSave.FindOrAdd(StrKey) = StrValue; FString ContentToSave; for (const TPair<FString, FString>& CVarPair : CVarsToSave) { ContentToSave.Append(FString::Format(TEXT("{0}={1}\r\n"), { CVarPair.Key, CVarPair.Value })); } const FString FullPath = FPaths::ProjectPersistentDownloadDir() / UE_HOTFIX_FOR_NEXT_BOOT_FILENAME; FFileHelper::SaveStringToFile(ContentToSave, *FullPath); UE_LOGF(LogConfig, Log, "Local boot hotfix file [%ls] saved with hotfixed CVar: %ls=%ls", *FullPath, *StrKey, *StrValue); })
235     Ветка препроцессора — #else
236       Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [StrKey, StrValue] { TMap<FString, FString> CVarsToSave; // Read from file, in case there are more than one cvar hotfix event in same run LoadCVarsFromFileForNextBoot(CVarsToSave); CVarsToSave.FindOrAdd(StrKey) = StrValue; FString ContentToSave; for (const TPair<FString, FString>& CVarPair : CVarsToSave) { ContentToSave.Append(FString::Format(TEXT("{0}={1}\r\n"), { CVarPair.Key, CVarPair.Value })); } const FString FullPath = FPaths::ProjectPersistentDownloadDir() / UE_HOTFIX_FOR_NEXT_BOOT_FILENAME; FFileHelper::SaveStringToFile(ContentToSave, *FullPath); UE_LOGF(LogConfig, Log, "Local boot hotfix file [%ls] saved with hotfixed CVar: %ls=%ls", *FullPath, *StrKey, *StrValue); }, LowLevelTasks::ETaskPriority::BackgroundLow)
```

<a id="sym-1199051"></a>

## UE::ConfigUtilities::SaveCVarForNextBoot::__anond3b6aef80102

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 216 · function

```
UE::ConfigUtilities::SaveCVarForNextBoot::__anond3b6aef80102
```

Лямбда AST · строки 216–234

```
216 Захват лямбды — [StrKey, StrValue]
217 Объявляет — TMap<FString, FString> CVarsToSave;
220 Вызывает LoadCVarsFromFileForNextBoot(CVarsToSave)
222 Записывает в CVarsToSave.FindOrAdd(StrKey) значение StrValue
224 Объявляет — FString ContentToSave;
225 Перебор — for (const TPair<FString, FString>& CVarPair : CVarsToSave)
227   Вызывает ContentToSave.Append(FString::Format(TEXT("{0}={1}\r\n"), { CVarPair.Key, CVarPair.Value }))
230 Объявляет — const FString FullPath = FPaths::ProjectPersistentDownloadDir() / UE_HOTFIX_FOR_NEXT_BOOT_FILENAME;
231 Вызывает FFileHelper::SaveStringToFile(ContentToSave, *FullPath)
233 Вызывает UE_LOGF(LogConfig, Log, "Local boot hotfix file [%ls] saved with hotfixed CVar: %ls=%ls", *FullPath, *StrKey, *StrValue)
```

<a id="sym-1199052"></a>

## UE::ConfigUtilities::SaveCVarForNextBoot::__anond3b6aef80202

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 236 · function

```
UE::ConfigUtilities::SaveCVarForNextBoot::__anond3b6aef80202
```

Лямбда AST · строки 236–254

```
236 Захват лямбды — [StrKey, StrValue]
237 Объявляет — TMap<FString, FString> CVarsToSave;
240 Вызывает LoadCVarsFromFileForNextBoot(CVarsToSave)
242 Записывает в CVarsToSave.FindOrAdd(StrKey) значение StrValue
244 Объявляет — FString ContentToSave;
245 Перебор — for (const TPair<FString, FString>& CVarPair : CVarsToSave)
247   Вызывает ContentToSave.Append(FString::Format(TEXT("{0}={1}\r\n"), { CVarPair.Key, CVarPair.Value }))
250 Объявляет — const FString FullPath = FPaths::ProjectPersistentDownloadDir() / UE_HOTFIX_FOR_NEXT_BOOT_FILENAME;
251 Вызывает FFileHelper::SaveStringToFile(ContentToSave, *FullPath)
253 Вызывает UE_LOGF(LogConfig, Log, "Local boot hotfix file [%ls] saved with hotfixed CVar: %ls=%ls", *FullPath, *StrKey, *StrValue)
```

<a id="sym-1199053"></a>

## UE::ConfigUtilities::ApplyCVarsFromBootHotfix

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 263 · function

```
void UE::ConfigUtilities::ApplyCVarsFromBootHotfix()
```

AST · строки 263–305

```
265 Ветка препроцессора — #if !UE_SERVER
266   Объявляет — TMap<FString, FString> CVarsToApply;
267   Вызывает LoadCVarsFromFileForNextBoot(CVarsToApply)
269   Ветка препроцессора — #if !UE_BUILD_SHIPPING
271     Объявляет — FString BootCvars;
272     Если (FParse::Value(FCommandLine::Get(), TEXT("BootHotfixCvars="), BootCvars))
274       Объявляет — TArray<FString> Pairs;
275       Вызывает BootCvars.ParseIntoArray(Pairs, TEXT(","), true)
276       Перебор — for (const FString& Pair : Pairs)
278         Объявляет — FString Key, Value;
279         Если (Pair.Split(TEXT("="), &Key, &Value))
281           Вызывает CVarsToApply.Add(Key, Value)
282           Вызывает UE_LOGF(LogConfig, Log, "Applied commandline boot hotfix cvar %ls=%ls", *Key, *Value)
288   Цикл — for (auto It = CVarsToApply.CreateIterator(); It; ++It)
290     Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*It->Key);
291     Если (CVar && CVar->TestFlags(ECVF_SaveForNextBoot))
293       Вызывает CVar->Set(*It->Value, ECVF_SetByHotfix)
294       Вызывает It.RemoveCurrent()
298   Ветка препроцессора — #if UE_EDITOR
299     Если (!CVarsToApply.IsEmpty())
301       Записывает в CVarsToApplyForDlls значение MoveTemp(CVarsToApply)
```

<a id="sym-1199054"></a>

## UE::ConfigUtilities::ApplyCVarOfDllFromBootHotfix

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 308 · function

```
void UE::ConfigUtilities::ApplyCVarOfDllFromBootHotfix(const TCHAR * Key,IConsoleObject * Obj)
```

AST · строки 308–319

```
310 Объявляет — FString* Value = CVarsToApplyForDlls.Find(Key);
311 Если (Value)
313   Если (IConsoleVariable* CVar = Obj->AsVariable())
315     Вызывает CVar->Set(*(*Value), ECVF_SetByHotfix)
317   Вызывает CVarsToApplyForDlls.Remove(Key)
```

<a id="sym-1199055"></a>

## UE::ConfigUtilities::OnSetCVarFromIniEntry

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 322 · function

```
void UE::ConfigUtilities::OnSetCVarFromIniEntry(const TCHAR * IniFile,const TCHAR * Key,const TCHAR * Value,uint32 SetBy,bool bAllowCheating,bool bNoLogging,FName Tag)
```

AST · строки 322–427

```
324 Вызывает check(IniFile && Key && Value)
325 Вызывает check((SetBy & ECVF_FlagMask) == 0)
327 Записывает в Value значение ConvertValueFromHumanFriendlyValue(Value)
330 Объявляет — bool bTrackFrequentCalls = false;
331 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(Key, bTrackFrequentCalls);
333 Если (CVar)
335   Объявляет — bool bCheatFlag = CVar->TestFlags(EConsoleVariableFlags::ECVF_Cheat);
337   Если (SetBy == ECVF_SetByScalability)
339     Если (!CVar->TestFlags(EConsoleVariableFlags::ECVF_Scalability) && !CVar->TestFlags(EConsoleVariableFlags::ECVF_ScalabilityGroup))
341       Объявляет — FString Msg = FString::Printf(TEXT("Scalability.ini can only set ECVF_Scalability console variables ('%s'='%s' is ignored)"), Key, Value);
342       Вызывает ensureMsgf(false, TEXT("%s"), *Msg)
343       Вызывает UE_LOGF(LogConfig, Log, "%ls", *Msg)
344       Завершает вызов без значения
348   Объявляет — bool bAllowChange = !bCheatFlag || bAllowCheating;
350   Если (bAllowChange)
352     Ветка препроцессора — #if !NO_LOGGING
353       Объявляет — bool BoolValue = CVar->IsVariableBool() ? CVar->GetBool() : false;
354       Объявляет — int32 IntValue = CVar->IsVariableInt() ? CVar->GetInt() : 0;
355       Объявляет — float FloatValue = CVar->IsVariableFloat() ? CVar->GetFloat() : 0.0f;
356       Объявляет — FString StringValue = CVar->IsVariableString() ? CVar->GetString() : FString();
357       Объявляет — bool bFirstSet = (CVar->GetFlags() & ECVF_SetByMask) == ECVF_SetByConstructor;
359     Если (SetBy == ECVF_SetByMask)
361       Вызывает CVar->SetWithCurrentPriority(Value, Tag)
363     Иначе
365       Вызывает CVar->Set(Value, (EConsoleVariableFlags)SetBy, Tag)
367     Ветка препроцессора — #if !NO_LOGGING
368       Объявляет — bool bChanged = bFirstSet;
369       Если (!bChanged)
371         Если (CVar->IsVariableBool())
373           Записывает в bChanged значение BoolValue != CVar->GetBool()
375         Иначе
375           Если (CVar->IsVariableInt())
377             Записывает в bChanged значение IntValue != CVar->GetInt()
379           Иначе
379             Если (CVar->IsVariableFloat())
381               Записывает в bChanged значение FloatValue != CVar->GetFloat()
383             Иначе
383               Если (CVar->IsVariableString())
385                 Записывает в bChanged значение StringValue != CVar->GetString()
388       Вызывает UE_CLOGF(!bNoLogging && bChanged, LogConfig, Log, "Set CVar [[%ls:%ls]]", Key, Value)
391   Иначе
393     Ветка препроцессора — #if !DISABLE_CHEAT_CVARS
394       Если (bCheatFlag)
397         Если (FCString::Stricmp(Key, TEXT("con.DebugEarlyCheat")) != 0)
399           Вызывает ensureMsgf(false, TEXT("The ini file '%s' tries to set the console variable '%s' marked with ECVF_Cheat, this is only allowed in consolevariables.ini"), IniFile, Key)
406   Если (CVar->TestFlags(ECVF_SaveForNextBoot) && (SetBy == ECVF_SetByHotfix))
408     Вызывает UE_LOGF(LogConfig, Log, "Saving %ls for boot hotfix", Key)
409     Вызывает SaveCVarForNextBoot(Key, Value)
412 Иначе
414   Если (Tag != NAME_None)
416     Вызывает UE_LOGF(LogConfig, Warning, "Setting unregistered CVar %ls with Tag %ls. This will not be unloaded when the Taqg is unloaded, and it won't be usable until registered in code.", Key, *Tag.ToString())
421   Вызывает IConsoleManager::Get().RegisterConsoleVariable(Key, Value, TEXT("IAmNoRealVariable"), (uint32)ECVF_Unregistered | (uint32)ECVF_CreatedFromIni | SetBy)
423   Ветка препроцессора — #if !UE_BUILD_SHIPPING
424     Вызывает UE_LOGF(LogConfig, Log, "CVar [[%ls:%ls]] deferred - dummy variable created", Key, Value)
```

<a id="sym-1199056"></a>

## UE::ConfigUtilities::ApplyCVarSettingsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 430 · function

```
void UE::ConfigUtilities::ApplyCVarSettingsFromIni(const TCHAR * InSectionName,const TCHAR * InIniFilename,uint32 SetBy,bool bAllowCheating,FName Tag)
```

AST · строки 430–447

```
432 Вызывает FCoreDelegates::OnApplyCVarFromIni.Broadcast(InSectionName, InIniFilename, SetBy, bAllowCheating)
434 Вызывает UE_LOGF(LogConfig,Log,"Applying CVar settings from Section [%ls] File [%ls]",InSectionName,InIniFilename)
436 Если (const FConfigSection* Section = GConfig->GetSection(InSectionName, false, InIniFilename))
438   Цикл — for (FConfigSectionMap::TConstIterator It(*Section); It; ++It)
440     Объявляет — TStringBuilder<128> KeyString;
441     Вызывает It.Key().ToString(KeyString)
442     Объявляет — const FString& ValueString = It.Value().GetValue();
444     Вызывает OnSetCVarFromIniEntry(InIniFilename, *KeyString, *ValueString, SetBy, bAllowCheating, false, Tag)
```

<a id="sym-1199057"></a>

## UE::ConfigUtilities::ForEachCVarInSectionFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 449 · function

```
void UE::ConfigUtilities::ForEachCVarInSectionFromIni(const TCHAR * InSectionName,const TCHAR * InIniFilename,TFunction<void (IConsoleVariable * CVar,const FString & KeyString,const FString & ValueString)> InEvaluationFunction)
```

AST · строки 449–465

```
451 Если (const FConfigSection* Section = GConfig->GetSection(InSectionName, false, InIniFilename))
453   Цикл — for (FConfigSectionMap::TConstIterator It(*Section); It; ++It)
455     Объявляет — const FString& KeyString = It.Key().ToString();
456     Объявляет — const FString& ValueString = ConvertValueFromHumanFriendlyValue(*It.Value().GetValue());
458     Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*KeyString);
459     Если (CVar)
461       Вызывает InEvaluationFunction(CVar, KeyString, ValueString)
```

<a id="sym-1199058"></a>

## UE::ConfigUtilities::FCVarIniHistoryHelper::FCVarIniHistory::FCVarIniHistory

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 476 · function

```
UE::ConfigUtilities::FCVarIniHistoryHelper::FCVarIniHistory::FCVarIniHistory(const FString & InSectionName,const FString & InIniName,uint32 InSetBy,bool InbAllowCheating)
```

AST · строки 476–478

```
476 Инициализирует — : SectionName(InSectionName), FileName(InIniName), SetBy(InSetBy), bAllowCheating(InbAllowCheating)
478 Пустое тело функции.
```

<a id="sym-1199059"></a>

## UE::ConfigUtilities::FCVarIniHistoryHelper::OnApplyCVarFromIniCallback

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 488 · function

```
void UE::ConfigUtilities::FCVarIniHistoryHelper::OnApplyCVarFromIniCallback(const TCHAR * SectionName,const TCHAR * IniFilename,uint32 SetBy,bool bAllowCheating)
```

AST · строки 488–495

```
490 Если ( bRecurseCheck == true )
492   Завершает вызов без значения
494 Вызывает CVarIniHistory.Add(FCVarIniHistory(SectionName, IniFilename, SetBy, bAllowCheating))
```

<a id="sym-1199060"></a>

## UE::ConfigUtilities::FCVarIniHistoryHelper::FCVarIniHistoryHelper

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 499 · function

```
UE::ConfigUtilities::FCVarIniHistoryHelper::FCVarIniHistoryHelper()
```

AST · строки 499–502

```
499 Инициализирует — : bRecurseCheck( false )
501 Вызывает FCoreDelegates::OnApplyCVarFromIni.AddRaw(this, &FCVarIniHistoryHelper::OnApplyCVarFromIniCallback)
```

<a id="sym-1199061"></a>

## UE::ConfigUtilities::FCVarIniHistoryHelper::~FCVarIniHistoryHelper

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 504 · function

```
UE::ConfigUtilities::FCVarIniHistoryHelper::~FCVarIniHistoryHelper()
```

Передаёт управление FCoreDelegates::OnApplyCVarFromIni.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает FCoreDelegates::OnApplyCVarFromIni.RemoveAll(this)
```

<a id="sym-1199062"></a>

## UE::ConfigUtilities::FCVarIniHistoryHelper::ReapplyIniHistory

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 509 · function

```
void UE::ConfigUtilities::FCVarIniHistoryHelper::ReapplyIniHistory()
```

AST · строки 509–570

```
511 Перебор — for (const FCVarIniHistory& IniHistory : CVarIniHistory)
513   Объявляет — const FString& SectionName = IniHistory.SectionName;
514   Объявляет — const FString& IniFilename = IniHistory.FileName;
515   Объявляет — const uint32& SetBy = IniHistory.SetBy;
516   Если (const FConfigSection* Section = GConfig->GetSection(*SectionName, false, *IniFilename))
518     Цикл — for (FConfigSectionMap::TConstIterator It(*Section); It; ++It)
520       Объявляет — TStringBuilder<128> KeyString;
521       Вызывает It.Key().ToString(KeyString)
522       Объявляет — const FString& ValueString = It.Value().GetValue();
524       Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*KeyString);
526       Если ( !CVar )
528         Переходит к следующей итерации — continue;
533       Если (!CVar->TestFlags((EConsoleVariableFlags)SetBy))
535         Переходит к следующей итерации — continue;
539       Объявляет — const TCHAR* HumanFriendlyValue = ConvertValueFromHumanFriendlyValue(*ValueString);
540       Объявляет — const FString CurrentValue = CVar->GetString();
541       Если (CurrentValue.Compare(HumanFriendlyValue, ESearchCase::CaseSensitive) == 0)
543         Переходит к следующей итерации — continue;
545       Иначе
548         Если (CurrentValue.Compare(HumanFriendlyValue, ESearchCase::IgnoreCase) == 0)
550           Переходит к следующей итерации — continue;
554       Если (CVar->TestFlags(EConsoleVariableFlags::ECVF_ReadOnly) )
556         Вызывает UE_LOGF(LogConfig, Warning, "Failed to change Readonly CVAR value %ls %ls -> %ls Config %ls %ls", *KeyString, *CurrentValue, HumanFriendlyValue, *IniFilename, *SectionName)
559         Переходит к следующей итерации — continue;
562       Вызывает UE_LOGF(LogConfig, Display, "Applied changed CVAR value %ls %ls -> %ls Config %ls %ls", *KeyString, *CurrentValue, HumanFriendlyValue, *IniFilename, *SectionName)
565       Вызывает OnSetCVarFromIniEntry(*IniFilename, *KeyString, *ValueString, SetBy, IniHistory.bAllowCheating, false)
569 Записывает в bRecurseCheck значение false
```

<a id="sym-1199063"></a>

## UE::ConfigUtilities::LexToString

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 585 · function

```
const TCHAR * UE::ConfigUtilities::LexToString(HistoryType Type)
```

AST · строки 585–595

```
587 Объявляет — static const TCHAR* Strings[] = { TEXT("Value"), TEXT("Section"), TEXT("SectionName") };
592 Операция — using UnderType = __underlying_type(HistoryType);
593 Операция — static_assert(static_cast<UnderType>(HistoryType::Count) == UE_ARRAY_COUNT(Strings), "");
594 Возвращает Strings[static_cast<UnderType>(Type)]
```

<a id="sym-1199064"></a>

## UE::ConfigUtilities::GetTypeHash

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 605 · function

```
uint32 UE::ConfigUtilities::GetTypeHash(const FConfigHistory & CH)
```

AST · строки 605–612

```
607 Объявляет — uint32 Hash = ::GetTypeHash(CH.Type);
608 Записывает в Hash значение HashCombine(Hash, GetTypeHash(CH.FileName))
609 Записывает в Hash значение HashCombine(Hash, GetTypeHash(CH.SectionName))
610 Записывает в Hash значение HashCombine(Hash, GetTypeHash(CH.Key))
611 Возвращает Hash
```

<a id="sym-1199065"></a>

## UE::ConfigUtilities::operator ==

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 613 · function

```
bool UE::ConfigUtilities::operator ==(const FConfigHistory & A,const FConfigHistory & B)
```

AST · строки 613–620

```
615 Возвращает A.Type == B.Type && A.FileName == B.FileName && A.SectionName == B.SectionName && A.Key == B.Key
```

<a id="sym-1199066"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::OnConfigValueRead

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 624 · function

```
void UE::ConfigUtilities::FConfigHistoryHelper::OnConfigValueRead(const TCHAR * FileName,const TCHAR * SectionName,const TCHAR * Key)
```

Передаёт управление History.Emplace с аргументами FConfigHistory{ HistoryType::Value, FileName, SectionName, Key }. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает History.Emplace(FConfigHistory{ HistoryType::Value, FileName, SectionName, Key })
```

<a id="sym-1199067"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::OnConfigSectionRead

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 629 · function

```
void UE::ConfigUtilities::FConfigHistoryHelper::OnConfigSectionRead(const TCHAR * FileName,const TCHAR * SectionName)
```

Передаёт управление History.Emplace с аргументами FConfigHistory{ HistoryType::Section, FileName, SectionName }. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает History.Emplace(FConfigHistory{ HistoryType::Section, FileName, SectionName })
```

<a id="sym-1199068"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::OnConfigSectionNameRead

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 634 · function

```
void UE::ConfigUtilities::FConfigHistoryHelper::OnConfigSectionNameRead(const TCHAR * FileName,const TCHAR * SectionName)
```

Передаёт управление History.Emplace с аргументами FConfigHistory{ HistoryType::SectionName, FileName, SectionName }. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает History.Emplace(FConfigHistory{ HistoryType::SectionName, FileName, SectionName })
```

<a id="sym-1199069"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::FConfigHistoryHelper

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 640 · function

```
UE::ConfigUtilities::FConfigHistoryHelper::FConfigHistoryHelper()
```

AST · строки 640–645

```
642 Вызывает FCoreDelegates::TSOnConfigValueRead().AddRaw(this, &FConfigHistoryHelper::OnConfigValueRead)
643 Вызывает FCoreDelegates::TSOnConfigSectionRead().AddRaw(this, &FConfigHistoryHelper::OnConfigSectionRead)
644 Вызывает FCoreDelegates::TSOnConfigSectionNameRead().AddRaw(this, &FConfigHistoryHelper::OnConfigSectionNameRead)
```

<a id="sym-1199070"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::~FConfigHistoryHelper

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 647 · function

```
UE::ConfigUtilities::FConfigHistoryHelper::~FConfigHistoryHelper()
```

AST · строки 647–652

```
649 Вызывает FCoreDelegates::TSOnConfigValueRead().RemoveAll(this)
650 Вызывает FCoreDelegates::TSOnConfigSectionRead().RemoveAll(this)
651 Вызывает FCoreDelegates::TSOnConfigSectionNameRead().RemoveAll(this)
```

<a id="sym-1199071"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::DumpHistory

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 654 · function

```
void UE::ConfigUtilities::FConfigHistoryHelper::DumpHistory()
```

AST · строки 654–689

```
656 Объявляет — const FString SavePath = FPaths::ProjectLogDir() / TEXT("ConfigHistory.csv");
658 Объявляет — FArchive* Writer = IFileManager::Get().CreateFileWriter(*SavePath, FILEWRITE_NoFail);
660 Объявляет — auto WriteLine = [Writer](FString&& Line) { UE_LOGF(LogConfig, Display, "%ls", *Line); FTCHARToUTF8 UTF8String(*(MoveTemp(Line) + LINE_TERMINATOR)); Writer->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length()); };
667 Вызывает UE_LOGF(LogConfig, Display, "Dumping History of Config Reads to %ls", *SavePath)
668 Вызывает UE_LOGF(LogConfig, Display, "Begin History of Config Reads")
669 Вызывает UE_LOGF(LogConfig, Display, "------------------------------------------------------")
670 Вызывает WriteLine(FString::Printf(TEXT("Type, File, Section, Key")))
671 Перебор — for (const FConfigHistory& CH : History)
673   Выбор ветви — switch (CH.Type)
675     Ветка HistoryType::Value
676       Вызывает WriteLine(FString::Printf(TEXT("%s, %s, %s, %s"), LexToString(CH.Type), *CH.FileName, *CH.SectionName, *CH.Key))
677       Выходит из ближайшего цикла или switch — break;
678     Ветка HistoryType::Section
679     Ветка HistoryType::SectionName
680       Вызывает WriteLine(FString::Printf(TEXT("%s, %s, %s, None"), LexToString(CH.Type), *CH.FileName, *CH.SectionName))
681       Выходит из ближайшего цикла или switch — break;
684 Вызывает UE_LOGF(LogConfig, Display, "------------------------------------------------------")
685 Вызывает UE_LOGF(LogConfig, Display, "End History of Config Reads")
687 Операция — delete Writer
688 Записывает в Writer значение nullptr
```

<a id="sym-1199072"></a>

## UE::ConfigUtilities::FConfigHistoryHelper::DumpHistory::__anond3b6aef80302

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 661 · function

```
UE::ConfigUtilities::FConfigHistoryHelper::DumpHistory::__anond3b6aef80302(FString&& Line)
```

Лямбда AST · строки 661–665

```
660 Захват лямбды — [Writer]
662 Вызывает UE_LOGF(LogConfig, Display, "%ls", *Line)
663 Объявляет — FTCHARToUTF8 UTF8String(*(MoveTemp(Line) + LINE_TERMINATOR));
664 Вызывает Writer->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length())
```

<a id="sym-1199073"></a>

## UE::ConfigUtilities::RecordApplyCVarSettingsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 695 · function

```
void UE::ConfigUtilities::RecordApplyCVarSettingsFromIni()
```

AST · строки 695–699

```
697 Вызывает check(IniHistoryHelper == nullptr)
698 Записывает в IniHistoryHelper значение MakeUnique<FCVarIniHistoryHelper>()
```

<a id="sym-1199074"></a>

## UE::ConfigUtilities::ReapplyRecordedCVarSettingsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 701 · function

```
void UE::ConfigUtilities::ReapplyRecordedCVarSettingsFromIni()
```

AST · строки 701–717

```
704 Перебор — for (const FString& Filename : GConfig->GetFilenames())
706   Объявляет — FConfigFile* ConfigFile = GConfig->FindConfigFile(Filename);
707   Если (ConfigFile->Num() > 0)
709     Объявляет — FName BaseName = ConfigFile->Name;
711     Вызывает verify(FConfigCacheIni::LoadLocalIniFile(*ConfigFile, *BaseName.ToString(), true, nullptr, true))
715 Вызывает check(IniHistoryHelper != nullptr)
716 Вызывает IniHistoryHelper->ReapplyIniHistory()
```

<a id="sym-1199075"></a>

## UE::ConfigUtilities::DeleteRecordedCVarSettingsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 719 · function

```
void UE::ConfigUtilities::DeleteRecordedCVarSettingsFromIni()
```

AST · строки 719–723

```
721 Вызывает check(IniHistoryHelper != nullptr)
722 Записывает в IniHistoryHelper значение nullptr
```

<a id="sym-1199076"></a>

## UE::ConfigUtilities::RecordConfigReadsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 725 · function

```
void UE::ConfigUtilities::RecordConfigReadsFromIni()
```

AST · строки 725–731

```
727 Ветка препроцессора — #if !UE_BUILD_SHIPPING
728   Вызывает check(ConfigHistoryHelper == nullptr)
729   Записывает в ConfigHistoryHelper значение MakeUnique<FConfigHistoryHelper>()
```

<a id="sym-1199077"></a>

## UE::ConfigUtilities::DumpRecordedConfigReadsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 733 · function

```
void UE::ConfigUtilities::DumpRecordedConfigReadsFromIni()
```

AST · строки 733–739

```
735 Ветка препроцессора — #if !UE_BUILD_SHIPPING
736   Вызывает check(ConfigHistoryHelper)
737   Вызывает ConfigHistoryHelper->DumpHistory()
```

<a id="sym-1199078"></a>

## UE::ConfigUtilities::DeleteRecordedConfigReadsFromIni

Source/Runtime/Core/Private/Misc/ConfigUtilities.cpp, строка 741 · function

```
void UE::ConfigUtilities::DeleteRecordedConfigReadsFromIni()
```

AST · строки 741–747

```
743 Ветка препроцессора — #if !UE_BUILD_SHIPPING
744   Вызывает check(ConfigHistoryHelper)
745   Записывает в ConfigHistoryHelper значение nullptr
```

<a id="sym-1199079"></a>

## FCoreAsyncTaskNotificationImpl::FCoreAsyncTaskNotificationImpl

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 10 · function

```
FCoreAsyncTaskNotificationImpl::FCoreAsyncTaskNotificationImpl()
```

AST · строки 10–13

```
12 Вызывает checkf(IsInGameThread(), TEXT("AsyncTaskNotification must be constructed on the game thread before being optionally passed to another thread."))
```

<a id="sym-1199080"></a>

## FCoreAsyncTaskNotificationImpl::~FCoreAsyncTaskNotificationImpl

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 15 · function

```
FCoreAsyncTaskNotificationImpl::~FCoreAsyncTaskNotificationImpl()
```

AST · строки 15–18

```
17 Вызывает checkf(State != EAsyncTaskNotificationState::Pending, TEXT("AsyncTaskNotification was still pending when destroyed. Missing call to SetComplete?"))
```

<a id="sym-1199081"></a>

## FCoreAsyncTaskNotificationImpl::Initialize

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 20 · function

```
void FCoreAsyncTaskNotificationImpl::Initialize(const FAsyncTaskNotificationConfig & InConfig)
```

AST · строки 20–29

```
22 Объявляет — FScopeLock Lock(&SynchronizationObject);
24 Записывает в TitleText значение InConfig.TitleText
25 Записывает в ProgressText значение InConfig.ProgressText
26 Записывает в LogCategory значение InConfig.LogCategory
28 Вызывает UpdateNotification()
```

<a id="sym-1199082"></a>

## FCoreAsyncTaskNotificationImpl::SetTitleText

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 31 · function

```
void FCoreAsyncTaskNotificationImpl::SetTitleText(const FText & InTitleText,const bool bClearProgressText)
```

AST · строки 31–42

```
33 Объявляет — FScopeLock Lock(&SynchronizationObject);
35 Записывает в TitleText значение InTitleText
36 Если (bClearProgressText)
38   Записывает в ProgressText значение FText()
41 Вызывает UpdateNotification()
```

<a id="sym-1199083"></a>

## FCoreAsyncTaskNotificationImpl::SetProgressText

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 44 · function

```
void FCoreAsyncTaskNotificationImpl::SetProgressText(const FText & InProgressText)
```

AST · строки 44–50

```
46 Объявляет — FScopeLock Lock(&SynchronizationObject);
48 Записывает в ProgressText значение InProgressText
49 Вызывает UpdateNotification()
```

<a id="sym-1199084"></a>

## FCoreAsyncTaskNotificationImpl::SetPromptText

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 52 · function

```
void FCoreAsyncTaskNotificationImpl::SetPromptText(const FText & InPromptText)
```

AST · строки 52–58

```
54 Объявляет — FScopeLock Lock(&SynchronizationObject);
56 Записывает в PromptText значение InPromptText
57 Вызывает UpdateNotification()
```

<a id="sym-1199085"></a>

## FCoreAsyncTaskNotificationImpl::SetHyperlink

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 60 · function

```
void FCoreAsyncTaskNotificationImpl::SetHyperlink(const FSimpleDelegate & InHyperlink,const FText & InHyperlinkText)
```

AST · строки 60–68

```
62 Объявляет — FScopeLock Lock(&SynchronizationObject);
64 Записывает в Hyperlink значение InHyperlink
65 Записывает в HyperlinkText значение InHyperlinkText
67 Вызывает UpdateNotification()
```

<a id="sym-1199086"></a>

## FCoreAsyncTaskNotificationImpl::SetComplete

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 70 · function

```
void FCoreAsyncTaskNotificationImpl::SetComplete(const bool bSuccess)
```

AST · строки 70–77

```
72 Объявляет — FScopeLock Lock(&SynchronizationObject);
74 Записывает в State значение bSuccess ? EAsyncTaskNotificationState::Success : EAsyncTaskNotificationState::Failure
76 Вызывает UpdateNotification()
```

<a id="sym-1199087"></a>

## FCoreAsyncTaskNotificationImpl::SetComplete

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 79 · function

```
void FCoreAsyncTaskNotificationImpl::SetComplete(const FText & InTitleText,const FText & InProgressText,const bool bSuccess)
```

AST · строки 79–86

```
81 Объявляет — FAsyncNotificationStateData StateData(InTitleText, InProgressText, bSuccess ? EAsyncTaskNotificationState::Success : EAsyncTaskNotificationState::Failure);
82 Записывает в StateData.PromptText значение PromptText
83 Записывает в StateData.HyperlinkText значение HyperlinkText
84 Записывает в StateData.Hyperlink значение Hyperlink
85 Вызывает SetNotificationState(StateData)
```

<a id="sym-1199088"></a>

## FCoreAsyncTaskNotificationImpl::SetNotificationState

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 89 · function

```
void FCoreAsyncTaskNotificationImpl::SetNotificationState(const FAsyncNotificationStateData & InState)
```

AST · строки 89–109

```
91 Объявляет — FScopeLock Lock(&SynchronizationObject);
92 Объявляет — bool bUpdateNotification = !TitleText.IdenticalTo(InState.TitleText) || !ProgressText.IdenticalTo(InState.ProgressText) || !PromptText.IdenticalTo(InState.PromptText) || !HyperlinkText.IdenticalTo(InState.HyperlinkText) || State != InState.State;
98 Записывает в TitleText значение InState.TitleText
99 Записывает в ProgressText значение InState.ProgressText
100 Записывает в PromptText значение InState.PromptText
101 Записывает в HyperlinkText значение InState.HyperlinkText
102 Записывает в Hyperlink значение InState.Hyperlink
103 Записывает в State значение InState.State
105 Если (bUpdateNotification)
107   Вызывает UpdateNotification()
```

<a id="sym-1199089"></a>

## FCoreAsyncTaskNotificationImpl::SetCanCancel

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 111 · function

```
void FCoreAsyncTaskNotificationImpl::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1199090"></a>

## FCoreAsyncTaskNotificationImpl::SetKeepOpenOnSuccess

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 115 · function

```
void FCoreAsyncTaskNotificationImpl::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-1199091"></a>

## FCoreAsyncTaskNotificationImpl::SetKeepOpenOnFailure

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 119 · function

```
void FCoreAsyncTaskNotificationImpl::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1199092"></a>

## FCoreAsyncTaskNotificationImpl::GetPromptAction

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 123 · function

```
EAsyncTaskNotificationPromptAction FCoreAsyncTaskNotificationImpl::GetPromptAction() const
```

AST · строки 123–126

```
125 Возвращает EAsyncTaskNotificationPromptAction::Unattended
```

<a id="sym-1199093"></a>

## FCoreAsyncTaskNotificationImpl::UpdateNotification

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 128 · function

```
void FCoreAsyncTaskNotificationImpl::UpdateNotification()
```

Передаёт управление LogNotification без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает LogNotification()
```

<a id="sym-1199094"></a>

## FCoreAsyncTaskNotificationImpl::LogNotification

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 133 · function

```
void FCoreAsyncTaskNotificationImpl::LogNotification()
```

AST · строки 133–192

```
135 Ветка препроцессора — #if !NO_LOGGING
136   Объявляет — const ELogVerbosity::Type LogVerbosity = State == EAsyncTaskNotificationState::Failure ? ELogVerbosity::Error : ELogVerbosity::Log;
137   Если (LogCategory && !LogCategory->IsSuppressed(LogVerbosity))
139     Объявляет — FString NotificationMessage;
140     Обновляет NotificationMessage операцией += с TitleText.ToString()
141     Если (!ProgressText.IsEmpty())
143       Если (!NotificationMessage.IsEmpty())
145         Обновляет NotificationMessage операцией += с TEXT(" - ")
147       Обновляет NotificationMessage операцией += с ProgressText.ToString()
149     Если (!HyperlinkText.IsEmpty())
151       Если (!NotificationMessage.IsEmpty())
153         Обновляет NotificationMessage операцией += с TEXT(" - ")
155       Обновляет NotificationMessage операцией += с HyperlinkText.ToString()
157     Если (!PromptText.IsEmpty())
159       Если (!NotificationMessage.IsEmpty())
161         Обновляет NotificationMessage операцией += с TEXT(" - ")
163       Обновляет NotificationMessage операцией += с PromptText.ToString()
166     Если (!NotificationMessage.IsEmpty())
168       Объявляет — static const FText PendingStateText = LOCTEXT("NotificationState_Pending", "Pending");
169       Объявляет — static const FText SuccessStateText = LOCTEXT("NotificationState_Success", "Success");
170       Объявляет — static const FText FailureStateText = LOCTEXT("NotificationState_Failure", "Failure");
171       Объявляет — static const FText PromptStateText = LOCTEXT("NotificationState_Prompt", "Prompt");
173       Объявляет — FText StateText = PendingStateText;
174       Выбор ветви — switch (State)
176         Ветка EAsyncTaskNotificationState::Success
177           Записывает в StateText значение SuccessStateText
178           Выходит из ближайшего цикла или switch — break;
179         Ветка EAsyncTaskNotificationState::Failure
180           Записывает в StateText значение FailureStateText
181           Выходит из ближайшего цикла или switch — break;
182         Ветка EAsyncTaskNotificationState::Prompt
183           Записывает в StateText значение PromptStateText
184           Выходит из ближайшего цикла или switch — break;
188       Вызывает FMsg::Logf(nullptr, 0, LogCategory->GetCategoryName(), LogVerbosity, TEXT("[%s] %s"), *StateText.ToString(), *NotificationMessage)
```

<a id="sym-1199095"></a>

## FAsyncTaskNotificationFactory::Get

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 194 · function

```
FAsyncTaskNotificationFactory & FAsyncTaskNotificationFactory::Get()
```

Границы Ctags · строки 194–198

```
196 Объявляет — static FAsyncTaskNotificationFactory Factory;
197 Возвращает Factory
```

<a id="sym-1199096"></a>

## FAsyncTaskNotificationFactory::RegisterFactory

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 200 · function

```
void FAsyncTaskNotificationFactory::RegisterFactory(const FName InName,const FFactoryFunc & InFunc)
```

AST · строки 200–204

```
202 Вызывает UnregisterFactory(InName)
203 Вызывает Factories.Add(MakeTuple(InName, InFunc))
```

<a id="sym-1199097"></a>

## FAsyncTaskNotificationFactory::UnregisterFactory

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 206 · function

```
void FAsyncTaskNotificationFactory::UnregisterFactory(const FName InName)
```

AST · строки 206–212

```
208 Вызывает Factories.RemoveAll([InName](const TTuple<FName, FFactoryFunc>& FactoryPair) { return FactoryPair.Key == InName; })
```

<a id="sym-1199098"></a>

## FAsyncTaskNotificationFactory::UnregisterFactory::__anon97a745b90102

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 209 · function

```
FAsyncTaskNotificationFactory::UnregisterFactory::__anon97a745b90102(const TTuple<FName, FFactoryFunc>& FactoryPair)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [InName]
210 Возвращает FactoryPair.Key == InName
```

<a id="sym-1199099"></a>

## FAsyncTaskNotificationFactory::InvokeFactory

Source/Runtime/Core/Private/Misc/CoreAsyncTaskNotificationImpl.cpp, строка 214 · function

```
FAsyncTaskNotificationFactory::FImplPointerType FAsyncTaskNotificationFactory::InvokeFactory() const
```

AST · строки 214–219

```
216 Возвращает Factories.Num() > 0 ? Factories.Last().Value() : MakeShared<FCoreAsyncTaskNotificationImpl>()
```

<a id="sym-1199100"></a>

## FCoreDelegates::GetHotfixDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 16 · function

```
TDelegate<void (void *,int32)> & FCoreDelegates::GetHotfixDelegate(EHotfixDelegates::Type HotFix)
```

Границы Ctags · строки 16–23

```
18 Если (HotFix >= HotFixDelegates.Num())
20   Вызывает HotFixDelegates.SetNum(HotFix + 1)
22 Возвращает HotFixDelegates[HotFix]
```

<a id="sym-1199101"></a>

## FCoreDelegates::GetPreMainInitDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 25 · function

```
TMulticastDelegate<void ()> & FCoreDelegates::GetPreMainInitDelegate()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static TMulticastDelegate<void()> StaticDelegate;
28 Возвращает StaticDelegate
```

<a id="sym-1199102"></a>

## FCoreDelegates::GetOnPakFileMounted2

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 39 · function

```
TTSMulticastDelegate<void (const IPakFile &)> & FCoreDelegates::GetOnPakFileMounted2()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static TTSMulticastDelegate<void(const IPakFile&)> Singleton;
42 Возвращает Singleton
```

<a id="sym-1199103"></a>

## FCoreDelegates::GetOnPakFileUnmounting

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 45 · function

```
TTSMulticastDelegate<void (const IPakFile &)> & FCoreDelegates::GetOnPakFileUnmounting()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static TTSMulticastDelegate<void(const IPakFile&)> Singleton;
48 Возвращает Singleton
```

<a id="sym-1199104"></a>

## FCoreDelegates::GetOnPakFileUnmounted

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 51 · function

```
TTSMulticastDelegate<void (const IPakFile &)> & FCoreDelegates::GetOnPakFileUnmounted()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static TTSMulticastDelegate<void(const IPakFile&)> Singleton;
54 Возвращает Singleton
```

<a id="sym-1199105"></a>

## FCoreDelegates::GetOnFileOpenedForReadFromPakFile

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 61 · function

```
TTSMulticastDelegate<void (const TCHAR *,const TCHAR *)> & FCoreDelegates::GetOnFileOpenedForReadFromPakFile()
```

Границы Ctags · строки 61–65

```
63 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, const TCHAR*)> Singleton;
64 Возвращает Singleton
```

<a id="sym-1199106"></a>

## FCoreInternalDelegates::GetOnPakMountOperation

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 70 · function

```
FMountOperationPak & FCoreInternalDelegates::GetOnPakMountOperation()
```

Границы Ctags · строки 70–74

```
72 Объявляет — static FMountOperationPak Delegate;
73 Возвращает Delegate
```

<a id="sym-1199107"></a>

## FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 76 · function

```
FCurrentlyMountedPaksDelegate & FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate()
```

Границы Ctags · строки 76–80

```
78 Объявляет — static FCurrentlyMountedPaksDelegate Delegate;
79 Возвращает Delegate
```

<a id="sym-1199108"></a>

## FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 96 · function

```
TMulticastDelegate<void (const FGuid &,const FAES::FAESKey &)> & FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate()
```

Границы Ctags · строки 96–100

```
98 Объявляет — static TMulticastDelegate<void(const FGuid&, const FAES::FAESKey&)> RegisterEncryptionKeyDelegate;
99 Возвращает RegisterEncryptionKeyDelegate
```

<a id="sym-1199109"></a>

## FCoreDelegates::GetPakEncryptionKeyDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 102 · function

```
TDelegate<void (uint8[32])> & FCoreDelegates::GetPakEncryptionKeyDelegate()
```

Границы Ctags · строки 102–106

```
104 Объявляет — static TDelegate<void(uint8[32])> PakEncryptionKeyDelegate;
105 Возвращает PakEncryptionKeyDelegate
```

<a id="sym-1199110"></a>

## FCoreDelegates::GetPakSigningKeysDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 108 · function

```
TDelegate<void (TArray<uint8> &,TArray<uint8> &)> & FCoreDelegates::GetPakSigningKeysDelegate()
```

Границы Ctags · строки 108–112

```
110 Объявляет — static TDelegate<void(TArray<uint8>&, TArray<uint8>&)> PakSigningKeysDelegate;
111 Возвращает PakSigningKeysDelegate
```

<a id="sym-1199111"></a>

## FCoreDelegates::GetApplicationWillTerminateDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 161 · function

```
TTSMulticastDelegate<void ()> & FCoreDelegates::GetApplicationWillTerminateDelegate()
```

Границы Ctags · строки 161–165

```
163 Объявляет — static TTSMulticastDelegate<void()> Singleton;
164 Возвращает Singleton
```

<a id="sym-1199112"></a>

## FCoreDelegates::GetOnPostEngineInit

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 191 · function

```
FSimpleMulticastDelegate & FCoreDelegates::GetOnPostEngineInit()
```

Границы Ctags · строки 191–195

```
193 Объявляет — static FSimpleMulticastDelegate Singleton;
194 Возвращает Singleton
```

<a id="sym-1199113"></a>

## FCoreDelegates::TSCountPreLoadConfigFileRespondersDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 197 · function

```
TTSMulticastDelegate<void (const TCHAR *,int32 &)> & FCoreDelegates::TSCountPreLoadConfigFileRespondersDelegate()
```

Границы Ctags · строки 197–201

```
199 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, int32&)> Singleton;
200 Возвращает Singleton
```

<a id="sym-1199114"></a>

## FCoreDelegates::TSPreLoadConfigFileDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 203 · function

```
TTSMulticastDelegate<void (const TCHAR *,FString &)> & FCoreDelegates::TSPreLoadConfigFileDelegate()
```

Границы Ctags · строки 203–207

```
205 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, FString&)> Singleton;
206 Возвращает Singleton
```

<a id="sym-1199115"></a>

## FCoreDelegates::TSPreSaveConfigFileDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 209 · function

```
TTSMulticastDelegate<void (const TCHAR *,const FString &,int32 &)> & FCoreDelegates::TSPreSaveConfigFileDelegate()
```

Границы Ctags · строки 209–213

```
211 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, const FString&, int32&)> Singleton;
212 Возвращает Singleton
```

<a id="sym-1199116"></a>

## FCoreDelegates::TSPreDeleteConfigFileDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 215 · function

```
TTSMulticastDelegate<void (const TCHAR *,bool &)> & FCoreDelegates::TSPreDeleteConfigFileDelegate()
```

Границы Ctags · строки 215–219

```
217 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, bool&)> Singleton;
218 Возвращает Singleton
```

<a id="sym-1199117"></a>

## FCoreDelegates::TSOnFConfigCreated

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 221 · function

```
TTSMulticastDelegate<void (const FConfigFile *)> & FCoreDelegates::TSOnFConfigCreated()
```

Границы Ctags · строки 221–225

```
223 Объявляет — static TTSMulticastDelegate<void(const FConfigFile*)> Singleton;
224 Возвращает Singleton
```

<a id="sym-1199118"></a>

## FCoreDelegates::TSOnFConfigDeleted

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 227 · function

```
TTSMulticastDelegate<void (const FConfigFile *)> & FCoreDelegates::TSOnFConfigDeleted()
```

Границы Ctags · строки 227–231

```
229 Объявляет — static TTSMulticastDelegate<void(const FConfigFile*)> Singleton;
230 Возвращает Singleton
```

<a id="sym-1199119"></a>

## FCoreDelegates::TSOnConfigValueRead

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 233 · function

```
TTSMulticastDelegate<void (const TCHAR *,const TCHAR *,const TCHAR *)> & FCoreDelegates::TSOnConfigValueRead()
```

Границы Ctags · строки 233–237

```
235 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, const TCHAR*, const TCHAR*)> Singleton;
236 Возвращает Singleton
```

<a id="sym-1199120"></a>

## FCoreDelegates::TSOnConfigSectionRead

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 239 · function

```
TTSMulticastDelegate<void (const TCHAR *,const TCHAR *)> & FCoreDelegates::TSOnConfigSectionRead()
```

Границы Ctags · строки 239–243

```
241 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, const TCHAR*)> Singleton;
242 Возвращает Singleton
```

<a id="sym-1199121"></a>

## FCoreDelegates::TSOnConfigSectionNameRead

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 245 · function

```
TTSMulticastDelegate<void (const TCHAR *,const TCHAR *)> & FCoreDelegates::TSOnConfigSectionNameRead()
```

Границы Ctags · строки 245–249

```
247 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, const TCHAR*)> Singleton;
248 Возвращает Singleton
```

<a id="sym-1199122"></a>

## FCoreDelegates::TSOnConfigSectionsChanged

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 251 · function

```
TTSMulticastDelegate<void (const FString &,const TSet<FString> &)> & FCoreDelegates::TSOnConfigSectionsChanged()
```

Границы Ctags · строки 251–255

```
253 Объявляет — static TTSMulticastDelegate<void(const FString&, const TSet<FString>&)> Singleton;
254 Возвращает Singleton
```

<a id="sym-1199123"></a>

## FCoreDelegates::TSOnConfigBranchUnloaded

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 257 · function

```
TTSMulticastDelegate<void (const TCHAR *)> & FCoreDelegates::TSOnConfigBranchUnloaded()
```

Границы Ctags · строки 257–261

```
259 Объявляет — static TTSMulticastDelegate<void(const TCHAR*)> Singleton;
260 Возвращает Singleton
```

<a id="sym-1199124"></a>

## FCoreDelegates::TSOnConfigBranchReloaded

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 263 · function

```
TTSMulticastDelegate<void (const TCHAR *,float)> & FCoreDelegates::TSOnConfigBranchReloaded()
```

Границы Ctags · строки 263–267

```
265 Объявляет — static TTSMulticastDelegate<void(const TCHAR*, float)> Singleton;
266 Возвращает Singleton
```

<a id="sym-1199125"></a>

## FCoreDelegates::GetOnAsyncLoadPackage

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 306 · function

```
TTSMulticastDelegate<void (FStringView)> & FCoreDelegates::GetOnAsyncLoadPackage()
```

Границы Ctags · строки 306–310

```
308 Объявляет — static TTSMulticastDelegate<void(FStringView)> Singleton;
309 Возвращает Singleton
```

<a id="sym-1199126"></a>

## FCoreDelegates::TSConfigReadyForUse

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 318 · function

```
TTSMulticastDelegate<void ()> & FCoreDelegates::TSConfigReadyForUse()
```

Границы Ctags · строки 318–322

```
320 Объявляет — static TTSMulticastDelegate<void()> Singleton;
321 Возвращает Singleton
```

<a id="sym-1199127"></a>

## FCoreDelegates::TSAccessExtraBinaryConfigData

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 333 · function

```
TTSMulticastDelegate<void (FCoreDelegates::FExtraBinaryConfigData &)> & FCoreDelegates::TSAccessExtraBinaryConfigData()
```

Границы Ctags · строки 333–337

```
335 Объявляет — static TTSMulticastDelegate<void(FCoreDelegates::FExtraBinaryConfigData&)> Singleton;
336 Возвращает Singleton
```

<a id="sym-1199128"></a>

## FCrashOverrideParameters::~FCrashOverrideParameters

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 349 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCrashOverrideParameters::~FCrashOverrideParameters()
```

AST · строки 349–351

```
350 Пустое тело функции.
```

<a id="sym-1199129"></a>

## FCoreDelegates::GetMemoryTrimDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 355 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSimpleMulticastDelegate & FCoreDelegates::GetMemoryTrimDelegate()
```

Границы Ctags · строки 355–359

```
357 Объявляет — static FSimpleMulticastDelegate OnMemoryTrim;
358 Возвращает OnMemoryTrim
```

<a id="sym-1199130"></a>

## FCoreDelegates::GetLowLevelAllocatorMemoryTrimDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 361 · function

```
FSimpleMulticastDelegate & FCoreDelegates::GetLowLevelAllocatorMemoryTrimDelegate()
```

Границы Ctags · строки 361–365

```
363 Объявляет — static FSimpleMulticastDelegate OnLowLevelAllocatorMemoryTrim;
364 Возвращает OnLowLevelAllocatorMemoryTrim
```

<a id="sym-1199131"></a>

## FCoreDelegates::GetRefreshLowLevelAllocatorDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 367 · function

```
FSimpleMulticastDelegate & FCoreDelegates::GetRefreshLowLevelAllocatorDelegate()
```

Границы Ctags · строки 367–371

```
369 Объявляет — static FSimpleMulticastDelegate OnRefreshLowLevelAllocator;
370 Возвращает OnRefreshLowLevelAllocator
```

<a id="sym-1199132"></a>

## FCoreDelegates::GetOutOfMemoryDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 374 · function

```
FSimpleMulticastDelegate & FCoreDelegates::GetOutOfMemoryDelegate()
```

Границы Ctags · строки 374–378

```
376 Объявляет — static FSimpleMulticastDelegate OnOOM;
377 Возвращает OnOOM
```

<a id="sym-1199133"></a>

## FCoreDelegates::GetGPUOutOfMemoryDelegate

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 381 · function

```
TMulticastDelegate<void (const uint64,const uint64)> & FCoreDelegates::GetGPUOutOfMemoryDelegate()
```

Границы Ctags · строки 381–385

```
383 Объявляет — static TMulticastDelegate<void(const uint64, const uint64)> OnGPUOOM;
384 Возвращает OnGPUOOM
```

<a id="sym-1199134"></a>

## RegisterSigningKeyCallback

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 392 · function

```
void RegisterSigningKeyCallback(TSigningKeyFunc InCallback)
```

AST · строки 392–398

```
394 Вызывает FCoreDelegates::GetPakSigningKeysDelegate().BindLambda([InCallback](TArray<uint8>& OutExponent, TArray<uint8>& OutModulus) { InCallback(OutExponent, OutModulus); })
```

<a id="sym-1199135"></a>

## RegisterSigningKeyCallback::__anon6f5ca8dd0102

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 395 · function

```
RegisterSigningKeyCallback::__anon6f5ca8dd0102(TArray<uint8>& OutExponent, TArray<uint8>& OutModulus)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [InCallback]
396 Вызывает InCallback(OutExponent, OutModulus)
```

<a id="sym-1199136"></a>

## RegisterEncryptionKeyCallback

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 400 · function

```
void RegisterEncryptionKeyCallback(TEncryptionKeyFunc InCallback)
```

AST · строки 400–406

```
402 Вызывает FCoreDelegates::GetPakEncryptionKeyDelegate().BindLambda([InCallback](uint8 OutKey[32]) { InCallback(OutKey); })
```

<a id="sym-1199137"></a>

## RegisterEncryptionKeyCallback::__anon6f5ca8dd0202

Source/Runtime/Core/Private/Misc/CoreDelegates.cpp, строка 403 · function

```
RegisterEncryptionKeyCallback::__anon6f5ca8dd0202(uint8 OutKey[32])
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [InCallback]
404 Вызывает InCallback(OutKey)
```

<a id="sym-1199138"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 36 · prototype

```
CSV_DEFINE_CATEGORY(EngineInit,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1199139"></a>

## FCoreModule::SupportsDynamicReloading

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 41 · function

```
bool FCoreModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–45

```
44 Возвращает false
```

<a id="sym-1199140"></a>

## IMPLEMENT_MODULE

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FCoreModule,Core)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1199141"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 61 · prototype

```
TSAN_ATOMIC(FMalloc *)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1199142"></a>

## FCoreTextsSingleton::FCoreTextsSingleton

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 79 · function

```
FCoreTextsSingleton::FCoreTextsSingleton()
```

AST · строки 79–93

```
80 Инициализирует — : True (LOCTEXT("True", "True")) , False(LOCTEXT("False", "False")) , Yes (LOCTEXT("Yes", "Yes")) , No (LOCTEXT("No", "No")) , None (LOCTEXT("None", "None")) , Texts{ True, False, Yes, No, None }
92 Пустое тело функции.
```

<a id="sym-1199143"></a>

## FCoreTexts::Get

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 104 · function

```
const FCoreTexts & FCoreTexts::Get()
```

Границы Ctags · строки 104–107

```
106 Возвращает TLazySingleton<FCoreTextsSingleton>::Get().Texts
```

<a id="sym-1199144"></a>

## FCoreTexts::TearDown

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 109 · function

```
void FCoreTexts::TearDown()
```

AST · строки 109–112

```
111 Вызывает TLazySingleton<FCoreTextsSingleton>::TearDown()
```

<a id="sym-1199145"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 209 · prototype

```
TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1199146"></a>

## GIsRunning

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 211 · prototype

```
bool GIsRunning(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199147"></a>

## IMPLEMENT_FOREIGN_ENGINE_DIR

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 288 · function

```
IMPLEMENT_FOREIGN_ENGINE_DIR()
```

Границы Ctags · строки 288–294

```
293 Пустое тело функции.
```

<a id="sym-1199148"></a>

## IsEngineStartupModuleLoadingComplete

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 297 · function

```
bool IsEngineStartupModuleLoadingComplete()
```

Возвращает результат GEngineStartupModuleLoadingComplete.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает GEngineStartupModuleLoadingComplete.load(std::memory_order_acquire)
```

<a id="sym-1199149"></a>

## SetEngineStartupModuleLoadingComplete

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 302 · function

```
void SetEngineStartupModuleLoadingComplete()
```

AST · строки 302–310

```
304 Если (ensure(!GEngineStartupModuleLoadingComplete.load(std::memory_order_relaxed)))
306   Вызывает GEngineStartupModuleLoadingComplete.store(true, std::memory_order_release)
307   Вызывает SCOPED_BOOT_TIMING("OnAllModuleLoadingPhasesComplete.Broadcast")
308   Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.Broadcast()
```

<a id="sym-1199150"></a>

## BeginExitIfRequested

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 315 · function

```
void BeginExitIfRequested()
```

AST с фрагментами · строки 315–323

```
317 Если (UNLIKELY(GShouldRequestExit))
319   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsRequestingExit = true;
321   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1199151"></a>

## RequestEngineExit

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 325 · function

```
void RequestEngineExit(const TCHAR * ReasonString)
```

AST с фрагментами · строки 325–342

```
327 Вызывает ensureMsgf(ReasonString && FCString::Strlen(ReasonString) > 4, TEXT("RequestEngineExit must be given a valid reason (reason \"%s\""), ReasonString)
329 Вызывает TRACE_BOOKMARK(TEXT("Engine exit requested (reason: %s)"), ReasonString)
331 Вызывает FGenericCrashContext::SetEngineExit(true)
333 Ветка препроцессора — #if UE_SET_REQUEST_EXIT_ON_TICK_ONLY
334   Вызывает UE_LOGF(LogCore, Log, "Engine exit requested (reason: %ls%ls)", ReasonString, GShouldRequestExit ? TEXT("; note: exit was already requested") : TEXT(""))
335   Записывает в GShouldRequestExit значение true
336   Ветка препроцессора — #else
337     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(LogCore, Log, "Engine exit requested (reason: %ls%ls)", ReasonString, GIsRequestingExit ? TEXT("; note: exit was already requested") : TEXT(""));
339     Записывает в GIsRequestingExit значение true
340     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1199152"></a>

## RequestEngineExit

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 344 · function

```
void RequestEngineExit(const FString & ReasonString)
```

Передаёт управление RequestEngineExit с аргументами *ReasonString. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает RequestEngineExit(*ReasonString)
```

<a id="sym-1199153"></a>

## IsAsyncLoadingCoreInternal

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 352 · function

```
bool IsAsyncLoadingCoreInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 352–356

```
355 Возвращает false
```

<a id="sym-1199154"></a>

## LoaderNotInitialized

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 365 · function

```
ELoaderType LoaderNotInitialized()
```

AST · строки 365–368

```
367 Возвращает ELoaderType::NotInitialized
```

<a id="sym-1199155"></a>

## LexToString

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 371 · function

```
const TCHAR * LexToString(ELoaderType Type)
```

AST · строки 371–387

```
373 Выбор ветви — switch (Type)
375   Ветка ELoaderType::NotInitialized
376     Возвращает TEXT("NotInitialized")
377   Ветка ELoaderType::LegacyLoader
378     Возвращает TEXT("LegacyLoader")
379   Ветка ELoaderType::EditorPackageLoader
380     Возвращает TEXT("EditorPackageLoader")
381   Ветка ELoaderType::ZenLoader
382     Возвращает TEXT("ZenLoader")
383   Ветка default
384     Вызывает check(false)
385     Возвращает TEXT("")
```

<a id="sym-1199156"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 442 · prototype

```
TSAN_ATOMIC(ELogTimes::Type)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
How to print the time in log output
```

<a id="sym-1199157"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 444 · prototype

```
TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
How to print the category in log output.
```

<a id="sym-1199158"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 446 · prototype

```
TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
How to print the verbosity in log output.
```

<a id="sym-1199159"></a>

## GHitchDetected

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 449 · prototype

```
bool GHitchDetected(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199160"></a>

## GetEmitDrawEvents

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 482 · function

```
bool GetEmitDrawEvents()
```

AST · строки 482–485

```
484 Возвращает GEmitDrawEvents
```

<a id="sym-1199161"></a>

## SetEmitDrawEvents

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 487 · function

```
void SetEmitDrawEvents(bool EmitDrawEvents)
```

Выполняет присваивание GEmitDrawEvents из EmitDrawEvents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 487–490

```
489 Записывает в GEmitDrawEvents значение EmitDrawEvents
```

<a id="sym-1199162"></a>

## ToggleGDebugPUCrashedFlag

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 492 · function

```
void ToggleGDebugPUCrashedFlag(const TArray<FString> & Args)
```

AST · строки 492–496

```
494 Записывает в GIsGPUCrashed значение !GIsGPUCrashed
495 Вызывает UE_LOGF(LogCore, Log, "Gpu crashed flag forcibly set to: %i", GIsGPUCrashed ? 1 : 0)
```

<a id="sym-1199163"></a>

## FBootTimingStart::FBootTimingStart

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 502 · function

```
FBootTimingStart::FBootTimingStart()
```

AST · строки 502–505

```
503 Инициализирует — : FirstTime(FPlatformTime::Seconds())
504 Пустое тело функции.
```

<a id="sym-1199164"></a>

## FEngineTrackedActivityScope::FEngineTrackedActivityScope

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 508 · function

```
FEngineTrackedActivityScope::FEngineTrackedActivityScope(const TCHAR * Fmt,...)
```

AST · строки 508–516

```
510 Объявляет — va_list Args;
511 Вызывает va_start(Args, Fmt)
512 Объявляет — TCHAR Str[4096];
513 Вызывает FCString::GetVarArgs(Str, UE_ARRAY_COUNT(Str), Fmt, Args)
514 Вызывает FTrackedActivity::GetEngineActivity().Push(Str)
515 Вызывает va_end(Args)
```

<a id="sym-1199165"></a>

## FEngineTrackedActivityScope::FEngineTrackedActivityScope

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 518 · function

```
FEngineTrackedActivityScope::FEngineTrackedActivityScope(const FString & Text)
```

AST · строки 518–521

```
520 Вызывает FTrackedActivity::GetEngineActivity().Push(*Text)
```

<a id="sym-1199166"></a>

## FEngineTrackedActivityScope::~FEngineTrackedActivityScope

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 523 · function

```
FEngineTrackedActivityScope::~FEngineTrackedActivityScope()
```

AST · строки 523–526

```
525 Вызывает FTrackedActivity::GetEngineActivity().Pop()
```

<a id="sym-1199167"></a>

## FScopedBootTiming::FScopedBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 534 · function

```
FScopedBootTiming::FScopedBootTiming(const ANSICHAR * InMessage)
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_BOOT_PROFILING
```

AST · строки 534–547

```
536 Вызывает UE_LOGFMT(LogInit, Verbose, "{Message}", InMessage)
537 Ветка препроцессора — #if CSV_BOOT_PROFILING
538   Если (!GBootTimingCompleted && IsInGameThread() && FCsvProfiler::IsCapturing())
540     Записывает в Message значение InMessage
541     Если (Message.Len())
543       Вызывает CSV_REGION_BEGIN(EngineInit, *Message)
```

<a id="sym-1199168"></a>

## FScopedBootTiming::FScopedBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 549 · function

```
FScopedBootTiming::FScopedBootTiming(const ANSICHAR * InMessage,FName Suffix)
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_BOOT_PROFILING
```

AST · строки 549–562

```
551 Вызывает UE_LOGFMT(LogInit, Verbose, "{Message}: {Suffix}", InMessage, Suffix)
552 Ветка препроцессора — #if CSV_BOOT_PROFILING
553   Если (!GBootTimingCompleted && IsInGameThread() && FCsvProfiler::IsCapturing())
555     Записывает в Message значение FString(InMessage) + Suffix.ToString()
556     Если (Message.Len())
558       Вызывает CSV_REGION_BEGIN(EngineInit, *Message)
```

<a id="sym-1199169"></a>

## FScopedBootTiming::~FScopedBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 564 · function

```
FScopedBootTiming::~FScopedBootTiming()
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_BOOT_PROFILING
```

AST · строки 564–573

```
566 Ветка препроцессора — #if CSV_BOOT_PROFILING
567   Если (!Message.IsEmpty())
569     Вызывает CSV_REGION_END(EngineInit, *Message)
```

<a id="sym-1199170"></a>

## BootTimingPoint

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 574 · function

```
void BootTimingPoint(const ANSICHAR * Message)
```

AST · строки 574–577

```
576 Вызывает TRACE_BOOKMARK(TEXT("%s"), *FString(Message))
```

<a id="sym-1199171"></a>

## DumpBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 578 · function

```
void DumpBootTiming()
```

Выполняет присваивание GBootTimingCompleted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в GBootTimingCompleted значение true
```

<a id="sym-1199172"></a>

## DumpBootTimingString

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 586 · function

```
void DumpBootTimingString(const TCHAR * Message)
```

AST · строки 586–597

```
588 Если (0)
590   Вызывает UE_LOGF(LogCore, Display, "%ls", Message)
592 Иначе
595   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s\n"), Message)
```

<a id="sym-1199173"></a>

## DumpBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 599 · function

```
void DumpBootTiming()
```

AST · строки 599–609

```
601 Записывает в GBootTimingCompleted значение true
602 Вызывает DumpBootTimingString(TEXT("************* Boot timing:"))
603 Перебор — for (auto& Item : GAllBootTiming)
605   Вызывает DumpBootTimingString(*Item)
607 Вызывает GAllBootTiming.Empty()
608 Вызывает DumpBootTimingString(TEXT("************* Boot timing end"))
```

<a id="sym-1199174"></a>

## BootTimingPoint

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 611 · function

```
void BootTimingPoint(const TCHAR * Message,const TCHAR * Prefix=nullptr,int32 Depth=0,double TookTime=0.0)
```

AST · строки 611–702

```
613 Вызывает TRACE_BOOKMARK(TEXT("%s"), Message)
615 Объявляет — static double LastTime = 0.0;
616 Объявляет — static TArray<FString> MessageStack;
617 Объявляет — static FString LastGapMessage;
618 Объявляет — double Now = FPlatformTime::Seconds();
620 Объявляет — FString Result;
621 Объявляет — FString GapTime;
622 Объявляет — FString LastMessage;
624 Если (MessageStack.Num())
626   Записывает в LastMessage значение MessageStack.Last()
629 Если (!Prefix || FCString::Strcmp(Prefix, TEXT("}")) || LastMessage != FString(Message))
631   Если (LastTime != 0.0 && float(Now - LastTime) >= 0.005f)
633     Записывает в GapTime значение FString::Printf(TEXT("              %7.3fs **Gap**"), float(Now - LastTime))
634     Вызывает GAllBootTiming.Add(GapTime)
635     Вызывает DumpBootTimingString(*FString::Printf(TEXT("[BT]******** %s"), *GapTime))
636     Записывает в LastGapMessage значение LastMessage
639 Записывает в LastTime значение Now
641 Если (Prefix)
643   Если (FCString::Strcmp(Prefix, TEXT("}")) == 0)
645     Если (LastMessage == Message)
647       Вызывает MessageStack.Pop()
648       Если (LastGapMessage == Message)
650         Вызывает LastGapMessage.Reset()
654   Иначе
654     Если (FCString::Strcmp(Prefix, TEXT("{")) == 0)
656       Вызывает MessageStack.Add(Message)
659   Если (TookTime != 0.0)
661     Записывает в Result значение FString::Printf(TEXT("%7.3fs took %7.3fs %s   %1s %s"), float(Now - GBootTimingStart.FirstTime), float(TookTime), FCString::Spc(Depth * 2), Prefix, Message)
663   Иначе
665     Записывает в Result значение FString::Printf(TEXT("%7.3fs               %s   %1s %s"), float(Now - GBootTimingStart.FirstTime), FCString::Spc(Depth * 2), Prefix, Message)
668 Иначе
670   Если (TookTime != 0.0)
672     Записывает в Result значение FString::Printf(TEXT("%7.3fs took %7.3fs : %s"), float(Now - GBootTimingStart.FirstTime), float(TookTime), Message)
674   Иначе
676     Записывает в Result значение FString::Printf(TEXT("%7.3fs : %s"), float(Now - GBootTimingStart.FirstTime), Message)
679 Объявляет — bool bKeep = true;
680 Если (Prefix && TookTime > 0.0 && GAllBootTiming.Num())
683   Если (MessageStack.Num() != 0 && MessageStack.Last() == LastGapMessage)
685     Вызывает LastGapMessage.Reset()
687   Иначе
687     Если (TookTime < 0.001)
690       Если (GAllBootTiming.Last().Contains(Message))
692         Вызывает GAllBootTiming.Pop()
693         Записывает в bKeep значение false
697 Если (bKeep)
699   Вызывает GAllBootTiming.Add(Result)
701 Вызывает DumpBootTimingString(*FString::Printf(TEXT("[BT]******** %s"), *Result))
```

<a id="sym-1199175"></a>

## BootTimingPoint

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 704 · function

```
void BootTimingPoint(const ANSICHAR * Message)
```

AST · строки 704–711

```
706 Если (GBootTimingCompleted || !IsInGameThread())
708   Завершает вызов без значения
710 Вызывает BootTimingPoint(*FString(Message))
```

<a id="sym-1199176"></a>

## FScopedBootTiming::FScopedBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 713 · function

```
FScopedBootTiming::FScopedBootTiming(const ANSICHAR * InMessage)
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_BOOT_PROFILING → #else
```

AST · строки 713–726

```
715 Если (GBootTimingCompleted || !IsInGameThread())
717   Завершает вызов без значения
719 Записывает в Message значение InMessage
720 Записывает в StartTime значение FPlatformTime::Seconds()
721 Вызывает BootTimingPoint(*Message, TEXT("{"), GBootScopeDepth)
722 Ветка препроцессора — #if CSV_BOOT_PROFILING
723   Вызывает CSV_REGION_BEGIN(EngineInit, *Message)
725 Операция — GBootScopeDepth++
```

<a id="sym-1199177"></a>

## FScopedBootTiming::FScopedBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 728 · function

```
FScopedBootTiming::FScopedBootTiming(const ANSICHAR * InMessage,FName Suffix)
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_BOOT_PROFILING → #else
```

AST · строки 728–741

```
730 Если (GBootTimingCompleted || !IsInGameThread())
732   Завершает вызов без значения
734 Записывает в Message значение FString(InMessage) + Suffix.ToString()
735 Записывает в StartTime значение FPlatformTime::Seconds()
736 Вызывает BootTimingPoint(*Message, TEXT("{"), GBootScopeDepth)
737 Ветка препроцессора — #if CSV_BOOT_PROFILING
738   Вызывает CSV_REGION_BEGIN(EngineInit, *Message)
740 Операция — GBootScopeDepth++
```

<a id="sym-1199178"></a>

## FScopedBootTiming::~FScopedBootTiming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 743 · function

```
FScopedBootTiming::~FScopedBootTiming()
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_BOOT_PROFILING → #else
```

AST · строки 743–753

```
745 Если (Message.Len())
747   Операция — GBootScopeDepth--
748   Вызывает BootTimingPoint(*Message, TEXT("}"), GBootScopeDepth, FPlatformTime::Seconds() - StartTime)
749   Ветка препроцессора — #if CSV_BOOT_PROFILING
750     Вызывает CSV_REGION_END(EngineInit, *Message)
```

<a id="sym-1199179"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 764 · prototype

```
DEFINE_STAT(STAT_AudioMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199180"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 765 · prototype

```
DEFINE_STAT(STAT_TextureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199181"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 766 · prototype

```
DEFINE_STAT(STAT_MemoryPhysXTotalAllocationSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199182"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 767 · prototype

```
DEFINE_STAT(STAT_MemoryICUTotalAllocationSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199183"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 768 · prototype

```
DEFINE_STAT(STAT_MemoryICUDataFileAllocationSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199184"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 769 · prototype

```
DEFINE_STAT(STAT_PrecomputedVisibilityMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199185"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 770 · prototype

```
DEFINE_STAT(STAT_SkeletalMeshVertexMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199186"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 771 · prototype

```
DEFINE_STAT(STAT_SkeletalMeshIndexMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199187"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 772 · prototype

```
DEFINE_STAT(STAT_SkeletalMeshMotionBlurSkinningMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199188"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 773 · prototype

```
DEFINE_STAT(STAT_VertexShaderMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199189"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 774 · prototype

```
DEFINE_STAT(STAT_PixelShaderMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199190"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 775 · prototype

```
DEFINE_STAT(STAT_NavigationMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199191"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 777 · prototype

```
DEFINE_STAT(STAT_ReflectionCaptureTextureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199192"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 778 · prototype

```
DEFINE_STAT(STAT_ReflectionCaptureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199193"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 782 · prototype

```
DEFINE_STAT(STAT_RenderingIdleTime_WaitingForGPUQuery)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199194"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 783 · prototype

```
DEFINE_STAT(STAT_RenderingIdleTime_WaitingForGPUPresent)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199195"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 784 · prototype

```
DEFINE_STAT(STAT_RenderingIdleTime_RenderThreadSleepTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199196"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 786 · prototype

```
DEFINE_STAT(STAT_RenderingIdleTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199197"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 787 · prototype

```
DEFINE_STAT(STAT_RenderingBusyTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199198"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 788 · prototype

```
DEFINE_STAT(STAT_GameIdleTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199199"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 789 · prototype

```
DEFINE_STAT(STAT_GameTickWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199200"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 790 · prototype

```
DEFINE_STAT(STAT_GameTickWantedWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199201"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 791 · prototype

```
DEFINE_STAT(STAT_GameTickAdditionalWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199202"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 793 · prototype

```
DEFINE_STAT(STAT_TaskGraph_OtherTasks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199203"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 794 · prototype

```
DEFINE_STAT(STAT_TaskGraph_OtherStalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199204"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 796 · prototype

```
DEFINE_STAT(STAT_TaskGraph_RenderStalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199205"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 798 · prototype

```
DEFINE_STAT(STAT_TaskGraph_GameTasks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199206"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 799 · prototype

```
DEFINE_STAT(STAT_TaskGraph_GameStalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199207"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 801 · prototype

```
DEFINE_STAT(STAT_CPUTimePct)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199208"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 802 · prototype

```
DEFINE_STAT(STAT_CPUTimePctRelative)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1199209"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 804 · prototype

```
DEFINE_LOG_CATEGORY(LogHAL)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199210"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 805 · prototype

```
DEFINE_LOG_CATEGORY(LogSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199211"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 806 · prototype

```
DEFINE_LOG_CATEGORY(LogContentComparisonCommandlet)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199212"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 807 · prototype

```
DEFINE_LOG_CATEGORY(LogNetPackageMap)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199213"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 808 · prototype

```
DEFINE_LOG_CATEGORY(LogNetSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199214"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 809 · prototype

```
DEFINE_LOG_CATEGORY(LogMemory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199215"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 810 · prototype

```
DEFINE_LOG_CATEGORY(LogProfilingDebugging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199216"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 811 · prototype

```
DEFINE_LOG_CATEGORY(LogTemp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199217"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 812 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199218"></a>

## DEFINE_LOG_CATEGORY_HELPER

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 817 · prototype

```
DEFINE_LOG_CATEGORY_HELPER(PLATFORM_GLOBAL_LOG_CATEGORY)
```

[Одноимённые определения макроса](macros.md#macro-423)

<a id="sym-1199219"></a>

## DEFINE_LOG_CATEGORY_HELPER

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 820 · prototype

```
DEFINE_LOG_CATEGORY_HELPER(PLATFORM_GLOBAL_LOG_CATEGORY_ALT)
```

[Одноимённые определения макроса](macros.md#macro-423)

<a id="sym-1199220"></a>

## FIsDuplicatingClassForReinstancing::operator =

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 825 · function

```
FIsDuplicatingClassForReinstancing & FIsDuplicatingClassForReinstancing::operator =(bool bOther)
```

Границы Ctags · строки 825–829

```
827 Записывает в PRIVATE_GIsDuplicatingClassForReinstancing значение bOther
828 Возвращает *this
```

<a id="sym-1199221"></a>

## FIsDuplicatingClassForReinstancing::operator bool

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 831 · function

```
FIsDuplicatingClassForReinstancing::operator bool() const
```

Границы Ctags · строки 831–834

```
833 Возвращает PRIVATE_GIsDuplicatingClassForReinstancing
```

<a id="sym-1199222"></a>

## PlayInEditorIDImpl::GetPointer

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 844 · function

```
int32 * PlayInEditorIDImpl::GetPointer()
```

AST · строки 844–863

```
846 Если (IsInAsyncLoadingThread())
848   Если (IsInGameThread())
850     Возвращает &PRIVATE_GPlayInEditorID_GameThreadAsLoadingThread
852   Иначе
854     Возвращает &PRIVATE_GPlayInEditorID_ActualLoadingThread
857 Иначе
857   Если (IsInGameThread())
859     Возвращает &PRIVATE_GPlayInEditorID_GameThread
862 Возвращает nullptr
```

<a id="sym-1199223"></a>

## PRIVATE_GetGPlayInEditorID

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 866 · function

```
int32 PRIVATE_GetGPlayInEditorID()
```

AST · строки 866–877

```
868 Если (int32* Pointer = PlayInEditorIDImpl::GetPointer())
870   Возвращает *Pointer
872 Иначе
875   Возвращает -1
```

<a id="sym-1199224"></a>

## PRIVATE_SetGPlayInEditorID

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 879 · function

```
void PRIVATE_SetGPlayInEditorID(int32 InValue)
```

AST · строки 879–889

```
881 Если (int32* Pointer = PlayInEditorIDImpl::GetPointer())
883   Записывает в *Pointer значение InValue
885 Иначе
```

<a id="sym-1199225"></a>

## UE::Core::Private::FPlayInEditorLoadingScope::FPlayInEditorLoadingScope

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 893 · function

```
UE::Core::Private::FPlayInEditorLoadingScope::FPlayInEditorLoadingScope(int32 PlayInEditorID)
```

AST · строки 893–897

```
894 Инициализирует — : OldValue(PRIVATE_GetGPlayInEditorID())
896 Вызывает PRIVATE_SetGPlayInEditorID(PlayInEditorID)
```

<a id="sym-1199226"></a>

## UE::Core::Private::FPlayInEditorLoadingScope::~FPlayInEditorLoadingScope

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 899 · function

```
UE::Core::Private::FPlayInEditorLoadingScope::~FPlayInEditorLoadingScope()
```

Передаёт управление PRIVATE_SetGPlayInEditorID с аргументами OldValue. Сам вызов записан как отдельная инструкция.

AST · строки 899–902

```
901 Вызывает PRIVATE_SetGPlayInEditorID(OldValue)
```

<a id="sym-1199227"></a>

## UE::GetPlayInEditorID

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 907 · function

```
int32 UE::GetPlayInEditorID()
```

AST · строки 907–912

```
909 Объявляет — int32 Value = PRIVATE_GetGPlayInEditorID();
910 Вызывает checkf(Value != -2, TEXT("GPlayInEditorID has not been properly forwarded by the loading-thread."))
911 Возвращает Value
```

<a id="sym-1199228"></a>

## UE::SetPlayInEditorID

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 913 · function

```
void UE::SetPlayInEditorID(int32 InPlayInEditorID)
```

Передаёт управление PRIVATE_SetGPlayInEditorID с аргументами InPlayInEditorID. Сам вызов записан как отдельная инструкция.

AST · строки 913–916

```
915 Вызывает PRIVATE_SetGPlayInEditorID(InPlayInEditorID)
```

<a id="sym-1199229"></a>

## UE::GetIsEditorLoadingPackage

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 923 · function

```
bool UE::GetIsEditorLoadingPackage()
```

AST · строки 923–943

```
925 Если (IsInGameThread())
927   Если (GIsEditor && IsInAsyncLoadingThread())
929     Вызывает ensureMsgf(PRIVATE_GIsEditorLoadingPackage, TEXT("GIsEditorLoadingPackage should always be true during editor loading."))
931   Возвращает PRIVATE_GIsEditorLoadingPackage
933 Иначе
933   Если (IsInAsyncLoadingThread())
936     Возвращает GIsEditor
938   Иначе
940     Вызывает ensureMsgf(false, TEXT("Querying GIsEditorLoadingPackage from any thread is not safe, you should capture the value instead if needed."))
941     Возвращает false
```

<a id="sym-1199230"></a>

## UE::SetIsEditorLoadingPackage

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 944 · function

```
void UE::SetIsEditorLoadingPackage(bool InValue)
```

AST · строки 944–961

```
946 Если (IsInGameThread())
948   Если (GIsEditor && !InValue && IsInAsyncLoadingThread())
950     Вызывает ensureMsgf(false, TEXT("Overriding GIsEditorLoadingPackage to false during editor loading is prohibited."))
952   Иначе
954     Записывает в PRIVATE_GIsEditorLoadingPackage значение InValue
957 Иначе
959   Вызывает ensureMsgf(false, TEXT("Overriding GIsEditorLoadingPackage only makes sense for the game thread."))
```

<a id="sym-1199231"></a>

## IsRunningCookOnTheFly

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 966 · function

```
bool IsRunningCookOnTheFly()
```

AST · строки 966–983

```
968 Ветка препроцессора — #if WITH_COTF
969   Объявляет — static struct FCookOnTheFlyCommandline { bool bParsed; FCookOnTheFlyCommandline(const TCHAR* CmdLine) { FString Host; bParsed = FParse::Value(CmdLine, TEXT("-FileHostIP="), Host); } } CookOnTheFlyCommandline(FCommandLine::Get());
979   Возвращает CookOnTheFlyCommandline.bParsed
980   Ветка препроцессора — #else
981     Возвращает false
```

<a id="sym-1199232"></a>

## IsRunningCookOnTheFly::FCookOnTheFlyCommandline::FCookOnTheFlyCommandline

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 972 · function

```
IsRunningCookOnTheFly::FCookOnTheFlyCommandline::FCookOnTheFlyCommandline(const TCHAR * CmdLine)
```

AST · строки 972–976

```
974 Объявляет — FString Host;
975 Записывает в bParsed значение FParse::Value(CmdLine, TEXT("-FileHostIP="), Host)
```

<a id="sym-1199233"></a>

## GetCommandletNameFromCmdline

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 985 · function

```
FString GetCommandletNameFromCmdline()
```

AST · строки 985–994

```
987 Объявляет — FString CommandletName;
989 Ветка препроцессора — #if WITH_ENGINE
990   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-run="), CommandletName)
993 Возвращает CommandletName
```

<a id="sym-1199234"></a>

## UE::GetMultiprocessId

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 999 · function

```
int32 UE::GetMultiprocessId()
```

AST · строки 999–1006

```
1001 Ветка препроцессора — #if WITH_EDITOR
1002   Возвращает UE::Private::GMultiprocessId
1003   Ветка препроцессора — #else
1004     Возвращает 0
```

<a id="sym-1199235"></a>

## UE::IsUsingZenPakFileStreaming

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1010 · function

```
bool UE::IsUsingZenPakFileStreaming()
```

AST · строки 1010–1025

```
1012 Если (GIsUsingZenPakFileStreaming == -1)
1014   Если (FParse::Param(FCommandLine::Get(), TEXT("ZenPak")))
1016     Записывает в GIsUsingZenPakFileStreaming значение 1
1018   Иначе
1020     Записывает в GIsUsingZenPakFileStreaming значение 0
1024 Возвращает GIsUsingZenPakFileStreaming == 1
```

<a id="sym-1199236"></a>

## IsThisNotNull

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1029 · function

```
bool IsThisNotNull(const void * This,const ANSICHAR * Function)
```

AST · строки 1029–1038

```
1031 Если (This)
1033   Возвращает true
1036 Вызывает UE_LOGF(LogCore, Warning, "'%s' was called with a null 'this' pointer - this is no longer supported.", Function)
1037 Возвращает false
```

<a id="sym-1199237"></a>

## UE::Private::SetMultiprocessId

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1043 · function

```
void UE::Private::SetMultiprocessId(int32 MultiprocessId)
```

AST · строки 1043–1048

```
1045 Ветка препроцессора — #if WITH_EDITOR
1046   Записывает в UE::Private::GMultiprocessId значение MultiprocessId
```

<a id="sym-1199238"></a>

## UE::Private::FScopeDisableRunningCookCommandlet::FScopeDisableRunningCookCommandlet

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1050 · function

```
UE::Private::FScopeDisableRunningCookCommandlet::FScopeDisableRunningCookCommandlet()
```

AST · строки 1050–1056

```
1052 Ветка препроцессора — #if WITH_EDITOR
1053   Записывает в bPrevious значение PRIVATE_GIsRunningCookCommandlet
1054   Записывает в PRIVATE_GIsRunningCookCommandlet значение false
```

<a id="sym-1199239"></a>

## UE::Private::FScopeDisableRunningCookCommandlet::~FScopeDisableRunningCookCommandlet

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1058 · function

```
UE::Private::FScopeDisableRunningCookCommandlet::~FScopeDisableRunningCookCommandlet()
```

AST · строки 1058–1063

```
1060 Ветка препроцессора — #if WITH_EDITOR
1061   Записывает в PRIVATE_GIsRunningCookCommandlet значение bPrevious
```

<a id="sym-1199240"></a>

## UE::IsGCLocked

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1070 · function

```
bool UE::IsGCLocked()
```

AST · строки 1070–1073

```
1072 Возвращает IsGCLockedFuncPtr && IsGCLockedFuncPtr()
```

<a id="sym-1199241"></a>

## UE::Private::SetIsGCLockedFunction

Source/Runtime/Core/Private/Misc/CoreGlobals.cpp, строка 1078 · function

```
void UE::Private::SetIsGCLockedFunction(bool (* InIsGCLockedFuncPtr)())
```

Выполняет присваивание IsGCLockedFuncPtr из InIsGCLockedFuncPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1078–1081

```
1080 Записывает в IsGCLockedFuncPtr значение InIsGCLockedFuncPtr
```

<a id="sym-1199242"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogSHA)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199243"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogStats)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199244"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199245"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogInit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199246"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogExit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199247"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogExec)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199248"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogScript)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199249"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogLocalization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199250"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogLongPackageNames)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199251"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogProcess)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199252"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogLoad)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199253"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199254"></a>

## GetExecRegistryLock

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 47 · function

```
FTransactionallySafeCriticalSection * GetExecRegistryLock()
```

AST · строки 47–53

```
51 Объявляет — static FTransactionallySafeCriticalSection ExecRegistryLock;
52 Возвращает &ExecRegistryLock
```

<a id="sym-1199255"></a>

## GetExecRegistry

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 55 · function

```
FSelfRegisteredExecArray & GetExecRegistry()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static FSelfRegisteredExecArray Execs;
58 Возвращает Execs
```

<a id="sym-1199256"></a>

## FSelfRegisteringExec::FSelfRegisteringExec

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 62 · function

```
FSelfRegisteringExec::FSelfRegisteringExec()
```

AST · строки 62–66

```
64 Объявляет — UE::TScopeLock ScopeLock(*GetExecRegistryLock());
65 Вызывает GetExecRegistry().Add( this )
```

<a id="sym-1199257"></a>

## FSelfRegisteringExec::~FSelfRegisteringExec

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 69 · function

```
FSelfRegisteringExec::~FSelfRegisteringExec()
```

AST · строки 69–73

```
71 Объявляет — UE::TScopeLock ScopeLock(*GetExecRegistryLock());
72 Вызывает verify(GetExecRegistry().Remove( this ) == 1 )
```

<a id="sym-1199258"></a>

## FSelfRegisteringExec::StaticExec

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 75 · function

```
bool FSelfRegisteringExec::StaticExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 75–87

```
77 Объявляет — UE::TScopeLock ScopeLock(*GetExecRegistryLock());
78 Перебор — for (FSelfRegisteringExec* Exe : GetExecRegistry())
80   Если (Exe->Exec( InWorld, Cmd,Ar ))
82     Возвращает true
86 Возвращает false
```

<a id="sym-1199259"></a>

## FStaticSelfRegisteringExec::FStaticSelfRegisteringExec

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 89 · function

```
FStaticSelfRegisteringExec::FStaticSelfRegisteringExec(bool (* InStaticExecFunc)(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar))
```

AST · строки 89–91

```
90 Инициализирует — : StaticExecFunc(InStaticExecFunc)
91 Пустое тело функции.
```

<a id="sym-1199260"></a>

## FStaticSelfRegisteringExec::Exec

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 94 · function

```
bool FStaticSelfRegisteringExec::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 94–97

```
96 Возвращает (*StaticExecFunc)( InWorld, Cmd,Ar)
```

<a id="sym-1199261"></a>

## FStaticSelfRegisteringExec_Dev::FStaticSelfRegisteringExec_Dev

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 100 · function

```
FStaticSelfRegisteringExec_Dev::FStaticSelfRegisteringExec_Dev(bool (* InStaticExecFunc)(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar))
```

AST · строки 100–102

```
101 Инициализирует — : StaticExecFunc(InStaticExecFunc)
102 Пустое тело функции.
```

<a id="sym-1199262"></a>

## FStaticSelfRegisteringExec_Dev::Exec_Dev

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 104 · function

```
bool FStaticSelfRegisteringExec_Dev::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 104–107

```
106 Возвращает (*StaticExecFunc)(InWorld, Cmd, Ar)
```

<a id="sym-1199263"></a>

## FStaticSelfRegisteringExec_Editor::FStaticSelfRegisteringExec_Editor

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 109 · function

```
FStaticSelfRegisteringExec_Editor::FStaticSelfRegisteringExec_Editor(bool (* InStaticExecFunc)(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar))
```

AST · строки 109–111

```
110 Инициализирует — : StaticExecFunc(InStaticExecFunc)
111 Пустое тело функции.
```

<a id="sym-1199264"></a>

## FStaticSelfRegisteringExec_Editor::Exec_Editor

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 113 · function

```
bool FStaticSelfRegisteringExec_Editor::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 113–116

```
115 Возвращает (*StaticExecFunc)(InWorld, Cmd, Ar)
```

<a id="sym-1199265"></a>

## GetDerivedDataCache

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 125 · function

```
FDerivedDataCacheInterface * GetDerivedDataCache()
```

AST · строки 125–142

```
127 Объявляет — static FDerivedDataCacheInterface* const* Cache;
128 Объявляет — static bool bInitialized = false;
129 Если (!bInitialized)
131   Если (!FPlatformProperties::RequiresCookedData())
133     Вызывает check(IsInGameThread())
134     Записывает в bInitialized значение true
135     Если (IDerivedDataCacheModule* Module = FModuleManager::LoadModulePtr<IDerivedDataCacheModule>("DerivedDataCache"))
137       Записывает в Cache значение Module->CreateOrGetCache()
141 Возвращает Cache ? *Cache : nullptr
```

<a id="sym-1199266"></a>

## GetDerivedDataCacheRef

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 144 · function

```
FDerivedDataCacheInterface & GetDerivedDataCacheRef()
```

Границы Ctags · строки 144–153

```
146 Объявляет — FDerivedDataCacheInterface* Cache = GetDerivedDataCache();
147 Если (!Cache)
149   Вызывает UE_LOGF(LogInit, Fatal, "Derived Data Cache was requested, but not available.")
150   Вызывает CA_ASSUME(Cache)
152 Возвращает *Cache
```

<a id="sym-1199267"></a>

## TryGetDerivedDataCache

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 155 · function

```
FDerivedDataCacheInterface * TryGetDerivedDataCache()
```

AST · строки 155–165

```
157 Если (IDerivedDataCacheModule* Module = FModuleManager::GetModulePtr<IDerivedDataCacheModule>("DerivedDataCache"))
159   Если (FDerivedDataCacheInterface* const* Cache = Module->GetCache())
161     Возвращает *Cache
164 Возвращает nullptr
```

<a id="sym-1199268"></a>

## GetTargetPlatformManager

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 167 · function

```
class:ITargetPlatformManagerModule * GetTargetPlatformManager(bool bFailOnInitErrors)
```

AST · строки 167–187

```
169 Объявляет — static class ITargetPlatformManagerModule* SingletonInterface = NULL;
170 Если (!FPlatformProperties::RequiresCookedData())
172   Объявляет — static bool bInitialized = false;
173   Если (!bInitialized)
175     Вызывает check(IsInGameThread())
176     Записывает в bInitialized значение true
177     Записывает в SingletonInterface значение ITargetPlatformManagerModule::Get()
179     Объявляет — FString InitErrors;
180     Если (bFailOnInitErrors && SingletonInterface && SingletonInterface->HasInitErrors(&InitErrors))
182       Вызывает GError->Log(*InitErrors)
186 Возвращает SingletonInterface
```

<a id="sym-1199269"></a>

## GetTargetPlatformManagerRef

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 189 · function

```
class:ITargetPlatformManagerModule & GetTargetPlatformManagerRef()
```

Границы Ctags · строки 189–198

```
191 Объявляет — class ITargetPlatformManagerModule* SingletonInterface = GetTargetPlatformManager();
192 Если (!SingletonInterface)
194   Вызывает UE_LOGF(LogInit, Fatal, "Target platform manager was requested, but not available.")
195   Вызывает CA_ASSUME( SingletonInterface != NULL )
197 Возвращает *SingletonInterface
```

<a id="sym-1199270"></a>

## WillNeedAudioVisualData

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 200 · function

```
bool WillNeedAudioVisualData()
```

AST · строки 200–222

```
202 Объявляет — class ITargetPlatformManagerModule* SingletonInterface = GetTargetPlatformManager();
203 Ветка препроцессора — #if WITH_ENGINE
205   Если (SingletonInterface && SingletonInterface->RestrictFormatsToRuntimeOnly() == false)
207     Перебор — for (ITargetPlatform* Platform : SingletonInterface->GetActiveTargetPlatforms())
209       Если (Platform->AllowAudioVisualData())
211         Возвращает true
216     Возвращает false
221 Возвращает true
```

<a id="sym-1199271"></a>

## IsServerForOnlineSubsystems

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 230 · function

```
bool IsServerForOnlineSubsystems(FName WorldContextHandle)
```

AST · строки 230–240

```
232 Если (GIsServerDelegate.IsBound())
234   Возвращает GIsServerDelegate.Execute(WorldContextHandle)
236 Иначе
238   Возвращает IsRunningDedicatedServer()
```

<a id="sym-1199272"></a>

## SetIsServerForOnlineSubsystemsDelegate

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 242 · function

```
void SetIsServerForOnlineSubsystemsDelegate(FQueryIsRunningServer NewDelegate)
```

Выполняет присваивание GIsServerDelegate из NewDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в GIsServerDelegate значение NewDelegate
```

<a id="sym-1199273"></a>

## StaticDedicatedServerCheck

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 250 · function

```
int32 StaticDedicatedServerCheck()
```

AST · строки 250–265

```
252 Объявляет — static int32 HasServerSwitch = -1;
253 Если (HasServerSwitch == -1)
255   Объявляет — const FString CmdLine = FString(FCommandLine::Get()).TrimStart();
256   Объявляет — const TCHAR* TCmdLine = *CmdLine;
258   Объявляет — TArray<FString> Tokens;
259   Объявляет — TArray<FString> Switches;
260   Вызывает FCommandLine::Parse(TCmdLine, Tokens, Switches)
262   Записывает в HasServerSwitch значение (Switches.Contains(TEXT("SERVER")) || Switches.Contains(TEXT("RUN=SERVER"))) ? 1 : 0
264 Возвращает HasServerSwitch
```

<a id="sym-1199274"></a>

## StaticGameCheck

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 268 · function

```
int32 StaticGameCheck()
```

AST · строки 268–290

```
270 Объявляет — static int32 HasGameSwitch = -1;
271 Если (HasGameSwitch == -1)
273   Объявляет — const FString CmdLine = FString(FCommandLine::Get()).TrimStart();
274   Объявляет — const TCHAR* TCmdLine = *CmdLine;
276   Объявляет — TArray<FString> Tokens;
277   Объявляет — TArray<FString> Switches;
278   Вызывает FCommandLine::Parse(TCmdLine, Tokens, Switches)
280   Если (Switches.Contains(TEXT("GAME")))
282     Записывает в HasGameSwitch значение 1
284   Иначе
286     Записывает в HasGameSwitch значение 0
289 Возвращает HasGameSwitch
```

<a id="sym-1199275"></a>

## StaticClientOnlyCheck

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 293 · function

```
int32 StaticClientOnlyCheck()
```

AST · строки 293–308

```
295 Объявляет — static int32 HasClientSwitch = -1;
296 Если (HasClientSwitch == -1)
298   Объявляет — const FString CmdLine = FString(FCommandLine::Get()).TrimStart();
299   Объявляет — const TCHAR* TCmdLine = *CmdLine;
301   Объявляет — TArray<FString> Tokens;
302   Объявляет — TArray<FString> Switches;
303   Вызывает FCommandLine::Parse(TCmdLine, Tokens, Switches)
305   Записывает в HasClientSwitch значение (StaticGameCheck() && Switches.Contains(TEXT("ClientOnly"))) ? 1 : 0
307 Возвращает HasClientSwitch
```

<a id="sym-1199276"></a>

## FUrlConfig::Init

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 312 · function

```
void FUrlConfig::Init()
```

AST · строки 312–328

```
314 Записывает в DefaultProtocol значение GConfig->GetStr( TEXT("URL"), TEXT("Protocol"), GEngineIni )
315 Записывает в DefaultName значение GConfig->GetStr( TEXT("URL"), TEXT("Name"), GEngineIni )
317 Записывает в DefaultHost значение GConfig->GetStr( TEXT("URL"), TEXT("Host"), GEngineIni )
318 Записывает в DefaultPortal значение GConfig->GetStr( TEXT("URL"), TEXT("Portal"), GEngineIni )
319 Записывает в DefaultSaveExt значение GConfig->GetStr( TEXT("URL"), TEXT("SaveExt"), GEngineIni )
321 Объявляет — FString Port;
323 Если (FParse::Value(FCommandLine::Get(),TEXT("Port="),Port) == false)
325   Записывает в Port значение GConfig->GetStr( TEXT("URL"), TEXT("Port"), GEngineIni )
327 Записывает в DefaultPort значение FCString::Atoi( *Port )
```

<a id="sym-1199277"></a>

## FUrlConfig::Reset

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 330 · function

```
void FUrlConfig::Reset()
```

AST · строки 330–337

```
332 Записывает в DefaultProtocol значение TEXT("")
333 Записывает в DefaultName значение TEXT("")
334 Записывает в DefaultHost значение TEXT("")
335 Записывает в DefaultPortal значение TEXT("")
336 Записывает в DefaultSaveExt значение TEXT("")
```

<a id="sym-1199278"></a>

## StringHasBadDashes

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 339 · function

```
bool StringHasBadDashes(const TCHAR * Str)
```

AST · строки 339–349

```
342 Цикл с условием — while (TCHAR Ch = *Str++)
344   Если ((UCS2CHAR)Ch == 0x2013)
345     Возвращает true
348 Возвращает false
```

<a id="sym-1199279"></a>

## FBoolConfigValueHelper::FBoolConfigValueHelper

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 354 · function

```
FBoolConfigValueHelper::FBoolConfigValueHelper(const TCHAR * Section,const TCHAR * Key,const FString & Filename)
```

AST · строки 354–358

```
355 Инициализирует — : bValue(false)
357 Вызывает GConfig->GetBool(Section, Key, bValue, Filename)
```

<a id="sym-1199280"></a>

## FScriptExceptionHandler::Get

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 368 · function

```
FScriptExceptionHandler & FScriptExceptionHandler::Get()
```

Границы Ctags · строки 368–371

```
370 Возвращает TThreadSingleton<FScriptExceptionHandler>::Get()
```

<a id="sym-1199281"></a>

## FScriptExceptionHandler::PushExceptionHandler

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 373 · function

```
void FScriptExceptionHandler::PushExceptionHandler(const FScriptExceptionHandlerFunc & InFunc)
```

Передаёт управление ExceptionHandlerStack.Push с аргументами InFunc. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает ExceptionHandlerStack.Push(InFunc)
```

<a id="sym-1199282"></a>

## FScriptExceptionHandler::PopExceptionHandler

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 378 · function

```
void FScriptExceptionHandler::PopExceptionHandler()
```

AST · строки 378–382

```
380 Вызывает check(ExceptionHandlerStack.Num() > 0)
381 Вызывает ExceptionHandlerStack.Pop(EAllowShrinking::No)
```

<a id="sym-1199283"></a>

## FScriptExceptionHandler::HandleException

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 384 · function

```
void FScriptExceptionHandler::HandleException(ELogVerbosity::Type Verbosity,const TCHAR * ExceptionMessage,const TCHAR * StackMessage)
```

AST · строки 384–394

```
386 Если (ExceptionHandlerStack.Num() > 0)
388   Вызывает ExceptionHandlerStack.Top()(Verbosity, ExceptionMessage, StackMessage)
390 Иначе
392   Вызывает DefaultExceptionHandler(Verbosity, ExceptionMessage, StackMessage)
```

<a id="sym-1199284"></a>

## FScriptExceptionHandler::AssertionExceptionHandler

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 396 · function

```
void FScriptExceptionHandler::AssertionExceptionHandler(ELogVerbosity::Type Verbosity,const TCHAR * ExceptionMessage,const TCHAR * StackMessage)
```

AST · строки 396–407

```
399 Если (Verbosity <= ELogVerbosity::Error)
401   Вызывает ensureAlwaysMsgf(false, TEXT("Script Msg: %s\n%s"), ExceptionMessage, StackMessage)
403 Иначе
405   Вызывает LoggingExceptionHandler(Verbosity, ExceptionMessage, StackMessage)
```

<a id="sym-1199285"></a>

## FScriptExceptionHandler::LoggingExceptionHandler

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 409 · function

```
void FScriptExceptionHandler::LoggingExceptionHandler(ELogVerbosity::Type Verbosity,const TCHAR * ExceptionMessage,const TCHAR * StackMessage)
```

AST · строки 409–419

```
411 Ветка препроцессора — #if !NO_LOGGING
413   Вызывает FMsg::Logf_Internal(__FILE__, __LINE__, LogScript.GetCategoryName(), Verbosity, TEXT("Script Msg: %s"), ExceptionMessage)
414   Если (*StackMessage)
416     Вызывает FMsg::Logf_Internal(__FILE__, __LINE__, LogScript.GetCategoryName(), Verbosity, TEXT("%s"), StackMessage)
```

<a id="sym-1199286"></a>

## FScopedScriptExceptionHandler::FScopedScriptExceptionHandler

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 424 · function

```
FScopedScriptExceptionHandler::FScopedScriptExceptionHandler(const FScriptExceptionHandlerFunc & InFunc)
```

AST · строки 424–427

```
426 Вызывает FScriptExceptionHandler::Get().PushExceptionHandler(InFunc)
```

<a id="sym-1199287"></a>

## FScopedScriptExceptionHandler::~FScopedScriptExceptionHandler

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 429 · function

```
FScopedScriptExceptionHandler::~FScopedScriptExceptionHandler()
```

AST · строки 429–432

```
431 Вызывает FScriptExceptionHandler::Get().PopExceptionHandler()
```

<a id="sym-1199288"></a>

## EnsureRetrievingVTablePtrDuringCtor

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 436 · function

```
void EnsureRetrievingVTablePtrDuringCtor(const TCHAR * CtorSignature)
```

Передаёт управление UE_CLOGF с аргументами !GIsRetrievingVTablePtr, LogCore, Fatal, "The %ls constructor is for internal usage only for hot-reload purposes. Please do NOT use it.", CtorSignature. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает UE_CLOGF(!GIsRetrievingVTablePtr, LogCore, Fatal, "The %ls constructor is for internal usage only for hot-reload purposes. Please do NOT use it.", CtorSignature)
```

<a id="sym-1199289"></a>

## NotifyLoadingStateChanged

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 447 · function

```
void NotifyLoadingStateChanged(bool bState,const TCHAR * Message)
```

AST · строки 447–494

```
449 Объявляет — static bool bEnabled = FParse::Param(FCommandLine::Get(), TEXT("TrackBootLoading"));
450 Если (!bEnabled)
452   Завершает вызов без значения
455 Объявляет — static FCriticalSection Crit;
456 Объявляет — FScopeLock Lock(&Crit);
457 Объявляет — static double GLastTimeForNotifyAsyncLoadingStateHasMaybeChanged = FPlatformTime::Seconds();
459 Объявляет — static double TotalActiveTime = 0.0;
460 Объявляет — static double TotalInactiveTime = 0.0;
461 Объявляет — static int32 LoadCount = 0;
462 Объявляет — static int32 RecursiveCount = 0;
464 Объявляет — double Now = FPlatformTime::Seconds();
465 Объявляет — double Diff = Now - GLastTimeForNotifyAsyncLoadingStateHasMaybeChanged;
467 Если (bState)
469   Операция — RecursiveCount++
470   Вызывает UE_LOGF(LogStreaming, Display, "Loading Interval Starting %ls", Message)
472 Иначе
474   Операция — RecursiveCount--
475   Вызывает check(RecursiveCount >= 0)
476   Вызывает UE_LOGF(LogStreaming, Display, "Loading Interval Ending   %ls", Message)
479 Если (RecursiveCount == 1 && bState)
481   Обновляет TotalInactiveTime операцией += с Diff
483 Иначе
485   Обновляет TotalActiveTime операцией += с Diff
488 Если (!RecursiveCount)
490   Операция — LoadCount++
491   Вызывает UE_LOGF(LogStreaming, Display, "Loading Interval  %5d loading time intervals   %7.2fs spent loading    %7.2fs spent not loading", LoadCount, TotalActiveTime, TotalInactiveTime)
493 Записывает в GLastTimeForNotifyAsyncLoadingStateHasMaybeChanged значение Now
```

<a id="sym-1199290"></a>

## UEAsserts_Private::InternalLogNANDiagnosticMessage

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 516 · function

```
void VARARGS UEAsserts_Private::InternalLogNANDiagnosticMessage(const TCHAR * FormattedMsg,...)
```

AST · строки 516–522

```
518 Объявляет — const int32 TempStrSize = 4096;
519 Объявляет — TCHAR TempStr[TempStrSize];
520 Вызывает GET_TYPED_VARARGS(TCHAR, TempStr, TempStrSize, TempStrSize - 1, FormattedMsg, FormattedMsg)
521 Вызывает UE_LOGF(LogCore, Error, "%ls", TempStr)
```

<a id="sym-1199291"></a>

## FAutoNamedEventsToggler::Update

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 534 · function

```
void FAutoNamedEventsToggler::Update(bool bIsProfiling)
```

AST · строки 534–546

```
536 Если (bIsProfiling && !bSetNamedEventsEnabled && GAutoEnableNamedEventsWhenProfiling)
538   Операция — ++GCycleStatsShouldEmitNamedEvents
539   Записывает в bSetNamedEventsEnabled значение true
541 Иначе
541   Если (!bIsProfiling && bSetNamedEventsEnabled)
543     Записывает в GCycleStatsShouldEmitNamedEvents значение FMath::Max(0, GCycleStatsShouldEmitNamedEvents - 1)
544     Записывает в bSetNamedEventsEnabled значение false
```

<a id="sym-1199292"></a>

## __anon5809ca9b0102

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 552 · function

```
__anon5809ca9b0102(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 552–575

```
551 Захват лямбды — []
553 Если (Args.Num() > 0)
555   Объявляет — bool bShouldEnableNamedEvents = FCString::ToBool(*Args[0]);
556   Если (bShouldEnableNamedEvents)
558     Если (GCycleStatsShouldEmitNamedEvents == 0)
560       Записывает в GCycleStatsShouldEmitNamedEvents значение 1
563   Иначе
565     Если (GCycleStatsShouldEmitNamedEvents > 0)
567       Записывает в GCycleStatsShouldEmitNamedEvents значение 0
571 Иначе
573   Вызывает Ar.Logf(TEXT("Expected 0/1 argument"))
```

<a id="sym-1199293"></a>

## __anon5809ca9b0202

Source/Runtime/Core/Private/Misc/CoreMisc.cpp, строка 582 · function

```
__anon5809ca9b0202(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 582–596

```
581 Захват лямбды — []
583 Если (Args.Num() > 0)
585   Записывает в GShouldEmitVerboseNamedEvents значение FCString::ToBool(*Args[0])
587   Если (GShouldEmitVerboseNamedEvents && GCycleStatsShouldEmitNamedEvents == 0)
589     Записывает в GCycleStatsShouldEmitNamedEvents значение 1
592 Иначе
594   Вызывает Ar.Logf(TEXT("Expected on/off argument"))
```

<a id="sym-1199294"></a>

## MemCrc32SW

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 356 · prototype

```
uint32 MemCrc32SW(const void * InData,int32 Length,uint32 CRC)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199300)

<a id="sym-1199295"></a>

## MemCrc32ArmHW

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 358 · prototype

```
uint32 MemCrc32ArmHW(const void * InData,int32 Length,uint32 CRC)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199299)

<a id="sym-1199296"></a>

## CrcHwSignalHandler

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 369 · function

```
void CrcHwSignalHandler(int Sig)
```

Передаёт управление siglongjmp с аргументами CrcHwJump, Sig. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает siglongjmp(CrcHwJump, Sig)
```

<a id="sym-1199297"></a>

## CRCRuntimeHWSupportDetector::CRCRuntimeHWSupportDetector

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 376 · function

```
CRCRuntimeHWSupportDetector::CRCRuntimeHWSupportDetector()
```

AST · строки 376–422

```
378 Записывает в FCrc::MemCrc32Func значение &MemCrc32SW
379 Ветка препроцессора — #if PLATFORM_ANDROID_ARM64
380   Если (android_getCpuFeatures() & ANDROID_CPU_ARM64_FEATURE_CRC32)
382     Записывает в FCrc::MemCrc32Func значение &MemCrc32ArmHW
384   Ветка препроцессора — #elif PLATFORM_LINUXARM64
385     Если (getauxval(AT_HWCAP) & HWCAP_CRC32)
387       Записывает в FCrc::MemCrc32Func значение &MemCrc32ArmHW
389     Ветка препроцессора — #elif PLATFORM_IOS
390       Если (FPlatformMisc::CPUHasHwCrcSupport())
392         Записывает в FCrc::MemCrc32Func значение &MemCrc32ArmHW
394       Ветка препроцессора — #else
395         Объявляет — sigset_t SignalSet;
396         Вызывает sigemptyset(&SignalSet)
397         Вызывает sigaddset(&SignalSet, SIGILL)
399         Объявляет — struct sigaction SigAction;
400         Объявляет — struct sigaction OldSigAction;
401         Объявляет — sigset_t OldSignalSet;
402         Вызывает memset(&SigAction, 0, sizeof(SigAction))
403         Записывает в SigAction.sa_handler значение CrcHwSignalHandler
404         Записывает в SigAction.sa_mask значение SignalSet
406         Вызывает sigprocmask(SIG_SETMASK, &SigAction.sa_mask, &OldSignalSet)
407         Вызывает sigaction(SIGILL, &SigAction, &OldSigAction)
409         Если (sigsetjmp(CrcHwJump, 1) == 0)
411           Вызывает MemCrc32ArmHW(&SigAction, sizeof(SigAction))
412           Записывает в FCrc::MemCrc32Func значение &MemCrc32ArmHW
415         Вызывает sigaction(SIGILL, &OldSigAction, nullptr)
416         Вызывает sigprocmask(SIG_SETMASK, &OldSignalSet, nullptr)
418 Если (FCrc::MemCrc32Func == &MemCrc32ArmHW)
420   Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Hardware CRC support detected!\n"))
```

<a id="sym-1199298"></a>

## FCrc::Init

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 428 · function

```
void FCrc::Init()
```

AST · строки 428–486

```
430 Ветка препроцессора — #if !UE_BUILD_SHIPPING
431   Цикл — for( uint32 iCRC=0; iCRC < 256; iCRC++ )
433     Объявляет — uint32 CrcCheck = 0;
434     Цикл — for( uint32 c=iCRC<<24, j=8; j!=0; j-- )
436       Записывает в CrcCheck значение c = c & 0x80000000 ? (c << 1) ^ Crc32Poly : (c << 1)
439     Вызывает check(CrcCheck == CRCTable_DEPRECATED[iCRC])
442   Объявляет — uint32 RCrc32Poly = ReverseBits((uint32)Crc32Poly);
444   Цикл — for (uint32 i = 0; i != 256; ++i)
446     Объявляет — uint32 CRC = i;
447     Цикл — for (uint32 j = 8; j; --j)
449       Записывает в CRC значение (CRC & 1) ? (CRC >> 1) ^ RCrc32Poly : (CRC >> 1)
452     Вызывает check(CRCTablesSB8[0][i] == CRC)
455   Цикл — for (uint32 i = 0; i != 256; ++i)
457     Объявляет — uint32 CRC = CRCTablesSB8[0][i];
458     Цикл — for (uint32 j = 1; j != 8; ++j)
460       Записывает в CRC значение CRCTablesSB8[0][CRC & 0xFF] ^ (CRC >> 8)
461       Вызывает check(CRCTablesSB8[j][i] == CRC)
465   Цикл — for (uint32 Cell = 0; Cell != 256; ++Cell)
467     Объявляет — uint32 CRC = Cell << 24;
468     Цикл — for (uint32 Repeat = 8; Repeat; --Repeat)
470       Записывает в CRC значение (CRC & 0x80000000) ? (CRC << 1) ^ Crc32Poly : (CRC << 1)
473     Вызывает check(CRCTablesSB8_DEPRECATED[0][Cell] == BYTESWAP_ORDER32(CRC))
476   Цикл — for (uint32 Cell = 0; Cell != 256; ++Cell)
478     Объявляет — uint32 CRC = BYTESWAP_ORDER32(CRCTablesSB8_DEPRECATED[0][Cell]);
479     Цикл — for (uint32 Table = 1; Table != 8; ++Table)
481       Записывает в CRC значение BYTESWAP_ORDER32(CRCTablesSB8_DEPRECATED[0][CRC >> 24]) ^ (CRC << 8)
482       Вызывает check(CRCTablesSB8_DEPRECATED[Table][Cell] == BYTESWAP_ORDER32(CRC))
```

<a id="sym-1199299"></a>

## MemCrc32ArmHW

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 490 · function

```
uint32 MemCrc32ArmHW(const void * InData,int32 Length,uint32 CRC)
```

AST · строки 490–540

```
492 Записывает в CRC значение ~CRC
494 Объявляет — const uint8_t* __restrict Data = reinterpret_cast<const uint8_t*>(InData);
497 Объявляет — int32 InitBytes = Align(Data, 8) - Data;
499 Если (Length > InitBytes)
501   Обновляет Length операцией -= с InitBytes
503   Цикл — for (; InitBytes; --InitBytes)
505     Записывает в CRC значение (CRC >> 8) ^ __builtin_arm_crc32b(CRC & 0xFF, *Data++)
508   Объявляет — const uint64_t* Data8 = reinterpret_cast<const uint64_t*>(Data);
510   Цикл с условием — while (Length >= 64)
512     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
513     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
514     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
515     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
516     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
517     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
518     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
519     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
521     Обновляет Length операцией -= с 64
524   Цикл — for (uint32 Repeat = Length / 8; Repeat; --Repeat)
526     Записывает в CRC значение __builtin_arm_crc32d(CRC, *Data8++)
529   Записывает в Data значение reinterpret_cast<const uint8_t*>(Data8)
531   Обновляет Length операцией %= с 8
534 Цикл — for (; Length; --Length)
536   Записывает в CRC значение (CRC >> 8) ^ __builtin_arm_crc32b(CRC & 0xFF, *Data++)
539 Возвращает ~CRC
```

<a id="sym-1199300"></a>

## MemCrc32SW

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 543 · function

```
uint32 MemCrc32SW(const void * InData,int32 Length,uint32 CRC)
```

AST · строки 543–590

```
548 Записывает в CRC значение ~CRC
550 Объявляет — const uint8* __restrict Data = (uint8*)InData;
553 Объявляет — int32 InitBytes = UE_PTRDIFF_TO_INT32(Align(Data, 4) - Data);
555 Если (Length > InitBytes)
557   Обновляет Length операцией -= с InitBytes
559   Цикл — for (; InitBytes; --InitBytes)
561     Записывает в CRC значение (CRC >> 8) ^ FCrc::CRCTablesSB8[0][(CRC & 0xFF) ^ *Data++]
564   Объявляет — auto Data4 = (const uint32*)Data;
565   Цикл — for (uint32 Repeat = Length / 8; Repeat; --Repeat)
567     Объявляет — uint32 V1 = *Data4++ ^ CRC;
568     Объявляет — uint32 V2 = *Data4++;
569     Записывает в CRC значение FCrc::CRCTablesSB8[7][ V1 & 0xFF] ^ FCrc::CRCTablesSB8[6][(V1 >> 8) & 0xFF] ^ FCrc::CRCTablesSB8[5][(V1 >> 16) & 0xFF] ^ FCrc::CRCTablesSB8[4][ V1 >> 24 ] ^ FCrc::CRCTablesSB8[3][ V2 & 0xFF] ^ FCrc::CRCTablesSB8[2][(V2 >> 8) & 0xFF] ^ FCrc::CRCTablesSB8[1][(V2 >> 16) & 0xFF] ^ FCrc::CRCTablesSB8[0][ V2 >> 24 ]
579   Записывает в Data значение (const uint8*)Data4
581   Обновляет Length операцией %= с 8
584 Цикл — for (; Length; --Length)
586   Записывает в CRC значение (CRC >> 8) ^ FCrc::CRCTablesSB8[0][(CRC & 0xFF) ^ *Data++]
589 Возвращает ~CRC
```

<a id="sym-1199301"></a>

## FCrc::MemCrc_DEPRECATED

Source/Runtime/Core/Private/Misc/Crc.cpp, строка 592 · function

```
uint32 FCrc::MemCrc_DEPRECATED(const void * InData,int32 Length,uint32 CRC)
```

AST · строки 592–639

```
597 Записывает в CRC значение ~BYTESWAP_ORDER32(CRC)
599 Объявляет — const uint8* __restrict Data = (uint8*)InData;
602 Объявляет — int32 InitBytes = UE_PTRDIFF_TO_INT32(Align(Data, 4) - Data);
604 Если (Length > InitBytes)
606   Обновляет Length операцией -= с InitBytes
608   Цикл — for (; InitBytes; --InitBytes)
610     Записывает в CRC значение (CRC >> 8) ^ CRCTablesSB8_DEPRECATED[0][(CRC & 0xFF) ^ *Data++]
613   Объявляет — auto Data4 = (const uint32*)Data;
614   Цикл — for (uint32 Repeat = Length / 8; Repeat; --Repeat)
616     Объявляет — uint32 V1 = *Data4++ ^ CRC;
617     Объявляет — uint32 V2 = *Data4++;
618     Записывает в CRC значение CRCTablesSB8_DEPRECATED[7][ V1 & 0xFF] ^ CRCTablesSB8_DEPRECATED[6][(V1 >> 8) & 0xFF] ^ CRCTablesSB8_DEPRECATED[5][(V1 >> 16) & 0xFF] ^ CRCTablesSB8_DEPRECATED[4][ V1 >> 24 ] ^ CRCTablesSB8_DEPRECATED[3][ V2 & 0xFF] ^ CRCTablesSB8_DEPRECATED[2][(V2 >> 8) & 0xFF] ^ CRCTablesSB8_DEPRECATED[1][(V2 >> 16) & 0xFF] ^ CRCTablesSB8_DEPRECATED[0][ V2 >> 24 ]
628   Записывает в Data значение (const uint8*)Data4
630   Обновляет Length операцией %= с 8
633 Цикл — for (; Length; --Length)
635   Записывает в CRC значение (CRC >> 8) ^ CRCTablesSB8_DEPRECATED[0][(CRC & 0xFF) ^ *Data++]
638 Возвращает BYTESWAP_ORDER32(~CRC)
```

<a id="sym-1199302"></a>

## GetParentIniFromDDPI

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 28 · function

```
FString GetParentIniFromDDPI(const FString & DDPIPath)
```

AST · строки 28–40

```
30 Объявляет — FString IniParent;
31 Объявляет — FString IniContents;
32 Если (FFileHelper::LoadFileToString(IniContents, *DDPIPath))
34   Объявляет — FConfigFile IniFile;
35   Вызывает IniFile.ProcessInputFileContents(IniContents, DDPIPath)
37   Вызывает IniFile.GetString(TEXT("DataDrivenPlatformInfo"), TEXT("IniParent"), IniParent)
39 Возвращает IniParent
```

<a id="sym-1199303"></a>

## GetAllDataDrivenIniFilenames

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 42 · function

```
const TArray<FString> GetAllDataDrivenIniFilenames()
```

AST · строки 42–75

```
44 Объявляет — TArray<FString> DataDrivenIniFilenames;
47 Вызывает IFileManager::Get().FindFilesRecursive(DataDrivenIniFilenames, *FPaths::EngineConfigDir(), TEXT("DataDrivenPlatformInfo.ini"), true, false)
50 Объявляет — TArray<FString> PlatformDirs;
51 Вызывает IFileManager::Get().FindFiles(PlatformDirs, *FPaths::Combine(FPaths::EngineDir(), TEXT("Platforms"), TEXT("*")), false, true)
53 Перебор — for (const FString& PlatformDir : PlatformDirs)
55   Объявляет — FString IniPath = FPaths::Combine(FPaths::EnginePlatformExtensionDir(*PlatformDir), TEXT("Config/DataDrivenPlatformInfo.ini"));
56   Если (IFileManager::Get().FileExists(*IniPath))
58     Вызывает DataDrivenIniFilenames.Add(IniPath)
63 Объявляет — TArray<FString> ProjectPlatformDirs;
64 Вызывает IFileManager::Get().FindFiles(ProjectPlatformDirs, *FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("*")), false, true)
65 Перебор — for (const FString& PlatformDir : ProjectPlatformDirs)
67   Объявляет — FString IniPath = FPaths::Combine(FPaths::ProjectPlatformExtensionDir(*PlatformDir), TEXT("Config/DataDrivenPlatformInfo.ini"));
68   Если (IFileManager::Get().FileExists(*IniPath))
70     Вызывает DataDrivenIniFilenames.AddUnique(IniPath)
74 Возвращает DataDrivenIniFilenames
```

<a id="sym-1199304"></a>

## GetHostAndTargetDataDrivenIniFilenames

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 77 · function

```
const TArray<FString> GetHostAndTargetDataDrivenIniFilenames()
```

AST · строки 77–151

```
80 Объявляет — TArray<FString> DataDrivenIniFilenames = GetAllDataDrivenIniFilenames();
82 Объявляет — FString TargetPlatformCmdLine;
83 Если (FParse::Value(FCommandLine::Get(), TEXT("TargetPlatform="), TargetPlatformCmdLine) && TargetPlatformCmdLine != TEXT("All"))
85   Объявляет — TSet<FString> HostAndTargetPlatforms;
86   Вызывает HostAndTargetPlatforms.Add(FString::Printf(TEXT("/%s/"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName())))
88   Объявляет — TArray<FString> TargetPlatformNames;
89   Вызывает TargetPlatformCmdLine.ParseIntoArray(TargetPlatformNames, TEXT("+"), true)
91   Перебор — for (const FString& TargetPlatformName : TargetPlatformNames)
93     Объявляет — FString Stripped = TargetPlatformName;
94     Вызывает Stripped.RemoveFromEnd("Client")
95     Вызывает Stripped.RemoveFromEnd("Server")
96     Вызывает Stripped.RemoveFromEnd("Editor")
98     Объявляет — int32 UnderscoreIdx = INDEX_NONE;
99     Если (Stripped.FindChar(TEXT('_'), UnderscoreIdx))
101       Вызывает Stripped.LeftInline(UnderscoreIdx)
105     Вызывает HostAndTargetPlatforms.Add(FString::Printf(TEXT("/%s/"), *Stripped))
108   Объявляет — TSet<FString> AllPlatforms(HostAndTargetPlatforms);
109   Объявляет — TSet<FString> PlatformsToCheck = HostAndTargetPlatforms;
111   Цикл с условием — while (PlatformsToCheck.Num() > 0)
113     Объявляет — TSet<FString> NewParentPlatforms;
115     Перебор — for (const FString& DataDrivenIniFilename : DataDrivenIniFilenames)
117       Перебор — for (const FString& Platform : PlatformsToCheck)
119         Если (DataDrivenIniFilename.Contains(Platform))
121           Объявляет — FString ParentIniPlatform = GetParentIniFromDDPI(DataDrivenIniFilename);
122           Если (!ParentIniPlatform.IsEmpty() && !AllPlatforms.Contains(ParentIniPlatform))
124             Объявляет — FString ParentIniWithSlash = FString(TEXT("/") + ParentIniPlatform + TEXT("/"));
125             Вызывает AllPlatforms.Add(ParentIniWithSlash)
126             Вызывает NewParentPlatforms.Add(ParentIniWithSlash)
128           Выходит из ближайшего цикла или switch — break;
133     Записывает в PlatformsToCheck значение MoveTemp(NewParentPlatforms)
137   Вызывает DataDrivenIniFilenames.RemoveAll([&AllPlatforms](const FString& Filename) { for (const FString& Component : AllPlatforms) { if (Filename.Contains(Component)) { return false; } } return true; })
150 Возвращает DataDrivenIniFilenames
```

<a id="sym-1199305"></a>

## GetHostAndTargetDataDrivenIniFilenames::__anon8563c9320202

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 138 · function

```
GetHostAndTargetDataDrivenIniFilenames::__anon8563c9320202(const FString& Filename)
```

Лямбда AST · строки 138–147

```
137 Захват лямбды — [&AllPlatforms]
139 Перебор — for (const FString& Component : AllPlatforms)
141   Если (Filename.Contains(Component))
143     Возвращает false
146 Возвращает true
```

<a id="sym-1199306"></a>

## GetDataDrivenIniFilenames

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 153 · function

```
const TArray<FString> & GetDataDrivenIniFilenames()
```

Границы Ctags · строки 153–173

```
155 Объявляет — static bool bHasSearchedForFiles = false;
156 Объявляет — static TArray<FString> DataDrivenIniFilenames;
158 Если (bHasSearchedForFiles == false)
160   Записывает в bHasSearchedForFiles значение true
162   Если (FParse::Param(FCommandLine::Get(), TEXT("-LoadOnlyHostAndTargetPlatformModules")))
164     Записывает в DataDrivenIniFilenames значение GetHostAndTargetDataDrivenIniFilenames()
166   Иначе
168     Записывает в DataDrivenIniFilenames значение GetAllDataDrivenIniFilenames()
172 Возвращает DataDrivenIniFilenames
```

<a id="sym-1199307"></a>

## FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 175 · function

```
int32 FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles()
```

AST · строки 175–178

```
177 Возвращает GetDataDrivenIniFilenames().Num()
```

<a id="sym-1199308"></a>

## FDataDrivenPlatformInfoRegistry::LoadDataDrivenIniFile

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 180 · function

```
bool FDataDrivenPlatformInfoRegistry::LoadDataDrivenIniFile(int32 Index,FConfigFile & IniFile,FString & PlatformName)
```

AST · строки 180–217

```
182 Объявляет — const TArray<FString>& IniFilenames = GetDataDrivenIniFilenames();
183 Если (Index < 0 || Index >= IniFilenames.Num())
185   Возвращает false
190 Объявляет — FString IniContents;
191 Если (FFileHelper::LoadFileToString(IniContents, *IniFilenames[Index]))
193   Вызывает IniFile.ProcessInputFileContents(IniContents, IniFilenames[Index])
196   Если (IniFilenames[Index].StartsWith(FPaths::EnginePlatformExtensionDir(TEXT("")).TrimChar('/')))
198     Записывает в PlatformName значение FPaths::GetCleanFilename(FPaths::GetPath(FPaths::GetPath(IniFilenames[Index])))
200   Иначе
200     Если (IniFilenames[Index].StartsWith(FPaths::ProjectPlatformExtensionDir(TEXT("")).TrimChar('/')))
202       Записывает в PlatformName значение FPaths::GetCleanFilename(FPaths::GetPath(FPaths::GetPath(IniFilenames[Index])))
204     Иначе
207       Записывает в PlatformName значение FPaths::GetCleanFilename(FPaths::GetPath(IniFilenames[Index]))
210   Записывает в IniFile.PlatformName значение PlatformName
211   Записывает в IniFile.bHasPlatformName значение !PlatformName.IsEmpty()
213   Возвращает true
216 Возвращает false
```

<a id="sym-1199309"></a>

## DDPIIniRedirect

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 219 · function

```
void DDPIIniRedirect(FString & StringData)
```

AST · строки 219–237

```
221 Объявляет — TArray<FString> Tokens;
222 Вызывает StringData.ParseIntoArray(Tokens, TEXT(":"))
223 Если (Tokens.Num() != 5)
225   Записывает в StringData значение TEXT("")
226   Завершает вызов без значения
230 Объявляет — FConfigFile LocalIni;
231 Вызывает FConfigCacheIni::LoadLocalIniFile(LocalIni, *Tokens[1], true, *Tokens[2])
234 Объявляет — FString FoundValue;
235 Вызывает LocalIni.GetString(*Tokens[3], *Tokens[4], FoundValue)
236 Записывает в StringData значение FoundValue
```

<a id="sym-1199310"></a>

## DDPITryRedirect

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 241 · function

```
FString DDPITryRedirect(const FConfigFile & IniFile,const TCHAR * Key,bool * OutHadBang=nullptr)
```

AST · строки 241–275

```
244 Если (GCommandLinePrefix.Len() > 0)
246   Объявляет — FString CmdLineValue;
247   Если (FParse::Value(FCommandLine::Get(), *(GCommandLinePrefix + Key + TEXT("=")), CmdLineValue))
249     Вызывает UE_LOGF(LogTemp, Display, "--> Overriding DDPI setting %ls for to %ls (via prefix %ls)", Key, *CmdLineValue, *GCommandLinePrefix)
250     Возвращает CmdLineValue
254 Объявляет — FString StringData;
255 Объявляет — bool bWasFound = false;
256 Если ((bWasFound = IniFile.GetString(TEXT("DataDrivenPlatformInfo"), Key, StringData)) == false)
258   Записывает в bWasFound значение IniFile.GetString(TEXT("DataDrivenPlatformInfo"), *FString::Printf(TEXT("%s:%s"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()), Key), StringData)
260 Если (bWasFound)
262   Если (StringData.StartsWith(TEXT("ini:")) || StringData.StartsWith(TEXT("!ini:")))
265     Если (OutHadBang != nullptr)
267       Записывает в *OutHadBang значение StringData[0] == TEXT('!')
271     Вызывает DDPIIniRedirect(StringData)
274 Возвращает StringData
```

<a id="sym-1199311"></a>

## DDPIGetBool

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 277 · function

```
void DDPIGetBool(const FConfigFile & IniFile,const TCHAR * Key,bool & OutBool)
```

AST · строки 277–287

```
279 Объявляет — bool bHadNot = false;
280 Объявляет — FString StringData = DDPITryRedirect(IniFile, Key, &bHadNot);
283 Если (StringData.Len() > 0)
285   Записывает в OutBool значение bHadNot ? !StringData.ToBool() : StringData.ToBool()
```

<a id="sym-1199312"></a>

## DDPIGetInt

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 289 · function

```
void DDPIGetInt(const FConfigFile & IniFile,const TCHAR * Key,int32 & OutInt)
```

AST · строки 289–298

```
291 Объявляет — FString StringData = DDPITryRedirect(IniFile, Key);
294 Если (StringData.Len() > 0)
296   Записывает в OutInt значение FCString::Atoi(*StringData)
```

<a id="sym-1199313"></a>

## DDPIGetUInt

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 300 · function

```
void DDPIGetUInt(const FConfigFile & IniFile,const TCHAR * Key,uint32 & OutInt)
```

AST · строки 300–309

```
302 Объявляет — FString StringData = DDPITryRedirect(IniFile, Key);
305 Если (StringData.Len() > 0)
307   Записывает в OutInt значение (uint32)FCString::Strtoui64(*StringData, nullptr, 10)
```

<a id="sym-1199314"></a>

## DDPIGetName

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 311 · function

```
void DDPIGetName(const FConfigFile & IniFile,const TCHAR * Key,FName & OutName)
```

AST · строки 311–320

```
313 Объявляет — FString StringData = DDPITryRedirect(IniFile, Key);
316 Если (StringData.Len() > 0)
318   Записывает в OutName значение FName(*StringData)
```

<a id="sym-1199315"></a>

## DDPIGetString

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 322 · function

```
void DDPIGetString(const FConfigFile & IniFile,const TCHAR * Key,FString & OutString)
```

AST · строки 322–331

```
324 Объявляет — FString StringData = DDPITryRedirect(IniFile, Key);
327 Если (StringData.Len() > 0)
329   Записывает в OutString значение StringData
```

<a id="sym-1199316"></a>

## DDPIGetGuid

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 333 · function

```
void DDPIGetGuid(const FConfigFile & IniFile,const TCHAR * Key,FGuid & OutGuid)
```

AST · строки 333–342

```
335 Объявляет — FString StringData = DDPITryRedirect(IniFile, Key);
338 Если (StringData.Len() > 0)
340   Записывает в OutGuid значение FGuid(StringData)
```

<a id="sym-1199317"></a>

## DDPIGetStringArray

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 344 · function

```
void DDPIGetStringArray(const FConfigFile & IniFile,const TCHAR * Key,TArray<FString> & OutArray)
```

AST · строки 344–348

```
347 Вызывает IniFile.GetArray(TEXT("DataDrivenPlatformInfo"), Key, OutArray)
```

<a id="sym-1199318"></a>

## GetSectionString

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 351 · function

```
FString GetSectionString(const FConfigSection & Section,FName Key)
```

AST · строки 351–355

```
353 Объявляет — const FConfigValue* Value = Section.Find(Key);
354 Возвращает Value ? Value->GetValue() : FString()
```

<a id="sym-1199319"></a>

## GetSectionString

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 358 · function

```
FName GetSectionString(const FConfigSection & Section,FName Key,FName DefaultValue)
```

AST · строки 358–362

```
360 Объявляет — const FConfigValue* Value = Section.Find(Key);
361 Возвращает Value ? *Value->GetValue() : DefaultValue
```

<a id="sym-1199320"></a>

## ParsePreviewPlatforms

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 365 · function

```
void ParsePreviewPlatforms(const FConfigFile & IniFile)
```

AST · строки 365–459

```
367 Ветка препроцессора — #if UE_ENABLE_CONFIG_SYSTEM
368   Если (!FParse::Param(FCommandLine::Get(), TEXT("NoPreviewPlatforms")))
371     Перебор — for (const auto& Section : IniFile)
373       Если (Section.Key.StartsWith(TEXT("PreviewPlatform ")))
375         Объявляет — const FString& SectionName = Section.Key;
378         Объявляет — auto ShouldEarlyOut = [&](const FName& KeyName, bool bValueToEarlyOut) -> bool { TArray<FString> Tokens; GetSectionString(Section.Value, KeyName).ParseIntoArray(Tokens, TEXT(":")); if (Tokens.Num() == 5) { // now load a local version of the ini hierarchy FConfigFile LocalIni; FConfigCacheIni::LoadLocalIniFile(LocalIni, *Tokens[1], true, *Tokens[2]); // and get the enabled cvar's value bool bEnabled = false; LocalIni.GetBool(*Tokens[3], *Tokens[4], bEnabled); if (bEnabled == bValueToEarlyOut) { return true; } } return false; };
399         Если (ShouldEarlyOut(FName("EnabledCVar"), false) || ShouldEarlyOut(FName("DisabledCVar"), true))
401           Переходит к следующей итерации — continue;
404         Объявляет — FName PlatformName = *GetSectionString(Section.Value, FName("PlatformName"));
405         Вызывает checkf(PlatformName != NAME_None, TEXT("DataDrivenPlatformInfo section [%s] must specify a PlatformName"), *SectionName)
407         Объявляет — FPreviewPlatformMenuItem Item;
408         Записывает в Item.PlatformName значение PlatformName
409         Записывает в Item.ShaderPlatformToPreview значение *GetSectionString(Section.Value, FName("ShaderPlatform"))
410         Вызывает checkf(Item.ShaderPlatformToPreview != NAME_None, TEXT("DataDrivenPlatformInfo section [PreviewPlatform %s] must specify a ShaderPlatformToPreview"), *SectionName)
412         Объявляет — FName PreviewPlatformName = FName(Item.ShaderPlatformToPreview.ToString() + TEXT("_Preview"));
413         Записывает в Item.PreviewShaderPlatformName значение GetSectionString(Section.Value, FName("PreviewShaderPlatform"), PreviewPlatformName)
414         Записывает в Item.ShaderFormat значение *GetSectionString(Section.Value, FName("ShaderFormat"))
415         Вызывает checkf(Item.ShaderFormat != NAME_None, TEXT("DataDrivenPlatformInfo section [PreviewPlatform %s] must specify a ShaderFormat"), *SectionName)
416         Записывает в Item.ActiveIconPath значение GetSectionString(Section.Value, FName("ActiveIconPath"))
417         Записывает в Item.ActiveIconName значение *GetSectionString(Section.Value, FName("ActiveIconName"))
418         Записывает в Item.InactiveIconPath значение GetSectionString(Section.Value, FName("InactiveIconPath"))
419         Записывает в Item.InactiveIconName значение *GetSectionString(Section.Value, FName("InactiveIconName"))
421         Записывает в Item.PreviewFeatureLevelName значение *GetSectionString(Section.Value, FName("PreviewFeatureLevel"))
424         Вызывает FTextStringHelper::ReadFromBuffer(*GetSectionString(Section.Value, FName("MenuTooltip")), Item.MenuTooltip)
425         Вызывает FTextStringHelper::ReadFromBuffer(*GetSectionString(Section.Value, FName("IconText")), Item.IconText)
428         Объявляет — FString AllDeviceProfiles = GetSectionString(Section.Value, FName("DeviceProfileName"));
429         Объявляет — FString AllFriendlyName = GetSectionString(Section.Value, FName("FriendlyName"));
430         Объявляет — TArray<FString> DeviceProfileNames, FriendlyNames;
431         Вызывает AllDeviceProfiles.ParseIntoArray(DeviceProfileNames, TEXT(":"))
432         Вызывает AllFriendlyName.ParseIntoArray(FriendlyNames, TEXT(":"))
434         Если (DeviceProfileNames.Num() == 0)
436           Вызывает DeviceProfileNames.Add(TEXT(""))
437           Вызывает FriendlyNames.Add(TEXT(""))
440         Цикл — for (int DPIndex = 0; DPIndex < DeviceProfileNames.Num(); DPIndex++)
442           Записывает в Item.DeviceProfileName значение *DeviceProfileNames[DPIndex].TrimStartAndEnd()
443           Если (DPIndex < FriendlyNames.Num())
445             Вызывает FTextStringHelper::ReadFromBuffer(*FriendlyNames[DPIndex].TrimStartAndEnd(), Item.OptionalFriendlyNameOverride)
447           Иначе
447             Если (DeviceProfileNames.Num() > 1)
449               Записывает в Item.OptionalFriendlyNameOverride значение FText::FromString(Item.DeviceProfileName.ToString())
452           Вызывает ShaderPlatformNameToMenuItem.FindOrAdd(Item.ShaderPlatformToPreview).Add(Item)
453           Вызывает PreviewPlatformMenuItems.Add(Item)
```

<a id="sym-1199321"></a>

## ParsePreviewPlatforms::__anon8563c9320302

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 379 · function

```
bool ParsePreviewPlatforms::__anon8563c9320302(const FName& KeyName, bool bValueToEarlyOut)
```

Лямбда AST · строки 379–397

```
378 Захват лямбды — [&]
380 Объявляет — TArray<FString> Tokens;
381 Вызывает GetSectionString(Section.Value, KeyName).ParseIntoArray(Tokens, TEXT(":"))
382 Если (Tokens.Num() == 5)
385   Объявляет — FConfigFile LocalIni;
386   Вызывает FConfigCacheIni::LoadLocalIniFile(LocalIni, *Tokens[1], true, *Tokens[2])
389   Объявляет — bool bEnabled = false;
390   Вызывает LocalIni.GetBool(*Tokens[3], *Tokens[4], bEnabled)
391   Если (bEnabled == bValueToEarlyOut)
393     Возвращает true
396 Возвращает false
```

<a id="sym-1199322"></a>

## LoadDDPIIniSettings

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 462 · function

```
void LoadDDPIIniSettings(const FConfigFile & IniFile,FDataDrivenPlatformInfo & Info,FName PlatformName)
```

AST · строки 462–559

```
465 Объявляет — FString CmdLinePrefix = FString::Printf(TEXT("ddpi:%s:"), *PlatformName.ToString());
466 Если (FCString::Strifind(FCommandLine::Get(), *CmdLinePrefix) != nullptr)
468   Записывает в GCommandLinePrefix значение CmdLinePrefix
471 Вызывает DDPIGetBool(IniFile, TEXT("bIsConfidential"), Info.bIsConfidential)
472 Вызывает DDPIGetBool(IniFile, TEXT("bIsFakePlatform"), Info.bIsFakePlatform)
473 Вызывает DDPIGetString(IniFile, TEXT("TargetSettingsIniSectionName"), Info.TargetSettingsIniSectionName)
474 Вызывает DDPIGetString(IniFile, TEXT("HardwareCompressionFormat"), Info.HardwareCompressionFormat)
475 Вызывает DDPIGetString(IniFile, TEXT("ICUDataVersion"), Info.ICUDataVersion)
476 Вызывает DDPIGetStringArray(IniFile, TEXT("AdditionalRestrictedFolders"), Info.AdditionalRestrictedFolders)
478 Вызывает DDPIGetBool(IniFile, TEXT("Freezing_b32Bit"), Info.Freezing_b32Bit)
479 Вызывает DDPIGetUInt(IniFile, Info.Freezing_b32Bit ? TEXT("Freezing_MaxFieldAlignment32") : TEXT("Freezing_MaxFieldAlignment64"), Info.Freezing_MaxFieldAlignment)
480 Вызывает DDPIGetBool(IniFile, TEXT("Freezing_bForce64BitMemoryImagePointers"), Info.Freezing_bForce64BitMemoryImagePointers)
481 Вызывает DDPIGetBool(IniFile, TEXT("Freezing_bAlignBases"), Info.Freezing_bAlignBases)
483 Вызывает DDPIGetGuid(IniFile, TEXT("GlobalIdentifier"), Info.GlobalIdentifier)
484 Вызывает checkf(Info.GlobalIdentifier != FGuid(), TEXT("Platform %s didn't have a valid GlobalIdentifier set in DataDrivenPlatformInfo.ini"), *PlatformName.ToString())
487 Вызывает DDPIGetBool(IniFile, TEXT("bHasDedicatedGamepad"), Info.bHasDedicatedGamepad)
488 Вызывает DDPIGetBool(IniFile, TEXT("bDefaultInputStandardKeyboard"), Info.bDefaultInputStandardKeyboard)
490 Вызывает DDPIGetBool(IniFile, TEXT("bInputSupportConfigurable"), Info.bInputSupportConfigurable)
491 Вызывает DDPIGetString(IniFile, TEXT("DefaultInputType"), Info.DefaultInputType)
492 Вызывает DDPIGetBool(IniFile, TEXT("bSupportsMouseAndKeyboard"), Info.bSupportsMouseAndKeyboard)
493 Вызывает DDPIGetBool(IniFile, TEXT("bSupportsGamepad"), Info.bSupportsGamepad)
494 Вызывает DDPIGetBool(IniFile, TEXT("bCanChangeGamepadType"), Info.bCanChangeGamepadType)
495 Вызывает DDPIGetBool(IniFile, TEXT("bSupportsTouch"), Info.bSupportsTouch)
497 Вызывает DDPIGetName(IniFile, TEXT("OverrideCookPlatformName"), Info.OverrideCookPlatformName)
499 Ветка препроцессора — #if DDPI_HAS_EXTENDED_PLATFORMINFO_DATA
501   Вызывает DDPIGetString(IniFile, TEXT("AutoSDKPath"), Info.AutoSDKPath)
502   Вызывает DDPIGetString(IniFile, TEXT("TutorialPath"), Info.SDKTutorial)
503   Вызывает DDPIGetName(IniFile, TEXT("PlatformGroupName"), Info.PlatformGroupName)
504   Вызывает DDPIGetName(IniFile, TEXT("PlatformSubMenu"), Info.PlatformSubMenu)
507   Вызывает DDPIGetString(IniFile, TEXT("NormalIconPath"), Info.IconPaths.NormalPath)
508   Вызывает DDPIGetString(IniFile, TEXT("LargeIconPath"), Info.IconPaths.LargePath)
509   Вызывает DDPIGetString(IniFile, TEXT("XLargeIconPath"), Info.IconPaths.XLargePath)
510   Если (Info.IconPaths.XLargePath == TEXT(""))
512     Записывает в Info.IconPaths.XLargePath значение Info.IconPaths.LargePath
515   Объявляет — FString PlatformString = PlatformName.ToString();
516   Записывает в Info.IconPaths.NormalStyleName значение *FString::Printf(TEXT("Launcher.Platform_%s"), *PlatformString)
517   Записывает в Info.IconPaths.LargeStyleName значение *FString::Printf(TEXT("Launcher.Platform_%s.Large"), *PlatformString)
518   Записывает в Info.IconPaths.XLargeStyleName значение *FString::Printf(TEXT("Launcher.Platform_%s.XLarge"), *PlatformString)
520   Записывает в Info.bCanUseCrashReporter значение true
521   Вызывает DDPIGetBool(IniFile, TEXT("bCanUseCrashReporter"), Info.bCanUseCrashReporter)
522   Вызывает DDPIGetBool(IniFile, TEXT("bUsesHostCompiler"), Info.bUsesHostCompiler)
523   Вызывает DDPIGetBool(IniFile, TEXT("bUATClosesAfterLaunch"), Info.bUATClosesAfterLaunch)
524   Вызывает DDPIGetBool(IniFile, TEXT("bIsEnabled"), Info.bEnabledForUse)
526   Вызывает DDPIGetName(IniFile, TEXT("UBTPlatformName"), Info.UBTPlatformName)
528   Если (Info.UBTPlatformName == NAME_None)
530     Записывает в Info.UBTPlatformName значение PlatformName
532   Записывает в Info.UBTPlatformString значение Info.UBTPlatformName.ToString()
534   Записывает в GCommandLinePrefix значение TEXT("")
538   Записывает в Info.bHasCompiledTargetSupport значение FDataDrivenPlatformInfoRegistry::HasCompiledSupportForPlatform(PlatformName, FDataDrivenPlatformInfoRegistry::EPlatformNameType::TargetPlatform)
542   Объявляет — auto IniHasRealShaderPlatforms = [&IniFile]() { for (const auto& Section : IniFile) { if (Section.Key.StartsWith(TEXT("ShaderPlatform "))) { return true; } } return false; };
554   Если (Info.bEnabledForUse || Info.bIsFakePlatform || !IniHasRealShaderPlatforms())
556     Вызывает ParsePreviewPlatforms(IniFile)
```

<a id="sym-1199323"></a>

## LoadDDPIIniSettings::__anon8563c9320402

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 543 · function

```
LoadDDPIIniSettings::__anon8563c9320402()
```

Лямбда AST · строки 543–552

```
542 Захват лямбды — [&IniFile]
544 Перебор — for (const auto& Section : IniFile)
546   Если (Section.Key.StartsWith(TEXT("ShaderPlatform ")))
548     Возвращает true
551 Возвращает false
```

<a id="sym-1199324"></a>

## FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 564 · function

```
const TMap<FName,FDataDrivenPlatformInfo> & FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos()
```

Границы Ctags · строки 564–659

```
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos)
568 Объявляет — static bool bHasSearchedForPlatforms = false;
571 Если (bHasSearchedForPlatforms == false)
573   Записывает в bHasSearchedForPlatforms значение true
575   Объявляет — int32 NumFiles = FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles();
577   Объявляет — TMap<FString, FString> IniParents;
578   Цикл — for (int32 Index = 0; Index < NumFiles; Index++)
581     Объявляет — FConfigFile IniFile;
582     Объявляет — FString PlatformString;
583     Вызывает FDataDrivenPlatformInfoRegistry::LoadDataDrivenIniFile(Index, IniFile, PlatformString)
585     Объявляет — FName PlatformName(*PlatformString);
587     Если (IniFile.Contains(TEXT("DataDrivenPlatformInfo")))
590       Объявляет — FDataDrivenPlatformInfo& Info = DataDrivenPlatforms.FindOrAdd(PlatformName, FDataDrivenPlatformInfo());
591       Вызывает LoadDDPIIniSettings(IniFile, Info, PlatformName)
592       Записывает в Info.IniPlatformName значение PlatformName
595       Объявляет — FString IniParent;
596       Объявляет — bool bSettingPresent = IniFile.GetString(TEXT("DataDrivenPlatformInfo"), TEXT("IniParent"), IniParent);
601       Если (!IniParents.Contains(PlatformString) || bSettingPresent)
603         Вызывает IniParents.Add(PlatformString, IniParent)
607       Объявляет — FString PlatformNameAliasesStr;
608       Вызывает IniFile.GetString(TEXT("DataDrivenPlatformInfo"), TEXT("PlatformNameAliases"), PlatformNameAliasesStr)
609       Объявляет — TArray<FString> PlatformNameAliases;
610       Вызывает PlatformNameAliasesStr.ParseIntoArrayWS(PlatformNameAliases, TEXT(","))
611       Перебор — for (const FString& PlatformNameAlias : PlatformNameAliases)
613         Вызывает GlobalPlatformNameAliases.Add(*PlatformNameAlias, PlatformName)
619   Перебор — for (auto& It : DataDrivenPlatforms)
622     Цикл — for (FString CurrentPlatform = IniParents.FindRef(It.Key.ToString()); CurrentPlatform != TEXT(""); CurrentPlatform = IniParents.FindRef(CurrentPlatform))
625       Вызывает It.Value.IniParentChain.Insert(CurrentPlatform, 0)
629   Вызывает DataDrivenPlatforms.GetKeys(AllSortedPlatformNames)
631   Вызывает Algo::Sort(AllSortedPlatformNames, [](FName One, FName Two) -> bool { return One.Compare(Two) < 0; })
637   Записывает в SortedPlatformNames значение AllSortedPlatformNames
638   Вызывает SortedPlatformNames.RemoveAll([](FName Platform) { return DataDrivenPlatforms[Platform].bIsFakePlatform; })
645   Вызывает AllSortedPlatformInfos.AddZeroed(AllSortedPlatformNames.Num())
646   Цикл — for (int Index = 0; Index < AllSortedPlatformInfos.Num(); Index++)
648     Записывает в AllSortedPlatformInfos[Index] значение &DataDrivenPlatforms[AllSortedPlatformNames[Index]]
651   Вызывает SortedPlatformInfos.AddZeroed(SortedPlatformNames.Num())
652   Цикл — for (int Index = 0; Index < SortedPlatformInfos.Num(); Index++)
654     Записывает в SortedPlatformInfos[Index] значение &DataDrivenPlatforms[SortedPlatformNames[Index]]
658 Возвращает DataDrivenPlatforms
```

<a id="sym-1199325"></a>

## FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos::__anon8563c9320502

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 632 · function

```
bool FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos::__anon8563c9320502(FName One, FName Two)
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — []
633 Возвращает One.Compare(Two) < 0
```

<a id="sym-1199326"></a>

## FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos::__anon8563c9320602

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 639 · function

```
FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos::__anon8563c9320602(FName Platform)
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — []
640 Возвращает DataDrivenPlatforms[Platform].bIsFakePlatform
```

<a id="sym-1199327"></a>

## FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 661 · function

```
const TArray<FName> FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType PlatformType)
```

AST · строки 661–667

```
664 Вызывает GetAllPlatformInfos()
666 Возвращает PlatformType == EPlatformInfoType::AllPlatformInfos ? AllSortedPlatformNames : SortedPlatformNames
```

<a id="sym-1199328"></a>

## FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 669 · function

```
const TArray<const FDataDrivenPlatformInfo * > & FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType PlatformType)
```

Границы Ctags · строки 669–675

```
672 Вызывает GetAllPlatformInfos()
674 Возвращает PlatformType == EPlatformInfoType::AllPlatformInfos ? AllSortedPlatformInfos : SortedPlatformInfos
```

<a id="sym-1199329"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformDirectoryNames

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 677 · function

```
const TArray<FString> & FDataDrivenPlatformInfoRegistry::GetPlatformDirectoryNames(bool bCheckValid)
```

Границы Ctags · строки 677–713

```
679 Объявляет — static bool bHasSearchedForPlatforms[2] = { false, false };
680 Объявляет — static TArray<FString> PlatformDirectories[2];
683 Объявляет — int32 CacheIndex = bCheckValid ? 1 : 0;
685 Если (bHasSearchedForPlatforms[CacheIndex] == false)
687   Записывает в bHasSearchedForPlatforms[CacheIndex] значение true
690   Объявляет — const TMap<FName, FDataDrivenPlatformInfo>& Infos = GetAllPlatformInfos();
691   Перебор — for (auto Pair : Infos)
693     Ветка препроцессора — #if DDPI_HAS_EXTENDED_PLATFORMINFO_DATA
695       Если (bCheckValid && !HasCompiledSupportForPlatform(Pair.Key, EPlatformNameType::Ini))
697         Переходит к следующей итерации — continue;
702     Вызывает PlatformDirectories[CacheIndex].AddUnique(Pair.Key.ToString())
705     Перебор — for (FString& AdditionalDir : Pair.Value.AdditionalRestrictedFolders)
707       Вызывает PlatformDirectories[CacheIndex].AddUnique(AdditionalDir)
712 Возвращает PlatformDirectories[CacheIndex]
```

<a id="sym-1199330"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformInfo

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 715 · function

```
const FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetPlatformInfo(FName PlatformName)
```

Границы Ctags · строки 715–724

```
717 Объявляет — const FDataDrivenPlatformInfo* Info = GetAllPlatformInfos().Find(PlatformName);
718 Объявляет — static FDataDrivenPlatformInfo Empty;
719 Если (Info == nullptr && GlobalPlatformNameAliases.Contains(PlatformName))
721   Записывает в Info значение GetAllPlatformInfos().Find(GlobalPlatformNameAliases.FindChecked(PlatformName))
723 Возвращает Info ? *Info : Empty
```

<a id="sym-1199331"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformInfo

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 726 · function

```
const FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetPlatformInfo(const FString & PlatformName)
```

Границы Ctags · строки 726–729

```
728 Возвращает GetPlatformInfo(FName(*PlatformName))
```

<a id="sym-1199332"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformInfo

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 731 · function

```
const FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetPlatformInfo(const char * PlatformName)
```

Границы Ctags · строки 731–734

```
733 Возвращает GetPlatformInfo(FName(PlatformName))
```

<a id="sym-1199333"></a>

## FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 737 · function

```
const TArray<FName> & FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms()
```

Границы Ctags · строки 737–758

```
739 Объявляет — static bool bHasSearchedForPlatforms = false;
740 Объявляет — static TArray<FName> FoundPlatforms;
743 Если (bHasSearchedForPlatforms == false)
745   Перебор — for (auto It : GetAllPlatformInfos())
747     Если (It.Value.bIsConfidential)
749       Вызывает FoundPlatforms.Add(It.Key)
753   Записывает в bHasSearchedForPlatforms значение true
757 Возвращает FoundPlatforms
```

<a id="sym-1199334"></a>

## FDataDrivenPlatformInfoRegistry::HasCompiledSupportForPlatform

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 762 · function

```
bool FDataDrivenPlatformInfoRegistry::HasCompiledSupportForPlatform(FName PlatformName,EPlatformNameType PlatformNameType)
```

AST · строки 762–796

```
764 Если (PlatformNameType == EPlatformNameType::Ini)
767   Объявляет — const FDataDrivenPlatformInfo& Info = GetPlatformInfo(PlatformName);
768   Возвращает Info.bHasCompiledTargetSupport
770 Иначе
770   Если (PlatformNameType == EPlatformNameType::UBT)
773     Перебор — for (auto& Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
776       Если (Pair.Value.UBTPlatformName == PlatformName)
778         Возвращает HasCompiledSupportForPlatform(Pair.Key, EPlatformNameType::Ini)
782     Возвращает false
784   Иначе
784     Если (PlatformNameType == EPlatformNameType::TargetPlatform)
789       Возвращает !FModuleManager::Get().ModuleExists(TEXT("TargetPlatform")) || FModuleManager::Get().ModuleExists(*FString::Printf(TEXT("%sTargetPlatform"), *PlatformName.ToString())) || FModuleManager::Get().ModuleExists(*FString::Printf(TEXT("%sShaderFormat"), *PlatformName.ToString()))
795 Возвращает false
```

<a id="sym-1199335"></a>

## FDataDrivenPlatformInfoRegistry::GetAllPreviewPlatformMenuItems

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 798 · function

```
const TArray<struct FPreviewPlatformMenuItem> & FDataDrivenPlatformInfoRegistry::GetAllPreviewPlatformMenuItems()
```

Границы Ctags · строки 798–801

```
800 Возвращает PreviewPlatformMenuItems
```

<a id="sym-1199336"></a>

## FDataDrivenPlatformInfoRegistry::GetMenuItemForShaderPlatformName

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 803 · function

```
const TArray<struct FPreviewPlatformMenuItem> * FDataDrivenPlatformInfoRegistry::GetMenuItemForShaderPlatformName(FName ShaderPlatformName)
```

Возвращает результат ShaderPlatformNameToMenuItem.Find с аргументами ShaderPlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает ShaderPlatformNameToMenuItem.Find(ShaderPlatformName)
```

<a id="sym-1199337"></a>

## FDataDrivenPlatformInfoRegistry::IsPlatformHiddenFromUI

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 808 · function

```
bool FDataDrivenPlatformInfoRegistry::IsPlatformHiddenFromUI(FName PlatformName)
```

Возвращает результат PlatformsHiddenFromUI.Contains с аргументами PlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает PlatformsHiddenFromUI.Contains(PlatformName)
```

<a id="sym-1199338"></a>

## FDataDrivenPlatformInfoRegistry::SetPlatformHiddenFromUI

Source/Runtime/Core/Private/Misc/DataDrivenPlatformInfoRegistry.cpp, строка 813 · function

```
void FDataDrivenPlatformInfoRegistry::SetPlatformHiddenFromUI(FName PlatformName)
```

Передаёт управление PlatformsHiddenFromUI.Add с аргументами PlatformName. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает PlatformsHiddenFromUI.Add(PlatformName)
```

<a id="sym-1199339"></a>

## FDateTime::FDateTime

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 38 · function

```
FDateTime::FDateTime(int32 Year,int32 Month,int32 Day,int32 Hour,int32 Minute,int32 Second,int32 Millisecond)
```

AST · строки 38–68

```
40 Если (!Validate(Year, Month, Day, Hour, Minute, Second, Millisecond))
42   Вызывает UE_LOGF(LogCore, Fatal, "Invalid Date values. Y:%d, M:%d, D:%d, H:%d, M:%d, S:%d, Ms:%d", Year, Month, Day, Hour, Minute, Second, Millisecond)
46 Объявляет — int32 TotalDays = 0;
48 Если ((Month > 2) && IsLeapYear(Year))
50   Операция — ++TotalDays
53 Операция — --Year
54 Операция — --Month
56 Обновляет TotalDays операцией += с Year * 365
57 Обновляет TotalDays операцией += с Year / 4
58 Обновляет TotalDays операцией -= с Year / 100
59 Обновляет TotalDays операцией += с Year / 400
60 Обновляет TotalDays операцией += с DaysToMonth[Month]
61 Обновляет TotalDays операцией += с Day - 1
63 Записывает в Ticks значение TotalDays * ETimespan::TicksPerDay + Hour * ETimespan::TicksPerHour + Minute * ETimespan::TicksPerMinute + Second * ETimespan::TicksPerSecond + Millisecond * ETimespan::TicksPerMillisecond
```

<a id="sym-1199340"></a>

## FDateTime::ExportTextItem

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 74 · function

```
bool FDateTime::ExportTextItem(FString & ValueStr,FDateTime const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 74–79

```
76 Обновляет ValueStr операцией += с ToString()
78 Возвращает true
```

<a id="sym-1199341"></a>

## FDateTime::GetDate

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 82 · function

```
void FDateTime::GetDate(int32 & OutYear,int32 & OutMonth,int32 & OutDay) const
```

AST · строки 82–104

```
88 Объявляет — int32 i, j, k, l, n;
90 Записывает в l значение FMath::FloorToInt32(GetDate().GetJulianDay() + 0.5) + 68569
91 Записывает в n значение 4 * l / 146097
92 Записывает в l значение l - (146097 * n + 3) / 4
93 Записывает в i значение 4000 * (l + 1) / 1461001
94 Записывает в l значение l - 1461 * i / 4 + 31
95 Записывает в j значение 80 * l / 2447
96 Записывает в k значение l - 2447 * j / 80
97 Записывает в l значение j / 11
98 Записывает в j значение j + 2 - 12 * l
99 Записывает в i значение 100 * (n - 49) + i + l
101 Записывает в OutYear значение i
102 Записывает в OutMonth значение j
103 Записывает в OutDay значение k
```

<a id="sym-1199342"></a>

## FDateTime::GetDay

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 107 · function

```
int32 FDateTime::GetDay() const
```

AST · строки 107–113

```
109 Объявляет — int32 Year, Month, Day;
110 Вызывает GetDate(Year, Month, Day)
112 Возвращает Day
```

<a id="sym-1199343"></a>

## FDateTime::GetDayOfWeek

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 116 · function

```
EDayOfWeek FDateTime::GetDayOfWeek() const
```

AST · строки 116–120

```
119 Возвращает static_cast<EDayOfWeek>((Ticks / ETimespan::TicksPerDay) % 7)
```

<a id="sym-1199344"></a>

## FDateTime::GetDayOfYear

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 123 · function

```
int32 FDateTime::GetDayOfYear() const
```

AST · строки 123–134

```
125 Объявляет — int32 Year, Month, Day;
126 Вызывает GetDate(Year, Month, Day)
128 Цикл — for (int32 CurrentMonth = 1; CurrentMonth < Month; ++CurrentMonth)
130   Обновляет Day операцией += с DaysInMonth(Year, CurrentMonth)
133 Возвращает Day
```

<a id="sym-1199345"></a>

## FDateTime::GetHour12

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 137 · function

```
int32 FDateTime::GetHour12() const
```

AST · строки 137–152

```
139 Объявляет — int32 Hour = GetHour();
141 Если (Hour < 1)
143   Возвращает 12
146 Если (Hour > 12)
148   Возвращает (Hour - 12)
151 Возвращает Hour
```

<a id="sym-1199346"></a>

## FDateTime::GetMonth

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 155 · function

```
int32 FDateTime::GetMonth() const
```

AST · строки 155–161

```
157 Объявляет — int32 Year, Month, Day;
158 Вызывает GetDate(Year, Month, Day)
160 Возвращает Month
```

<a id="sym-1199347"></a>

## FDateTime::GetYear

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 164 · function

```
int32 FDateTime::GetYear() const
```

AST · строки 164–170

```
166 Объявляет — int32 Year, Month, Day;
167 Вызывает GetDate(Year, Month, Day)
169 Возвращает Year
```

<a id="sym-1199348"></a>

## FDateTime::ImportTextItem

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 173 · function

```
bool FDateTime::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 173–190

```
175 Объявляет — const int32 ExportDateTimeLen = 19;
177 Если (FPlatformString::Strlen(Buffer) < ExportDateTimeLen)
179   Возвращает false
182 Если (!Parse(FString(Buffer).Left(ExportDateTimeLen), *this))
184   Возвращает false
187 Обновляет Buffer операцией += с ExportDateTimeLen
189 Возвращает true
```

<a id="sym-1199349"></a>

## FDateTime::Serialize

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 193 · function

```
bool FDateTime::Serialize(FArchive & Ar)
```

AST · строки 193–198

```
195 Операция — Ar << *this
197 Возвращает true
```

<a id="sym-1199350"></a>

## FDateTime::NetSerialize

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 201 · function

```
bool FDateTime::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 201–206

```
203 Операция — Ar << *this
204 Записывает в bOutSuccess значение true
205 Возвращает true
```

<a id="sym-1199351"></a>

## FDateTime::ToHttpDate

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 208 · function

```
FString FDateTime::ToHttpDate() const
```

AST · строки 208–213

```
210 Объявляет — FString Time = FString::Printf(TEXT("%02i:%02i:%02i"), GetHour(), GetMinute(), GetSecond());
212 Возвращает FString::Printf(TEXT("%s, %02d %s %d %s GMT"), ShortDayNames[(int32)GetDayOfWeek()], GetDay(), ShortMonthNames[(int32)GetMonthOfYear() - 1], GetYear(), *Time)
```

<a id="sym-1199352"></a>

## FDateTime::ToIso8601

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 216 · function

```
FString FDateTime::ToIso8601() const
```

AST · строки 216–219

```
218 Возвращает ToString(TEXT("%Y-%m-%dT%H:%M:%S.%sZ"))
```

<a id="sym-1199353"></a>

## FDateTime::ToString

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 222 · function

```
FString FDateTime::ToString() const
```

AST · строки 222–225

```
224 Возвращает ToString(TEXT("%Y.%m.%d-%H.%M.%S"))
```

<a id="sym-1199354"></a>

## FDateTime::ToString

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 228 · function

```
FString FDateTime::ToString(const TCHAR * Format) const
```

AST · строки 228–233

```
230 Объявляет — TStringBuilder<48> Result;
231 Вызывает ToString(Format, Result)
232 Возвращает FString(Result)
```

<a id="sym-1199355"></a>

## FDateTime::ToString

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 235 · function

```
void FDateTime::ToString(const TCHAR * Format,FStringBuilderBase & Result) const
```

AST · строки 235–290

```
237 Если (UNLIKELY(!Format))
239   Завершает вызов без значения
242 Объявляет — const auto AppendZeroPaddedInteger = [](FStringBuilderBase& Output, int32 Value, int32 DigitCount) { const int32 OutputIndex = Output.AddUninitialized(DigitCount); TCHAR* const OutputData = Output.GetData(); for (; DigitCount--; Value /= 10) { OutputData[OutputIndex + DigitCount] = TEXT('0') + (Value % 10); } };
252 Объявляет — int32 Year = 0, Month = 0, Day = 0;
253 Объявляет — const auto GetLocalDateIfZero = [this, &Year, &Month, &Day](int32 Arg) { if (Arg == 0) { GetDate(Year, Month, Day); } };
260 Объявляет — const auto GetLocalYear = [this, &Year, &GetLocalDateIfZero] { GetLocalDateIfZero(Year); return Year; };
261 Объявляет — const auto GetLocalMonth = [this, &Month, &GetLocalDateIfZero] { GetLocalDateIfZero(Month); return Month; };
262 Объявляет — const auto GetLocalDay = [this, &Day, &GetLocalDateIfZero] { GetLocalDateIfZero(Day); return Day; };
264 Цикл — for (; *Format; ++Format)
266   Если (*Format == TCHAR('%') && *++Format)
268     Выбор ветви — switch (*Format)
270       Ветка TCHAR('a')
270         Вызывает Result.Append(IsMorning() ? TEXT("am") : TEXT("pm"))
270         Выходит из ближайшего цикла или switch — break;
271       Ветка TCHAR('A')
271         Вызывает Result.Append(IsMorning() ? TEXT("AM") : TEXT("PM"))
271         Выходит из ближайшего цикла или switch — break;
272       Ветка TCHAR('D')
272         Вызывает AppendZeroPaddedInteger(Result, GetDayOfYear(), 3)
272         Выходит из ближайшего цикла или switch — break;
273       Ветка TCHAR('d')
273         Вызывает AppendZeroPaddedInteger(Result, GetLocalDay(), 2)
273         Выходит из ближайшего цикла или switch — break;
274       Ветка TCHAR('m')
274         Вызывает AppendZeroPaddedInteger(Result, GetLocalMonth(), 2)
274         Выходит из ближайшего цикла или switch — break;
275       Ветка TCHAR('y')
275         Вызывает AppendZeroPaddedInteger(Result, GetLocalYear() % 100, 2)
275         Выходит из ближайшего цикла или switch — break;
276       Ветка TCHAR('Y')
276         Вызывает AppendZeroPaddedInteger(Result, GetLocalYear(), 4)
276         Выходит из ближайшего цикла или switch — break;
277       Ветка TCHAR('h')
277         Вызывает AppendZeroPaddedInteger(Result, GetHour12(), 2)
277         Выходит из ближайшего цикла или switch — break;
278       Ветка TCHAR('H')
278         Вызывает AppendZeroPaddedInteger(Result, GetHour(), 2)
278         Выходит из ближайшего цикла или switch — break;
279       Ветка TCHAR('M')
279         Вызывает AppendZeroPaddedInteger(Result, GetMinute(), 2)
279         Выходит из ближайшего цикла или switch — break;
280       Ветка TCHAR('S')
280         Вызывает AppendZeroPaddedInteger(Result, GetSecond(), 2)
280         Выходит из ближайшего цикла или switch — break;
281       Ветка TCHAR('s')
281         Вызывает AppendZeroPaddedInteger(Result, GetMillisecond(), 3)
281         Выходит из ближайшего цикла или switch — break;
282       Ветка default
282         Вызывает Result.AppendChar(*Format)
285   Иначе
287     Вызывает Result.AppendChar(*Format)
```

<a id="sym-1199356"></a>

## FDateTime::ToString::__anonadf270130102

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 243 · function

```
FDateTime::ToString::__anonadf270130102(FStringBuilderBase& Output, int32 Value, int32 DigitCount)
```

Лямбда AST · строки 243–250

```
242 Захват лямбды — []
244 Объявляет — const int32 OutputIndex = Output.AddUninitialized(DigitCount);
245 Объявляет — TCHAR* const OutputData = Output.GetData();
246 Цикл — for (; DigitCount--; Value /= 10)
248   Записывает в OutputData[OutputIndex + DigitCount] значение TEXT('0') + (Value % 10)
```

<a id="sym-1199357"></a>

## FDateTime::ToString::__anonadf270130202

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 254 · function

```
FDateTime::ToString::__anonadf270130202(int32 Arg)
```

Лямбда AST · строки 254–259

```
253 Захват лямбды — [this, &Year, &Month, &Day]
255 Если (Arg == 0)
257   Вызывает GetDate(Year, Month, Day)
```

<a id="sym-1199358"></a>

## FDateTime::ToString::__anonadf270130302

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 260 · function

```
FDateTime::ToString::__anonadf270130302
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this, &Year, &GetLocalDateIfZero]
260 Вызывает GetLocalDateIfZero(Year)
260 Возвращает Year
```

<a id="sym-1199359"></a>

## FDateTime::ToString::__anonadf270130402

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 261 · function

```
FDateTime::ToString::__anonadf270130402
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this, &Month, &GetLocalDateIfZero]
261 Вызывает GetLocalDateIfZero(Month)
261 Возвращает Month
```

<a id="sym-1199360"></a>

## FDateTime::ToString::__anonadf270130502

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 262 · function

```
FDateTime::ToString::__anonadf270130502
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this, &Day, &GetLocalDateIfZero]
262 Вызывает GetLocalDateIfZero(Day)
262 Возвращает Day
```

<a id="sym-1199361"></a>

## FDateTime::ToFormattedString

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 292 · function

```
FString FDateTime::ToFormattedString(const TCHAR * Format) const
```

AST · строки 292–336

```
294 Объявляет — TStringBuilder<32> Result;
296 Если (Format != nullptr)
298   Цикл с условием — while (*Format != TCHAR('\0'))
300     Если ((*Format == TCHAR('%')) && (*(++Format) != TCHAR('\0')))
302       Выбор ветви — switch (*Format)
304         Ветка TCHAR('a')
304           Вызывает Result.Append(ShortDayNames[(int32)GetDayOfWeek()])
304           Выходит из ближайшего цикла или switch — break;
305         Ветка TCHAR('A')
305           Вызывает Result.Append(LongDayNames[(int32)GetDayOfWeek()])
305           Выходит из ближайшего цикла или switch — break;
306         Ветка TCHAR('w')
306           Вызывает Result.Appendf(TEXT("%i"), ((int32)GetDayOfWeek() + 1) % 7)
306           Выходит из ближайшего цикла или switch — break;
307         Ветка TCHAR('y')
307           Вызывает Result.Appendf(TEXT("%02i"), GetYear() % 100)
307           Выходит из ближайшего цикла или switch — break;
308         Ветка TCHAR('Y')
308           Вызывает Result.Appendf(TEXT("%04i"), GetYear())
308           Выходит из ближайшего цикла или switch — break;
309         Ветка TCHAR('b')
309           Вызывает Result.Append(ShortMonthNames[(int32)GetMonthOfYear() - 1])
309           Выходит из ближайшего цикла или switch — break;
310         Ветка TCHAR('B')
310           Вызывает Result.Append(LongMonthNames[(int32)GetMonthOfYear() - 1])
310           Выходит из ближайшего цикла или switch — break;
311         Ветка TCHAR('m')
311           Вызывает Result.Appendf(TEXT("%02i"), GetMonth())
311           Выходит из ближайшего цикла или switch — break;
312         Ветка TCHAR('d')
312           Вызывает Result.Appendf(TEXT("%02i"), GetDay())
312           Выходит из ближайшего цикла или switch — break;
313         Ветка TCHAR('e')
313           Вызывает Result.Appendf(TEXT("%i"), GetDay())
313           Выходит из ближайшего цикла или switch — break;
314         Ветка TCHAR('l')
314           Вызывает Result.Appendf(TEXT("%i"), GetHour12())
314           Выходит из ближайшего цикла или switch — break;
315         Ветка TCHAR('I')
315           Вызывает Result.Appendf(TEXT("%02i"), GetHour12())
315           Выходит из ближайшего цикла или switch — break;
316         Ветка TCHAR('H')
316           Вызывает Result.Appendf(TEXT("%02i"), GetHour())
316           Выходит из ближайшего цикла или switch — break;
317         Ветка TCHAR('M')
317           Вызывает Result.Appendf(TEXT("%02i"), GetMinute())
317           Выходит из ближайшего цикла или switch — break;
318         Ветка TCHAR('S')
318           Вызывает Result.Appendf(TEXT("%02i"), GetSecond())
318           Выходит из ближайшего цикла или switch — break;
319         Ветка TCHAR('p')
319           Вызывает Result.Append(IsMorning() ? TEXT("AM") : TEXT("PM"))
319           Выходит из ближайшего цикла или switch — break;
320         Ветка TCHAR('P')
320           Вызывает Result.Append(IsMorning() ? TEXT("am") : TEXT("pm"))
320           Выходит из ближайшего цикла или switch — break;
321         Ветка TCHAR('j')
321           Вызывает Result.Appendf(TEXT("%03i"), GetDayOfYear())
321           Выходит из ближайшего цикла или switch — break;
322         Ветка default
322           Вызывает Result.AppendChar(*Format)
325     Иначе
327       Вызывает Result.AppendChar(*Format)
331     Операция — Format++
335 Возвращает FString(Result)
```

<a id="sym-1199362"></a>

## FDateTime::DaysInMonth

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 342 · function

```
int32 FDateTime::DaysInMonth(int32 Year,int32 Month)
```

AST · строки 342–352

```
344 Вызывает check((Month >= 1) && (Month <= 12))
346 Если ((Month == 2) && IsLeapYear(Year))
348   Возвращает 29
351 Возвращает DaysPerMonth[Month]
```

<a id="sym-1199363"></a>

## FDateTime::DaysInYear

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 355 · function

```
int32 FDateTime::DaysInYear(int32 Year)
```

AST · строки 355–363

```
357 Если (IsLeapYear(Year))
359   Возвращает 366
362 Возвращает 365
```

<a id="sym-1199364"></a>

## FDateTime::IsLeapYear

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 366 · function

```
bool FDateTime::IsLeapYear(int32 Year)
```

AST · строки 366–374

```
368 Если ((Year % 4) == 0)
370   Возвращает (((Year % 100) != 0) || ((Year % 400) == 0))
373 Возвращает false
```

<a id="sym-1199365"></a>

## FDateTime::Now

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 377 · function

```
FDateTime FDateTime::Now()
```

AST · строки 377–385

```
379 Объявляет — int32 Year, Month, Day, DayOfWeek;
380 Объявляет — int32 Hour, Minute, Second, Millisecond;
382 Вызывает FPlatformTime::SystemTime(Year, Month, DayOfWeek, Day, Hour, Minute, Second, Millisecond)
384 Возвращает FDateTime(Year, Month, Day, Hour, Minute, Second, Millisecond)
```

<a id="sym-1199366"></a>

## FDateTime::Parse

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 388 · function

```
bool FDateTime::Parse(const FString & DateTimeString,FDateTime & OutDateTime)
```

AST · строки 388–422

```
391 Объявляет — FString FixedString = DateTimeString.Replace(TEXT("-"), TEXT(" "));
392 Вызывает FixedString.ReplaceInline(TEXT(":"), TEXT(" "), ESearchCase::CaseSensitive)
393 Вызывает FixedString.ReplaceInline(TEXT("."), TEXT(" "), ESearchCase::CaseSensitive)
396 Объявляет — TArray<FString> Tokens;
397 Вызывает FixedString.ParseIntoArray(Tokens, TEXT(" "), true)
400 Если ((Tokens.Num() < 6) || (Tokens.Num() > 7))
402   Возвращает false
405 Объявляет — const int32 Year = FCString::Atoi(*Tokens[0]);
406 Объявляет — const int32 Month = FCString::Atoi(*Tokens[1]);
407 Объявляет — const int32 Day = FCString::Atoi(*Tokens[2]);
408 Объявляет — const int32 Hour = FCString::Atoi(*Tokens[3]);
409 Объявляет — const int32 Minute = FCString::Atoi(*Tokens[4]);
410 Объявляет — const int32 Second = FCString::Atoi(*Tokens[5]);
411 Объявляет — const int32 Millisecond = Tokens.Num() > 6 ? FCString::Atoi(*Tokens[6]) : 0;
413 Если (!Validate(Year, Month, Day, Hour, Minute, Second, Millisecond))
415   Возвращает false
419 Записывает в OutDateTime.Ticks значение FDateTime(Year, Month, Day, Hour, Minute, Second, Millisecond).Ticks
421 Возвращает true
```

<a id="sym-1199367"></a>

## FDateTime::ParseHttpDate

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 425 · function

```
bool FDateTime::ParseHttpDate(const FString & HttpDate,FDateTime & OutDateTime)
```

AST · строки 425–713

```
427 Объявляет — auto ParseTime = [](const FString& Time, int32& Hour, int32& Minute, int32& Second) -> bool { // 2DIGIT ":" 2DIGIT ":" 2DIGIT // ; 00:00 : 00 - 23 : 59 : 59 TArray<FString> Tokens; // split up on a single delimiter int32 NumTokens = Time.ParseIntoArray(Tokens, TEXT(":"), true); if (NumTokens == 3) { Hour = FCString::Atoi(*Tokens[0]); Minute = FCString::Atoi(*Tokens[1]); Second = FCString::Atoi(*Tokens[2]); return (Hour >= 0 && Hour < 24) && (Minute >= 0 && Minute <= 59) && (Second >= 0 && Second <= 59); } return false; };
448 Объявляет — auto ParseWkday = [](const FString& WkDay) -> int32 { const int32 NumChars = WkDay.Len(); if (NumChars == 3) { if (WkDay.Equals(TEXT("Mon"))) { return 1; } else if (WkDay.Equals(TEXT("Tue"))) { return 2; } else if (WkDay.Equals(TEXT("Wed"))) { return 3; } else if (WkDay.Equals(TEXT("Thu"))) { return 4; } else if (WkDay.Equals(TEXT("Fri"))) { return 5; } else if (WkDay.Equals(TEXT("Sat"))) { return 6; } else if (WkDay.Equals(TEXT("Sun"))) { return 7; } } return -1; };
487 Объявляет — auto ParseWeekday = [](const FString& WeekDay) -> int32 { const int32 NumChars = WeekDay.Len(); if (NumChars >= 6 && NumChars <= 9) { if (WeekDay.Equals(TEXT("Monday"))) { return 1; } else if (WeekDay.Equals(TEXT("Tuesday"))) { return 2; } else if (WeekDay.Equals(TEXT("Wednesday"))) { return 3; } else if (WeekDay.Equals(TEXT("Thursday"))) { return 4; } else if (WeekDay.Equals(TEXT("Friday"))) { return 5; } else if (WeekDay.Equals(TEXT("Saturday"))) { return 6; } else if (WeekDay.Equals(TEXT("Sunday"))) { return 7; } } return -1; };
526 Объявляет — auto ParseMonth = [](const FString& Month) -> int32 { const int32 NumChars = Month.Len(); if (NumChars == 3) { if (Month.Equals(TEXT("Jan"))) { return 1; } else if (Month.Equals(TEXT("Feb"))) { return 2; } else if (Month.Equals(TEXT("Mar"))) { return 3; } else if (Month.Equals(TEXT("Apr"))) { return 4; } else if (Month.Equals(TEXT("May"))) { return 5; } else if (Month.Equals(TEXT("Jun"))) { return 6; } else if (Month.Equals(TEXT("Jul"))) { return 7; } else if (Month.Equals(TEXT("Aug"))) { return 8; } else if (Month.Equals(TEXT("Sep"))) { return 9; } else if (Month.Equals(TEXT("Oct"))) { return 10; } else if (Month.Equals(TEXT("Nov"))) { return 11; } else if (Month.Equals(TEXT("Dec"))) { return 12; } } return -1; };
585 Объявляет — auto ParseDate1 = [ParseMonth](const FString& DayStr, const FString& MonStr, const FString& YearStr, int32& Month, int32& Day, int32& Year) -> bool { // date1 = 2DIGIT SP month SP 4DIGIT // ; day month year(e.g., 02 Jun 1982) Day = FCString::Atoi(*DayStr); Month = ParseMonth(MonStr); Year = (YearStr.Len() == 4) ? FCString::Atoi(*YearStr) : -1; return (Day > 0 && Day <= 31) && (Month > 0 && Month <= 12) && (Year > 0 && Year <= 9999); };
597 Объявляет — auto ParseDate2 = [ParseMonth](const FString& Date2, int32& Month, int32& Day, int32& Year) -> bool { // date2 = 2DIGIT "-" month "-" 2DIGIT // ; day - month - year(e.g., 02 - Jun - 82) TArray<FString> Tokens; // split up on a single delimiter int32 NumTokens = Date2.ParseIntoArray(Tokens, TEXT("-"), true); if (NumTokens == 3) { Day = FCString::Atoi(*Tokens[0]); Month = ParseMonth(Tokens[1]); Year = FCString::Atoi(*Tokens[2]); // Horrible assumption here, but this is a deprecated part of the spec Year += 1900; } return (Day > 0 && Day <= 31) && (Month > 0 && Month <= 12) && (Year > 0 && Year <= 9999); };
618 Объявляет — auto ParseDate3 = [ParseMonth](const FString& MonStr, const FString& DayStr, int32& Month, int32& Day) -> bool { // date3 = month SP(2DIGIT | (SP 1DIGIT)) // ; month day(e.g., Jun 2) const int32 NumDigits = DayStr.Len(); Day = (NumDigits > 0 && NumDigits <= 2) ? FCString::Atoi(*DayStr) : -1; Month = ParseMonth(MonStr); return (Day > 0 && Day <= 31) && (Month > 0 && Month <= 12); };
629 Если (!HttpDate.IsEmpty())
631   Объявляет — TArray<FString> Tokens;
634   Объявляет — int32 NumTokens = HttpDate.ParseIntoArray(Tokens, TEXT(" "), true);
636   Если (NumTokens > 0 && ensure(Tokens.Num() == NumTokens))
638     Объявляет — int32 Month = 0;
639     Объявляет — int32 Day = 0;
640     Объявляет — int32 Year = 0;
641     Объявляет — int32 Hour = 0;
642     Объявляет — int32 Minute = 0;
643     Объявляет — int32 Second = 0;
644     Объявляет — int32 Millisecond = 0;
646     Если (Tokens[0].EndsWith(TEXT(",")))
648       Вызывает Tokens[0].RemoveAt(Tokens[0].Len() - 1, 1)
651     Если (Tokens[Tokens.Num() - 1].Equals(TEXT("GMT")))
654       Если (Tokens.Num() == 6)
656         Объявляет — int32 WkDay = ParseWkday(Tokens[0]);
658         Если (WkDay > 0)
661           Если (ParseDate1(Tokens[1], Tokens[2], Tokens[3], Month, Day, Year))
663             Вызывает ParseTime(Tokens[4], Hour, Minute, Second)
667       Иначе
667         Если (Tokens.Num() == 4)
670           Объявляет — int32 WeekDay = ParseWeekday(Tokens[0]);
672           Если (WeekDay > 0)
674             Если (ParseDate2(Tokens[1], Month, Day, Year))
676               Вызывает ParseTime(Tokens[2], Hour, Minute, Second)
682     Иначе
682       Если (Tokens.Num() == 5)
685         Объявляет — int32 WkDay = ParseWkday(Tokens[0]);
687         Если (WkDay > 0)
689           Если (ParseDate3(Tokens[1], Tokens[2], Month, Day))
691             Если (ParseTime(Tokens[3], Hour, Minute, Second))
693               Если (Tokens[4].Len() == 4)
695                 Записывает в Year значение FCString::Atoi(*Tokens[4])
702     Если (Validate(Year, Month, Day, Hour, Minute, Second, Millisecond))
705       Записывает в OutDateTime значение FDateTime(Year, Month, Day, Hour, Minute, Second, Millisecond)
707       Возвращает true
712 Возвращает false
```

<a id="sym-1199368"></a>

## FDateTime::ParseHttpDate::__anonadf270130602

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 428 · function

```
bool FDateTime::ParseHttpDate::__anonadf270130602(const FString& Time, int32& Hour, int32& Minute, int32& Second)
```

Лямбда AST · строки 428–446

```
427 Захват лямбды — []
431 Объявляет — TArray<FString> Tokens;
434 Объявляет — int32 NumTokens = Time.ParseIntoArray(Tokens, TEXT(":"), true);
436 Если (NumTokens == 3)
438   Записывает в Hour значение FCString::Atoi(*Tokens[0])
439   Записывает в Minute значение FCString::Atoi(*Tokens[1])
440   Записывает в Second значение FCString::Atoi(*Tokens[2])
442   Возвращает (Hour >= 0 && Hour < 24) && (Minute >= 0 && Minute <= 59) && (Second >= 0 && Second <= 59)
445 Возвращает false
```

<a id="sym-1199369"></a>

## FDateTime::ParseHttpDate::__anonadf270130702

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 449 · function

```
int32 FDateTime::ParseHttpDate::__anonadf270130702(const FString& WkDay)
```

Лямбда AST · строки 449–485

```
448 Захват лямбды — []
450 Объявляет — const int32 NumChars = WkDay.Len();
452 Если (NumChars == 3)
454   Если (WkDay.Equals(TEXT("Mon")))
456     Возвращает 1
458   Иначе
458     Если (WkDay.Equals(TEXT("Tue")))
460       Возвращает 2
462     Иначе
462       Если (WkDay.Equals(TEXT("Wed")))
464         Возвращает 3
466       Иначе
466         Если (WkDay.Equals(TEXT("Thu")))
468           Возвращает 4
470         Иначе
470           Если (WkDay.Equals(TEXT("Fri")))
472             Возвращает 5
474           Иначе
474             Если (WkDay.Equals(TEXT("Sat")))
476               Возвращает 6
478             Иначе
478               Если (WkDay.Equals(TEXT("Sun")))
480                 Возвращает 7
484 Возвращает -1
```

<a id="sym-1199370"></a>

## FDateTime::ParseHttpDate::__anonadf270130802

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 488 · function

```
int32 FDateTime::ParseHttpDate::__anonadf270130802(const FString& WeekDay)
```

Лямбда AST · строки 488–524

```
487 Захват лямбды — []
489 Объявляет — const int32 NumChars = WeekDay.Len();
491 Если (NumChars >= 6 && NumChars <= 9)
493   Если (WeekDay.Equals(TEXT("Monday")))
495     Возвращает 1
497   Иначе
497     Если (WeekDay.Equals(TEXT("Tuesday")))
499       Возвращает 2
501     Иначе
501       Если (WeekDay.Equals(TEXT("Wednesday")))
503         Возвращает 3
505       Иначе
505         Если (WeekDay.Equals(TEXT("Thursday")))
507           Возвращает 4
509         Иначе
509           Если (WeekDay.Equals(TEXT("Friday")))
511             Возвращает 5
513           Иначе
513             Если (WeekDay.Equals(TEXT("Saturday")))
515               Возвращает 6
517             Иначе
517               Если (WeekDay.Equals(TEXT("Sunday")))
519                 Возвращает 7
523 Возвращает -1
```

<a id="sym-1199371"></a>

## FDateTime::ParseHttpDate::__anonadf270130902

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 527 · function

```
int32 FDateTime::ParseHttpDate::__anonadf270130902(const FString& Month)
```

Лямбда AST · строки 527–583

```
526 Захват лямбды — []
528 Объявляет — const int32 NumChars = Month.Len();
530 Если (NumChars == 3)
532   Если (Month.Equals(TEXT("Jan")))
534     Возвращает 1
536   Иначе
536     Если (Month.Equals(TEXT("Feb")))
538       Возвращает 2
540     Иначе
540       Если (Month.Equals(TEXT("Mar")))
542         Возвращает 3
544       Иначе
544         Если (Month.Equals(TEXT("Apr")))
546           Возвращает 4
548         Иначе
548           Если (Month.Equals(TEXT("May")))
550             Возвращает 5
552           Иначе
552             Если (Month.Equals(TEXT("Jun")))
554               Возвращает 6
556             Иначе
556               Если (Month.Equals(TEXT("Jul")))
558                 Возвращает 7
560               Иначе
560                 Если (Month.Equals(TEXT("Aug")))
562                   Возвращает 8
564                 Иначе
564                   Если (Month.Equals(TEXT("Sep")))
566                     Возвращает 9
568                   Иначе
568                     Если (Month.Equals(TEXT("Oct")))
570                       Возвращает 10
572                     Иначе
572                       Если (Month.Equals(TEXT("Nov")))
574                         Возвращает 11
576                       Иначе
576                         Если (Month.Equals(TEXT("Dec")))
578                           Возвращает 12
582 Возвращает -1
```

<a id="sym-1199372"></a>

## FDateTime::ParseHttpDate::__anonadf270130a02

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 586 · function

```
bool FDateTime::ParseHttpDate::__anonadf270130a02(const FString& DayStr, const FString& MonStr, const FString& YearStr, int32& Month, int32& Day, int32& Year)
```

Лямбда AST · строки 586–595

```
585 Захват лямбды — [ParseMonth]
590 Записывает в Day значение FCString::Atoi(*DayStr)
591 Записывает в Month значение ParseMonth(MonStr)
592 Записывает в Year значение (YearStr.Len() == 4) ? FCString::Atoi(*YearStr) : -1
594 Возвращает (Day > 0 && Day <= 31) && (Month > 0 && Month <= 12) && (Year > 0 && Year <= 9999)
```

<a id="sym-1199373"></a>

## FDateTime::ParseHttpDate::__anonadf270130b02

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 598 · function

```
bool FDateTime::ParseHttpDate::__anonadf270130b02(const FString& Date2, int32& Month, int32& Day, int32& Year)
```

Лямбда AST · строки 598–616

```
597 Захват лямбды — [ParseMonth]
601 Объявляет — TArray<FString> Tokens;
604 Объявляет — int32 NumTokens = Date2.ParseIntoArray(Tokens, TEXT("-"), true);
605 Если (NumTokens == 3)
607   Записывает в Day значение FCString::Atoi(*Tokens[0])
608   Записывает в Month значение ParseMonth(Tokens[1])
609   Записывает в Year значение FCString::Atoi(*Tokens[2])
612   Обновляет Year операцией += с 1900
615 Возвращает (Day > 0 && Day <= 31) && (Month > 0 && Month <= 12) && (Year > 0 && Year <= 9999)
```

<a id="sym-1199374"></a>

## FDateTime::ParseHttpDate::__anonadf270130c02

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 619 · function

```
bool FDateTime::ParseHttpDate::__anonadf270130c02(const FString& MonStr, const FString& DayStr, int32& Month, int32& Day)
```

Лямбда AST · строки 619–627

```
618 Захват лямбды — [ParseMonth]
622 Объявляет — const int32 NumDigits = DayStr.Len();
623 Записывает в Day значение (NumDigits > 0 && NumDigits <= 2) ? FCString::Atoi(*DayStr) : -1
624 Записывает в Month значение ParseMonth(MonStr)
626 Возвращает (Day > 0 && Day <= 31) && (Month > 0 && Month <= 12)
```

<a id="sym-1199375"></a>

## FDateTime::ParseIso8601

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 716 · function

```
bool FDateTime::ParseIso8601(const TCHAR * DateTimeString,FDateTime & OutDateTime)
```

AST · строки 716–874

```
721 Объявляет — const TCHAR* Ptr = DateTimeString;
722 Объявляет — TCHAR* Next = nullptr;
724 Объявляет — int32 Year = 0, Month = 0, Day = 0;
725 Объявляет — int32 Hour = 0, Minute = 0, Second = 0, Millisecond = 0;
726 Объявляет — int32 TzHour = 0, TzMinute = 0;
729 Записывает в Year значение FCString::Strtoi(Ptr, &Next, 10)
731 Если ((Next <= Ptr) || (*Next == TCHAR('\0')))
733   Возвращает false
736 Записывает в Ptr значение Next + 1
737 Записывает в Month значение FCString::Strtoi(Ptr, &Next, 10)
739 Если ((Next <= Ptr) || (*Next == TCHAR('\0')))
741   Возвращает false
744 Записывает в Ptr значение Next + 1
745 Записывает в Day значение FCString::Strtoi(Ptr, &Next, 10)
747 Если (Next <= Ptr)
749   Возвращает false
753 Если (*Next == TCHAR('T'))
755   Записывает в Ptr значение Next + 1
758   Записывает в Hour значение FCString::Strtoi(Ptr, &Next, 10)
760   Если ((Next <= Ptr) || (*Next == TCHAR('\0')))
762     Возвращает false
765   Записывает в Ptr значение Next + 1
766   Записывает в Minute значение FCString::Strtoi(Ptr, &Next, 10)
768   Если ((Next <= Ptr) || (*Next == TCHAR('\0')))
770     Возвращает false
773   Записывает в Ptr значение Next + 1
774   Записывает в Second значение FCString::Strtoi(Ptr, &Next, 10)
776   Если (Next <= Ptr)
778     Возвращает false
782   Если (*Next == TCHAR('.'))
784     Записывает в Ptr значение Next + 1
786     Объявляет — int64 MillisecondTemp = FCString::Strtoi64(Ptr, &Next, 10);
790     Если ((Next <= Ptr) || (Next > Ptr + 18))
792       Возвращает false
795     Объявляет — int32 Digits = UE_PTRDIFF_TO_INT32(Next - Ptr);
797     Если (Digits < 3)
800       Цикл — for (; Digits < 3; ++Digits)
802         Обновляет MillisecondTemp операцией *= с 10
805     Иначе
805       Если (Digits > 3)
808         Объявляет — int64 Divisor = 1;
809         Цикл — for (; Digits > 3; --Digits)
811           Обновляет Divisor операцией *= с 10
814         Записывает в MillisecondTemp значение (MillisecondTemp + (Divisor >> 1 )) / Divisor
817     Записывает в Millisecond значение FMath::Min(static_cast<int32>(MillisecondTemp), 999)
821   Если (*Next == TCHAR('+') || *Next == TCHAR('-'))
824     Записывает в Ptr значение Next
827     Записывает в TzHour значение FCString::Strtoi(Ptr, &Next, 10)
829     Если (Next - Ptr == 3)
831       Если (*Next != TCHAR('\0'))
833         Если (*Next != TCHAR(':'))
835           Возвращает false
837         Записывает в Ptr значение Next + 1
838         Записывает в TzMinute значение FCString::Strtoi(Ptr, &Next, 10)
841     Иначе
841       Если (Next - Ptr == 5)
843         Записывает в TzMinute значение TzHour % 100
844         Обновляет TzHour операцией /= с 100
846       Иначе
848         Возвращает false
851   Иначе
851     Если ((*Next != TCHAR('\0')) && (*Next != TCHAR('Z')))
853       Возвращает false
856 Иначе
856   Если (*Next != TCHAR('\0'))
858     Возвращает false
861 Если (!Validate(Year, Month, Day, Hour, Minute, Second, Millisecond))
863   Возвращает false
866 Объявляет — FDateTime Final(Year, Month, Day, Hour, Minute, Second, Millisecond);
869 Объявляет — int32 TzOffsetMinutes = (TzHour < 0) ? TzHour * 60 - TzMinute : TzHour * 60 + TzMinute;
870 Обновляет Final операцией -= с FTimespan::FromMinutes(TzOffsetMinutes)
871 Записывает в OutDateTime значение Final
873 Возвращает true
```

<a id="sym-1199376"></a>

## PlatformUtcNow

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 876 · function

```
FDateTime PlatformUtcNow()
```

AST · строки 876–884

```
878 Объявляет — int32 Year, Month, Day, DayOfWeek;
879 Объявляет — int32 Hour, Minute, Second, Millisecond;
881 Вызывает FPlatformTime::UtcTime(Year, Month, DayOfWeek, Day, Hour, Minute, Second, Millisecond)
883 Возвращает FDateTime(Year, Month, Day, Hour, Minute, Second, Millisecond)
```

<a id="sym-1199377"></a>

## RebaseEstimatedUtcNow

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 888 · function

```
void RebaseEstimatedUtcNow()
```

Передаёт управление FPlatformAtomics::AtomicStore с аргументами &RebaseEstimatedUtcNowViaDelegate, true. Сам вызов записан как отдельная инструкция.

AST · строки 888–891

```
890 Вызывает FPlatformAtomics::AtomicStore(&RebaseEstimatedUtcNowViaDelegate, true)
```

<a id="sym-1199378"></a>

## EstimatedUtcNow

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 893 · function

```
FDateTime EstimatedUtcNow()
```

AST · строки 893–977

```
895 Объявляет — static volatile int32 bInitialized = false;
896 Объявляет — static volatile int32 InitializationGate = false;
897 Объявляет — static volatile int32 FastPathCounter = 0;
899 Объявляет — static FDateTime BaseUtc;
900 Объявляет — static uint64 BaseCycleCounter;
903 Вызывает FPlatformAtomics::InterlockedIncrement(&FastPathCounter)
905 Если (!FPlatformAtomics::AtomicRead(&bInitialized))
908   Вызывает FPlatformAtomics::InterlockedDecrement(&FastPathCounter)
911   Объявляет — const int32_t OriginalValue = FPlatformAtomics::InterlockedCompareExchange(&InitializationGate, true, false);
912   Объявляет — const bool bCanInitialize = InitializationGate != OriginalValue && FastPathCounter == 0;
914   Если (bCanInitialize)
916     Записывает в BaseUtc значение PlatformUtcNow()
917     Записывает в BaseCycleCounter значение FPlatformTime::Cycles64()
919     Объявляет — static FDelegateHandle AppResumeDelegateHandle;
920     Объявляет — static FDelegateHandle AppReactivatedDelegateHandle;
922     Если (!AppResumeDelegateHandle.IsValid())
924       Записывает в AppResumeDelegateHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic(&RebaseEstimatedUtcNow)
926     Если (!AppReactivatedDelegateHandle.IsValid())
928       Записывает в AppReactivatedDelegateHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic(&RebaseEstimatedUtcNow)
931     Вызывает FPlatformAtomics::AtomicStore(&bInitialized, true)
932     Вызывает FPlatformAtomics::AtomicStore(&RebaseEstimatedUtcNowViaDelegate, false)
933     Возвращает BaseUtc
935   Иначе
937     Возвращает PlatformUtcNow()
940 Иначе
943   Объявляет — uint64_t CyclesElapsed = FPlatformTime::Cycles64() - BaseCycleCounter;
944   Объявляет — FTimespan SecondsElapsedSinceInit = FTimespan::FromSeconds(FPlatformTime::ToSeconds64(CyclesElapsed));
945   Объявляет — FDateTime CurrentUtc = BaseUtc + SecondsElapsedSinceInit;
954   Объявляет — int32 BaseDay;
955   Записывает в BaseDay значение BaseUtc.GetDay()
957   Объявляет — int32 CurrentDay;
958   Записывает в CurrentDay значение CurrentUtc.GetDay()
960   Объявляет — static int32 SecondsBeforeRebase = FMath::Max<int32>(0, CVarEstimatedUtcNowRebaseTimeSeconds.GetValueOnAnyThread());
961   Объявляет — static FTimespan SecondsBeforeRebaseTimespan = FTimespan::FromSeconds(SecondsBeforeRebase);
963   Объявляет — const bool CheckForLeapSecondRebase = (CurrentDay == 1 && BaseDay != 1);
964   Объявляет — const bool TimeElapsedRebase = SecondsElapsedSinceInit > SecondsBeforeRebaseTimespan;
965   Если (CheckForLeapSecondRebase || TimeElapsedRebase || FPlatformAtomics::AtomicRead(&RebaseEstimatedUtcNowViaDelegate))
967     Вызывает FPlatformAtomics::AtomicStore(&InitializationGate, false)
968     Вызывает FPlatformAtomics::AtomicStore(&bInitialized, false)
970     Вызывает FPlatformAtomics::InterlockedDecrement(&FastPathCounter)
971     Возвращает PlatformUtcNow()
974   Вызывает FPlatformAtomics::InterlockedDecrement(&FastPathCounter)
975   Возвращает CurrentUtc
```

<a id="sym-1199379"></a>

## FDateTime::UtcNow

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 980 · function

```
FDateTime FDateTime::UtcNow()
```

AST · строки 980–987

```
982 Ветка препроцессора — #if USE_ESTIMATED_UTCNOW
983   Возвращает EstimatedUtcNow()
984   Ветка препроцессора — #else
985     Возвращает PlatformUtcNow()
```

<a id="sym-1199380"></a>

## FDateTime::Validate

Source/Runtime/Core/Private/Misc/DateTime.cpp, строка 989 · function

```
bool FDateTime::Validate(int32 Year,int32 Month,int32 Day,int32 Hour,int32 Minute,int32 Second,int32 Millisecond)
```

AST · строки 989–998

```
991 Возвращает (Year >= 1) && (Year <= 9999) && (Month >= 1) && (Month <= 12) && (Day >= 1) && (Day <= DaysInMonth(Year, Month)) && (Hour >= 0) && (Hour <= 23) && (Minute >= 0) && (Minute <= 59) && (Second >= 0) && (Second <= 59) && (Millisecond >= 0) && (Millisecond <= 999)
```

<a id="sym-1199381"></a>

## FDefaultValueHelper::Is

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 16 · function

```
bool FDefaultValueHelper::Is(const FString & Source,const TCHAR * CompareStr)
```

AST · строки 16–38

```
18 Вызывает check(NULL != CompareStr)
20 Объявляет — int32 Pos = 0;
21 Если ( !Trim(Pos, Source) )
23   Возвращает false
26 Если ( Source.Find(CompareStr, ESearchCase::CaseSensitive) != Pos )
28   Возвращает false
30 Обновляет Pos операцией += с FCString::Strlen(CompareStr)
32 Если ( Trim(Pos, Source) )
34   Возвращает false
37 Возвращает true
```

<a id="sym-1199382"></a>

## FDefaultValueHelper::RemoveWhitespaces

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 41 · function

```
FString FDefaultValueHelper::RemoveWhitespaces(const FString & Source)
```

AST · строки 41–56

```
43 Объявляет — FString Result;
44 Если ( !Source.IsEmpty() )
46   Вызывает Result.Reserve( Source.Len() )
47   Цикл — for(int Pos = 0; Pos < Source.Len(); ++Pos)
49     Если ( !IsWhitespace( Source[Pos] ) )
51       Вызывает Result.AppendChar( Source[Pos] )
55 Возвращает Result
```

<a id="sym-1199383"></a>

## FDefaultValueHelper::EndOf

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 59 · function

```
const TCHAR * FDefaultValueHelper::EndOf(const FString & Source)
```

AST · строки 59–63

```
61 Вызывает check(!Source.IsEmpty())
62 Возвращает *Source + Source.Len()
```

<a id="sym-1199384"></a>

## FDefaultValueHelper::StartOf

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 66 · function

```
const TCHAR * FDefaultValueHelper::StartOf(const FString & Source)
```

AST · строки 66–70

```
68 Вызывает check(!Source.IsEmpty())
69 Возвращает *Source
```

<a id="sym-1199385"></a>

## FDefaultValueHelper::TS

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 73 · function

```
TCHAR FDefaultValueHelper::TS(const TCHAR * Sign)
```

AST · строки 73–78

```
75 Вызывает check(NULL != Sign)
76 Вызывает check(0 != Sign[0])
77 Возвращает Sign[0]
```

<a id="sym-1199386"></a>

## FDefaultValueHelper::IsWhitespace

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 81 · function

```
bool FDefaultValueHelper::IsWhitespace(TCHAR Char)
```

AST · строки 81–86

```
83 Возвращает FChar::IsWhitespace(Char) || FChar::IsLinebreak(Char) || ( TS(TEXT("\r")) == Char )
```

<a id="sym-1199387"></a>

## FDefaultValueHelper::Trim

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 89 · function

```
bool FDefaultValueHelper::Trim(int32 & Pos,const FString & Source)
```

AST · строки 89–93

```
91 Цикл — for(; Pos < Source.Len() && IsWhitespace(Source[Pos]); ++Pos)
92 Возвращает (Pos < Source.Len())
```

<a id="sym-1199388"></a>

## FDefaultValueHelper::Trim

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 96 · function

```
bool FDefaultValueHelper::Trim(const TCHAR * & Start,const TCHAR * End)
```

AST · строки 96–102

```
98 Вызывает check(NULL != Start)
99 Вызывает check(NULL != End)
100 Цикл — for(; ( Start < End ) && IsWhitespace( *Start ); ++Start )
101 Возвращает Start < End
```

<a id="sym-1199389"></a>

## FDefaultValueHelper::GetUnqualifiedEnumValue

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 105 · function

```
FString FDefaultValueHelper::GetUnqualifiedEnumValue(const FString & Source)
```

AST · строки 105–114

```
107 Объявляет — auto SeparatorPosition = Source.Find(FString("::"), ESearchCase::CaseSensitive);
108 Если (SeparatorPosition == INDEX_NONE)
110   Возвращает Source
113 Возвращает Source.RightChop(SeparatorPosition + 2)
```

<a id="sym-1199390"></a>

## FDefaultValueHelper::HasWhitespaces

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 117 · function

```
bool FDefaultValueHelper::HasWhitespaces(const FString & Source)
```

AST · строки 117–127

```
119 Цикл — for(int Pos = 0; Pos < Source.Len(); ++Pos)
121   Если ( IsWhitespace( Source[Pos] ) )
123     Возвращает true
126 Возвращает false
```

<a id="sym-1199391"></a>

## FDefaultValueHelper::GetParameters

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 130 · function

```
bool FDefaultValueHelper::GetParameters(const FString & Source,const FString & TypeName,FString & OutForm)
```

AST · строки 130–185

```
132 Объявляет — int32 Pos = 0;
134 Если ( !Trim(Pos, Source) )
136   Возвращает false
140 Если ( Source.Find(TypeName, ESearchCase::CaseSensitive) != Pos )
142   Возвращает false
144 Обновляет Pos операцией += с TypeName.Len()
145 Если ( !Trim(Pos, Source) )
147   Возвращает false
149 Если ( TS(TEXT("(")) != Source[Pos++] )
151   Возвращает false
153 Если ( !Trim(Pos, Source) )
155   Возвращает false
157 Объявляет — const int32 StartPos = Pos;
159 Объявляет — int32 EndPos = -1, PendingParentheses = 1;
161 Цикл — for(Pos = Source.Len() - 1; Pos >= StartPos; --Pos )
163   Если ( TS(TEXT(")")) == Source[Pos])
165     Если (--PendingParentheses == 0 && Pos == StartPos)
168       Записывает в EndPos значение StartPos
171   Иначе
171     Если (!IsWhitespace(Source[Pos]))
173       Записывает в EndPos значение Pos+1
174       Выходит из ближайшего цикла или switch — break;
178 Если (EndPos < 0 || 0 != PendingParentheses)
180   Возвращает false
183 Записывает в OutForm значение Source.Mid(StartPos, EndPos - StartPos)
184 Возвращает true
```

<a id="sym-1199392"></a>

## FDefaultValueHelper::IsStringValidInteger

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 190 · function

```
bool FDefaultValueHelper::IsStringValidInteger(const TCHAR * Start,const TCHAR * End,int32 & OutBase)
```

AST · строки 190–247

```
192 Объявляет — bool bAllowHex = false;
193 Объявляет — bool bADigitFound = false;
195 Если ( !Trim(Start, End) )
197   Возвращает false
200 Если ( ( TS(TEXT("-")) == *Start ) || ( TS(TEXT("+")) == *Start ) )
202   Операция — Start++
205 Если ( !Trim(Start, End) )
207   Возвращает false
210 Если ( TS(TEXT("0")) == *Start )
212   Операция — Start++
213   Записывает в bADigitFound значение true
214   Если ( ( TS(TEXT("x")) == *Start ) || ( TS(TEXT("X")) == *Start ) )
216     Операция — Start++
217     Записывает в bAllowHex значение true
218     Записывает в bADigitFound значение false
219     Записывает в OutBase значение 16
221   Иначе
223     Записывает в OutBase значение 8
226 Иначе
228   Записывает в OutBase значение 10
231 Если ( bAllowHex )
233   Цикл — for(; ( Start < End ) && FChar::IsHexDigit( *Start ); ++Start)
235     Записывает в bADigitFound значение true
238 Иначе
240   Цикл — for(; ( Start < End ) && FChar::IsDigit( *Start ); ++Start)
242     Записывает в bADigitFound значение true
246 Возвращает ( !Trim(Start, End) ) && bADigitFound
```

<a id="sym-1199393"></a>

## FDefaultValueHelper::IsStringValidInteger

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 250 · function

```
bool FDefaultValueHelper::IsStringValidInteger(const TCHAR * Start,const TCHAR * End)
```

AST · строки 250–254

```
252 Объявляет — int32 Base;
253 Возвращает IsStringValidInteger(Start, End, /*out*/ Base)
```

<a id="sym-1199394"></a>

## FDefaultValueHelper::IsStringValidInteger

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 257 · function

```
bool FDefaultValueHelper::IsStringValidInteger(const FString & Source)
```

AST · строки 257–265

```
259 Если (!Source.IsEmpty())
261   Объявляет — int32 Base;
262   Возвращает IsStringValidInteger(StartOf(Source), EndOf(Source), Base)
264 Возвращает false
```

<a id="sym-1199395"></a>

## FDefaultValueHelper::IsStringValidFloat

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 268 · function

```
bool FDefaultValueHelper::IsStringValidFloat(const TCHAR * Start,const TCHAR * End)
```

AST · строки 268–307

```
270 Если ( !Trim(Start, End) )
272   Возвращает false
275 Если ( ( TS(TEXT("-")) == *Start ) || ( TS(TEXT("+")) == *Start ) )
277   Операция — Start++
279 Если ( !Trim(Start, End) )
281   Возвращает false
284 Цикл — for(; ( Start < End ) && FChar::IsDigit( *Start ); ++Start )
285 Если ( TS(TEXT(".")) == *Start )
287   Операция — Start++
290 Цикл — for(; ( Start < End ) && FChar::IsDigit( *Start ); ++Start )
292 Если ( ( TS(TEXT("e")) == *Start ) || ( TS(TEXT("E")) == *Start ) )
294   Операция — Start++
295   Если ( ( TS(TEXT("-")) == *Start ) || ( TS(TEXT("+")) == *Start ) )
297     Операция — Start++
300 Цикл — for(; ( Start < End ) && FChar::IsDigit( *Start ); ++Start)
301 Если ( ( TS(TEXT("f")) == *Start ) || ( TS(TEXT("F")) == *Start ) )
303   Операция — Start++
306 Возвращает !Trim(Start, End)
```

<a id="sym-1199396"></a>

## FDefaultValueHelper::IsStringValidFloat

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 310 · function

```
bool FDefaultValueHelper::IsStringValidFloat(const FString & Source)
```

AST · строки 310–317

```
312 Если (!Source.IsEmpty())
314   Возвращает IsStringValidFloat( StartOf(Source), EndOf(Source) )
316 Возвращает false
```

<a id="sym-1199397"></a>

## FDefaultValueHelper::IsStringValidVector

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 320 · function

```
bool FDefaultValueHelper::IsStringValidVector(const FString & Source)
```

AST · строки 320–324

```
322 Объявляет — FVector TempVector;
323 Возвращает FDefaultValueHelper::ParseVector(Source, TempVector)
```

<a id="sym-1199398"></a>

## FDefaultValueHelper::IsStringValidRotator

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 327 · function

```
bool FDefaultValueHelper::IsStringValidRotator(const FString & Source)
```

Возвращает результат IsStringValidVector с аргументами Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает IsStringValidVector(Source)
```

<a id="sym-1199399"></a>

## FDefaultValueHelper::IsStringValidLinearColor

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 333 · function

```
bool FDefaultValueHelper::IsStringValidLinearColor(const FString & Source)
```

AST · строки 333–337

```
335 Объявляет — FLinearColor TempColor;
336 Возвращает ParseLinearColor(Source, TempColor)
```

<a id="sym-1199400"></a>

## FDefaultValueHelper::StringFromCppString

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 340 · function

```
bool FDefaultValueHelper::StringFromCppString(const FString & Source,const FString & TypeName,FString & OutForm)
```

AST · строки 340–427

```
342 Объявляет — int32 Pos = 0, PendingParentheses = 0;
344 Если ( !Trim(Pos, Source) )
346   Возвращает false
350 Если (Source.Find(TypeName, ESearchCase::CaseSensitive) == Pos)
352   Обновляет Pos операцией += с TypeName.Len()
353   Если ( !Trim(Pos, Source) )
355     Возвращает false
358   Если ( TS(TEXT("(")) != Source[Pos++] )
360     Возвращает false
362   Операция — PendingParentheses++
363   Если ( !Trim(Pos, Source) )
365     Возвращает false
370 Объявляет — const TCHAR* TextStr = TEXT("TEXT");
371 Если (Source.Find(TextStr, ESearchCase::CaseSensitive) == Pos)
373   Обновляет Pos операцией += с FCString::Strlen(TextStr)
374   Если ( !Trim(Pos, Source) )
376     Возвращает false
378   Если ( TS(TEXT("(")) != Source[Pos++] )
380     Возвращает false
382   Операция — PendingParentheses++
383   Если ( !Trim(Pos, Source) )
385     Возвращает false
390 Если ( TS(TEXT("\"")) != Source[Pos++] )
392   Возвращает false
394 Объявляет — const int32 StartPos = Pos;
395 Объявляет — int32 EndPos = -1;
398 Цикл — for(; Pos < Source.Len(); ++Pos)
400   Если ( ( TS(TEXT("\"")) == Source[Pos] ) && ( TS(TEXT("\\")) != Source[Pos-1] ) )
402     Записывает в EndPos значение Pos
403     Операция — Pos++
404     Выходит из ближайшего цикла или switch — break;
408 Цикл — for(; Pos < Source.Len(); ++Pos)
410   Если ( TS(TEXT(")")) == Source[Pos] )
412     Операция — PendingParentheses--
414   Иначе
414     Если (!IsWhitespace(Source[Pos]))
416       Возвращает false
420 Если (EndPos < 0 || 0 != PendingParentheses)
422   Возвращает false
425 Записывает в OutForm значение Source.Mid(StartPos, EndPos - StartPos)
426 Возвращает true
```

<a id="sym-1199401"></a>

## FDefaultValueHelper::ParseVector

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 432 · function

```
bool FDefaultValueHelper::ParseVector(const FString & Source,FVector3f & OutVal)
```

AST · строки 432–442

```
435 Объявляет — FVector3d TempVec;
436 Если (ParseVector(Source, TempVec))
438   Записывает в OutVal значение FVector3f(TempVec)
439   Возвращает true
441 Возвращает false
```

<a id="sym-1199402"></a>

## FDefaultValueHelper::ParseVector

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 444 · function

```
bool FDefaultValueHelper::ParseVector(const FString & Source,FVector3d & OutVal)
```

AST · строки 444–487

```
446 Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
447 Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
448 Объявляет — const FString& ProperSource = bHasWhitespace ? NoWhitespace : Source;
449 Если (ProperSource.IsEmpty())
451   Возвращает false
454 Объявляет — const TCHAR* Start = StartOf(ProperSource);
455 Объявляет — const TCHAR* FirstComma = FCString::Strstr( Start, TEXT(",") );
456 Если (!FirstComma)
458   Возвращает false
461 Объявляет — const TCHAR* SecondComma = FCString::Strstr( FirstComma + 1, TEXT(",") );
462 Если (!SecondComma)
464   Возвращает false
468 Если ( FCString::Strstr( SecondComma + 1, TEXT(",") ) )
470   Возвращает false
473 Объявляет — const TCHAR* End = EndOf(ProperSource);
474 Если ( !IsStringValidFloat( Start, FirstComma ) || !IsStringValidFloat( FirstComma + 1, SecondComma ) || !IsStringValidFloat( SecondComma + 1, End ) )
479   Возвращает OutVal.InitFromString(Source)
482 Записывает в OutVal значение FVector3d( FCString::Atod(Start), FCString::Atod(FirstComma + 1), FCString::Atod(SecondComma + 1) )
486 Возвращает true
```

<a id="sym-1199403"></a>

## FDefaultValueHelper::ParseVector2D

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 491 · function

```
bool FDefaultValueHelper::ParseVector2D(const FString & Source,FVector2f & OutVal)
```

AST · строки 491–501

```
494 Объявляет — FVector2d TempVec;
495 Если (ParseVector2D(Source, TempVec))
497   Записывает в OutVal значение FVector2f(TempVec)
498   Возвращает true
500 Возвращает false
```

<a id="sym-1199404"></a>

## FDefaultValueHelper::ParseVector2D

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 503 · function

```
bool FDefaultValueHelper::ParseVector2D(const FString & Source,FVector2d & OutVal)
```

AST · строки 503–532

```
505 Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
506 Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
507 Объявляет — const FString& ProperSource = bHasWhitespace ? NoWhitespace : Source;
508 Если (ProperSource.IsEmpty())
510   Возвращает false
513 Объявляет — const TCHAR* Start = StartOf(ProperSource);
514 Объявляет — const TCHAR* FirstComma = FCString::Strstr( Start, TEXT(",") );
515 Если (!FirstComma)
517   Возвращает false
520 Объявляет — const TCHAR* End = EndOf(ProperSource);
521 Если ( !IsStringValidFloat( Start, FirstComma ) || !IsStringValidFloat( FirstComma + 1, End ) )
525   Возвращает OutVal.InitFromString(Source)
528 Записывает в OutVal значение FVector2d( FCString::Atod(Start), FCString::Atod(FirstComma + 1) )
531 Возвращает true
```

<a id="sym-1199405"></a>

## FDefaultValueHelper::ParseVector4

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 535 · function

```
bool FDefaultValueHelper::ParseVector4(const FString & Source,FVector4f & OutVal)
```

AST · строки 535–545

```
538 Объявляет — FVector4d TempVec;
539 Если (ParseVector4(Source, TempVec))
541   Записывает в OutVal значение FVector4f(TempVec)
542   Возвращает true
544 Возвращает false
```

<a id="sym-1199406"></a>

## FDefaultValueHelper::ParseVector4

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 547 · function

```
bool FDefaultValueHelper::ParseVector4(const FString & Source,FVector4d & OutVal)
```

AST · строки 547–564

```
549 Объявляет — double X, Y, Z, W;
550 Объявляет — TArray<FString> SourceParts;
552 Если (Source.ParseIntoArray(SourceParts, TEXT(",")) == 4 && ParseDouble(SourceParts[0], X) && ParseDouble(SourceParts[1], Y) && ParseDouble(SourceParts[2], Z) && ParseDouble(SourceParts[3], W))
558   Записывает в OutVal значение FVector4d(X, Y, Z, W)
559   Возвращает true
563 Возвращает OutVal.InitFromString(Source)
```

<a id="sym-1199407"></a>

## FDefaultValueHelper::ParseRotator

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 567 · function

```
bool FDefaultValueHelper::ParseRotator(const FString & Source,FRotator3f & OutVal)
```

AST · строки 567–577

```
570 Объявляет — FRotator3d TempRotator;
571 Если (ParseRotator(Source, TempRotator))
573   Записывает в OutVal значение FRotator3f(TempRotator)
574   Возвращает true
576 Возвращает false
```

<a id="sym-1199408"></a>

## FDefaultValueHelper::ParseRotator

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 579 · function

```
bool FDefaultValueHelper::ParseRotator(const FString & Source,FRotator3d & OutVal)
```

AST · строки 579–606

```
581 Объявляет — FVector3d Vector;
582 Если (ParseVector(Source, Vector))
584   Операция — using FReal = decltype(FRotator3d::Pitch);
585   Записывает в OutVal значение FRotator3d((FReal)Vector.X, (FReal)Vector.Y, (FReal)Vector.Z)
586   Возвращает true
590 Если (OutVal.InitFromString(Source))
592   Возвращает true
596 Объявляет — FRotator3d Rotator = FRotator3d::ZeroRotator;
597 Если (FParse::Value(*Source, TEXT("Pitch="), Rotator.Pitch) && FParse::Value(*Source, TEXT("Yaw="), Rotator.Yaw) && FParse::Value(*Source, TEXT("Roll="), Rotator.Roll))
601   Записывает в OutVal значение Rotator
602   Возвращает true
605 Возвращает false
```

<a id="sym-1199409"></a>

## FDefaultValueHelper::ParseInt

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 609 · function

```
bool FDefaultValueHelper::ParseInt(const TCHAR * Source,int32 & OutVal)
```

AST · строки 609–621

```
611 Объявляет — int32 Base;
612 Объявляет — const int32 Len = (Source && *Source) ? FCString::Strlen(Source) : 0;
613 Если ( Len > 0 && IsStringValidInteger( Source, Source + Len, Base ) )
615   Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
616   Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
617   Записывает в OutVal значение FCString::Strtoi( bHasWhitespace ? *NoWhitespace : Source , NULL, Base )
618   Возвращает true
620 Возвращает false
```

<a id="sym-1199410"></a>

## FDefaultValueHelper::ParseBool

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 623 · function

```
bool FDefaultValueHelper::ParseBool(const FString & Source,bool & OutVal)
```

AST · строки 623–656

```
625 Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
626 Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
627 Объявляет — const FString& ProperSource = bHasWhitespace ? NoWhitespace : Source;
628 Если (ProperSource.IsEmpty())
630   Возвращает false
633 Объявляет — const FString SourceToLower = ProperSource.ToLower();
634 Если (SourceToLower == TEXT("true"))
636   Записывает в OutVal значение true
637   Возвращает true
640 Если (SourceToLower == TEXT("false"))
642   Записывает в OutVal значение false
643   Возвращает true
647 Объявляет — int32 Base;
648 Если (!Source.IsEmpty() && IsStringValidInteger(StartOf(Source), EndOf(Source), Base))
650   Объявляет — int32 ValAsInteger = FCString::Strtoi(*ProperSource, NULL, Base);
651   Записывает в OutVal значение static_cast<bool>(ValAsInteger)
652   Возвращает true
655 Возвращает false
```

<a id="sym-1199411"></a>

## FDefaultValueHelper::ParseInt64

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 658 · function

```
bool FDefaultValueHelper::ParseInt64(const FString & Source,int64 & OutVal)
```

AST · строки 658–669

```
660 Объявляет — int32 Base;
661 Если ( !Source.IsEmpty() && IsStringValidInteger( StartOf(Source), EndOf(Source), Base ) )
663   Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
664   Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
665   Записывает в OutVal значение FCString::Strtoui64( bHasWhitespace ? *NoWhitespace : *Source , NULL, Base )
666   Возвращает true
668 Возвращает false
```

<a id="sym-1199412"></a>

## FDefaultValueHelper::ParseFloat

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 672 · function

```
bool FDefaultValueHelper::ParseFloat(const FString & Source,float & OutVal)
```

AST · строки 672–682

```
674 Если ( IsStringValidFloat( Source ) )
676   Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
677   Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
678   Записывает в OutVal значение FCString::Atof( bHasWhitespace ? *NoWhitespace : *Source )
679   Возвращает true
681 Возвращает false
```

<a id="sym-1199413"></a>

## FDefaultValueHelper::ParseDouble

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 685 · function

```
bool FDefaultValueHelper::ParseDouble(const FString & Source,double & OutVal)
```

AST · строки 685–695

```
687 Если ( IsStringValidFloat( Source ) )
689   Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
690   Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
691   Записывает в OutVal значение FCString::Atod( bHasWhitespace ? *NoWhitespace : *Source )
692   Возвращает true
694 Возвращает false
```

<a id="sym-1199414"></a>

## FDefaultValueHelper::ParseLinearColor

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 698 · function

```
bool FDefaultValueHelper::ParseLinearColor(const FString & Source,FLinearColor & OutVal)
```

AST · строки 698–744

```
700 Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
701 Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
702 Объявляет — const FString& ProperSource = bHasWhitespace ? NoWhitespace : Source;
703 Если (ProperSource.IsEmpty())
705   Возвращает false
708 Объявляет — const TCHAR* Start = StartOf(ProperSource);
709 Объявляет — const TCHAR* FirstComma = FCString::Strstr( Start, TEXT(",") );
710 Если (!FirstComma)
712   Возвращает false
715 Объявляет — const TCHAR* SecondComma = FCString::Strstr( FirstComma + 1, TEXT(",") );
716 Если (!SecondComma)
718   Возвращает false
721 Объявляет — const TCHAR* ThirdComma = FCString::Strstr( SecondComma + 1, TEXT(",") );
722 Объявляет — const TCHAR* End = EndOf(ProperSource);
723 Если ( ( NULL != ThirdComma ) && !IsStringValidFloat( ThirdComma + 1, End ) )
725   Возвращает false
728 Если ( !IsStringValidFloat( Start, FirstComma ) || !IsStringValidFloat( FirstComma + 1, SecondComma ) || !IsStringValidFloat( SecondComma + 1, ( NULL != ThirdComma ) ? ThirdComma : End ) )
733   Возвращает OutVal.InitFromString(Source)
736 Объявляет — const float Alpha = ( NULL != ThirdComma ) ? FCString::Atof( ThirdComma + 1 ) : 1.0f;
737 Записывает в OutVal значение FLinearColor( FCString::Atof( Start ), FCString::Atof( FirstComma + 1 ), FCString::Atof( SecondComma + 1 ), Alpha )
743 Возвращает true
```

<a id="sym-1199415"></a>

## FDefaultValueHelper::ParseColor

Source/Runtime/Core/Private/Misc/DefaultValueHelper.cpp, строка 746 · function

```
bool FDefaultValueHelper::ParseColor(const FString & Source,FColor & OutVal)
```

AST · строки 746–792

```
748 Объявляет — const bool bHasWhitespace = HasWhitespaces(Source);
749 Объявляет — const FString NoWhitespace = bHasWhitespace ? RemoveWhitespaces(Source) : FString();
750 Объявляет — const FString& ProperSource = bHasWhitespace ? NoWhitespace : Source;
751 Если (ProperSource.IsEmpty())
753   Возвращает false
756 Объявляет — const TCHAR* Start = StartOf(ProperSource);
757 Объявляет — const TCHAR* FirstComma = FCString::Strstr( Start, TEXT(",") );
758 Если (!FirstComma)
760   Возвращает false
763 Объявляет — const TCHAR* SecondComma = FCString::Strstr( FirstComma + 1, TEXT(",") );
764 Если (!SecondComma)
766   Возвращает false
769 Объявляет — const TCHAR* ThirdComma = FCString::Strstr( SecondComma + 1, TEXT(",") );
770 Объявляет — const TCHAR* End = EndOf(ProperSource);
771 Если ( ( NULL != ThirdComma ) && !IsStringValidInteger( ThirdComma + 1, End ) )
773   Возвращает false
776 Если ( !IsStringValidInteger( Start, FirstComma ) || !IsStringValidInteger( FirstComma + 1, SecondComma ) || !IsStringValidInteger( SecondComma + 1, ( NULL != ThirdComma ) ? ThirdComma : End ) )
781   Возвращает OutVal.InitFromString(Source)
784 Объявляет — const uint8 Alpha = ( NULL != ThirdComma ) ? (uint8)FCString::Atoi( ThirdComma + 1 ) : 255;
785 Записывает в OutVal значение FColor( (uint8)FCString::Atoi( Start ), (uint8)FCString::Atoi( FirstComma + 1 ), (uint8)FCString::Atoi( SecondComma + 1 ), Alpha )
791 Возвращает true
```

<a id="sym-1199416"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDelayedAutoRegisterDelegate,EDelayedRegisterRunPhase)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FDelayedAutoRegisterDelegate,EDelayedRegisterRunPhase). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1199417"></a>

## GetDelayedAutoRegisterDelegate

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 16 · function

```
FDelayedAutoRegisterDelegate & GetDelayedAutoRegisterDelegate(EDelayedRegisterRunPhase Phase)
```

Границы Ctags · строки 16–20

```
18 Объявляет — static FDelayedAutoRegisterDelegate Singleton[(uint8)EDelayedRegisterRunPhase::NumPhases];
19 Возвращает Singleton[(uint8)Phase]
```

<a id="sym-1199418"></a>

## __anon1d2584fc0102

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 25 · function

```
__anon1d2584fc0102(const EDelayedRegisterRunPhase)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — [RegistrationFunction]
25 Вызывает RegistrationFunction()
```

<a id="sym-1199419"></a>

## FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 22 · function

```
FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase Phase,TFunction<void ()> RegistrationFunction,const bool bRerunOnLiveCodingReload)
```

AST · строки 22–28

```
23 Инициализирует — : FDelayedAutoRegisterHelper( Phase, [RegistrationFunction](const EDelayedRegisterRunPhase) { RegistrationFunction(); }, bRerunOnLiveCodingReload)
27 Пустое тело функции.
```

<a id="sym-1199420"></a>

## FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 30 · function

```
FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase Phase,TFunction<void (const EDelayedRegisterRunPhase)> RegistrationFunction,const bool bRerunOnLiveCodingReload)
```

AST · строки 30–52

```
35 Ветка препроцессора — #if WITH_EDITOR && WITH_LIVE_CODING
37   Если (bRerunOnLiveCodingReload && Phase != EDelayedRegisterRunPhase::LiveCodingReload)
39     Вызывает GetDelayedAutoRegisterDelegate(EDelayedRegisterRunPhase::LiveCodingReload).AddLambda(RegistrationFunction)
44 Если (Phase < EDelayedRegisterRunPhase::NumRunOncePhases && GPhasesAlreadyRun.Contains(Phase))
46   Вызывает RegistrationFunction(Phase)
48 Иначе
50   Вызывает GetDelayedAutoRegisterDelegate(Phase).AddLambda(RegistrationFunction)
```

<a id="sym-1199421"></a>

## __anon1d2584fc0211::LexToString

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 56 · function

```
const TCHAR * __anon1d2584fc0211::LexToString(EDelayedRegisterRunPhase Phase)
```

AST · строки 56–81

```
58 Выбор ветви — switch (Phase)
60   Ветка EDelayedRegisterRunPhase::StartOfEnginePreInit
60     Возвращает TEXT("StartOfEnginePreInit")
61   Ветка EDelayedRegisterRunPhase::FileSystemReady
61     Возвращает TEXT("FileSystemReady")
62   Ветка EDelayedRegisterRunPhase::TaskGraphSystemReady
62     Возвращает TEXT("TaskGraphSystemReady")
63   Ветка EDelayedRegisterRunPhase::StatSystemReady
63     Возвращает TEXT("StatSystemReady")
64   Ветка EDelayedRegisterRunPhase::IniSystemReady
64     Возвращает TEXT("IniSystemReady")
65   Ветка EDelayedRegisterRunPhase::EarliestPossiblePluginsLoaded
65     Возвращает TEXT("EarliestPossiblePluginsLoaded")
66   Ветка EDelayedRegisterRunPhase::PreRHIInit
66     Возвращает TEXT("PreRHIInit")
67   Ветка EDelayedRegisterRunPhase::ShaderTypesReady
67     Возвращает TEXT("ShaderTypesReady")
68   Ветка EDelayedRegisterRunPhase::PreObjectSystemReady
68     Возвращает TEXT("PreObjectSystemReady")
69   Ветка EDelayedRegisterRunPhase::ObjectSystemReady
69     Возвращает TEXT("ObjectSystemReady")
70   Ветка EDelayedRegisterRunPhase::DeviceProfileManagerReady
70     Возвращает TEXT("DeviceProfileManagerReady")
71   Ветка EDelayedRegisterRunPhase::EndOfEngineInit
71     Возвращает TEXT("EndOfEngineInit")
72   Ветка EDelayedRegisterRunPhase::LiveCodingReload
72     Возвращает TEXT("LiveCodingReload")
74   Ветка EDelayedRegisterRunPhase::NumRunOncePhases
75   Ветка EDelayedRegisterRunPhase::NumPhases
75     Возвращает TEXT("UnprintableValue")
77   Ветка default
77     Вызывает checkf(false, TEXT("Add Phase to LexToString(EDelayedRegisterRunPhase) [int value: %d]"), (int)Phase)
77     Выходит из ближайшего цикла или switch — break;
80 Возвращает TEXT("Unknown")
```

<a id="sym-1199422"></a>

## FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 84 · function

```
void FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase RunPhase)
```

AST · строки 84–143

```
86 Объявляет — const bool bIsRunOncePhase = RunPhase < EDelayedRegisterRunPhase::NumRunOncePhases;
87 Если (bIsRunOncePhase)
89   Вызывает checkf(!GPhasesAlreadyRun.Contains(RunPhase), TEXT("Delayed Startup phase %s has already run - it is not expected to be run again!"), LexToString(RunPhase))
92 Вызывает UE_LOGF(LogInit, Log, "Running DelayedAutoRegister Phase %ls", LexToString(RunPhase))
95 Если (RunPhase >= EDelayedRegisterRunPhase::IniSystemReady)
97   Объявляет — EDelayedRegisterRunPhase FirstPhase = RunPhase;
98   Объявляет — EDelayedRegisterRunPhase LastPhase = RunPhase;
101   Если (RunPhase == EDelayedRegisterRunPhase::IniSystemReady)
103     Записывает в FirstPhase значение EDelayedRegisterRunPhase::StartOfEnginePreInit
107   Объявляет — auto LoadModulesFromConfigProperty = [RunPhase](EDelayedRegisterRunPhase IniPhase, const TCHAR* ConfigPropertyName) { TArray<FString> ModuleNames; GConfig->GetArray(ConfigPropertyName, LexToString(IniPhase), ModuleNames, GEngineIni); for (const FString& ModuleName : ModuleNames) { UE_LOGF(LogInit, Verbose, "Auto-loading module %ls during startup phase %ls", *ModuleName, LexToString(RunPhase)); if (FModuleManager::Get().LoadModule(*ModuleName) == nullptr) { UE_LOGF(LogInit, Log, "Failed to auto-load module %ls during startup phase %ls", *ModuleName, LexToString(RunPhase)); } } };
121   Цикл — for (EDelayedRegisterRunPhase IniPhase = FirstPhase; IniPhase <= LastPhase; IniPhase = (EDelayedRegisterRunPhase)((int)IniPhase + 1))
124     Вызывает LoadModulesFromConfigProperty(IniPhase, TEXT("AutoLoadModulesByPhase"))
127     Если (GIsEditor)
129       Вызывает LoadModulesFromConfigProperty(IniPhase, TEXT("AutoLoadModulesByPhase_Editor"))
136 Вызывает GetDelayedAutoRegisterDelegate(RunPhase).Broadcast(RunPhase)
138 Если (bIsRunOncePhase)
140   Вызывает GetDelayedAutoRegisterDelegate(RunPhase).Clear()
141   Вызывает GPhasesAlreadyRun.Add(RunPhase)
```

<a id="sym-1199423"></a>

## FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates::__anon1d2584fc0302

Source/Runtime/Core/Private/Misc/DelayedAutoRegister.cpp, строка 108 · function

```
FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates::__anon1d2584fc0302(EDelayedRegisterRunPhase IniPhase, const TCHAR* ConfigPropertyName)
```

Лямбда AST · строки 108–119

```
107 Захват лямбды — [RunPhase]
109 Объявляет — TArray<FString> ModuleNames;
110 Вызывает GConfig->GetArray(ConfigPropertyName, LexToString(IniPhase), ModuleNames, GEngineIni)
111 Перебор — for (const FString& ModuleName : ModuleNames)
113   Вызывает UE_LOGF(LogInit, Verbose, "Auto-loading module %ls during startup phase %ls", *ModuleName, LexToString(RunPhase))
114   Если (FModuleManager::Get().LoadModule(*ModuleName) == nullptr)
116     Вызывает UE_LOGF(LogInit, Log, "Failed to auto-load module %ls during startup phase %ls", *ModuleName, LexToString(RunPhase))
```

<a id="sym-1199424"></a>

## FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 26 · function

```
FEmbeddedDelegates::FEmbeddedCommunicationParamsDelegate & FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(FName SubsystemName)
```

Возвращает результат NativeToEmbeddedDelegateMap.FindOrAdd с аргументами SubsystemName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–29

```
28 Возвращает NativeToEmbeddedDelegateMap.FindOrAdd(SubsystemName)
```

<a id="sym-1199425"></a>

## FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 32 · function

```
FEmbeddedDelegates::FEmbeddedCommunicationParamsDelegate & FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(FName SubsystemName)
```

Возвращает результат EmbeddedToNativeDelegateMap.FindOrAdd с аргументами SubsystemName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает EmbeddedToNativeDelegateMap.FindOrAdd(SubsystemName)
```

<a id="sym-1199426"></a>

## FEmbeddedDelegates::IsEmbeddedSubsystemAvailable

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 37 · function

```
bool FEmbeddedDelegates::IsEmbeddedSubsystemAvailable(FName SubsystemName)
```

AST · строки 37–42

```
39 Объявляет — FEmbeddedCommunicationParamsDelegate* NativeToEmbeddedDelegate = NativeToEmbeddedDelegateMap.Find(SubsystemName);
41 Возвращает NativeToEmbeddedDelegate && NativeToEmbeddedDelegate->IsBound()
```

<a id="sym-1199427"></a>

## FEmbeddedDelegates::SetNamedObject

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 44 · function

```
void FEmbeddedDelegates::SetNamedObject(const FString & Name,void * Object)
```

AST · строки 44–48

```
46 Объявляет — FScopeLock Lock(&NamedObjectRegistryLock);
47 Вызывает NamedObjectRegistry.Add(Name, Object)
```

<a id="sym-1199428"></a>

## FEmbeddedDelegates::GetNamedObject

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 49 · function

```
void * FEmbeddedDelegates::GetNamedObject(const FString & Name)
```

AST · строки 49–53

```
51 Объявляет — FScopeLock Lock(&NamedObjectRegistryLock);
52 Возвращает NamedObjectRegistry.FindRef(Name)
```

<a id="sym-1199429"></a>

## HasMessagesInQueue

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 67 · function

```
bool HasMessagesInQueue()
```

AST · строки 67–79

```
69 Объявляет — FScopeLock Lock(&GEmbeddedLock);
71 Перебор — for (auto& It : GEmbeddedQueues)
73   Если (!It.IsEmpty())
75     Возвращает true
78 Возвращает false
```

<a id="sym-1199430"></a>

## FEmbeddedCommunication::Init

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 82 · function

```
void FEmbeddedCommunication::Init()
```

AST · строки 82–91

```
84 Ветка препроцессора — #if BUILD_EMBEDDED_APP
85   Объявляет — FScopeLock Lock(&GEmbeddedLock);
86   Записывает в GSleepEvent значение FPlatformProcess::GetSynchEventFromPool(false)
87   Записывает в GTickWithoutSleepCount значение 0
89   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&FEmbeddedCommunication::TickGameThread))
```

<a id="sym-1199431"></a>

## FEmbeddedCommunication::ForceTick

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 93 · function

```
void FEmbeddedCommunication::ForceTick(int ID,float MinTimeSlice,float MaxTimeSlice)
```

AST · строки 93–156

```
95 Ветка препроцессора — #if BUILD_EMBEDDED_APP
96   Если (!HasMessagesInQueue())
98     Вызывает UE_LOGF(LogInit, Display, "###ForceTick %d: no messages", ID)
99     Завершает вызов без значения
102   Ветка препроцессора — #if !UE_BUILD_SHIPPING
104     Объявляет — static bool bParsedOverrides = false;
105     Объявляет — static float OverrideMinTimeSlice = -1.0f;
106     Объявляет — static float OverrideMaxTimeSlice = -1.0f;
107     Если (!bParsedOverrides)
109       Записывает в bParsedOverrides значение true
111       Объявляет — FString Override;
112       Если (FParse::Value(FCommandLine::Get(), TEXT("ForceTickMin="), Override))
114         Записывает в OverrideMinTimeSlice значение FCString::Atoi(*Override)
116       Если (FParse::Value(FCommandLine::Get(), TEXT("ForceTickMax="), Override))
118         Записывает в OverrideMaxTimeSlice значение FCString::Atoi(*Override)
122     Если (OverrideMinTimeSlice >= 0.0f)
124       Записывает в MinTimeSlice значение OverrideMinTimeSlice
126     Если (OverrideMaxTimeSlice >= 0.0f)
128       Записывает в MaxTimeSlice значение OverrideMaxTimeSlice
132   Объявляет — double LastTime = FPlatformTime::Seconds();
133   Объявляет — double EndMin = LastTime + MinTimeSlice;
134   Объявляет — double EndMax = LastTime + MaxTimeSlice;
135   Объявляет — double DeltaTime = 0.01;
137   Объявляет — double Now = FPlatformTime::Seconds();
138   Цикл с условием — while (Now < EndMin || (HasMessagesInQueue() && Now < EndMax))
140     Вызывает UE_LOGF(LogInit, Display, "###ForceTick %d: processing messages...", ID)
142     Вызывает FTSTicker::GetCoreTicker().Tick(Now - LastTime)
143     Вызывает FThreadManager::Get().Tick()
145     Вызывает FPlatformProcess::Sleep(DeltaTime)
148     Записывает в LastTime значение Now
149     Записывает в Now значение FPlatformTime::Seconds()
151   Если (FPlatformTime::Seconds() > EndMax)
153     Вызывает UE_LOGF(LogInit, Display, "  ###ForceTick %d timed out", ID)
```

<a id="sym-1199432"></a>

## FEmbeddedCommunication::KeepAwake

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 158 · function

```
void FEmbeddedCommunication::KeepAwake(FName Requester,bool bNeedsRendering)
```

AST · строки 158–184

```
160 Ветка препроцессора — #if BUILD_EMBEDDED_APP
161   Объявляет — FScopeLock Lock(&GEmbeddedLock);
164   Объявляет — TMap<FName, int>& WakeMap = bNeedsRendering ? GRenderingWakeMap : GTickWakeMap;
167   Объявляет — int* WakeCount = WakeMap.Find(Requester);
168   Если (WakeCount == nullptr)
171     Вызывает checkf((bNeedsRendering ? GRenderingWakeMap : GTickWakeMap).Find(Requester) == nullptr, TEXT("Called KeepAwake with existing Requester (%s) that was previously had different bNeedsRendering (%d)"), *Requester.ToString(), bNeedsRendering)
174     Вызывает WakeMap.Add(Requester, 1)
176   Иначе
178     Операция — (*WakeCount)++
181   Вызывает WakeGameThread()
```

<a id="sym-1199433"></a>

## FEmbeddedCommunication::AllowSleep

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 186 · function

```
void FEmbeddedCommunication::AllowSleep(FName Requester)
```

AST · строки 186–217

```
188 Ветка препроцессора — #if BUILD_EMBEDDED_APP
189   Объявляет — FScopeLock Lock(&GEmbeddedLock);
192   Объявляет — bool bForRendering = true;
193   Объявляет — int* WakeCount = GRenderingWakeMap.Find(Requester);
194   Если (WakeCount == nullptr)
196     Записывает в WakeCount значение GTickWakeMap.Find(Requester)
197     Записывает в bForRendering значение false
200   Если (WakeCount == nullptr)
202     Вызывает checkf(Requester == TEXT("Debug"), TEXT("Called a unmatched non-Debug AllowSleep, Requester = %s"), *Requester.ToString())
203     Завершает вызов без значения
205   Иначе
207     Операция — (*WakeCount)--
210     Если (*WakeCount == 0)
212       Вызывает (bForRendering ? GRenderingWakeMap : GTickWakeMap).Remove(Requester)
```

<a id="sym-1199434"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 221 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBridge,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1199435"></a>

## FEmbeddedCommunication::UELogFatal

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 225 · function

```
void FEmbeddedCommunication::UELogFatal(const TCHAR * String)
```

AST · строки 225–233

```
227 Ветка препроцессора — #if BUILD_EMBEDDED_APP
228   Если (GWarn && UE_LOG_ACTIVE(LogBridge, Fatal))
230     Вызывает GWarn->Log("LogBridge", ELogVerbosity::Fatal, String)
```

<a id="sym-1199436"></a>

## FEmbeddedCommunication::UELogError

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 235 · function

```
void FEmbeddedCommunication::UELogError(const TCHAR * String)
```

AST · строки 235–243

```
237 Ветка препроцессора — #if BUILD_EMBEDDED_APP
238   Если (GWarn && UE_LOG_ACTIVE(LogBridge, Error))
240     Вызывает GWarn->Log("LogBridge", ELogVerbosity::Error, String)
```

<a id="sym-1199437"></a>

## FEmbeddedCommunication::UELogWarning

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 245 · function

```
void FEmbeddedCommunication::UELogWarning(const TCHAR * String)
```

AST · строки 245–253

```
247 Ветка препроцессора — #if BUILD_EMBEDDED_APP
248   Если (GWarn && UE_LOG_ACTIVE(LogBridge, Warning))
250     Вызывает GWarn->Log("LogBridge", ELogVerbosity::Warning, String)
```

<a id="sym-1199438"></a>

## FEmbeddedCommunication::UELogDisplay

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 255 · function

```
void FEmbeddedCommunication::UELogDisplay(const TCHAR * String)
```

AST · строки 255–263

```
257 Ветка препроцессора — #if BUILD_EMBEDDED_APP
258   Если (GLog && UE_LOG_ACTIVE(LogBridge, Display))
260     Вызывает GLog->Log("LogBridge", ELogVerbosity::Display, String)
```

<a id="sym-1199439"></a>

## FEmbeddedCommunication::UELogLog

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 265 · function

```
void FEmbeddedCommunication::UELogLog(const TCHAR * String)
```

AST · строки 265–273

```
267 Ветка препроцессора — #if BUILD_EMBEDDED_APP
268   Если (GLog && UE_LOG_ACTIVE(LogBridge, Log))
270     Вызывает GLog->Log("LogBridge", ELogVerbosity::Log, String)
```

<a id="sym-1199440"></a>

## FEmbeddedCommunication::UELogVerbose

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 275 · function

```
void FEmbeddedCommunication::UELogVerbose(const TCHAR * String)
```

AST · строки 275–283

```
277 Ветка препроцессора — #if BUILD_EMBEDDED_APP
278   Если (GLog && UE_LOG_ACTIVE(LogBridge, Verbose))
280     Вызывает GLog->Log("LogBridge", ELogVerbosity::Verbose, String)
```

<a id="sym-1199441"></a>

## FEmbeddedCommunication::IsAwakeForTicking

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 285 · function

```
bool FEmbeddedCommunication::IsAwakeForTicking()
```

AST · строки 285–294

```
287 Ветка препроцессора — #if BUILD_EMBEDDED_APP
288   Объявляет — FScopeLock Lock(&GEmbeddedLock);
290   Возвращает GRenderingWakeMap.Num() > 0 || GTickWakeMap.Num() > 0
291   Ветка препроцессора — #else
292     Возвращает true
```

<a id="sym-1199442"></a>

## FEmbeddedCommunication::IsAwakeForRendering

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 296 · function

```
bool FEmbeddedCommunication::IsAwakeForRendering()
```

AST · строки 296–304

```
298 Ветка препроцессора — #if BUILD_EMBEDDED_APP
299   Объявляет — FScopeLock Lock(&GEmbeddedLock);
300   Возвращает GRenderingWakeMap.Num() > 0
301   Ветка препроцессора — #else
302     Возвращает true
```

<a id="sym-1199443"></a>

## FEmbeddedCommunication::RunOnGameThread

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 307 · function

```
void FEmbeddedCommunication::RunOnGameThread(int Priority,TFunction<void ()> Lambda)
```

AST · строки 307–323

```
309 Ветка препроцессора — #if BUILD_EMBEDDED_APP
310   Вызывает check(Priority < UE_ARRAY_COUNT(GEmbeddedQueues))
313   Объявляет — FScopeLock Lock(&GEmbeddedLock);
314   Вызывает GEmbeddedQueues[Priority].Enqueue(Lambda)
317   Если (GSleepEvent)
319     Вызывает GSleepEvent->Trigger()
```

<a id="sym-1199444"></a>

## FEmbeddedCommunication::WakeGameThread

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 325 · function

```
void FEmbeddedCommunication::WakeGameThread()
```

AST · строки 325–338

```
327 Ветка препроцессора — #if BUILD_EMBEDDED_APP
331   Записывает в GTickWithoutSleepCount значение 2
333   Если (GSleepEvent)
335     Вызывает GSleepEvent->Trigger()
```

<a id="sym-1199445"></a>

## FEmbeddedCommunication::TickGameThread

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 340 · function

```
bool FEmbeddedCommunication::TickGameThread(float DeltaTime)
```

AST · строки 340–440

```
342 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FEmbeddedCommunication_TickGameThread)
344 Ветка препроцессора — #if BUILD_EMBEDDED_APP
345   Объявляет — bool bEnableTickMultipleFunctors = false;
346   Вызывает GConfig->GetBool(TEXT("EmbeddedCommunication"), TEXT("bEnableTickMultipleFunctors"), bEnableTickMultipleFunctors, GEngineIni)
347   Объявляет — double TickMaxTimeSeconds = 0.1;
348   Если (bEnableTickMultipleFunctors)
350     Вызывает GConfig->GetDouble(TEXT("EmbeddedCommunication"), TEXT("TickMaxTimeSeconds"), TickMaxTimeSeconds, GEngineIni)
353   Объявляет — double TimeSliceEnd = FPlatformTime::Seconds() + TickMaxTimeSeconds;
354   Объявляет — bool bLambdaWasCalled = false;
355   Тело цикла — do
357     Объявляет — TFunction<void()> LambdaToCall;
359     Объявляет — FScopeLock Lock(&GEmbeddedLock);
361     Цикл — for (int Queue = 0; Queue < UE_ARRAY_COUNT(GEmbeddedQueues); Queue++)
363       Если (GEmbeddedQueues[Queue].Dequeue(LambdaToCall))
365         Выходит из ближайшего цикла или switch — break;
370     Если (LambdaToCall)
372       Вызывает LambdaToCall()
373       Записывает в bLambdaWasCalled значение true
375     Иначе
377       Выходит из ближайшего цикла или switch — break;
355   Условие продолжения — (bEnableTickMultipleFunctors && FPlatformTime::Seconds() < TimeSliceEnd)
384   Если (!bLambdaWasCalled && GRenderingWakeMap.Num() == 0 && GTickWakeMap.Num() == 0 && GTickWithoutSleepCount <= 0)
389     Объявляет — double IdleSleepTimeSeconds = 5.0;
390     Вызывает GConfig->GetDouble(TEXT("EmbeddedCommunication"), TEXT("IdleSleepTimeSeconds"), IdleSleepTimeSeconds, GEngineIni)
392     Если (FEmbeddedDelegates::SleepTickDelegate.IsBound())
396       Объявляет — double IdleSleepTickIntervalSeconds = 1.0 / 60;
397       Вызывает GConfig->GetDouble(TEXT("EmbeddedCommunication"), TEXT("IdleSleepTickIntervalSeconds"), IdleSleepTickIntervalSeconds, GEngineIni)
399       Объявляет — bool bWasTriggered = false;
400       Объявляет — double SleepTickTimeSliceEnd = FPlatformTime::Seconds() + IdleSleepTimeSeconds;
401       Тело цикла — do
403         Объявляет — const double PlatformTimeBefore = FPlatformTime::Seconds();
405         Вызывает FEmbeddedDelegates::SleepTickDelegate.Broadcast()
407         Объявляет — const double PlatformTimeNow = FPlatformTime::Seconds();
408         Объявляет — const double TimeSpentInSleepTickDelegate = PlatformTimeNow - PlatformTimeBefore;
409         Объявляет — const double TimeUntilTimeSliceEnd = SleepTickTimeSliceEnd - PlatformTimeNow;
410         Объявляет — const double TimeRemainingThisSleepTickInterval = IdleSleepTickIntervalSeconds - TimeSpentInSleepTickDelegate;
412         Объявляет — const double SleepTimeSeconds = FMath::Min(TimeUntilTimeSliceEnd, TimeRemainingThisSleepTickInterval);
414         Если (SleepTimeSeconds > 0.0)
416           Вызывает UE_LOGF(LogInit, VeryVerbose, "FEmbeddedCommunication Sleeping GameThread for %ls seconds...", *FString::SanitizeFloat(SleepTimeSeconds))
417           Объявляет — const uint32 SleepTimeMilliseconds = 1000 * SleepTimeSeconds;
418           Записывает в bWasTriggered значение GSleepEvent->Wait(SleepTimeMilliseconds)
419           Вызывает UE_LOGF(LogInit, VeryVerbose, "FEmbeddedCommunication Woke up. Reason=[%ls]", bWasTriggered ? TEXT("Triggered") : TEXT("TimedOut"))
401       Условие продолжения — (!bWasTriggered && FPlatformTime::Seconds() < SleepTickTimeSliceEnd)
424     Иначе
427       Вызывает UE_LOGF(LogInit, VeryVerbose, "FEmbeddedCommunication Sleeping GameThread for %ls seconds...", *FString::SanitizeFloat(IdleSleepTimeSeconds))
428       Объявляет — const uint32 IdleSleepTimeMilliseconds = 1000 * IdleSleepTimeSeconds;
429       Объявляет — bool bWasTriggered = GSleepEvent->Wait(IdleSleepTimeMilliseconds);
430       Вызывает UE_LOGF(LogInit, VeryVerbose, "FEmbeddedCommunication Woke up. Reason=[%ls]", bWasTriggered ? TEXT("Triggered") : TEXT("TimedOut"))
433   Если (GTickWithoutSleepCount > 0)
435     Операция — --GTickWithoutSleepCount
439 Возвращает true
```

<a id="sym-1199446"></a>

## FEmbeddedCommunication::GetDebugInfo

Source/Runtime/Core/Private/Misc/EmbeddedCommunication.cpp, строка 443 · function

```
FString FEmbeddedCommunication::GetDebugInfo()
```

AST · строки 443–463

```
445 Ветка препроцессора — #if BUILD_EMBEDDED_APP
446   Объявляет — FScopeLock Lock(&GEmbeddedLock);
448   Объявляет — FString Str;
449   Перебор — for (auto It : GRenderingWakeMap)
451     Обновляет Str операцией += с FString::Printf(TEXT("%s:%d "), *It.Key.ToString(), It.Value)
453   Обновляет Str операцией += с ("|")
454   Перебор — for (auto It : GTickWakeMap)
456     Обновляет Str операцией += с FString::Printf(TEXT("%s:%d "), *It.Key.ToString(), It.Value)
458   Возвращает Str
460   Ветка препроцессора — #else
461     Возвращает TEXT("---")
```

<a id="sym-1199447"></a>

## UE::FEncryptionKeyManager::FEncryptionKeyManager

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 10 · function

```
UE::FEncryptionKeyManager::FEncryptionKeyManager()
```

AST · строки 10–24

```
12 Если (FCoreDelegates::GetPakEncryptionKeyDelegate().IsBound())
14   Объявляет — FAES::FAESKey Key;
15   Вызывает FCoreDelegates::GetPakEncryptionKeyDelegate().Execute(Key.Key)
17   Если (Key.IsValid())
19     Вызывает AddKey(FGuid(), Key)
23 Вызывает FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate().AddRaw(this, &FEncryptionKeyManager::AddKey)
```

<a id="sym-1199448"></a>

## UE::FEncryptionKeyManager::~FEncryptionKeyManager

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 26 · function

```
UE::FEncryptionKeyManager::~FEncryptionKeyManager()
```

AST · строки 26–29

```
28 Вызывает FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate().RemoveAll(this)
```

<a id="sym-1199449"></a>

## UE::FEncryptionKeyManager::ContainsKey

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 31 · function

```
bool UE::FEncryptionKeyManager::ContainsKey(const FGuid & Id) const
```

AST · строки 31–35

```
33 Объявляет — TUniqueLock Lock(Mutex);
34 Возвращает Keys.Contains(Id)
```

<a id="sym-1199450"></a>

## UE::FEncryptionKeyManager::AddKey

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 37 · function

```
void UE::FEncryptionKeyManager::AddKey(const FGuid & Id,const FAES::FAESKey & Key)
```

AST · строки 37–54

```
39 Объявляет — bool bAdded = false;
41 Объявляет — TUniqueLock Lock(Mutex);
43 Если (!Keys.Contains(Id))
45   Вызывает Keys.Add(Id, Key)
46   Записывает в bAdded значение true
50 Если (bAdded && KeyAdded.IsBound())
52   Вызывает KeyAdded.Broadcast(Id, Key)
```

<a id="sym-1199451"></a>

## UE::FEncryptionKeyManager::TryGetKey

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 56 · function

```
bool UE::FEncryptionKeyManager::TryGetKey(const FGuid & Id,FAES::FAESKey & OutKey) const
```

AST · строки 56–66

```
58 Объявляет — TUniqueLock Lock(Mutex);
59 Если (const FAES::FAESKey* Key = Keys.Find(Id))
61   Записывает в OutKey значение *Key
62   Возвращает true
65 Возвращает false
```

<a id="sym-1199452"></a>

## UE::FEncryptionKeyManager::GetAllKeys

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 68 · function

```
TMap<FGuid,FAES::FAESKey> UE::FEncryptionKeyManager::GetAllKeys() const
```

AST · строки 68–72

```
70 Объявляет — TUniqueLock Lock(Mutex);
71 Возвращает Keys
```

<a id="sym-1199453"></a>

## UE::FEncryptionKeyManager::Get

Source/Runtime/Core/Private/Misc/EncryptionKeyManager.cpp, строка 74 · function

```
FEncryptionKeyManager & UE::FEncryptionKeyManager::Get()
```

Границы Ctags · строки 74–78

```
76 Объявляет — static FEncryptionKeyManager Mgr;
77 Возвращает Mgr
```

<a id="sym-1199454"></a>

## FEngineBuildSettings::IsInternalBuild

Source/Runtime/Core/Private/Misc/EngineBuildSettings.cpp, строка 9 · function

```
bool FEngineBuildSettings::IsInternalBuild()
```

AST · строки 9–13

```
11 Объявляет — static bool bIsInternalBuild = FPaths::FileExists( FPaths::EngineDir() / TEXT("Restricted/NotForLicensees/Build/EpicInternal.txt") );
12 Возвращает bIsInternalBuild
```

<a id="sym-1199455"></a>

## FEngineBuildSettings::IsPerforceBuild

Source/Runtime/Core/Private/Misc/EngineBuildSettings.cpp, строка 16 · function

```
bool FEngineBuildSettings::IsPerforceBuild()
```

AST · строки 16–20

```
18 Объявляет — static bool bIsPerforceBuild = FPaths::FileExists(FPaths::EngineDir() / TEXT("Build/PerforceBuild.txt"));
19 Возвращает bIsPerforceBuild
```

<a id="sym-1199456"></a>

## FEngineBuildSettings::IsSourceDistribution

Source/Runtime/Core/Private/Misc/EngineBuildSettings.cpp, строка 23 · function

```
bool FEngineBuildSettings::IsSourceDistribution()
```

AST · строки 23–26

```
25 Возвращает IsSourceDistribution( FPaths::RootDir() )
```

<a id="sym-1199457"></a>

## FEngineBuildSettings::IsSourceDistribution

Source/Runtime/Core/Private/Misc/EngineBuildSettings.cpp, строка 29 · function

```
bool FEngineBuildSettings::IsSourceDistribution(const FString & RootDir)
```

AST · строки 29–33

```
31 Объявляет — static bool bIsSourceDistribution = FPaths::FileExists(RootDir / TEXT("Engine/Build/SourceDistribution.txt"));
32 Возвращает bIsSourceDistribution
```

<a id="sym-1199458"></a>

## FEngineVersionBase::FEngineVersionBase

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 26 · function

```
FEngineVersionBase::FEngineVersionBase(uint16 InMajor,uint16 InMinor,uint16 InPatch,uint32 InChangelist)
```

AST · строки 26–32

```
27 Инициализирует — : Major(InMajor) , Minor(InMinor) , Patch(InPatch) , Changelist(InChangelist)
31 Пустое тело функции.
```

<a id="sym-1199459"></a>

## FEngineVersionBase::GetChangelist

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 34 · function

```
uint32 FEngineVersionBase::GetChangelist() const
```

AST · строки 34–38

```
37 Возвращает Changelist & (uint32)0x7fffffffU
```

<a id="sym-1199460"></a>

## FEngineVersionBase::IsLicenseeVersion

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 40 · function

```
bool FEngineVersionBase::IsLicenseeVersion() const
```

AST · строки 40–44

```
43 Возвращает (Changelist & (uint32)0x80000000U) != 0
```

<a id="sym-1199461"></a>

## FEngineVersionBase::IsEmpty

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 46 · function

```
bool FEngineVersionBase::IsEmpty() const
```

AST · строки 46–49

```
48 Возвращает Major == 0 && Minor == 0 && Patch == 0
```

<a id="sym-1199462"></a>

## FEngineVersionBase::HasChangelist

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 51 · function

```
bool FEngineVersionBase::HasChangelist() const
```

AST · строки 51–54

```
53 Возвращает GetChangelist() != 0
```

<a id="sym-1199463"></a>

## FEngineVersionBase::GetNewest

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 56 · function

```
EVersionComparison FEngineVersionBase::GetNewest(const FEngineVersionBase & First,const FEngineVersionBase & Second,EVersionComponent * OutComponent)
```

AST · строки 56–91

```
58 Объявляет — EVersionComponent LocalComponent = EVersionComponent::Minor;
59 Объявляет — EVersionComponent& Component = OutComponent ? *OutComponent : LocalComponent;
62 Если (First.GetMajor() != Second.GetMajor())
64   Записывает в Component значение EVersionComponent::Major
65   Возвращает (First.GetMajor() > Second.GetMajor()) ? EVersionComparison::First : EVersionComparison::Second
69 Если (First.GetMinor() != Second.GetMinor())
71   Записывает в Component значение EVersionComponent::Minor
72   Возвращает (First.GetMinor() > Second.GetMinor()) ? EVersionComparison::First : EVersionComparison::Second
76 Если (First.GetPatch() != Second.GetPatch())
78   Записывает в Component значение EVersionComponent::Patch
79   Возвращает (First.GetPatch() > Second.GetPatch()) ? EVersionComparison::First : EVersionComparison::Second
83 Если (First.IsLicenseeVersion() == Second.IsLicenseeVersion() && First.HasChangelist() && Second.HasChangelist() && First.GetChangelist() != Second.GetChangelist())
85   Записывает в Component значение EVersionComponent::Changelist
86   Возвращает (First.GetChangelist() > Second.GetChangelist()) ? EVersionComparison::First : EVersionComparison::Second
90 Возвращает EVersionComparison::Neither
```

<a id="sym-1199464"></a>

## FEngineVersionBase::EncodeLicenseeChangelist

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 93 · function

```
uint32 FEngineVersionBase::EncodeLicenseeChangelist(uint32 Changelist)
```

AST · строки 93–96

```
95 Возвращает Changelist | 0x80000000
```

<a id="sym-1199465"></a>

## FEngineVersion::FEngineVersion

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 99 · function

```
FEngineVersion::FEngineVersion(uint16 InMajor,uint16 InMinor,uint16 InPatch,uint32 InChangelist,const FString & InBranch)
```

Передаёт управление Set с аргументами InMajor, InMinor, InPatch, InChangelist, InBranch. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Set(InMajor, InMinor, InPatch, InChangelist, InBranch)
```

<a id="sym-1199466"></a>

## FEngineVersion::Set

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 104 · function

```
void FEngineVersion::Set(uint16 InMajor,uint16 InMinor,uint16 InPatch,uint32 InChangelist,const FString & InBranch)
```

AST · строки 104–111

```
106 Записывает в Major значение InMajor
107 Записывает в Minor значение InMinor
108 Записывает в Patch значение InPatch
109 Записывает в Changelist значение InChangelist
110 Записывает в Branch значение InBranch
```

<a id="sym-1199467"></a>

## FEngineVersion::Empty

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 113 · function

```
void FEngineVersion::Empty()
```

AST · строки 113–116

```
115 Вызывает Set(0, 0, 0, 0, FString())
```

<a id="sym-1199468"></a>

## FEngineVersion::ExactMatch

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 118 · function

```
bool FEngineVersion::ExactMatch(const FEngineVersion & Other) const
```

AST · строки 118–121

```
120 Возвращает Major == Other.Major && Minor == Other.Minor && Patch == Other.Patch && Changelist == Other.Changelist && Branch == Other.Branch
```

<a id="sym-1199469"></a>

## FEngineVersion::IsCompatibleWith

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 123 · function

```
bool FEngineVersion::IsCompatibleWith(const FEngineVersionBase & Other) const
```

AST · строки 123–138

```
126 Если (!HasChangelist() || !Other.HasChangelist())
128   Возвращает true
130 Иначе
132   Объявляет — EVersionComponent ConflictingComponent = EVersionComponent::Minor;
133   Объявляет — EVersionComparison CompareResult = FEngineVersion::GetNewest(*this, Other, &ConflictingComponent);
135   Объявляет — const bool bIsCompatible = (CompareResult != EVersionComparison::Second) || (GSkipChangelistCompatibilityVersionCheck && ConflictingComponent == EVersionComponent::Changelist);
136   Возвращает bIsCompatible
```

<a id="sym-1199470"></a>

## FEngineVersion::ToString

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 140 · function

```
FString FEngineVersion::ToString(EVersionComponent LastComponent) const
```

AST · строки 140–160

```
142 Объявляет — FString Result = FString::Printf(TEXT("%u"), Major);
143 Если (LastComponent >= EVersionComponent::Minor)
145   Обновляет Result операцией += с FString::Printf(TEXT(".%u"), Minor)
146   Если (LastComponent >= EVersionComponent::Patch)
148     Обновляет Result операцией += с FString::Printf(TEXT(".%u"), Patch)
149     Если (LastComponent >= EVersionComponent::Changelist)
151       Обновляет Result операцией += с FString::Printf(TEXT("-%u"), GetChangelist())
152       Если (LastComponent >= EVersionComponent::Branch && Branch.Len() > 0)
154         Обновляет Result операцией += с FString::Printf(TEXT("+%s"), *Branch)
159 Возвращает Result
```

<a id="sym-1199471"></a>

## FEngineVersion::Parse

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 162 · function

```
bool FEngineVersion::Parse(const FString & Text,FEngineVersion & OutVersion)
```

AST · строки 162–197

```
164 Объявляет — TCHAR *End;
167 Объявляет — uint64 Major = FCString::Strtoui64(*Text, &End, 10);
168 Если (Major > MAX_uint16 || *(End++) != '.')
168   Возвращает false
170 Объявляет — uint64 Minor = FCString::Strtoui64(End, &End, 10);
171 Если (Minor > MAX_uint16 || *(End++) != '.')
171   Возвращает false
173 Объявляет — uint64 Patch = FCString::Strtoui64(End, &End, 10);
174 Если (Patch > MAX_uint16)
174   Возвращает false
177 Объявляет — uint64 Changelist = 0;
178 Если (*End == '-')
180   Операция — End++
181   Записывает в Changelist значение FCString::Strtoui64(End, &End, 10)
182   Если (Changelist > MAX_uint32)
182     Возвращает false
186 Объявляет — FString Branch;
187 Если (*End == '+')
189   Операция — End++
191   Записывает в Branch значение FString(End)
195 Вызывает OutVersion.Set((uint16)Major, (uint16)Minor, (uint16)Patch, (uint32)Changelist, Branch)
196 Возвращает true
```

<a id="sym-1199472"></a>

## FGlobalEngineVersions::FGlobalEngineVersions

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 204 · function

```
FGlobalEngineVersions::FGlobalEngineVersions()
```

AST · строки 204–209

```
205 Инициализирует — : Current(ENGINE_MAJOR_VERSION, ENGINE_MINOR_VERSION, ENGINE_PATCH_VERSION, BuildSettings::GetCurrentChangelist() | (BuildSettings::IsLicenseeVersion() ? (1U << 31) : 0), BuildSettings::GetBranchName()) , CompatibleWith(ENGINE_MAJOR_VERSION, ENGINE_MINOR_VERSION, (BuildSettings::IsLicenseeVersion() ? ENGINE_PATCH_VERSION : 0), BuildSettings::GetCompatibleChangelist() | (BuildSettings::IsLicenseeVersion() ? (1U << 31) : 0), BuildSettings::GetBranchName())
209 Пустое тело функции.
```

<a id="sym-1199473"></a>

## FEngineVersion::Current

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 212 · function

```
const FEngineVersion & FEngineVersion::Current()
```

Границы Ctags · строки 212–215

```
214 Возвращает TLazySingleton<FGlobalEngineVersions>::Get().Current
```

<a id="sym-1199474"></a>

## FEngineVersion::CompatibleWith

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 217 · function

```
const FEngineVersion & FEngineVersion::CompatibleWith()
```

Границы Ctags · строки 217–220

```
219 Возвращает TLazySingleton<FGlobalEngineVersions>::Get().CompatibleWith
```

<a id="sym-1199475"></a>

## FEngineVersion::TearDown

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 222 · function

```
void FEngineVersion::TearDown()
```

AST · строки 222–225

```
224 Вызывает TLazySingleton<FGlobalEngineVersions>::TearDown()
```

<a id="sym-1199476"></a>

## FEngineVersion::GetBranchDescriptor

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 227 · function

```
const FString & FEngineVersion::GetBranchDescriptor() const
```

Границы Ctags · строки 227–230

```
229 Возвращает Branch
```

<a id="sym-1199477"></a>

## operator <<

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 232 · function

```
void operator <<(FArchive & Ar,FEngineVersion & Version)
```

AST · строки 232–235

```
234 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Version
```

<a id="sym-1199478"></a>

## operator <<

Source/Runtime/Core/Private/Misc/EngineVersion.cpp, строка 237 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FEngineVersion & Version)
```

AST · строки 237–263

```
239 Объявляет — FArchive& BaseArchive = Slot.GetUnderlyingArchive();
240 Если (BaseArchive.IsTextFormat())
242   Если (BaseArchive.IsLoading())
244     Объявляет — FString VersionString;
245     Операция — Slot << VersionString
246     Вызывает FEngineVersion::Parse(VersionString, Version)
248   Иначе
250     Объявляет — FString VersionString = Version.ToString();
251     Операция — Slot << VersionString
254 Иначе
256   Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
257   Операция — Record << SA_VALUE(TEXT("Major"), Version.Major)
258   Операция — Record << SA_VALUE(TEXT("Minor"), Version.Minor)
259   Операция — Record << SA_VALUE(TEXT("Patch"), Version.Patch)
260   Операция — Record << SA_VALUE(TEXT("Changelist"), Version.Changelist)
261   Операция — Record << SA_VALUE(TEXT("Branch"), Version.Branch)
```

<a id="sym-1199479"></a>

## FSafeRecyclableEvent::FSafeRecyclableEvent

Source/Runtime/Core/Private/Misc/EventPool.h, строка 20 · function

```
FSafeRecyclableEvent::FSafeRecyclableEvent(FEvent * InInnerEvent)
```

AST · строки 20–23

```
21 Инициализирует — : InnerEvent(InInnerEvent)
22 Пустое тело функции.
```

<a id="sym-1199480"></a>

## FSafeRecyclableEvent::~FSafeRecyclableEvent

Source/Runtime/Core/Private/Misc/EventPool.h, строка 25 · function

```
FSafeRecyclableEvent::~FSafeRecyclableEvent()
```

Выполняет присваивание InnerEvent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в InnerEvent значение nullptr
```

<a id="sym-1199481"></a>

## FSafeRecyclableEvent::Create

Source/Runtime/Core/Private/Misc/EventPool.h, строка 30 · function

```
bool FSafeRecyclableEvent::Create(bool bIsManualReset=false)
```

AST с фрагментами · строки 30–35

```
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return InnerEvent->Create(bIsManualReset);
34 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1199482"></a>

## FSafeRecyclableEvent::IsManualReset

Source/Runtime/Core/Private/Misc/EventPool.h, строка 37 · function

```
bool FSafeRecyclableEvent::IsManualReset()
```

Возвращает результат InnerEvent->IsManualReset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает InnerEvent->IsManualReset()
```

<a id="sym-1199483"></a>

## FSafeRecyclableEvent::Trigger

Source/Runtime/Core/Private/Misc/EventPool.h, строка 42 · function

```
void FSafeRecyclableEvent::Trigger()
```

Передаёт управление InnerEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает InnerEvent->Trigger()
```

<a id="sym-1199484"></a>

## FSafeRecyclableEvent::Reset

Source/Runtime/Core/Private/Misc/EventPool.h, строка 47 · function

```
void FSafeRecyclableEvent::Reset()
```

Передаёт управление InnerEvent->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InnerEvent->Reset()
```

<a id="sym-1199485"></a>

## FSafeRecyclableEvent::Wait

Source/Runtime/Core/Private/Misc/EventPool.h, строка 52 · function

```
bool FSafeRecyclableEvent::Wait(uint32 WaitTime,const bool bIgnoreThreadIdleStats=false)
```

Возвращает результат InnerEvent->Wait с аргументами WaitTime, bIgnoreThreadIdleStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает InnerEvent->Wait(WaitTime, bIgnoreThreadIdleStats)
```

<a id="sym-1199486"></a>

## TEventPool::~TEventPool

Source/Runtime/Core/Private/Misc/EventPool.h, строка 75 · function

```
TEventPool::~TEventPool()
```

Передаёт управление EmptyPool без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает EmptyPool()
```

<a id="sym-1199487"></a>

## TEventPool::GetEventFromPool

Source/Runtime/Core/Private/Misc/EventPool.h, строка 87 · function

```
FEvent * TEventPool::GetEventFromPool()
```

AST · строки 87–90

```
89 Возвращает new FSafeRecyclableEvent(GetRawEvent())
```

<a id="sym-1199488"></a>

## TEventPool::ReturnToPool

Source/Runtime/Core/Private/Misc/EventPool.h, строка 98 · function

```
void TEventPool::ReturnToPool(FEvent * Event)
```

AST · строки 98–110

```
100 Вызывает check(Event)
101 Вызывает check(Event->IsManualReset() == (PoolType == EEventMode::ManualReset))
103 Объявляет — FSafeRecyclableEvent* SafeEvent = (FSafeRecyclableEvent*)Event;
104 Объявляет — FEvent* InnerEvent = SafeEvent->InnerEvent;
108 Операция — delete SafeEvent
109 Вызывает ReturnRawEvent(InnerEvent)
```

<a id="sym-1199489"></a>

## TEventPool::EmptyPool

Source/Runtime/Core/Private/Misc/EventPool.h, строка 112 · function

```
void TEventPool::EmptyPool()
```

AST · строки 112–120

```
114 Ветка препроцессора — #if USE_EVENT_POOLING
115   Цикл с условием — while (FEvent* Event = Pool.Pop())
117     Операция — delete Event
```

<a id="sym-1199490"></a>

## TEventPool::GetRawEvent

Source/Runtime/Core/Private/Misc/EventPool.h, строка 127 · function

```
FEvent * TEventPool::GetRawEvent()
```

AST с фрагментами · строки 127–148

```
129 Фрагмент с неоднозначным синтаксисом — FEvent* Event =
130 Ветка препроцессора — #if USE_EVENT_POOLING
131   Вызывает Pool.Pop()
132   Ветка препроцессора — #else
133     Операция — nullptr
136 Если (Event == nullptr)
138   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Event = FPlatformProcess::CreateSynchEvent(PoolType == EEventMode::ManualReset);
140   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
143 Вызывает check(Event)
145 Вызывает Event->AdvanceStats()
147 Возвращает Event
```

<a id="sym-1199491"></a>

## TEventPool::ReturnRawEvent

Source/Runtime/Core/Private/Misc/EventPool.h, строка 154 · function

```
void TEventPool::ReturnRawEvent(FEvent * Event)
```

AST · строки 154–164

```
156 Вызывает check(Event)
158 Ветка препроцессора — #if USE_EVENT_POOLING
159   Вызывает Event->Reset()
160   Вызывает Pool.Push(Event)
161   Ветка препроцессора — #else
162     Операция — delete Event
```

<a id="sym-1199492"></a>

## FExec::~FExec

Source/Runtime/Core/Private/Misc/Exec.cpp, строка 8 · function

```
FExec::~FExec()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1199493"></a>

## FExec::Exec

Source/Runtime/Core/Private/Misc/Exec.cpp, строка 13 · function

```
bool FExec::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ALLOW_EXEC_COMMANDS
```

AST · строки 13–28

```
15 Объявляет — bool bExecSuccess = false;
17 Ветка препроцессора — #if UE_ALLOW_EXEC_EDITOR
18   Записывает в bExecSuccess значение bExecSuccess || Exec_Editor( InWorld, Cmd, Ar )
21 Ветка препроцессора — #if UE_ALLOW_EXEC_DEV
22   Записывает в bExecSuccess значение bExecSuccess || Exec_Dev( InWorld, Cmd, Ar )
25 Записывает в bExecSuccess значение bExecSuccess || Exec_Runtime( InWorld, Cmd, Ar )
27 Возвращает bExecSuccess
```

<a id="sym-1199494"></a>

## FExec::Exec

Source/Runtime/Core/Private/Misc/Exec.cpp, строка 30 · function

```
bool FExec::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ALLOW_EXEC_COMMANDS → #else // UE_ALLOW_EXEC_COMMANDS
```

Возвращает результат Exec с аргументами  InWorld, Cmd . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Exec( InWorld, Cmd )
```

<a id="sym-1199495"></a>

## FExec::Exec

Source/Runtime/Core/Private/Misc/Exec.cpp, строка 35 · function

```
bool FExec::Exec(UWorld * InWorld,const TCHAR * Cmd)
```

AST · строки 35–41

```
37 Вызывает ensure(false)
38 Вызывает FCoreDelegates::OnDisallowedExecCommandCalled.Broadcast( Cmd )
40 Возвращает false
```

<a id="sym-1199496"></a>

## TTokenStream::TTokenStream

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 15 · function

```
TTokenStream::TTokenStream(const CharType * In)
```

AST · строки 15–20

```
16 Инициализирует — : Start(In) , End(Start + TCString<CharType>::Strlen(Start)) , ReadPos(In)
19 Пустое тело функции.
```

<a id="sym-1199497"></a>

## TTokenStream::IsReadPosValid

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 23 · function

```
bool TTokenStream::IsReadPosValid(const CharType * InPos,int32 MinNumChars) const
```

AST · строки 23–26

```
25 Возвращает InPos >= Start && InPos <= End - MinNumChars
```

<a id="sym-1199498"></a>

## TTokenStream::PeekChar

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 29 · function

```
CharType TTokenStream::PeekChar(int32 Offset) const
```

AST · строки 29–37

```
31 Если (ReadPos + Offset < End)
33   Возвращает *(ReadPos + Offset)
36 Возвращает CHARTEXT(CharType, '\0')
```

<a id="sym-1199499"></a>

## TTokenStream::CharsRemaining

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 40 · function

```
int32 TTokenStream::CharsRemaining() const
```

Возвращает результат UE_PTRDIFF_TO_INT32 с аргументами End - ReadPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UE_PTRDIFF_TO_INT32(End - ReadPos)
```

<a id="sym-1199500"></a>

## TTokenStream::IsEmpty

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 46 · function

```
bool TTokenStream::IsEmpty() const
```

Результат определяет оператор == для левого операнда ReadPos и правого операнда End.

AST · строки 46–49

```
48 Возвращает ReadPos == End
```

<a id="sym-1199501"></a>

## TTokenStream::GetPosition

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 52 · function

```
int32 TTokenStream::GetPosition() const
```

Возвращает результат UE_PTRDIFF_TO_INT32 с аргументами ReadPos - Start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UE_PTRDIFF_TO_INT32(ReadPos - Start)
```

<a id="sym-1199502"></a>

## TTokenStream::GetErrorContext

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 58 · function

```
FString TTokenStream::GetErrorContext() const
```

AST · строки 58–82

```
60 Объявляет — const CharType* StartPos = ReadPos;
61 Объявляет — const CharType* EndPos = StartPos;
64 Цикл с условием — while (TChar<CharType>::IsWhitespace(*EndPos))
66   Операция — EndPos++
70 Цикл с условием — while (!TChar<CharType>::IsWhitespace(*EndPos) && *EndPos != '\0')
72   Операция — EndPos++
75 Объявляет — static const int32 MaxChars = 32;
76 Объявляет — FString Context = FString::ConstructFromPtrSize(StartPos, FMath::Min(int32(EndPos - StartPos), MaxChars));
77 Если (EndPos - StartPos > MaxChars)
79   Обновляет Context операцией += с TEXT("...")
81 Возвращает Context
```

<a id="sym-1199503"></a>

## TTokenStream::ParseToken

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 86 · function

```
TOptional<TStringToken<CharType>> TTokenStream::ParseToken(TFunctionRef<EParseState (CharType)> Pred,TStringToken<CharType> * Accumulate) const
```

AST · строки 86–129

```
88 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
90 Если (!IsReadPosValid(OptReadPos))
92   Возвращает {}
95 Объявляет — TStringToken<CharType> Token(OptReadPos, 0, UE_PTRDIFF_TO_INT32(OptReadPos - Start));
97 Цикл с условием — while (Token.GetTokenEndPos() != End)
99   Объявляет — const EParseState State = Pred(*Token.GetTokenEndPos());
101   Если (State == EParseState::Cancel)
103     Возвращает {}
106   Если (State == EParseState::Continue || State == EParseState::StopAfter)
109     Операция — ++Token.TokenEnd
112   Если (State == EParseState::StopAfter || State == EParseState::StopBefore)
115     Выходит из ближайшего цикла или switch — break;
119 Если (Token.IsValid())
121   Если (Accumulate)
123     Вызывает Accumulate->Accumulate(Token)
125   Возвращает Token
128 Возвращает {}
```

<a id="sym-1199504"></a>

## TTokenStream::ParseSymbol

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 132 · function

```
TOptional<TStringToken<CharType>> TTokenStream::ParseSymbol(TStringToken<CharType> * Accumulate) const
```

AST · строки 132–150

```
134 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
136 Если (!IsReadPosValid(OptReadPos))
138   Возвращает {}
141 Объявляет — TStringToken<CharType> Token(OptReadPos, 0, UE_PTRDIFF_TO_INT32(OptReadPos - Start));
142 Операция — ++Token.TokenEnd
144 Если (Accumulate)
146   Вызывает Accumulate->Accumulate(Token)
149 Возвращает Token
```

<a id="sym-1199505"></a>

## TTokenStream::ParseSymbol

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 153 · function

```
TOptional<TStringToken<CharType>> TTokenStream::ParseSymbol(CharType Symbol,TStringToken<CharType> * Accumulate) const
```

AST · строки 153–177

```
155 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
157 Если (!IsReadPosValid(OptReadPos))
159   Возвращает {}
162 Объявляет — TStringToken<CharType> Token(OptReadPos, 0, UE_PTRDIFF_TO_INT32(OptReadPos - Start));
164 Если (*Token.TokenEnd == Symbol)
166   Операция — ++Token.TokenEnd
168   Если (Accumulate)
170     Вызывает Accumulate->Accumulate(Token)
173   Возвращает Token
176 Возвращает {}
```

<a id="sym-1199506"></a>

## TTokenStream::ParseToken

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 180 · function

```
TOptional<TStringToken<CharType>> TTokenStream::ParseToken(const CharType * Symbol,TStringToken<CharType> * Accumulate) const
```

AST · строки 180–210

```
182 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
184 Объявляет — const int32 Len = TCString<CharType>::Strlen(Symbol);
185 Если (!IsReadPosValid(OptReadPos, Len))
187   Возвращает {}
190 Если (*OptReadPos != *Symbol)
192   Возвращает {}
195 Объявляет — TStringToken<CharType> Token(OptReadPos, 0, UE_PTRDIFF_TO_INT32(OptReadPos - Start));
197 Если (TCString<CharType>::Strncmp(Token.GetTokenEndPos(), Symbol, Len) == 0)
199   Обновляет Token.TokenEnd операцией += с Len
201   Если (Accumulate)
203     Вызывает Accumulate->Accumulate(Token)
206   Возвращает Token
209 Возвращает {}
```

<a id="sym-1199507"></a>

## TTokenStream::ParseTokenIgnoreCase

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 213 · function

```
TOptional<TStringToken<CharType>> TTokenStream::ParseTokenIgnoreCase(const CharType * Symbol,TStringToken<CharType> * Accumulate) const
```

AST · строки 213–238

```
215 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
217 Объявляет — const int32 Len = TCString<CharType>::Strlen(Symbol);
218 Если (!IsReadPosValid(OptReadPos, Len))
220   Возвращает {}
223 Объявляет — TStringToken<CharType> Token(OptReadPos, 0, UE_PTRDIFF_TO_INT32(OptReadPos - Start));
225 Если (TCString<CharType>::Strnicmp(OptReadPos, Symbol, Len) == 0)
227   Обновляет Token.TokenEnd операцией += с Len
229   Если (Accumulate)
231     Вызывает Accumulate->Accumulate(Token)
234   Возвращает Token
237 Возвращает {}
```

<a id="sym-1199508"></a>

## TTokenStream::ParseWhitespace

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 241 · function

```
TOptional<TStringToken<CharType>> TTokenStream::ParseWhitespace(TStringToken<CharType> * Accumulate) const
```

AST · строки 241–251

```
243 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
245 Если (IsReadPosValid(OptReadPos))
247   Возвращает ParseToken([](CharType InC){ return TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore; }, Accumulate)
250 Возвращает {}
```

<a id="sym-1199509"></a>

## TTokenStream::ParseWhitespace::__anon661321a30102

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 247 · function

```
TTokenStream::ParseWhitespace::__anon661321a30102(CharType InC)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Возвращает TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore
```

<a id="sym-1199510"></a>

## TTokenStream::GenerateToken

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 254 · function

```
TOptional<TStringToken<CharType>> TTokenStream::GenerateToken(int32 NumChars,TStringToken<CharType> * Accumulate) const
```

AST · строки 254–270

```
256 Объявляет — const CharType* OptReadPos = Accumulate ? Accumulate->GetTokenEndPos() : ReadPos;
258 Если (IsReadPosValid(OptReadPos, NumChars))
260   Объявляет — TStringToken<CharType> Token(OptReadPos, 0, UE_PTRDIFF_TO_INT32(OptReadPos - Start));
261   Обновляет Token.TokenEnd операцией += с NumChars
262   Если (Accumulate)
264     Вызывает Accumulate->Accumulate(Token)
266   Возвращает Token
269 Возвращает {}
```

<a id="sym-1199511"></a>

## TTokenStream::SetReadPos

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 273 · function

```
void TTokenStream::SetReadPos(const TStringToken<CharType> & Token)
```

AST · строки 273–279

```
275 Если (ensure(IsReadPosValid(Token.TokenEnd, 0)))
277   Записывает в ReadPos значение Token.TokenEnd
```

<a id="sym-1199512"></a>

## TExpressionTokenConsumer::TExpressionTokenConsumer

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 282 · function

```
TExpressionTokenConsumer::TExpressionTokenConsumer(const CharType * InExpression)
```

AST · строки 282–285

```
283 Инициализирует — : Stream(InExpression)
284 Пустое тело функции.
```

<a id="sym-1199513"></a>

## TExpressionTokenConsumer::Extract

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 288 · function

```
TArray<TExpressionToken<CharType>> TExpressionTokenConsumer::Extract()
```

AST · строки 288–293

```
290 Объявляет — TArray<TExpressionToken<CharType>> Swapped;
291 Вызывает Swap(Swapped, Tokens)
292 Возвращает Swapped
```

<a id="sym-1199514"></a>

## TExpressionTokenConsumer::Add

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 296 · function

```
void TExpressionTokenConsumer::Add(const TStringToken<CharType> & SourceToken,FExpressionNode && Node)
```

AST · строки 296–300

```
298 Вызывает Stream.SetReadPos(SourceToken)
299 Вызывает Tokens.Emplace(SourceToken, MoveTemp(Node))
```

<a id="sym-1199515"></a>

## TExpressionTokenConsumer::GetStream

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 303 · function

```
TTokenStream<CharType> & TExpressionTokenConsumer::GetStream()
```

Границы Ctags · строки 303–306

```
305 Возвращает Stream
```

<a id="sym-1199516"></a>

## TTokenDefinitions::IgnoreWhitespace

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 309 · function

```
void TTokenDefinitions::IgnoreWhitespace()
```

Выполняет присваивание bIgnoreWhitespace из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в bIgnoreWhitespace значение true
```

<a id="sym-1199517"></a>

## TTokenDefinitions::DefineToken

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 315 · function

```
void TTokenDefinitions::DefineToken(TFunction<TExpressionDefinition<CharType>> && Definition)
```

AST · строки 315–318

```
317 Вызывает Definitions.Emplace(MoveTemp(Definition))
```

<a id="sym-1199518"></a>

## TTokenDefinitions::DoesIgnoreWhitespace

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 321 · function

```
bool TTokenDefinitions::DoesIgnoreWhitespace()
```

AST · строки 321–324

```
323 Возвращает bIgnoreWhitespace
```

<a id="sym-1199519"></a>

## TTokenDefinitions::ConsumeToken

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 327 · function

```
TOptional<FExpressionError> TTokenDefinitions::ConsumeToken(TExpressionTokenConsumer<CharType> & Consumer) const
```

AST · строки 327–370

```
329 Объявляет — auto& Stream = Consumer.GetStream();
332 Если (bIgnoreWhitespace)
334   Объявляет — TOptional<TStringToken<CharType>> Whitespace = Stream.ParseWhitespace();
335   Если (Whitespace.IsSet())
337     Вызывает Stream.SetReadPos(Whitespace.GetValue())
341 Если (Stream.IsEmpty())
344   Возвращает {}
347 Объявляет — const auto* Pos = Stream.GetRead();
350 Перебор — for (const auto& Def : Definitions)
353   Объявляет — auto Error = Def(Consumer);
354   Если (Error.IsSet())
356     Возвращает Error
359   Иначе
359     Если (Stream.GetRead() != Pos)
361       Возвращает {}
366 Объявляет — FFormatOrderedArguments Args;
367 Вызывает Args.Add(FText::FromString(Consumer.GetStream().GetErrorContext()))
368 Вызывает Args.Add(Consumer.GetStream().GetPosition())
369 Возвращает FExpressionError(FText::Format(LOCTEXT("LexicalError", "Unrecognized token '{0}' at character {1}"), Args))
```

<a id="sym-1199520"></a>

## TTokenDefinitions::ConsumeTokens

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 373 · function

```
TOptional<FExpressionError> TTokenDefinitions::ConsumeTokens(TExpressionTokenConsumer<CharType> & Consumer) const
```

AST · строки 373–386

```
375 Объявляет — auto& Stream = Consumer.GetStream();
376 Цикл с условием — while(!Stream.IsEmpty())
378   Объявляет — auto Error = ConsumeToken(Consumer);
379   Если (Error.IsSet())
381     Возвращает Error
385 Возвращает {}
```

<a id="sym-1199521"></a>

## FExpressionNode::~FExpressionNode

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 388 · function

```
FExpressionNode::~FExpressionNode()
```

AST · строки 388–394

```
390 Если (auto* Data = GetData())
392   Вызывает Data->~IExpressionNodeStorage()
```

<a id="sym-1199522"></a>

## FExpressionNode::FExpressionNode

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 396 · function

```
FExpressionNode::FExpressionNode(FExpressionNode && In)
```

AST · строки 396–399

```
398 Записывает в *this значение MoveTemp(In)
```

<a id="sym-1199523"></a>

## FExpressionNode::operator =

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 401 · function

```
FExpressionNode & FExpressionNode::operator =(FExpressionNode && In)
```

Границы Ctags · строки 401–428

```
403 Если (TypeId == In.TypeId && TypeId.IsValid())
406   Вызывает In.GetData()->MoveAssign(InlineBytes)
408 Иначе
411   Если (auto* ThisData = GetData())
413     Вызывает ThisData->~IExpressionNodeStorage()
416   Записывает в TypeId значение In.TypeId
417   Если (auto* SrcData = In.GetData())
419     Вызывает SrcData->Reseat(InlineBytes)
422     Записывает в In.TypeId значение FGuid()
423     Вызывает SrcData->~IExpressionNodeStorage()
427 Возвращает *this
```

<a id="sym-1199524"></a>

## FExpressionNode::GetTypeId

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 430 · function

```
const FGuid & FExpressionNode::GetTypeId() const
```

Границы Ctags · строки 430–433

```
432 Возвращает TypeId
```

<a id="sym-1199525"></a>

## FExpressionNode::GetData

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 435 · function

```
Impl::IExpressionNodeStorage * FExpressionNode::GetData()
```

AST · строки 435–438

```
437 Возвращает TypeId.IsValid() ? reinterpret_cast<Impl::IExpressionNodeStorage*>(InlineBytes) : nullptr
```

<a id="sym-1199526"></a>

## FExpressionNode::GetData

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 440 · function

```
const Impl::IExpressionNodeStorage * FExpressionNode::GetData() const
```

AST · строки 440–443

```
442 Возвращает TypeId.IsValid() ? reinterpret_cast<const Impl::IExpressionNodeStorage*>(InlineBytes) : nullptr
```

<a id="sym-1199527"></a>

## FExpressionNode::Copy

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 445 · function

```
FExpressionNode FExpressionNode::Copy() const
```

AST · строки 445–452

```
447 Если (const auto* Data = GetData())
449   Возвращает Data->Copy()
451 Возвращает FExpressionNode()
```

<a id="sym-1199528"></a>

## FExpressionGrammar::GetGrouping

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 454 · function

```
const FGuid * FExpressionGrammar::GetGrouping(const FGuid & TypeId) const
```

Возвращает результат Groupings.Find с аргументами TypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает Groupings.Find(TypeId)
```

<a id="sym-1199529"></a>

## FExpressionGrammar::HasPreUnaryOperator

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 459 · function

```
bool FExpressionGrammar::HasPreUnaryOperator(const FGuid & InTypeId) const
```

Возвращает результат PreUnaryOperators.Contains с аргументами InTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает PreUnaryOperators.Contains(InTypeId)
```

<a id="sym-1199530"></a>

## FExpressionGrammar::HasPostUnaryOperator

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 464 · function

```
bool FExpressionGrammar::HasPostUnaryOperator(const FGuid & InTypeId) const
```

Возвращает результат PostUnaryOperators.Contains с аргументами InTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает PostUnaryOperators.Contains(InTypeId)
```

<a id="sym-1199531"></a>

## FExpressionGrammar::GetBinaryOperatorDefParameters

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 469 · function

```
const FOpParameters * FExpressionGrammar::GetBinaryOperatorDefParameters(const FGuid & InTypeId) const
```

Возвращает результат BinaryOperators.Find с аргументами InTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает BinaryOperators.Find(InTypeId)
```

<a id="sym-1199532"></a>

## TExpressionCompiler::TExpressionCompiler

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 477 · function

```
TExpressionCompiler::TExpressionCompiler(const FExpressionGrammar & InGrammar,TArray<TExpressionToken<CharType>> & InTokens)
```

AST · строки 477–483

```
478 Инициализирует — : Grammar(InGrammar) , Tokens(InTokens)
481 Записывает в CurrentTokenIndex значение 0
482 Вызывает Commands.Reserve(Tokens.Num())
```

<a id="sym-1199533"></a>

## TExpressionCompiler::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 485 · function

```
TValueOrError<TArray<TCompiledToken<CharType>>,FExpressionError> TExpressionCompiler::Compile()
```

AST · строки 485–493

```
487 Объявляет — auto Error = CompileGroup(nullptr, nullptr);
488 Если (Error.IsSet())
490   Возвращает MakeError(Error.GetValue())
492 Возвращает MakeValue(MoveTemp(Commands))
```

<a id="sym-1199534"></a>

## TExpressionCompiler::FWrappedOperator::FWrappedOperator

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 497 · function

```
TExpressionCompiler::FWrappedOperator::FWrappedOperator(TCompiledToken<CharType> InToken,int32 InPrecedence=0,int32 InShortCircuitIndex=INDEX_NONE)
```

AST · строки 497–502

```
498 Инициализирует — : Token(MoveTemp(InToken)) , Precedence(InPrecedence) , ShortCircuitIndex(InShortCircuitIndex)
501 Пустое тело функции.
```

<a id="sym-1199535"></a>

## TExpressionCompiler::FWrappedOperator::FWrappedOperator

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 504 · function

```
TExpressionCompiler::FWrappedOperator::FWrappedOperator(FWrappedOperator && In)
```

AST · строки 504–508

```
505 Инициализирует — : Token(MoveTemp(In.Token)) , Precedence(In.Precedence)
507 Пустое тело функции.
```

<a id="sym-1199536"></a>

## TExpressionCompiler::FWrappedOperator::operator =

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 510 · function

```
FWrappedOperator & TExpressionCompiler::FWrappedOperator::operator =(FWrappedOperator && In)
```

Границы Ctags · строки 510–515

```
512 Записывает в Token значение MoveTemp(In.Token)
513 Записывает в Precedence значение In.Precedence
514 Возвращает *this
```

<a id="sym-1199537"></a>

## TExpressionCompiler::FWrappedOperator::Steal

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 517 · function

```
TCompiledToken<CharType> TExpressionCompiler::FWrappedOperator::Steal()
```

Возвращает результат MoveTemp с аргументами Token. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает MoveTemp(Token)
```

<a id="sym-1199538"></a>

## TExpressionCompiler::CompileGroup

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 527 · function

```
TOptional<FExpressionError> TExpressionCompiler::CompileGroup(const TExpressionToken<CharType> * GroupStart,const FGuid * StopAt)
```

AST · строки 527–676

```
529 Операция — enum class EState { PreUnary, PostUnary, Binary }
531 Объявляет — TArray<FWrappedOperator> OperatorStack;
532 Вызывает OperatorStack.Reserve(Tokens.Num() - CurrentTokenIndex)
534 Объявляет — auto PopOperator = [&] { int32 ShortCircuitIndex = OperatorStack.Last().ShortCircuitIndex; Commands.Add(OperatorStack.Pop(EAllowShrinking::No).Steal()); if (ShortCircuitIndex != INDEX_NONE) { Commands[ShortCircuitIndex].ShortCircuitIndex = Commands.Num() - 1; } };
545 Объявляет — bool bFoundEndOfGroup = StopAt == nullptr;
548 Объявляет — EState State = EState::PreUnary;
549 Цикл — for (; CurrentTokenIndex < Tokens.Num(); ++CurrentTokenIndex)
551   Объявляет — auto& Token = Tokens[CurrentTokenIndex];
552   Объявляет — const auto& TypeId = Token.Node.GetTypeId();
554   Если (const FGuid* GroupingEnd = Grammar.GetGrouping(TypeId))
557     Операция — CurrentTokenIndex++
560     Объявляет — auto Error = CompileGroup(&Token, GroupingEnd);
562     Если (Error.IsSet())
564       Возвращает Error
567     Записывает в State значение EState::PostUnary
569   Иначе
569     Если (StopAt && TypeId == *StopAt)
572       Записывает в bFoundEndOfGroup значение true
573       Выходит из ближайшего цикла или switch — break;
575     Иначе
575       Если (State == EState::PreUnary)
577         Если (Grammar.HasPreUnaryOperator(TypeId))
580           Вызывает OperatorStack.Emplace(TCompiledToken<CharType>(TCompiledToken<CharType>::PreUnaryOperator, MoveTemp(Token)))
582         Иначе
582           Если (Grammar.GetBinaryOperatorDefParameters(TypeId))
584             Возвращает FExpressionError(FText::Format(LOCTEXT("SyntaxError_NoBinaryOperand", "Syntax error: No operand specified for operator '{0}'"), FText::FromString(Token.Context.GetString())))
586           Иначе
586             Если (Grammar.HasPostUnaryOperator(TypeId))
589               Записывает в State значение EState::PostUnary
592               Цикл с условием — while (OperatorStack.Num() > 0 && OperatorStack.Last().Precedence <= 0)
594                 Вызывает PopOperator()
598               Вызывает OperatorStack.Emplace(TCompiledToken<CharType>(TCompiledToken<CharType>::PostUnaryOperator, MoveTemp(Token)))
600             Иначе
603               Вызывает Commands.Add(TCompiledToken<CharType>(TCompiledToken<CharType>::Operand, MoveTemp(Token)))
604               Записывает в State значение EState::PostUnary
607       Иначе
607         Если (State == EState::PostUnary)
609           Если (Grammar.HasPostUnaryOperator(TypeId))
612             Цикл с условием — while (OperatorStack.Num() > 0 && OperatorStack.Last().Precedence <= 0)
614               Вызывает PopOperator()
618             Вызывает OperatorStack.Emplace(TCompiledToken<CharType>(TCompiledToken<CharType>::PostUnaryOperator, MoveTemp(Token)))
620           Иначе
623             Если (const FOpParameters* OpParms = Grammar.GetBinaryOperatorDefParameters(TypeId))
625               Объявляет — auto CheckPrecedence = [OpParms](int32 LastPrec, int32 Prec) { return (OpParms->Associativity == EAssociativity::LeftToRight ? (LastPrec <= Prec) : (LastPrec < Prec)); };
631               Цикл с условием — while (OperatorStack.Num() > 0 && CheckPrecedence(OperatorStack.Last().Precedence, OpParms->Precedence))
633                 Вызывает PopOperator()
636               Объявляет — int32 ShortCircuitIndex = INDEX_NONE;
637               Если (OpParms->bCanShortCircuit)
639                 Вызывает Commands.Add(TCompiledToken<CharType>(TCompiledToken<CharType>::ShortCircuit, TExpressionToken<CharType>(Token.Context, Token.Node.Copy()), Commands.Num()))
640                 Записывает в ShortCircuitIndex значение Commands.Num() - 1
644               Вызывает OperatorStack.Emplace(TCompiledToken<CharType>(TCompiledToken<CharType>::BinaryOperator, MoveTemp(Token)), OpParms->Precedence, ShortCircuitIndex)
647               Записывает в State значение EState::PreUnary
649             Иначе
653               Вызывает Commands.Add(TCompiledToken<CharType>(TCompiledToken<CharType>::Operand, MoveTemp(Token)))
654               Записывает в State значение EState::PreUnary
660 Если (!bFoundEndOfGroup)
662   Возвращает FExpressionError(FText::Format(LOCTEXT("SyntaxError_UnmatchedGroup", "Syntax error: Reached end of expression before matching end of group '{0}' at line {1}:{2}"), FText::FromString(GroupStart->Context.GetString()), FText::AsNumber(GroupStart->Context.GetLineNumber()), FText::AsNumber(GroupStart->Context.GetCharacterIndex()) ))
670 Цикл с условием — while (OperatorStack.Num() > 0)
672   Вызывает PopOperator()
675 Возвращает {}
```

<a id="sym-1199539"></a>

## TExpressionCompiler::CompileGroup::__anon661321a30202

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 535 · function

```
TExpressionCompiler::CompileGroup::__anon661321a30202
```

Лямбда AST · строки 535–543

```
534 Захват лямбды — [&]
536 Объявляет — int32 ShortCircuitIndex = OperatorStack.Last().ShortCircuitIndex;
538 Вызывает Commands.Add(OperatorStack.Pop(EAllowShrinking::No).Steal())
539 Если (ShortCircuitIndex != INDEX_NONE)
541   Записывает в Commands[ShortCircuitIndex].ShortCircuitIndex значение Commands.Num() - 1
```

<a id="sym-1199540"></a>

## TExpressionCompiler::CompileGroup::__anon661321a30302

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 626 · function

```
TExpressionCompiler::CompileGroup::__anon661321a30302(int32 LastPrec, int32 Prec)
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [OpParms]
627 Возвращает (OpParms->Associativity == EAssociativity::LeftToRight ? (LastPrec <= Prec) : (LastPrec < Prec))
```

<a id="sym-1199541"></a>

## ExpressionParser::Lex

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 695 · function

```
TLexResultType<CharType> ExpressionParser::Lex(const CharType * InExpression,const TTokenDefinitions<CharType> & TokenDefinitions)
```

AST · строки 695–706

```
697 Объявляет — TExpressionTokenConsumer<CharType> TokenConsumer(InExpression);
699 Объявляет — TOptional<FExpressionError> Error = TokenDefinitions.ConsumeTokens(TokenConsumer);
700 Если (Error.IsSet())
702   Возвращает MakeError(Error.GetValue())
705 Возвращает MakeValue(TokenConsumer.Extract())
```

<a id="sym-1199542"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 709 · function

```
TCompileResultType<CharType> ExpressionParser::Compile(const CharType * InExpression,const TTokenDefinitions<CharType> & InTokenDefinitions,const FExpressionGrammar & InGrammar)
```

AST · строки 709–719

```
711 Объявляет — TValueOrError<TArray<TExpressionToken<CharType>>, FExpressionError> Result = Lex(InExpression, InTokenDefinitions);
713 Если (!Result.IsValid())
715   Возвращает MakeError(Result.GetError())
718 Возвращает Compile(MoveTemp(Result.GetValue()), InGrammar)
```

<a id="sym-1199543"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 722 · function

```
TCompileResultType<CharType> ExpressionParser::Compile(TArray<TExpressionToken<CharType>> InTokens,const FExpressionGrammar & InGrammar)
```

AST · строки 722–725

```
724 Возвращает TExpressionCompiler<CharType>(InGrammar, InTokens).Compile()
```

<a id="sym-1199544"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 728 · function

```
FExpressionResult ExpressionParser::Evaluate(const CharType * InExpression,const TTokenDefinitions<CharType> & InTokenDefinitions,const FExpressionGrammar & InGrammar,const TIOperatorEvaluationEnvironment<CharType> & InEnvironment)
```

AST · строки 728–738

```
730 Объявляет — TValueOrError<TArray<TCompiledToken<CharType>>, FExpressionError> CompilationResult = Compile(InExpression, InTokenDefinitions, InGrammar);
732 Если (!CompilationResult.IsValid())
734   Возвращает MakeError(CompilationResult.GetError())
737 Возвращает Evaluate(CompilationResult.GetValue(), InEnvironment)
```

<a id="sym-1199545"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 741 · function

```
FExpressionResult ExpressionParser::Evaluate(const TArray<TCompiledToken<CharType>> & CompiledTokens,const TIOperatorEvaluationEnvironment<CharType> & InEnvironment)
```

AST · строки 741–850

```
746 Объявляет — TArray<TExpressionToken<CharType>> RuntimeGeneratedTokens;
747 Объявляет — TArray<int32> OperandStack;
750 Объявляет — auto GetToken = [&](int32 Index) -> const TExpressionToken<CharType>& { if (Index < CompiledTokens.Num()) { return CompiledTokens[Index]; } return RuntimeGeneratedTokens[Index - CompiledTokens.Num()]; };
760 Объявляет — auto AddToken = [&](TExpressionToken<CharType>&& In) -> int32 { auto Index = CompiledTokens.Num() + RuntimeGeneratedTokens.Num(); RuntimeGeneratedTokens.Emplace(MoveTemp(In)); return Index; };
767 Цикл — for (int32 Index = 0; Index < CompiledTokens.Num(); ++Index)
769   Объявляет — const auto& Token = CompiledTokens[Index];
771   Выбор ветви — switch(Token.Type)
773     Ветка TCompiledToken<CharType>::Benign
774       Переходит к следующей итерации — continue;
776     Ветка TCompiledToken<CharType>::Operand
777       Вызывает OperandStack.Push(Index)
778       Переходит к следующей итерации — continue;
780     Ветка TCompiledToken<CharType>::ShortCircuit
781       Если (OperandStack.Num() >= 1 && Token.ShortCircuitIndex.IsSet() && InEnvironment.ShouldShortCircuit(Token, GetToken(OperandStack.Last())))
783         Записывает в Index значение Token.ShortCircuitIndex.GetValue()
785       Переходит к следующей итерации — continue;
787     Ветка TCompiledToken<CharType>::BinaryOperator
788       Если (OperandStack.Num() >= 2)
791         Объявляет — const auto& R = GetToken(OperandStack.Pop());
792         Объявляет — const auto& L = GetToken(OperandStack.Pop());
794         Объявляет — auto OpResult = InEnvironment.ExecBinary(Token, L, R);
795         Если (OpResult.IsValid())
798           Вызывает OperandStack.Push(AddToken(TExpressionToken<CharType>(L.Context, MoveTemp(OpResult.GetValue()))))
800         Иначе
802           Возвращает MakeError(OpResult.GetError())
805       Иначе
807         Объявляет — FFormatOrderedArguments Args;
808         Вызывает Args.Add(FText::FromString(Token.Context.GetString()))
809         Возвращает MakeError(FText::Format(LOCTEXT("SyntaxError_NotEnoughOperandsBinary", "Not enough operands for binary operator {0}"), Args))
811       Выходит из ближайшего цикла или switch — break;
813     Ветка TCompiledToken<CharType>::PostUnaryOperator
814     Ветка TCompiledToken<CharType>::PreUnaryOperator
816       Если (OperandStack.Num() >= 1)
818         Объявляет — const auto& Operand = GetToken(OperandStack.Pop());
820         Объявляет — FExpressionResult OpResult = (Token.Type == TCompiledToken<CharType>::PreUnaryOperator) ? InEnvironment.ExecPreUnary(Token, Operand) : InEnvironment.ExecPostUnary(Token, Operand);
824         Если (OpResult.IsValid())
827           Вызывает OperandStack.Push(AddToken(TExpressionToken<CharType>(Operand.Context, MoveTemp(OpResult.GetValue()))))
829         Иначе
831           Возвращает MakeError(OpResult.GetError())
834       Иначе
836         Объявляет — FFormatOrderedArguments Args;
837         Вызывает Args.Add(FText::FromString(Token.Context.GetString()))
838         Возвращает MakeError(FText::Format(LOCTEXT("SyntaxError_NoUnaryOperand", "No operand for unary operator {0}"), Args))
840       Выходит из ближайшего цикла или switch — break;
844 Если (OperandStack.Num() == 1)
846   Возвращает MakeValue(GetToken(OperandStack[0]).Node.Copy())
849 Возвращает MakeError(LOCTEXT("SyntaxError_InvalidExpression", "Could not evaluate expression"))
```

<a id="sym-1199546"></a>

## ExpressionParser::Evaluate::__anon661321a30402

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 750 · function

```
const TExpressionToken<CharType> & ExpressionParser::Evaluate::__anon661321a30402(int32 Index)
```

Лямбда AST · строки 750–757

```
750 Захват лямбды — [&]
751 Если (Index < CompiledTokens.Num())
753   Возвращает CompiledTokens[Index]
756 Возвращает RuntimeGeneratedTokens[Index - CompiledTokens.Num()]
```

<a id="sym-1199547"></a>

## ExpressionParser::Evaluate::__anon661321a30502

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 760 · function

```
int32 ExpressionParser::Evaluate::__anon661321a30502(TExpressionToken<CharType>&& In)
```

Лямбда AST · строки 760–764

```
760 Захват лямбды — [&]
761 Объявляет — auto Index = CompiledTokens.Num() + RuntimeGeneratedTokens.Num();
762 Вызывает RuntimeGeneratedTokens.Emplace(MoveTemp(In))
763 Возвращает Index
```

<a id="sym-1199548"></a>

## ExpressionParser::Lex

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 852 · prototype

```
TLexResultType ExpressionParser::Lex(const ANSICHAR * InExpression,const TTokenDefinitions<ANSICHAR> & TokenDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199549"></a>

## ExpressionParser::Lex

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 853 · prototype

```
TLexResultType ExpressionParser::Lex(const UTF8CHAR * InExpression,const TTokenDefinitions<UTF8CHAR> & TokenDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199550"></a>

## ExpressionParser::Lex

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 854 · prototype

```
TLexResultType ExpressionParser::Lex(const WIDECHAR * InExpression,const TTokenDefinitions<WIDECHAR> & TokenDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199551"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 856 · prototype

```
TCompileResultType ExpressionParser::Compile(const ANSICHAR * InExpression,const TTokenDefinitions<ANSICHAR> & TokenDefinitions,const FExpressionGrammar & InGrammar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199552"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 857 · prototype

```
TCompileResultType ExpressionParser::Compile(const UTF8CHAR * InExpression,const TTokenDefinitions<UTF8CHAR> & TokenDefinitions,const FExpressionGrammar & InGrammar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199553"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 858 · prototype

```
TCompileResultType ExpressionParser::Compile(const WIDECHAR * InExpression,const TTokenDefinitions<WIDECHAR> & TokenDefinitions,const FExpressionGrammar & InGrammar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199554"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 860 · prototype

```
TCompileResultType ExpressionParser::Compile(TArray<TExpressionToken<ANSICHAR>> InTokens,const FExpressionGrammar & InGrammar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199555"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 861 · prototype

```
TCompileResultType ExpressionParser::Compile(TArray<TExpressionToken<UTF8CHAR>> InTokens,const FExpressionGrammar & InGrammar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199556"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 862 · prototype

```
TCompileResultType ExpressionParser::Compile(TArray<TExpressionToken<WIDECHAR>> InTokens,const FExpressionGrammar & InGrammar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1199557"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 864 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const ANSICHAR * InExpression,const TTokenDefinitions<ANSICHAR> & InTokenDefinitions,const FExpressionGrammar & InGrammar,const TIOperatorEvaluationEnvironment<ANSICHAR> & InEnvironment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-1200.md#sym-1199569)

<a id="sym-1199558"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 865 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const UTF8CHAR * InExpression,const TTokenDefinitions<UTF8CHAR> & InTokenDefinitions,const FExpressionGrammar & InGrammar,const TIOperatorEvaluationEnvironment<UTF8CHAR> & InEnvironment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-1200.md#sym-1199569)

<a id="sym-1199559"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 866 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const WIDECHAR * InExpression,const TTokenDefinitions<WIDECHAR> & InTokenDefinitions,const FExpressionGrammar & InGrammar,const TIOperatorEvaluationEnvironment<WIDECHAR> & InEnvironment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-1200.md#sym-1199569)

<a id="sym-1199560"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 868 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const TArray<TCompiledToken<ANSICHAR>> & CompiledTokens,const TIOperatorEvaluationEnvironment<ANSICHAR> & InEnvironment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-1200.md#sym-1199569)

<a id="sym-1199561"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 869 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const TArray<TCompiledToken<UTF8CHAR>> & CompiledTokens,const TIOperatorEvaluationEnvironment<UTF8CHAR> & InEnvironment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-1200.md#sym-1199569)

<a id="sym-1199562"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 870 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const TArray<TCompiledToken<WIDECHAR>> & CompiledTokens,const TIOperatorEvaluationEnvironment<WIDECHAR> & InEnvironment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-1200.md#sym-1199569)

<a id="sym-1199563"></a>

## Tests::FMoveableType::FMoveableType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 901 · function

```
Tests::FMoveableType::FMoveableType(int32 InId)
```

AST · строки 901–905

```
902 Инициализирует — : Id(InId), bOwnsLeak(true)
904 Операция — ++*LeakCount
```

<a id="sym-1199564"></a>

## Tests::FMoveableType::FMoveableType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 907 · function

```
Tests::FMoveableType::FMoveableType(FMoveableType && In)
```

AST · строки 907–907

```
907 Инициализирует — : Id(-1), bOwnsLeak(false)
907 Записывает в *this значение MoveTemp(In)
```

<a id="sym-1199565"></a>

## Tests::FMoveableType::operator =

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 908 · function

```
FMoveableType & Tests::FMoveableType::operator =(FMoveableType && In)
```

Границы Ctags · строки 908–923

```
910 Если (bOwnsLeak)
912   Записывает в bOwnsLeak значение false
913   Операция — --*LeakCount
916 Записывает в Id значение In.Id
917 Записывает в In.Id значение -1
919 Записывает в bOwnsLeak значение In.bOwnsLeak
921 Записывает в In.bOwnsLeak значение false
922 Возвращает *this
```

<a id="sym-1199566"></a>

## Tests::FMoveableType::FMoveableType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 925 · function

```
Tests::FMoveableType::FMoveableType(const FMoveableType & In)
```

AST · строки 925–925

```
925 Инициализирует — : Id(-1), bOwnsLeak(false)
925 Записывает в *this значение In
```

<a id="sym-1199567"></a>

## Tests::FMoveableType::operator =

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 926 · function

```
const FMoveableType & Tests::FMoveableType::operator =(const FMoveableType & In)
```

Границы Ctags · строки 926–940

```
928 Объявляет — const bool bDidOwnLeak = bOwnsLeak;
929 Записывает в bOwnsLeak значение In.bOwnsLeak
931 Если (bOwnsLeak && !bDidOwnLeak)
933   Операция — ++*LeakCount
935 Иначе
935   Если (!bOwnsLeak && bDidOwnLeak)
937     Операция — --*LeakCount
939 Возвращает *this
```

<a id="sym-1199568"></a>

## Tests::FMoveableType::~FMoveableType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 942 · function

```
Tests::FMoveableType::~FMoveableType()
```

AST · строки 942–948

```
944 Если (bOwnsLeak)
946   Операция — --*LeakCount
```

<a id="sym-1199569"></a>

## Tests::TestWithType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 957 · function

```
bool Tests::TestWithType(FAutomationTestBase * Test)
```

AST · строки 957–1023

```
959 Объявляет — int32 NumLeaks = 0;
963 Объявляет — TGuardValue<int32*> LeakCounter(T::LeakCount, &NumLeaks);
965 Объявляет — FExpressionNode Original(T(1));
966 Объявляет — FExpressionNode New = MoveTemp(Original);
968 Объявляет — int32 ResultingId = New.Cast<T>()->Id;
969 Если (ResultingId != 1)
971   Вызывает Test->AddError(FString::Printf(TEXT("Expression node move operator did not operate correctly. Expected moved-to state to be 1, it's actually %d."), ResultingId))
972   Возвращает false
976 Записывает в Original значение FExpressionNode(T(1))
977 Записывает в New значение MoveTemp(Original)
979 Записывает в ResultingId значение New.Cast<T>()->Id
980 Если (ResultingId != 1)
982   Вызывает Test->AddError(FString::Printf(TEXT("Expression node move operator did not operate correctly. Expected moved-to state to be 1, it's actually %d."), ResultingId))
983   Возвращает false
987 Объявляет — FTokenDefinitions TokenDefs;
988 Объявляет — FExpressionGrammar Grammar;
989 Объявляет — FOperatorJumpTable JumpTable;
992 Вызывает TokenDefs.DefineToken([](FExpressionTokenConsumer& Consumer){ auto Token = Consumer.GetStream().GenerateToken(1); if (Token.IsSet()) { switch(Consumer.GetStream().PeekChar()) { case 'a': Consumer.Add(Token.GetValue(), T(1)); break; case '+': Consumer.Add(Token.GetValue(), FOperator()); break; } } return TOptional<FExpressionError>(); })
1005 Вызывает Grammar.DefinePreUnaryOperator<FOperator>()
1006 Вызывает Grammar.DefineBinaryOperator<FOperator>(1)
1008 Вызывает JumpTable.MapPreUnary<FOperator>([](const T& A) { return T(A.Id); })
1009 Вызывает JumpTable.MapBinary<FOperator>([](const T& A, const T& B) { return T(A.Id); })
1011 Вызывает ExpressionParser::Evaluate(TEXT("+a"), TokenDefs, Grammar, JumpTable)
1012 Вызывает ExpressionParser::Evaluate(TEXT("a+a"), TokenDefs, Grammar, JumpTable)
1013 Вызывает ExpressionParser::Evaluate(TEXT("+a++a"), TokenDefs, Grammar, JumpTable)
1016 Если (NumLeaks != 0)
1018   Вызывает Test->AddError(FString::Printf(TEXT("Expression node did not call wrapped type's destructors correctly. Potentially resulted in %d leaks."), NumLeaks))
1019   Возвращает false
1022 Возвращает true
```

<a id="sym-1199570"></a>

## Tests::TestWithType::__anon661321a30602

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 992 · function

```
Tests::TestWithType::__anon661321a30602(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 992–1003

```
992 Захват лямбды — []
993 Объявляет — auto Token = Consumer.GetStream().GenerateToken(1);
994 Если (Token.IsSet())
996   Выбор ветви — switch(Consumer.GetStream().PeekChar())
998     Ветка 'a'
998       Вызывает Consumer.Add(Token.GetValue(), T(1))
998       Выходит из ближайшего цикла или switch — break;
999     Ветка '+'
999       Вызывает Consumer.Add(Token.GetValue(), FOperator())
999       Выходит из ближайшего цикла или switch — break;
1002 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1199571"></a>

## Tests::TestWithType::__anon661321a30702

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1008 · function

```
Tests::TestWithType::__anon661321a30702(const T& A)
```

Лямбда AST · строки 1008–1008

```
1008 Захват лямбды — []
1008 Возвращает T(A.Id)
```

<a id="sym-1199572"></a>

## Tests::TestWithType::__anon661321a30802

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1009 · function

```
Tests::TestWithType::__anon661321a30802(const T& A, const T& B)
```

Лямбда AST · строки 1009–1009

```
1009 Захват лямбды — []
1009 Возвращает T(A.Id)
```

<a id="sym-1199573"></a>

## Tests::FExpressionParserMoveableTypes::RunTest

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1026 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FExpressionParserMoveableTypes,"System.Core.Expression Parser.Moveable Types",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool Tests::FExpressionParserMoveableTypes::RunTest(const FString & Parameters)
```

AST · строки 1026–1029

```
1028 Возвращает TestWithType<FMoveableType>(this)
```

<a id="sym-1199574"></a>

## Tests::FHugeType::FHugeType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1033 · function

```
Tests::FHugeType::FHugeType(int32 InId)
```

AST · строки 1033–1033

```
1033 Инициализирует — : FMoveableType(InId)
1033 Пустое тело функции.
```

<a id="sym-1199575"></a>

## Tests::FHugeType::FHugeType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1034 · function

```
Tests::FHugeType::FHugeType(FHugeType && In)
```

AST · строки 1034–1034

```
1034 Инициализирует — : FMoveableType(MoveTemp(In))
1034 Пустое тело функции.
```

<a id="sym-1199576"></a>

## Tests::FHugeType::FHugeType

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1035 · function

```
Tests::FHugeType::FHugeType(const FHugeType & In)
```

AST · строки 1035–1035

```
1035 Инициализирует — : FMoveableType(In)
1035 Пустое тело функции.
```

<a id="sym-1199577"></a>

## Tests::FHugeType::operator =

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1037 · function

```
FHugeType & Tests::FHugeType::operator =(FHugeType && In)
```

Границы Ctags · строки 1037–1041

```
1039 Вызывает MoveTemp(In)
1040 Возвращает *this
```

<a id="sym-1199578"></a>

## Tests::FExpressionParserAllocatedTypes::RunTest

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1047 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FExpressionParserAllocatedTypes,"System.Core.Expression Parser.Allocated Types",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool Tests::FExpressionParserAllocatedTypes::RunTest(const FString & Parameters)
```

AST · строки 1047–1050

```
1049 Возвращает TestWithType<FHugeType>(this)
```

<a id="sym-1199579"></a>

## FShortCircuitTestContext::FShortCircuitTestContext

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1062 · function

```
FShortCircuitTestContext::FShortCircuitTestContext()
```

AST · строки 1062–1062

```
1062 Инициализирует — : NumOperatorsCalled(0)
1062 Пустое тело функции.
```

<a id="sym-1199580"></a>

## FShortCircuitParser::FShortCircuitParser

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1071 · function

```
FShortCircuitParser::FShortCircuitParser()
```

AST · строки 1071–1117

```
1073 Объявляет — using namespace ExpressionParser;
1074 Объявляет — using namespace Tests;
1077 Вызывает TokenDefinitions.IgnoreWhitespace()
1078 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) -> TOptional<FExpressionError> { TOptional<FStringToken> Token = Consumer.GetStream().ParseToken(TEXT("true")); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), true); } Token = Consumer.GetStream().ParseToken(TEXT("false")); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), false); } return TOptional<FExpressionError>(); })
1094 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSubExpressionStart>)
1095 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSubExpressionEnd>)
1096 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FAnd>)
1097 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FOr>)
1099 Вызывает Grammar.DefineGrouping<FSubExpressionStart, FSubExpressionEnd>()
1101 Объявляет — bool bCanShortCircuit = true;
1102 Вызывает Grammar.DefineBinaryOperator<FAnd>(1, EAssociativity::RightToLeft, bCanShortCircuit)
1103 Вызывает Grammar.DefineBinaryOperator<FOr>(1, EAssociativity::RightToLeft, bCanShortCircuit)
1105 Вызывает JumpTable.MapBinary<FAnd>([](bool A, bool B, const FShortCircuitTestContext* Context) { ++Context->NumOperatorsCalled; return A && B; })
1110 Вызывает JumpTable.MapBinary<FOr>([](bool A, bool B, const FShortCircuitTestContext* Context) { ++Context->NumOperatorsCalled; return A || B; })
1115 Вызывает JumpTable.MapShortCircuit<FOr>([](bool A) { return A; })
1116 Вызывает JumpTable.MapShortCircuit<FAnd>([](bool A) { return !A; })
```

<a id="sym-1199581"></a>

## FShortCircuitParser::FShortCircuitParser::__anon661321a30902

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1078 · function

```
TOptional<FExpressionError> FShortCircuitParser::FShortCircuitParser::__anon661321a30902(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 1078–1092

```
1078 Захват лямбды — []
1079 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseToken(TEXT("true"));
1080 Если (Token.IsSet())
1082   Вызывает Consumer.Add(Token.GetValue(), true)
1085 Записывает в Token значение Consumer.GetStream().ParseToken(TEXT("false"))
1086 Если (Token.IsSet())
1088   Вызывает Consumer.Add(Token.GetValue(), false)
1091 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1199582"></a>

## FShortCircuitParser::FShortCircuitParser::__anon661321a30a02

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1105 · function

```
FShortCircuitParser::FShortCircuitParser::__anon661321a30a02(bool A, bool B, const FShortCircuitTestContext* Context)
```

Лямбда AST · строки 1105–1108

```
1105 Захват лямбды — []
1106 Операция — ++Context->NumOperatorsCalled
1107 Возвращает A && B
```

<a id="sym-1199583"></a>

## FShortCircuitParser::FShortCircuitParser::__anon661321a30b02

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1110 · function

```
FShortCircuitParser::FShortCircuitParser::__anon661321a30b02(bool A, bool B, const FShortCircuitTestContext* Context)
```

Лямбда AST · строки 1110–1113

```
1110 Захват лямбды — []
1111 Операция — ++Context->NumOperatorsCalled
1112 Возвращает A || B
```

<a id="sym-1199584"></a>

## FShortCircuitParser::FShortCircuitParser::__anon661321a30c02

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1115 · function

```
FShortCircuitParser::FShortCircuitParser::__anon661321a30c02(bool A)
```

Лямбда AST · строки 1115–1115

```
1115 Захват лямбды — []
1115 Возвращает A
```

<a id="sym-1199585"></a>

## FShortCircuitParser::FShortCircuitParser::__anon661321a30d02

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1116 · function

```
FShortCircuitParser::FShortCircuitParser::__anon661321a30d02(bool A)
```

Лямбда AST · строки 1116–1116

```
1116 Захват лямбды — []
1116 Возвращает !A
```

<a id="sym-1199586"></a>

## FShortCircuitParser::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1119 · function

```
TValueOrError<bool,FExpressionError> FShortCircuitParser::Evaluate(const TCHAR * InExpression,const FShortCircuitTestContext & TestContext) const
```

AST · строки 1119–1148

```
1121 Объявляет — using namespace ExpressionParser;
1123 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TokenDefinitions);
1124 Если (!LexResult.IsValid())
1126   Возвращает MakeError(LexResult.StealError())
1129 Объявляет — TValueOrError<TArray<FCompiledToken>, FExpressionError> CompilationResult = ExpressionParser::Compile(LexResult.StealValue(), Grammar);
1130 Если (!CompilationResult.IsValid())
1132   Возвращает MakeError(CompilationResult.StealError())
1135 Объявляет — TOperatorEvaluationEnvironment<FShortCircuitTestContext> Env(JumpTable, &TestContext);
1136 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(CompilationResult.GetValue(), Env);
1137 Если (!Result.IsValid())
1139   Возвращает MakeError(Result.GetError())
1142 Если (const bool* Value = Result.GetValue().Cast<bool>())
1144   Возвращает MakeValue(*Value)
1147 Возвращает MakeError(NSLOCTEXT("Anon", "UnrecognizedResult", "Unrecognized result returned from expression"))
```

<a id="sym-1199587"></a>

## FShortCircuitParser::Get

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1150 · function

```
FShortCircuitParser & FShortCircuitParser::Get()
```

Границы Ctags · строки 1150–1154

```
1152 Объявляет — static FShortCircuitParser Singleton;
1153 Возвращает Singleton
```

<a id="sym-1199588"></a>

## FShortCircuitParserTest::RunTest

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1165 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FShortCircuitParserTest,"System.Core.Expression Parser.Short Circuit",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FShortCircuitParserTest::RunTest(const FString & Parameters)
```

AST · строки 1165–1191

```
1167 Операция — struct FExpectedResult { const TCHAR* const Expression; bool Result; int32 NumOperatorsCalled; }
1173 Объявляет — const FExpectedResult ExpectedResults[] = { FExpectedResult{ TEXT("true || (true && true)"), true, 0 }, FExpectedResult{ TEXT("false && (true)"), false, 0 }, };
1178 Перебор — for (const FExpectedResult& Expected : ExpectedResults)
1180   Объявляет — FShortCircuitTestContext Context;
1182   Объявляет — TValueOrError<bool, FExpressionError> Result = FShortCircuitParser::Get().Evaluate(Expected.Expression, Context);
1183   Если (ensureAlways(Result.IsValid()))
1185     Вызывает ensureAlways(Expected.Result == Result.GetValue())
1186     Вызывает ensureAlways(Expected.NumOperatorsCalled == Context.NumOperatorsCalled)
1190 Возвращает true
```

<a id="sym-1199589"></a>

## Tests::ConsumeCharRangeGreedy

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1196 · function

```
TOptional<FExpressionError> Tests::ConsumeCharRangeGreedy(FExpressionTokenConsumer & Consumer,TCHAR Start,TCHAR EndInclusive)
```

AST · строки 1196–1208

```
1198 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseToken([=](TCHAR Ch) { return Ch >= Start && Ch <= EndInclusive ? EParseState::Continue : EParseState::StopBefore; });
1202 Если (Token)
1204   Вызывает check(Token->IsValid())
1205   Вызывает Consumer.Add(*Token, ResultTokenType())
1207 Возвращает {}
```

<a id="sym-1199590"></a>

## Tests::ConsumeCharRangeGreedy::__anon661321a30e02

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1199 · function

```
Tests::ConsumeCharRangeGreedy::__anon661321a30e02(TCHAR Ch)
```

Лямбда AST · строки 1199–1201

```
1198 Захват лямбды — [=]
1200 Возвращает Ch >= Start && Ch <= EndInclusive ? EParseState::Continue : EParseState::StopBefore
```

<a id="sym-1199591"></a>

## Tests::ConsumeLowerAlphaGreedy

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1211 · function

```
TOptional<FExpressionError> Tests::ConsumeLowerAlphaGreedy(FExpressionTokenConsumer & Consumer)
```

AST · строки 1211–1214

```
1213 Возвращает ConsumeCharRangeGreedy<FLowerAlphaTokenTag>(Consumer, 'a', 'z')
```

<a id="sym-1199592"></a>

## Tests::ConsumeDigitsGreedy

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1217 · function

```
TOptional<FExpressionError> Tests::ConsumeDigitsGreedy(FExpressionTokenConsumer & Consumer)
```

AST · строки 1217–1220

```
1219 Возвращает ConsumeCharRangeGreedy<FDigitsTokenTag>(Consumer, '0', '9')
```

<a id="sym-1199593"></a>

## FBasicLexerTest::RunTest

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBasicLexerTest,"System.Core.Expression Parser.Lexer.Basic",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FBasicLexerTest::RunTest(const FString & Parameters)
```

AST · строки 1230–1241

```
1232 Объявляет — FTokenDefinitions TokenDefinitions;
1233 Вызывает TokenDefinitions.DefineToken(Tests::ConsumeLowerAlphaGreedy)
1235 Объявляет — ExpressionParser::LexResultType Result = ExpressionParser::Lex(TEXT("abc"), TokenDefinitions);
1236 Вызывает UTEST_TRUE(TEXT("Lex succeeded"), Result.HasValue())
1237 Вызывает UTEST_EQUAL(TEXT("Found one token"), Result.GetValue().Num(), 1)
1238 Вызывает UTEST_EQUAL(TEXT("Token contains expected 3 characters"), Result.GetValue()[0].Context.GetString().Len(), 3)
1240 Возвращает true
```

<a id="sym-1199594"></a>

## FLexerIgnoreWhitespaceTest::RunTest

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1244 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLexerIgnoreWhitespaceTest,"System.Core.Expression Parser.Lexer.Ignore whitespace",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FLexerIgnoreWhitespaceTest::RunTest(const FString & Parameters)
```

AST · строки 1244–1258

```
1246 Объявляет — FTokenDefinitions TokenDefinitions;
1247 Вызывает TokenDefinitions.DefineToken(Tests::ConsumeLowerAlphaGreedy)
1248 Вызывает TokenDefinitions.DefineToken(Tests::ConsumeDigitsGreedy)
1249 Вызывает TokenDefinitions.IgnoreWhitespace()
1251 Объявляет — ExpressionParser::LexResultType Result = ExpressionParser::Lex(TEXT("abc 123"), TokenDefinitions);
1252 Вызывает UTEST_TRUE(TEXT("Lex succeeded"), Result.HasValue())
1253 Вызывает UTEST_EQUAL(TEXT("Found two tokens"), Result.GetValue().Num(), 2)
1254 Вызывает UTEST_EQUAL(TEXT("First token contains expected 3 characters"), Result.GetValue()[0].Context.GetString().Len(), 3)
1255 Вызывает UTEST_EQUAL(TEXT("Second token contains expected 3 characters"), Result.GetValue()[1].Context.GetString().Len(), 3)
1257 Возвращает true
```

<a id="sym-1199595"></a>

## FLexerParseStringTest::RunTest

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1261 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLexerParseStringTest,"System.Core.Expression Parser.Lexer.Parse string",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FLexerParseStringTest::RunTest(const FString & Parameters)
```

AST · строки 1261–1306

```
1265 Объявляет — auto ConsumeString = [](FExpressionTokenConsumer& Consumer) -> TOptional<FExpressionError> { FTokenStream& Stream = Consumer.GetStream(); if (TOptional<FStringToken> InitialQuoteToken = Stream.ParseSymbol('"')) { TOptional<FStringToken> ContentsToken = Stream.ParseToken([](TCHAR C) { return C == '"' ? EParseState::StopBefore : EParseState::Continue; }, &*InitialQuoteToken); // note: continue to accumulate to initial token, leaving contents token untouched TOptional<FStringToken> CloseTokenToIgnore = Stream.ParseSymbol('"', &*InitialQuoteToken); if (!ContentsToken || !CloseTokenToIgnore) { return FExpressionError(FText::AsCultureInvariant(TEXT("Unterminated string"))); } Consumer.Add(*ContentsToken, Tests::FStringTokenTag()); // skip close quote Stream.SetReadPos(*CloseTokenToIgnore); } return {}; };
1288 Объявляет — FTokenDefinitions TokenDefinitions;
1289 Вызывает TokenDefinitions.DefineToken(ConsumeString)
1290 Вызывает TokenDefinitions.DefineToken(Tests::ConsumeDigitsGreedy)
1291 Вызывает TokenDefinitions.IgnoreWhitespace()
1293 Объявляет — ExpressionParser::LexResultType Result = ExpressionParser::Lex(TEXT("\"1 a\" 123"), TokenDefinitions);
1294 Вызывает UTEST_TRUE(TEXT("Lex succeeded"), Result.HasValue())
1295 Вызывает UTEST_EQUAL(TEXT("Found two tokens"), Result.GetValue().Num(), 2)
1296 Вызывает UTEST_EQUAL(TEXT("First token contains expected 3 characters"), Result.GetValue()[0].Context.GetString().Len(), 3)
1297 Вызывает UTEST_EQUAL(TEXT("Second token contains expected 3 characters"), Result.GetValue()[1].Context.GetString().Len(), 3)
1299 Объявляет — ExpressionParser::LexResultType ExpectedFailureResult = ExpressionParser::Lex(TEXT("\"abc"), TokenDefinitions);
1300 Вызывает UTEST_TRUE(TEXT("Unterminated string"), ExpectedFailureResult.HasError())
1302 Записывает в ExpectedFailureResult значение ExpressionParser::Lex(TEXT("\""), TokenDefinitions)
1303 Вызывает UTEST_TRUE(TEXT("Just quote"), ExpectedFailureResult.HasError())
1305 Возвращает true
```

<a id="sym-1199596"></a>

## FLexerParseStringTest::RunTest::__anon661321a30f02

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1265 · function

```
TOptional<FExpressionError> FLexerParseStringTest::RunTest::__anon661321a30f02(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 1265–1286

```
1265 Захват лямбды — []
1267 Объявляет — FTokenStream& Stream = Consumer.GetStream();
1268 Если (TOptional<FStringToken> InitialQuoteToken = Stream.ParseSymbol('"'))
1270   Объявляет — TOptional<FStringToken> ContentsToken = Stream.ParseToken([](TCHAR C) { return C == '"' ? EParseState::StopBefore : EParseState::Continue; }, &*InitialQuoteToken);
1276   Объявляет — TOptional<FStringToken> CloseTokenToIgnore = Stream.ParseSymbol('"', &*InitialQuoteToken);
1277   Если (!ContentsToken || !CloseTokenToIgnore)
1279     Возвращает FExpressionError(FText::AsCultureInvariant(TEXT("Unterminated string")))
1281   Вызывает Consumer.Add(*ContentsToken, Tests::FStringTokenTag())
1283   Вызывает Stream.SetReadPos(*CloseTokenToIgnore)
1285 Возвращает {}
```

<a id="sym-1199597"></a>

## FLexerParseStringTest::RunTest::__anon661321a30f02::__anon661321a31002

Source/Runtime/Core/Private/Misc/ExpressionParser.cpp, строка 1271 · function

```
FLexerParseStringTest::RunTest::__anon661321a30f02::__anon661321a31002(TCHAR C)
```

Лямбда AST · строки 1271–1273

```
1270 Захват лямбды — []
1272 Возвращает C == '"' ? EParseState::StopBefore : EParseState::Continue
```

<a id="sym-1199598"></a>

## FExampleMathEvaluator::FExampleMathEvaluator

Source/Runtime/Core/Private/Misc/ExpressionParserExamples.cpp, строка 23 · function

```
FExampleMathEvaluator::FExampleMathEvaluator()
```

AST · строки 23–52

```
25 Объявляет — using namespace ExpressionParser;
27 Вызывает TokenDefinitions.IgnoreWhitespace()
30 Вызывает TokenDefinitions.DefineToken(&ConsumeNumber)
33 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer){ // Called at the start of every new token - see if it's a + character
			TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol(TEXT('+')); if (Token.IsSet()) { // Add the token to the consumer. This moves the read position in the stream to the end of the token. Consumer.Add(Token.GetValue(), FExampleAdd()); } // Optionally return an error if there is a good reason to return TOptional<FExpressionError>(); })
49 Вызывает Grammar.DefineBinaryOperator<FExampleAdd>(5)
51 Вызывает JumpTable.MapBinary<FExampleAdd>([](double A, double B) { return A + B; })
```

<a id="sym-1199599"></a>

## FExampleMathEvaluator::FExampleMathEvaluator::__anon85783d820102

Source/Runtime/Core/Private/Misc/ExpressionParserExamples.cpp, строка 33 · function

```
FExampleMathEvaluator::FExampleMathEvaluator::__anon85783d820102(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 33–45

```
33 Захват лямбды — []
36 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol(TEXT('+'));
37 Если (Token.IsSet())
40   Вызывает Consumer.Add(Token.GetValue(), FExampleAdd())
44 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1199600"></a>

## FExampleMathEvaluator::FExampleMathEvaluator::__anon85783d820202

Source/Runtime/Core/Private/Misc/ExpressionParserExamples.cpp, строка 51 · function

```
FExampleMathEvaluator::FExampleMathEvaluator::__anon85783d820202(double A, double B)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает A + B
```

<a id="sym-1199601"></a>

## FExampleMathEvaluator::Evaluate

Source/Runtime/Core/Private/Misc/ExpressionParserExamples.cpp, строка 55 · function

```
TValueOrError<double,FExpressionError> FExampleMathEvaluator::Evaluate(const TCHAR * InExpression) const
```

AST · строки 55–71

```
57 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(InExpression, TokenDefinitions, Grammar, JumpTable);
58 Если (!Result.IsValid())
60   Возвращает MakeError(Result.GetError())
63 Если (const double* Numeric = Result.GetValue().Cast<double>())
65   Возвращает MakeValue(*Numeric)
67 Иначе
69   Возвращает MakeError(LOCTEXT("UnrecognizedResult", "Unrecognized result returned from expression"))
```

<a id="sym-1199602"></a>

## FFbxErrorToken::FFbxErrorToken

Source/Runtime/Core/Private/Misc/FbxErrors.cpp, строка 177 · function

```
FFbxErrorToken::FFbxErrorToken(const FName & InErrorName)
```

AST · строки 177–180

```
178 Инициализирует — : FDocumentationToken(FbxErrorsURLPath, FbxErrorsLocalPath, InErrorName.ToString())
179 Пустое тело функции.
```

<a id="sym-1199603"></a>

## FFeedbackContext::FFeedbackContext

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 17 · prototype

```
FFeedbackContext::FFeedbackContext()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1199604"></a>

## FFeedbackContext::~FFeedbackContext

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 19 · function

```
FFeedbackContext::~FFeedbackContext()
```

AST · строки 19–22

```
21 Вызывает ensureMsgf(LegacyAPIScopes.Num() == 0, TEXT("EndSlowTask has not been called for %d outstanding tasks"), LegacyAPIScopes.Num())
```

<a id="sym-1199605"></a>

## FFeedbackContext::Serialize

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 24 · function

```
void FFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 24–42

```
26 Записывает в Verbosity значение ResolveVerbosity(Verbosity)
27 Если (IsRunningCommandlet())
29   Если (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning)
31     Вызывает AddToHistory(V, Verbosity, Category, -1.0)
33   Если (GLogConsole && !GLog->IsRedirectingTo(GLogConsole))
35     Вызывает GLogConsole->Serialize(V, Verbosity, Category)
38 Если (!GLog->IsRedirectingTo(this))
40   Вызывает GLog->Serialize(V, Verbosity, Category)
```

<a id="sym-1199606"></a>

## FFeedbackContext::Serialize

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 44 · function

```
void FFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 44–62

```
46 Записывает в Verbosity значение ResolveVerbosity(Verbosity)
47 Если (IsRunningCommandlet())
49   Если (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning)
51     Вызывает AddToHistory(V, Verbosity, Category, Time)
53   Если (GLogConsole && !GLog->IsRedirectingTo(GLogConsole))
55     Вызывает GLogConsole->Serialize(V, Verbosity, Category, Time)
58 Если (!GLog->IsRedirectingTo(this))
60   Вызывает GLog->Serialize(V, Verbosity, Category, Time)
```

<a id="sym-1199607"></a>

## FFeedbackContext::SerializeRecord

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 64 · function

```
void FFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 64–88

```
66 Объявляет — ELogVerbosity::Type Verbosity = ResolveVerbosity(Record.GetVerbosity());
67 Объявляет — TOptional<UE::FLogRecord> RecordOverride;
68 Если (Record.GetVerbosity() != Verbosity)
70   Записывает в RecordOverride значение Record
71   Вызывает RecordOverride->SetVerbosity(Verbosity)
73 Если (IsRunningCommandlet())
75   Если (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning)
77     Вызывает AddRecordToHistory(RecordOverride.Get(Record))
79   Если (GLogConsole && !GLog->IsRedirectingTo(GLogConsole))
81     Вызывает GLogConsole->SerializeRecord(RecordOverride.Get(Record))
84 Если (!GLog->IsRedirectingTo(this))
86   Вызывает GLog->SerializeRecord(RecordOverride.Get(Record))
```

<a id="sym-1199608"></a>

## FFeedbackContext::ResolveVerbosity

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 90 · function

```
ELogVerbosity::Type FFeedbackContext::ResolveVerbosity(ELogVerbosity::Type Verbosity) const
```

AST · строки 90–108

```
92 Если (Verbosity == ELogVerbosity::Error && TreatErrorsAsWarnings)
98   Если (!GIsCriticalError)
100     Возвращает ELogVerbosity::Warning
103 Если (Verbosity == ELogVerbosity::Warning && TreatWarningsAsErrors)
105   Возвращает ELogVerbosity::Error
107 Возвращает Verbosity
```

<a id="sym-1199609"></a>

## FFeedbackContext::FormatLine

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 110 · function

```
void FFeedbackContext::FormatLine(FStringBuilderBase & Out,const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time,ELogVerbosity::Type * OutVerbosity) const
```

AST · строки 110–122

```
112 Записывает в Verbosity значение ResolveVerbosity(Verbosity)
113 Если (OutVerbosity)
115   Записывает в *OutVerbosity значение Verbosity
117 Если (FContextSupplier* Context = GetContext())
119   Вызывает Out.Append(Context->GetContext()).Append(TEXTVIEW(" : "))
121 Вызывает FOutputDeviceHelper::AppendFormatLogLine(Out, Verbosity, Category, V)
```

<a id="sym-1199610"></a>

## FFeedbackContext::FormatRecordLine

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 124 · function

```
void FFeedbackContext::FormatRecordLine(FStringBuilderBase & Out,const UE::FLogRecord & Record,ELogVerbosity::Type * OutVerbosity) const
```

AST · строки 124–137

```
126 Объявляет — ELogVerbosity::Type Verbosity = ResolveVerbosity(Record.GetVerbosity());
127 Если (OutVerbosity)
129   Записывает в *OutVerbosity значение Verbosity
131 Если (FContextSupplier* Context = GetContext())
133   Вызывает Out.Append(Context->GetContext()).Append(TEXTVIEW(" : "))
135 Вызывает FOutputDeviceHelper::AppendFormatLogLine(Out, Verbosity, Record.GetCategory())
136 Вызывает Record.FormatMessageTo(Out)
```

<a id="sym-1199611"></a>

## FFeedbackContext::AddToHistory

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 139 · function

```
void FFeedbackContext::AddToHistory(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 139–158

```
141 Если (GIsCriticalError)
146   Завершает вызов без значения
148 Объявляет — TStringBuilder<512> Line;
149 Вызывает FormatLine(Line, V, Verbosity, Category, Time, &Verbosity)
150 Если (Verbosity == ELogVerbosity::Error)
152   Вызывает AddError(FString(Line))
154 Иначе
156   Вызывает AddWarning(FString(Line))
```

<a id="sym-1199612"></a>

## FFeedbackContext::AddRecordToHistory

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 160 · function

```
void FFeedbackContext::AddRecordToHistory(const UE::FLogRecord & Record)
```

AST · строки 160–173

```
162 Объявляет — TStringBuilder<512> Line;
163 Объявляет — ELogVerbosity::Type Verbosity;
164 Вызывает FormatRecordLine(Line, Record, &Verbosity)
165 Если (Verbosity == ELogVerbosity::Warning)
167   Вызывает AddWarning(FString(Line))
169 Иначе
169   Если (Verbosity == ELogVerbosity::Error)
171     Вызывает AddError(FString(Line))
```

<a id="sym-1199613"></a>

## FFeedbackContext::YesNof

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 175 · function

```
bool FFeedbackContext::YesNof(const FText & Question)
```

AST · строки 175–182

```
177 Если (!GIsSilent && !FApp::IsUnattended())
179   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Question.ToString())
181 Возвращает false
```

<a id="sym-1199614"></a>

## FFeedbackContext::RequestUpdateUI

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 184 · function

```
void FFeedbackContext::RequestUpdateUI(bool bForceUpdate)
```

AST · строки 184–197

```
187 Объявляет — static double MinUpdateTimeS = 0.2;
189 Объявляет — static double LastUIUpdateTime = FPlatformTime::Seconds();
190 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
192 Если (bForceUpdate || CurrentTime - LastUIUpdateTime > MinUpdateTimeS)
194   Записывает в LastUIUpdateTime значение CurrentTime
195   Вызывает UpdateUI()
```

<a id="sym-1199615"></a>

## FFeedbackContext::UpdateUI

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 199 · function

```
void FFeedbackContext::UpdateUI()
```

AST · строки 199–207

```
201 Вызывает ensure(IsInGameThread())
203 Если (ScopeStack.Num() != 0)
205   Вызывает ProgressReported(ScopeStack.GetProgressFraction(0), ScopeStack[0]->GetCurrentMessage())
```

<a id="sym-1199616"></a>

## FFeedbackContext::BeginSlowTask

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 210 · function

```
void FFeedbackContext::BeginSlowTask(const FText & Task,bool ShowProgressDialog,bool bShowCancelButton)
```

AST · строки 210–222

```
212 Вызывает ensure(IsInGameThread())
214 Объявляет — TUniquePtr<FSlowTask> NewScope(new FSlowTask(0, Task, true, *this));
215 Если (ShowProgressDialog)
217   Вызывает NewScope->MakeDialogDelayed(3.0f, bShowCancelButton)
220 Вызывает NewScope->Initialize()
221 Вызывает LegacyAPIScopes.Add(MoveTemp(NewScope))
```

<a id="sym-1199617"></a>

## FFeedbackContext::UpdateProgress

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 224 · function

```
void FFeedbackContext::UpdateProgress(int32 Numerator,int32 Denominator)
```

AST · строки 224–235

```
226 Вызывает ensure(IsInGameThread())
228 Если (LegacyAPIScopes.Num() != 0)
230   Записывает в LegacyAPIScopes.Last()->TotalAmountOfWork значение (float)Denominator
231   Записывает в LegacyAPIScopes.Last()->CompletedWork значение (float)Numerator
232   Записывает в LegacyAPIScopes.Last()->CurrentFrameScope значение (float)(Denominator - Numerator)
233   Вызывает LegacyAPIScopes.Last()->TickProgress()
```

<a id="sym-1199618"></a>

## FFeedbackContext::StatusUpdate

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 237 · function

```
void FFeedbackContext::StatusUpdate(int32 Numerator,int32 Denominator,const FText & StatusText)
```

AST · строки 237–250

```
239 Вызывает ensure(IsInGameThread())
241 Если (LegacyAPIScopes.Num() != 0)
243   Если (Numerator > 0 && Denominator > 0)
245     Вызывает UpdateProgress(Numerator, Denominator)
247   Записывает в LegacyAPIScopes.Last()->FrameMessage значение StatusText
248   Вызывает RequestUpdateUI()
```

<a id="sym-1199619"></a>

## FFeedbackContext::StatusForceUpdate

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 252 · function

```
void FFeedbackContext::StatusForceUpdate(int32 Numerator,int32 Denominator,const FText & StatusText)
```

AST · строки 252–262

```
254 Вызывает ensure(IsInGameThread())
256 Если (LegacyAPIScopes.Num() != 0)
258   Вызывает UpdateProgress(Numerator, Denominator)
259   Записывает в LegacyAPIScopes.Last()->FrameMessage значение StatusText
260   Вызывает UpdateUI()
```

<a id="sym-1199620"></a>

## FFeedbackContext::EndSlowTask

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 264 · function

```
void FFeedbackContext::EndSlowTask()
```

AST · строки 264–271

```
266 Вызывает ensure(IsInGameThread())
268 Вызывает check(LegacyAPIScopes.Num() != 0)
269 Вызывает LegacyAPIScopes.Last()->Destroy()
270 Вызывает LegacyAPIScopes.Pop()
```

<a id="sym-1199621"></a>

## FFeedbackContext::IsPlayingInEditor

Source/Runtime/Core/Private/Misc/FeedbackContext.cpp, строка 274 · function

```
bool FFeedbackContext::IsPlayingInEditor() const
```

AST · строки 274–277

```
276 Возвращает GIsPlayInEditorWorld
```

<a id="sym-1199622"></a>

## FFeedbackContextMarkup::ParseCommand

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 15 · function

```
bool FFeedbackContextMarkup::ParseCommand(const FString & Line,FFeedbackContext * Warn)
```

AST · строки 15–41

```
17 Объявляет — const TCHAR *Text = *Line;
18 Если (ReadToken(Text, TEXT("@progress")))
20   Объявляет — FString Status;
21   Объявляет — bool bHaveStatus = ReadString(Text, Status);
23   Объявляет — int32 Numerator, Denominator;
24   Объявляет — bool bHaveProgress = ReadProgress(Text, Numerator, Denominator);
26   Если (*Text == 0)
28     Если (bHaveProgress && bHaveStatus)
30       Вызывает Warn->StatusUpdate(Numerator, Denominator, FText::FromString(Status))
31       Возвращает true
33     Если (bHaveProgress)
35       Вызывает Warn->UpdateProgress(Numerator, Denominator)
36       Возвращает true
40 Возвращает false
```

<a id="sym-1199623"></a>

## FFeedbackContextMarkup::PipeProcessOutput

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 43 · function

```
bool FFeedbackContextMarkup::PipeProcessOutput(const FText & Description,const FString & URL,const FString & Params,FFeedbackContext * Warn,int32 * OutExitCode)
```

AST · строки 43–104

```
45 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FFeedbackContextMarkup::PipeProcessOutput")
46 Объявляет — bool bRes;
49 Объявляет — void* PipeRead = NULL;
50 Объявляет — void* PipeWrite = NULL;
51 Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
54 Вызывает Warn->BeginSlowTask(Description, true, true)
57 Объявляет — FProcHandle ProcessHandle = FPlatformProcess::CreateProc(*URL, *Params, false, true, true, NULL, 0, NULL, PipeWrite);
58 Если (ProcessHandle.IsValid())
60   Объявляет — FString BufferedText;
61   Цикл — for(bool bProcessFinished = false; !bProcessFinished; )
63     Записывает в bProcessFinished значение FPlatformProcess::GetProcReturnCode(ProcessHandle, OutExitCode)
65     Если (!bProcessFinished && Warn->ReceivedUserCancel())
67       Вызывает FPlatformProcess::TerminateProc(ProcessHandle)
68       Записывает в bProcessFinished значение true
71     Обновляет BufferedText операцией += с FPlatformProcess::ReadPipe(PipeRead)
73     Объявляет — int32 EndOfLineIdx;
74     Цикл с условием — while(BufferedText.FindChar(TEXT('\n'), EndOfLineIdx))
76       Объявляет — FString Line = BufferedText.Left(EndOfLineIdx);
77       Вызывает Line.RemoveFromEnd(TEXT("\r"), ESearchCase::CaseSensitive)
79       Если (!ParseCommand(Line, Warn))
81         Вызывает Warn->Log(*Line)
84       Вызывает BufferedText.MidInline(EndOfLineIdx + 1, MAX_int32, EAllowShrinking::No)
87     Вызывает FPlatformProcess::Sleep(0.1f)
89   Вызывает ProcessHandle.Reset()
90   Записывает в bRes значение true
92 Иначе
94   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Couldn't create process '%s'"), *URL)
95   Записывает в bRes значение false
99 Вызывает Warn->EndSlowTask()
102 Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
103 Возвращает bRes
```

<a id="sym-1199624"></a>

## FFeedbackContextMarkup::ReadToken

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 106 · function

```
bool FFeedbackContextMarkup::ReadToken(const TCHAR * & Text,const TCHAR * Token)
```

AST · строки 106–118

```
108 Объявляет — int32 Length = FCString::Strlen(Token);
109 Если (FCString::Strncmp(Text, Token, Length) == 0)
111   Если (Text[Length] == 0 || FChar::IsWhitespace(Text[Length]))
113     Записывает в Text значение SkipWhitespace(Text + Length)
114     Возвращает true
117 Возвращает false
```

<a id="sym-1199625"></a>

## FFeedbackContextMarkup::ReadProgress

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 120 · function

```
bool FFeedbackContextMarkup::ReadProgress(const TCHAR * & Text,int32 & OutNumerator,int32 & OutDenominator)
```

AST · строки 120–147

```
122 Объявляет — uint32 FirstInteger;
123 Если (ReadInteger(Text, FirstInteger))
125   Если (*Text == '%')
127     Записывает в OutNumerator значение FirstInteger
128     Записывает в OutDenominator значение 100
129     Записывает в Text значение SkipWhitespace(Text + 1)
130     Возвращает true
132   Иначе
132     Если (*Text == '/')
134       Операция — Text++
136       Объявляет — uint32 SecondInteger;
137       Если (ReadInteger(Text, SecondInteger))
139         Записывает в OutNumerator значение FirstInteger
140         Записывает в OutDenominator значение SecondInteger
141         Записывает в Text значение SkipWhitespace(Text)
142         Возвращает true
146 Возвращает false
```

<a id="sym-1199626"></a>

## FFeedbackContextMarkup::ReadInteger

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 149 · function

```
bool FFeedbackContextMarkup::ReadInteger(const TCHAR * & Text,uint32 & OutInteger)
```

AST · строки 149–160

```
151 Если (FChar::IsDigit(*Text))
153   Объявляет — TCHAR *End;
154   Записывает в OutInteger значение (uint32)FCString::Strtoui64(Text, &End, 10)
155   Записывает в Text значение End
156   Цикл с условием — while(FChar::IsWhitespace(*Text))
156     Операция — Text++
157   Возвращает true
159 Возвращает false
```

<a id="sym-1199627"></a>

## FFeedbackContextMarkup::ReadString

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 162 · function

```
bool FFeedbackContextMarkup::ReadString(const TCHAR * & Text,FString & OutString)
```

AST · строки 162–178

```
164 Если (*Text == '\'' || *Text == '\"')
166   Цикл — for(const TCHAR *End = Text + 1; *End; End++)
168     Если (*End == *Text)
170       Записывает в OutString значение FString::ConstructFromPtrSize(Text + 1, UE_PTRDIFF_TO_INT32(End - (Text + 1)))
171       Тело цикла — do
171         Операция — End++
171       Условие продолжения — (FChar::IsWhitespace(*End))
172       Записывает в Text значение End
173       Возвращает true
177 Возвращает false
```

<a id="sym-1199628"></a>

## FFeedbackContextMarkup::SkipWhitespace

Source/Runtime/Core/Private/Misc/FeedbackContextMarkup.cpp, строка 180 · function

```
const TCHAR * FFeedbackContextMarkup::SkipWhitespace(const TCHAR * Text)
```

AST · строки 180–187

```
182 Цикл с условием — while(FChar::IsWhitespace(*Text))
184   Операция — Text++
186 Возвращает Text
```

<a id="sym-1199629"></a>

## FFileHelper::LoadFileToArray

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 43 · function

```
bool FFileHelper::LoadFileToArray(TArray<uint8> & Result,const TCHAR * Filename,uint32 Flags)
```

AST · строки 43–73

```
45 Объявляет — FScopedLoadingState ScopedLoadingState(Filename);
47 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader( Filename, Flags );
48 Если ( !Reader )
50   Если (!(Flags & FILEREAD_Silent))
52     Вызывает UE_LOGF(LogStreaming,Warning,"Failed to read file '%ls' error.",Filename)
54   Возвращает false
56 Объявляет — int64 TotalSize64 = Reader->TotalSize();
57 Если ( TotalSize64+2 > MAX_int32 )
59   Если (!(Flags & FILEREAD_Silent))
61     Вызывает UE_LOGF(LogStreaming,Error,"File '%ls' is too large for 32-bit reader (%lld), use TArray64.",Filename,TotalSize64)
63   Возвращает false
65 Объявляет — int32 TotalSize = (int32)TotalSize64;
67 Вызывает Result.Reset( TotalSize + 2 )
68 Вызывает Result.AddUninitialized( TotalSize )
69 Вызывает Reader->Serialize(Result.GetData(), Result.Num())
70 Объявляет — bool bSuccess = Reader->Close();
71 Операция — delete Reader
72 Возвращает bSuccess
```

<a id="sym-1199630"></a>

## FFileHelper::LoadFileToArray

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 79 · function

```
bool FFileHelper::LoadFileToArray(TArray64<uint8> & Result,const TCHAR * Filename,uint32 Flags)
```

AST · строки 79–100

```
81 Объявляет — FScopedLoadingState ScopedLoadingState(Filename);
83 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(Filename, Flags);
84 Если (!Reader)
86   Если (!(Flags & FILEREAD_Silent))
88     Вызывает UE_LOGF(LogStreaming, Warning, "Failed to read file '%ls' error.", Filename)
90   Возвращает false
92 Объявляет — int64 TotalSize = Reader->TotalSize();
94 Вызывает Result.Reset(TotalSize + 2)
95 Вызывает Result.AddUninitialized(TotalSize)
96 Вызывает Reader->Serialize(Result.GetData(), Result.Num())
97 Объявляет — bool bSuccess = Reader->Close();
98 Операция — delete Reader
99 Возвращает bSuccess
```

<a id="sym-1199631"></a>

## FFileHelper::LoadFileInBlocks

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 102 · function

```
bool FFileHelper::LoadFileInBlocks(FStringView Filename,TFunctionRef<void (FMemoryView)> BlockVisitor,int64 Offset,int64 Size,uint32 Flags,int64 BlockSize)
```

AST · строки 102–141

```
105 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*WriteToString<256>(Filename), Flags));
106 Если (!FileReader)
108   Возвращает false
111 Объявляет — const int64 DiskSize = FileReader->TotalSize();
111 Операция — ;
112 Записывает в Offset значение FMath::Clamp(Offset, (int64)0, DiskSize)
113 Объявляет — int64 RemainingLength = DiskSize - Offset;
114 Записывает в RemainingLength значение Size < 0 ? RemainingLength : FMath::Min(Size, RemainingLength)
116 Если (RemainingLength > 0)
118   Если (Offset > 0)
120     Вызывает FileReader->Seek(Offset)
123   Объявляет — constexpr int64 DefaultMaxBufferSize = 1024 * 1024;
124   Объявляет — const int64 MaxBufferSize = BlockSize <= 0 ? DefaultMaxBufferSize : BlockSize;
125   Объявляет — int64 BufferSize = FMath::Min(MaxBufferSize, RemainingLength);
126   Объявляет — TUniquePtr<uint8[]> Buffer(new uint8[BufferSize]);
127   Цикл с условием — while (RemainingLength > 0)
129     Объявляет — int64 ReadLength = FMath::Min(RemainingLength, BufferSize);
130     Вызывает FileReader->Serialize(Buffer.Get(), ReadLength)
131     Обновляет RemainingLength операцией -= с ReadLength
132     Вызывает BlockVisitor(FMemoryView(Buffer.Get(), ReadLength))
134   Если (FileReader->IsError())
136     Возвращает false
140 Возвращает true
```

<a id="sym-1199632"></a>

## FFileHelper::BufferToString

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 147 · function

```
void FFileHelper::BufferToString(FString & Result,const uint8 * Buffer,int32 Size)
```

AST · строки 147–195

```
149 Объявляет — TArray<TCHAR, FString::AllocatorType>& ResultArray = Result.GetCharArray();
150 Вызывает ResultArray.Empty()
152 Если ( Size >= 2 && !( Size & 1 ) && Buffer[0] == 0xff && Buffer[1] == 0xfe )
155   Вызывает ResultArray.AddUninitialized( Size / 2 )
156   Цикл — for( int32 i = 0; i < ( Size / 2 ) - 1; i++ )
158     Записывает в ResultArray[ i ] значение CharCast<TCHAR>( (UCS2CHAR)(( uint16 )Buffer[i * 2 + 2] + ( uint16 )Buffer[i * 2 + 3] * 256) )
161 Иначе
161   Если ( Size >= 2 && !( Size & 1 ) && Buffer[0] == 0xfe && Buffer[1] == 0xff )
164     Вызывает ResultArray.AddUninitialized( Size / 2 )
165     Цикл — for( int32 i = 0; i < ( Size / 2 ) - 1; i++ )
167       Записывает в ResultArray[ i ] значение CharCast<TCHAR>( (UCS2CHAR)(( uint16 )Buffer[i * 2 + 3] + ( uint16 )Buffer[i * 2 + 2] * 256) )
170   Иначе
172     Если ( Size >= 3 && Buffer[0] == 0xef && Buffer[1] == 0xbb && Buffer[2] == 0xbf )
175       Обновляет Buffer операцией += с 3
176       Обновляет Size операцией -= с 3
179     Объявляет — int32 Length = FUTF8ToTCHAR_Convert::ConvertedLength(reinterpret_cast<const ANSICHAR*>(Buffer), Size);
180     Вызывает ResultArray.AddUninitialized(Length + 1)
181     Вызывает FUTF8ToTCHAR_Convert::Convert(ResultArray.GetData(), ResultArray.Num(), reinterpret_cast<const ANSICHAR*>(Buffer), Size)
182     Записывает в ResultArray[Length] значение TEXT('\0')
185 Если (ResultArray.Num() == 1)
188   Вызывает ResultArray.Empty()
190 Иначе
193   Записывает в ResultArray.Last() значение TCHAR('\0')
```

<a id="sym-1199633"></a>

## FFileHelper::LoadFileToString

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 197 · function

```
bool FFileHelper::LoadFileToString(FString & Result,FArchive & Reader,EHashOptions VerifyFlags)
```

AST · строки 197–233

```
199 Объявляет — FScopedLoadingState ScopedLoadingState(*Reader.GetArchiveName());
201 Объявляет — int64 Size = Reader.TotalSize();
202 Если (!Size)
204   Вызывает Result.Empty()
205   Возвращает true
208 Если (Reader.Tell() != 0)
210   Вызывает UE_LOGF(LogStreaming, Warning, "Archive '%ls' has already been read from.", *Reader.GetArchiveName())
211   Возвращает false
214 Объявляет — uint8* Ch = (uint8*)FMemory::Malloc(Size);
215 Вызывает Reader.Serialize(Ch, Size)
216 Объявляет — bool bSuccess = !Reader.IsError();
218 Вызывает BufferToString(Result, Ch, (int32)Size)
221 Если (EnumHasAnyFlags(VerifyFlags, EHashOptions::EnableVerify) && (EnumHasAnyFlags(VerifyFlags, EHashOptions::ErrorMissingHash) || FSHA1::GetFileSHAHash(*Reader.GetArchiveName(), nullptr)))
224   Объявляет — FBufferReaderWithSHA Ar(Ch, Size, true, *Reader.GetArchiveName(), false, true);
226 Иначе
229   Вызывает FMemory::Free(Ch)
232 Возвращает bSuccess
```

<a id="sym-1199634"></a>

## FFileHelper::LoadFileToString

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 242 · function

```
bool FFileHelper::LoadFileToString(FString & Result,const TCHAR * Filename,EHashOptions VerifyFlags,uint32 ReadFlags)
```

AST · строки 242–259

```
244 Объявляет — bool bSuccess = false;
246 Записывает в Result значение AutoRTFM::Open([Filename, VerifyFlags, ReadFlags, &bSuccess]() -> FString { FString FileData; if (TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(Filename, ReadFlags)); Reader) { bSuccess = LoadFileToString(FileData, *Reader, VerifyFlags); } return FileData; })
258 Возвращает bSuccess
```

<a id="sym-1199635"></a>

## FFileHelper::LoadFileToString::__anon3f719ba60102

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 247 · function

```
FString FFileHelper::LoadFileToString::__anon3f719ba60102()
```

Лямбда AST · строки 247–256

```
246 Захват лямбды — [Filename, VerifyFlags, ReadFlags, &bSuccess]
248 Объявляет — FString FileData;
250 Если (TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(Filename, ReadFlags)); Reader)
252   Записывает в bSuccess значение LoadFileToString(FileData, *Reader, VerifyFlags)
255 Возвращает FileData
```

<a id="sym-1199636"></a>

## FFileHelper::LoadFileToString

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 261 · function

```
bool FFileHelper::LoadFileToString(FString & Result,IPlatformFile * PlatformFile,const TCHAR * Filename,EHashOptions VerifyFlags,uint32 ReadFlags)
```

AST · строки 261–295

```
263 Объявляет — bool bSuccess = false;
265 Если (PlatformFile)
267   Записывает в Result значение AutoRTFM::Open([PlatformFile, Filename, VerifyFlags, ReadFlags, &bSuccess]() -> FString { FString FileData; if (IFileHandle* File = PlatformFile->OpenRead(Filename)) { FArchiveFileReaderGeneric Reader{File, Filename, File->Size()}; bSuccess = LoadFileToString(FileData, Reader, VerifyFlags); } else { if (ReadFlags & FILEREAD_NoFail) { UE_LOGF(LogStreaming, Fatal, "Failed to read file: %ls", Filename); } if (!(ReadFlags & FILEREAD_Silent)) { UE_LOGF(LogStreaming, Warning, "Failed to read file '%ls' error.", Filename); } } return FileData; })
294 Возвращает bSuccess
```

<a id="sym-1199637"></a>

## FFileHelper::LoadFileToString::__anon3f719ba60202

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 268 · function

```
FString FFileHelper::LoadFileToString::__anon3f719ba60202()
```

Лямбда AST · строки 268–290

```
267 Захват лямбды — [PlatformFile, Filename, VerifyFlags, ReadFlags, &bSuccess]
269 Объявляет — FString FileData;
271 Если (IFileHandle* File = PlatformFile->OpenRead(Filename))
273   Объявляет — FArchiveFileReaderGeneric Reader{File, Filename, File->Size()};
274   Записывает в bSuccess значение LoadFileToString(FileData, Reader, VerifyFlags)
276 Иначе
278   Если (ReadFlags & FILEREAD_NoFail)
280     Вызывает UE_LOGF(LogStreaming, Fatal, "Failed to read file: %ls", Filename)
283   Если (!(ReadFlags & FILEREAD_Silent))
285     Вызывает UE_LOGF(LogStreaming, Warning, "Failed to read file '%ls' error.", Filename)
289 Возвращает FileData
```

<a id="sym-1199638"></a>

## FFileHelper::LoadFileToStringAsync

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 302 · function

```
UE::Tasks::TTask<TValueOrError<FString,FFileSystemError>> FFileHelper::LoadFileToStringAsync(const TCHAR * Filename,FLoadFileAsyncOptions Options)
```

AST · строки 302–418

```
304 Объявляет — IPlatformFile& PlatformFile = Options.OverridePlatformFile ? *Options.OverridePlatformFile : FPlatformFileManager::Get().GetPlatformFile();
305 Объявляет — FFileOpenAsyncResult Result = PlatformFile.OpenAsyncRead(Filename, IPlatformFile::EOpenReadFlags::None);
306 Если (Result.HasError())
308   Возвращает UE::Tasks::MakeCompletedTask<TValueOrError<FString, FFileSystemError>>(MakeError(Result.StealError()))
312 Операция — struct FState { TUniquePtr<IAsyncReadFileHandle> Handle; // The size and data requests must be deleted after their callback has finished executing // The callbacks may nest in the callstack if ReadRequest returns instantly with cached data so the SizeRequest cannot be deleted in the read callback. TUniquePtr<IAsyncReadRequest> SizeRequest; TUniquePtr<IAsyncReadRequest> DataRequest; UE::Tasks::FTaskEvent DataEvent{TEXT("LoadFileToStringAsync_DataEvent")}; int64 Size = 0; TUniquePtr<uint8[]> Data; FString HashFilename; EAsyncIOPriorityAndFlags PriorityAndFlags; EHashOptions VerifyFlags; }
326 Объявляет — TSharedPtr<FState> State = MakeShared<FState>(FState { .Handle = Result.StealValue(), .HashFilename = EnumHasAnyFlags(Options.VerifyFlags, EHashOptions::EnableVerify) ? FString(Filename) : FString(), .PriorityAndFlags = Options.PriorityAndFlags, .VerifyFlags = Options.VerifyFlags });
336 Объявляет — TFunction<void(bool, IAsyncReadRequest*)> SizeCallback = [State](bool bCancelled, IAsyncReadRequest* Request) mutable { State->SizeRequest.Reset(Request); State->Size = Request->GetSizeResults(); if (State->Size <= 0 || State->Size > (int64)MAX_int32) // Result is -1 on cancellation or error { // Trigger final task without reading State->DataEvent.Trigger(); return; } TFunction<void(bool, IAsyncReadRequest*)> ReadCallback = [State](bool bCancelled, IAsyncReadRequest* Request) mutable { State->DataRequest.Reset(Request); State->DataEvent.Trigger(); }; State->Data = MakeUnique<uint8[]>(State->Size); State->Handle->ReadRequest(0, State->Size, State->PriorityAndFlags, &ReadCallback, State->Data.Get()); };
354 Вызывает State->Handle->SizeRequest(&SizeCallback)
356 Если (EnumHasAnyFlags(Options.VerifyFlags, EHashOptions::EnableVerify))
358   Записывает в State->HashFilename значение Filename
361 Возвращает UE::Tasks::Launch(TEXT("LoadFileToStringAsync"), [State]() -> TValueOrError<FString, FFileSystemError> { // The start of this task can race with the IAsyncReadRequest code which calls the callback for us so that the completion flag is not properly set yet // Possibly overkill, but if the handles can't be released immediately, let a task do it
			// Put these tasks into a pipe so that an uncooperative API can only block a single worker
			// The file handle also shouldn't be closed until the requests are deleted UE::Core::Private::CloseHandlePipe.Launch(TEXT("DeleteReadRequests"), [SizeRequest=MoveTemp(State->SizeRequest),DataRequest=MoveTemp(State->DataRequest),Handle=MoveTemp(State->Handle)]() mutable { SizeRequest->EnsureCompletion(); SizeRequest.Reset(); if (DataRequest) { DataRequest->EnsureCompletion(); DataRequest.Reset(); } Handle.Reset(); }); if (State->Size < 0) { // Async read handle doesn't provide detailed errors at this point return MakeError(FFileSystemError(TEXT("Unknown error"))); } else if (State->Size == 0) { return MakeValue(FString()); } else if (State->Size > (int64)MAX_int32) { return MakeError(FFileSystemError(FString::Printf(TEXT("File too large (%lld) for FString"), State->Size))); } FString String; if (State->Data.IsValid()) { FFileHelper::BufferToString(String, State->Data.Get(), (int32)State->Size); } // Handle SHA verification of the file. if (EnumHasAnyFlags(State->VerifyFlags, EHashOptions::EnableVerify) && (EnumHasAnyFlags(State->VerifyFlags, EHashOptions::ErrorMissingHash) || FSHA1::GetFileSHAHash(*State->HashFilename, nullptr))) { // Buffer will be freed after async verification is finished FBufferReaderWithSHA Ar( (void*)State->Data.Release(), State->Size, /* free buffer on close */ true, *State->HashFilename, /* bIsPersistent */ false, /* bIsUnfoundHashAnError */ true); } return MakeValue(MoveTemp(String)); }, UE::Tasks::Prerequisites(State->DataEvent) )
```

<a id="sym-1199639"></a>

## FFileHelper::LoadFileToStringAsync::__anon3f719ba60302

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 337 · function

```
FFileHelper::LoadFileToStringAsync::__anon3f719ba60302(bool bCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 337–353

```
336 Захват лямбды — [State]
338 Вызывает State->SizeRequest.Reset(Request)
339 Записывает в State->Size значение Request->GetSizeResults()
340 Если (State->Size <= 0 || State->Size > (int64)MAX_int32)
343   Вызывает State->DataEvent.Trigger()
344   Завершает вызов без значения
346 Объявляет — TFunction<void(bool, IAsyncReadRequest*)> ReadCallback = [State](bool bCancelled, IAsyncReadRequest* Request) mutable { State->DataRequest.Reset(Request); State->DataEvent.Trigger(); };
351 Записывает в State->Data значение MakeUnique<uint8[]>(State->Size)
352 Вызывает State->Handle->ReadRequest(0, State->Size, State->PriorityAndFlags, &ReadCallback, State->Data.Get())
```

<a id="sym-1199640"></a>

## FFileHelper::LoadFileToStringAsync::__anon3f719ba60302::__anon3f719ba60402

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 347 · function

```
FFileHelper::LoadFileToStringAsync::__anon3f719ba60302::__anon3f719ba60402(bool bCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 347–350

```
346 Захват лямбды — [State]
348 Вызывает State->DataRequest.Reset(Request)
349 Вызывает State->DataEvent.Trigger()
```

<a id="sym-1199641"></a>

## FFileHelper::LoadFileToStringAsync::__anon3f719ba60502

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 362 · function

```
TValueOrError<FString,FFileSystemError> FFileHelper::LoadFileToStringAsync::__anon3f719ba60502()
```

Лямбда AST · строки 362–415

```
361 Захват лямбды — [State]
367 Вызывает UE::Core::Private::CloseHandlePipe.Launch(TEXT("DeleteReadRequests"), [SizeRequest=MoveTemp(State->SizeRequest),DataRequest=MoveTemp(State->DataRequest),Handle=MoveTemp(State->Handle)]() mutable { SizeRequest->EnsureCompletion(); SizeRequest.Reset(); if (DataRequest) { DataRequest->EnsureCompletion(); DataRequest.Reset(); } Handle.Reset(); })
380 Если (State->Size < 0)
383   Возвращает MakeError(FFileSystemError(TEXT("Unknown error")))
385 Иначе
385   Если (State->Size == 0)
387     Возвращает MakeValue(FString())
389   Иначе
389     Если (State->Size > (int64)MAX_int32)
391       Возвращает MakeError(FFileSystemError(FString::Printf(TEXT("File too large (%lld) for FString"), State->Size)))
394 Объявляет — FString String;
395 Если (State->Data.IsValid())
397   Вызывает FFileHelper::BufferToString(String, State->Data.Get(), (int32)State->Size)
401 Если (EnumHasAnyFlags(State->VerifyFlags, EHashOptions::EnableVerify) && (EnumHasAnyFlags(State->VerifyFlags, EHashOptions::ErrorMissingHash) || FSHA1::GetFileSHAHash(*State->HashFilename, nullptr)))
405   Объявляет — FBufferReaderWithSHA Ar( (void*)State->Data.Release(), State->Size, /* free buffer on close */ true, *State->HashFilename, /* bIsPersistent */ false, /* bIsUnfoundHashAnError */ true);
414 Возвращает MakeValue(MoveTemp(String))
```

<a id="sym-1199642"></a>

## FFileHelper::LoadFileToStringAsync::__anon3f719ba60502::__anon3f719ba60602

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 369 · function

```
FFileHelper::LoadFileToStringAsync::__anon3f719ba60502::__anon3f719ba60602()
```

Лямбда AST · строки 369–378

```
368 Захват лямбды — [SizeRequest=MoveTemp(State->SizeRequest),DataRequest=MoveTemp(State->DataRequest),Handle=MoveTemp(State->Handle)]
370 Вызывает SizeRequest->EnsureCompletion()
371 Вызывает SizeRequest.Reset()
372 Если (DataRequest)
374   Вызывает DataRequest->EnsureCompletion()
375   Вызывает DataRequest.Reset()
377 Вызывает Handle.Reset()
```

<a id="sym-1199643"></a>

## FFileHelper::LoadFileToStringArray

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 420 · function

```
bool FFileHelper::LoadFileToStringArray(TArray<FString> & Result,const TCHAR * Filename)
```

AST · строки 420–423

```
422 Возвращает LoadFileToStringArrayWithPredicate(Result, Filename, [](const FString&) { return true; })
```

<a id="sym-1199644"></a>

## FFileHelper::LoadFileToStringArray::__anon3f719ba60702

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 422 · function

```
FFileHelper::LoadFileToStringArray::__anon3f719ba60702(const FString&)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — []
422 Возвращает true
```

<a id="sym-1199645"></a>

## FFileHelper::LoadFileToStringArrayWithPredicate

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 425 · function

```
bool FFileHelper::LoadFileToStringArrayWithPredicate(TArray<FString> & Result,const TCHAR * Filename,TFunctionRef<bool (const FString &)> Predicate)
```

AST · строки 425–516

```
427 Вызывает Result.Empty()
429 Объявляет — TArray64<uint8> RawBuffer;
431 Если (!LoadFileToArray(RawBuffer, Filename, FILEREAD_Silent))
433   Возвращает false
438 Если (RawBuffer.Num() >= 2 && !(RawBuffer.Num() & 1) && ((RawBuffer[0] == 0xFF && RawBuffer[1] == 0xFE) || (RawBuffer[0] == 0xFE && RawBuffer[1] == 0xFF)))
442   Если (RawBuffer.Num() > MAX_int32)
444     Вызывает UE_LOGF(LogStreaming, Error, "A widechar format file used in LoadFileToStringArray[WithPredicate], but it's too large to be processed. File: %ls", Filename)
445     Возвращает false
448   Объявляет — FString Buffer;
449   Вызывает BufferToString(Buffer, RawBuffer.GetData(), (int32)RawBuffer.Num())
451   Цикл — for (const TCHAR* Pos = *Buffer; *Pos != 0; )
453     Объявляет — const TCHAR* LineStart = Pos;
454     Цикл с условием — while (*Pos != 0 && *Pos != '\r' && *Pos != '\n')
456       Операция — Pos++
459     Объявляет — FString Line = FString::ConstructFromPtrSize(LineStart, UE_PTRDIFF_TO_INT32(Pos - LineStart));
460     Если (Invoke(Predicate, Line))
462       Вызывает Result.Add(MoveTemp(Line))
465     Если (*Pos == '\r')
467       Операция — Pos++
469     Если (*Pos == '\n')
471       Операция — Pos++
475   Возвращает true
479 Объявляет — int64 Length = RawBuffer.Num();
480 Цикл — for (const uint8* Pos = (uint8*)RawBuffer.GetData(); Length > 0; )
482   Объявляет — const uint8* LineStart = Pos;
483   Цикл с условием — while (Length > 0 && *Pos != '\r' && *Pos != '\n')
485     Операция — Pos++
486     Операция — Length--
489   Если (Pos - LineStart > MAX_int32)
491     Вызывает UE_LOGF(LogStreaming, Error, "Single line too long found in LoadFileToStringArrayWithPredicate, File: %ls", Filename)
492     Возвращает false
495   Объявляет — FString Line;
496   Вызывает BufferToString(Line, LineStart, UE_PTRDIFF_TO_INT32(Pos - LineStart))
498   Если (Invoke(Predicate, Line))
500     Вызывает Result.Add(MoveTemp(Line))
503   Если (*Pos == '\r')
505     Операция — Pos++
506     Операция — Length--
508   Если (*Pos == '\n')
510     Операция — Pos++
511     Операция — Length--
515 Возвращает true
```

<a id="sym-1199646"></a>

## UE::FileHelper::Private::ParseEncoding

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 529 · function

```
EEncoding UE::FileHelper::Private::ParseEncoding(FMutableMemoryView & Buffer,const uint64 TotalSize)
```

AST · строки 529–548

```
531 Объявляет — const uint64 Size = Buffer.GetSize();
532 Объявляет — const uint8* const Bytes = static_cast<const uint8*>(Buffer.GetData());
533 Если (!(TotalSize & 1) && Size >= 2 && Bytes[0] == 0xff && Bytes[1] == 0xfe)
535   Обновляет Buffer операцией += с 2
536   Возвращает EEncoding::UTF16LE
538 Если (!(TotalSize & 1) && Size >= 2 && Bytes[0] == 0xfe && Bytes[1] == 0xff)
540   Обновляет Buffer операцией += с 2
541   Возвращает EEncoding::UTF16BE
543 Если (Size >= 3 && Bytes[0] == 0xef && Bytes[1] == 0xbb && Bytes[2] == 0xbf)
545   Обновляет Buffer операцией += с 3
547 Возвращает EEncoding::UTF8
```

<a id="sym-1199647"></a>

## UE::FileHelper::Private::ParseLinesUTF8

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 550 · function

```
FMutableMemoryView UE::FileHelper::Private::ParseLinesUTF8(FMutableMemoryView Buffer,TFunctionRef<void (FStringView Line)> Visitor,bool bLastBuffer)
```

AST · строки 550–580

```
552 Объявляет — const uint8* Pos = static_cast<const uint8*>(Buffer.GetData());
553 Объявляет — const uint8* const End = static_cast<const uint8*>(Buffer.GetDataEnd());
554 Цикл с условием — while (Pos < End)
556   Объявляет — const uint8* const Line = Pos;
558   Цикл с условием — while (Pos < End && *Pos != '\r' && *Pos != '\n')
560     Операция — ++Pos
563   Если (!bLastBuffer && (Pos == End || (Pos + 1 == End && *Pos == '\r')))
565     Возвращает Buffer.Right(static_cast<uint64>(End - Line))
568   Вызывает Visitor(FUTF8ToTCHAR(reinterpret_cast<const UTF8CHAR*>(Line), UE_PTRDIFF_TO_INT32(Pos - Line)))
570   Если (Pos < End && *Pos == '\r')
572     Операция — ++Pos
574   Если (Pos < End && *Pos == '\n')
576     Операция — ++Pos
579 Возвращает Buffer.Right(0)
```

<a id="sym-1199648"></a>

## UE::FileHelper::Private::ParseLinesUTF16BE

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 582 · function

```
FMutableMemoryView UE::FileHelper::Private::ParseLinesUTF16BE(FMutableMemoryView Buffer,TFunctionRef<void (FStringView Line)> Visitor,bool bLastBuffer)
```

AST · строки 582–624

```
584 Объявляет — uint16* Pos = static_cast<uint16*>(Buffer.GetData());
585 Объявляет — uint16* const End = static_cast<uint16*>(Buffer.GetDataEnd());
586 Цикл с условием — while (Pos < End)
588   Объявляет — uint16* const Line = Pos;
590   Цикл с условием — while (Pos < End)
592     Если (const uint16 CodeUnit = NETWORK_ORDER16(*Pos); CodeUnit == '\r' || CodeUnit == '\n')
594       Выходит из ближайшего цикла или switch — break;
596     Операция — ++Pos
599   Если (!bLastBuffer && (Pos == End || (Pos + 1 == End && NETWORK_ORDER16(*Pos) == '\r')))
601     Возвращает Buffer.Right(static_cast<uint64>(End - Line) * sizeof(uint16))
604   Если (PLATFORM_LITTLE_ENDIAN)
606     Цикл — for (uint16* SwapPos = Line; SwapPos < Pos; ++SwapPos)
608       Записывает в *SwapPos значение NETWORK_ORDER16(*SwapPos)
612   Вызывает Visitor(FUTF16ToTCHAR(reinterpret_cast<const UTF16CHAR*>(Line), UE_PTRDIFF_TO_INT32(Pos - Line)))
614   Если (Pos < End && NETWORK_ORDER16(*Pos) == '\r')
616     Операция — ++Pos
618   Если (Pos < End && NETWORK_ORDER16(*Pos) == '\n')
620     Операция — ++Pos
623 Возвращает Buffer.Right(0)
```

<a id="sym-1199649"></a>

## UE::FileHelper::Private::ParseLinesUTF16LE

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 626 · function

```
FMutableMemoryView UE::FileHelper::Private::ParseLinesUTF16LE(FMutableMemoryView Buffer,TFunctionRef<void (FStringView Line)> Visitor,bool bLastBuffer)
```

AST · строки 626–668

```
628 Объявляет — uint16* Pos = static_cast<uint16*>(Buffer.GetData());
629 Объявляет — uint16* const End = static_cast<uint16*>(Buffer.GetDataEnd());
630 Цикл с условием — while (Pos < End)
632   Объявляет — uint16* const Line = Pos;
634   Цикл с условием — while (Pos < End)
636     Если (const uint16 CodeUnit = INTEL_ORDER16(*Pos); CodeUnit == '\r' || CodeUnit == '\n')
638       Выходит из ближайшего цикла или switch — break;
640     Операция — ++Pos
643   Если (!bLastBuffer && (Pos == End || (Pos + 1 == End && INTEL_ORDER16(*Pos) == '\r')))
645     Возвращает Buffer.Right(static_cast<uint64>(End - Line) * sizeof(uint16))
648   Если (!PLATFORM_LITTLE_ENDIAN)
650     Цикл — for (uint16* SwapPos = Line; SwapPos < Pos; ++SwapPos)
652       Записывает в *SwapPos значение INTEL_ORDER16(*SwapPos)
656   Вызывает Visitor(FUTF16ToTCHAR(reinterpret_cast<const UTF16CHAR*>(Line), UE_PTRDIFF_TO_INT32(Pos - Line)))
658   Если (Pos < End && INTEL_ORDER16(*Pos) == '\r')
660     Операция — ++Pos
662   Если (Pos < End && INTEL_ORDER16(*Pos) == '\n')
664     Операция — ++Pos
667 Возвращает Buffer.Right(0)
```

<a id="sym-1199650"></a>

## FFileHelper::LoadFileToStringWithLineVisitor

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 672 · function

```
bool FFileHelper::LoadFileToStringWithLineVisitor(const TCHAR * Filename,TFunctionRef<void (FStringView Line)> Visitor)
```

AST · строки 672–733

```
674 Объявляет — using namespace UE::FileHelper::Private;
676 Объявляет — FScopedLoadingState ScopedLoadingState(Filename);
677 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(Filename, FILEREAD_Silent));
678 Если (!Ar)
680   Возвращает false
683 Объявляет — const int64 TotalSize = Ar->TotalSize();
684 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(FMath::Min<int64>(TotalSize, 1024 * 1024));
686 Объявляет — EEncoding Encoding = EEncoding::Unknown;
687 Объявляет — FMutableMemoryView BufferTail = Buffer;
688 Цикл — for (int64 RemainingSize = TotalSize; RemainingSize > 0;)
690   Объявляет — const FMutableMemoryView SerializeBuffer = BufferTail.Left(RemainingSize);
691   Вызывает Ar->Serialize(SerializeBuffer.GetData(), static_cast<int64>(SerializeBuffer.GetSize()))
692   Обновляет RemainingSize операцией -= с SerializeBuffer.GetSize()
694   Объявляет — FMutableMemoryView ParseBuffer = Buffer.GetView().LeftChop(BufferTail.GetSize() - SerializeBuffer.GetSize());
696   Если (Encoding == EEncoding::Unknown)
698     Записывает в Encoding значение ParseEncoding(ParseBuffer, TotalSize)
701   Выбор ветви — switch (Encoding)
703     Ветка EEncoding::UTF8
704       Записывает в ParseBuffer значение ParseLinesUTF8(ParseBuffer, Visitor, RemainingSize == 0)
705       Выходит из ближайшего цикла или switch — break;
706     Ветка EEncoding::UTF16BE
707       Записывает в ParseBuffer значение ParseLinesUTF16BE(ParseBuffer, Visitor, RemainingSize == 0)
708       Выходит из ближайшего цикла или switch — break;
709     Ветка EEncoding::UTF16LE
710       Записывает в ParseBuffer значение ParseLinesUTF16LE(ParseBuffer, Visitor, RemainingSize == 0)
711       Выходит из ближайшего цикла или switch — break;
712     Ветка default
713       Вызывает checkNoEntry()
714       Возвращает false
717   Если (Buffer.GetSize() == ParseBuffer.GetSize())
720     Объявляет — FUniqueBuffer NewBuffer = FUniqueBuffer::Alloc(2 * Buffer.GetSize());
721     Записывает в BufferTail значение NewBuffer.GetView().CopyFrom(ParseBuffer)
722     Записывает в Buffer значение MoveTemp(NewBuffer)
724   Иначе
727     Вызывает FMemory::Memmove(Buffer.GetData(), ParseBuffer.GetData(), ParseBuffer.GetSize())
728     Записывает в BufferTail значение Buffer.GetView() + ParseBuffer.GetSize()
732 Возвращает Ar->Close()
```

<a id="sym-1199651"></a>

## FFileHelper::SaveArrayToFile

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 738 · function

```
bool FFileHelper::SaveArrayToFile(TArrayView64<const uint8> Array,const TCHAR * Filename,IFileManager * FileManager,uint32 WriteFlags)
```

AST · строки 738–751

```
740 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>( FileManager->CreateFileWriter( Filename, WriteFlags ) );
741 Если ( !Ar )
743   Возвращает false
745 Вызывает Ar->Serialize(const_cast<uint8*>(Array.GetData()), Array.Num())
748 Вызывает Ar->Close()
750 Возвращает !Ar->IsError() && !Ar->IsCriticalError()
```

<a id="sym-1199652"></a>

## FFileHelper::SaveArrayToFile

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 756 · function

```
bool FFileHelper::SaveArrayToFile(const TArray64<uint8> & Array,const TCHAR * Filename,IFileManager * FileManager,uint32 WriteFlags)
```

AST · строки 756–769

```
758 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(FileManager->CreateFileWriter(Filename, WriteFlags));
759 Если (!Ar)
761   Возвращает false
763 Вызывает Ar->Serialize(const_cast<uint8*>(Array.GetData()), Array.Num())
766 Вызывает Ar->Close()
768 Возвращает !Ar->IsError() && !Ar->IsCriticalError()
```

<a id="sym-1199653"></a>

## FFileHelper::SaveStringToFile

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 775 · function

```
bool FFileHelper::SaveStringToFile(FStringView String,const TCHAR * Filename,EEncodingOptions EncodingOptions,IFileManager * FileManager,uint32 WriteFlags)
```

AST · строки 775–829

```
778 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>( FileManager->CreateFileWriter( Filename, WriteFlags ) );
779 Если (!Ar)
782   Возвращает false
785 Если (!String.IsEmpty())
787   Объявляет — bool SaveAsUnicode = EncodingOptions == EEncodingOptions::ForceUnicode || (EncodingOptions == EEncodingOptions::AutoDetect && !FCString::IsPureAnsi(String.GetData(), String.Len()));
788   Если (EncodingOptions == EEncodingOptions::ForceUTF8)
790     Объявляет — UTF8CHAR UTF8BOM[] = { (UTF8CHAR)0xEF, (UTF8CHAR)0xBB, (UTF8CHAR)0xBF };
791     Вызывает Ar->Serialize(&UTF8BOM, UE_ARRAY_COUNT(UTF8BOM) * sizeof(UTF8CHAR))
793     Объявляет — FTCHARToUTF8 UTF8String(String.GetData(), String.Len());
794     Вызывает Ar->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length() * sizeof(UTF8CHAR))
796   Иначе
796     Если (EncodingOptions == EEncodingOptions::ForceUTF8WithoutBOM)
798       Объявляет — FTCHARToUTF8 UTF8String(String.GetData(), String.Len());
799       Вызывает Ar->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length() * sizeof(UTF8CHAR))
801     Иначе
801       Если (SaveAsUnicode)
803         Объявляет — UTF16CHAR BOM = UNICODE_BOM;
804         Вызывает Ar->Serialize(&BOM, sizeof(UTF16CHAR))
807         Объявляет — FTCHARToUTF16 UTF16String(String.GetData(), String.Len());
808         Вызывает Ar->Serialize((UTF16CHAR*)UTF16String.Get(), UTF16String.Length() * sizeof(UTF16CHAR))
810       Иначе
812         Объявляет — auto Src = StringCast<ANSICHAR>(String.GetData(), String.Len());
813         Вызывает Ar->Serialize((ANSICHAR*)Src.Get(), Src.Length() * sizeof(ANSICHAR))
818 Вызывает Ar->Close()
820 Если (Ar->IsError())
822   Вызывает UE_LOGF(LogStreaming, Warning, "SaveStringToFile: Ar->IsError() == true. File:%ls", Filename)
824 Если (Ar->IsCriticalError())
826   Вызывает UE_LOGF(LogStreaming, Warning, "SaveStringToFile: Ar->IsCriticalError() == true. File:%ls", Filename)
828 Возвращает !Ar->IsError() && !Ar->IsCriticalError()
```

<a id="sym-1199654"></a>

## FFileHelper::SaveStringArrayToFile

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 831 · function

```
bool FFileHelper::SaveStringArrayToFile(const TArray<FString> & Lines,const TCHAR * Filename,EEncodingOptions EncodingOptions,IFileManager * FileManager,uint32 WriteFlags)
```

AST · строки 831–849

```
833 Объявляет — int32 Length = 10;
834 Перебор — for(const FString& Line : Lines)
836   Обновляет Length операцией += с Line.Len() + UE_ARRAY_COUNT(LINE_TERMINATOR)
839 Объявляет — FString CombinedString;
840 Вызывает CombinedString.Reserve(Length)
842 Перебор — for(const FString& Line : Lines)
844   Обновляет CombinedString операцией += с Line
845   Обновляет CombinedString операцией += с LINE_TERMINATOR
848 Возвращает SaveStringToFile(CombinedString, Filename, EncodingOptions, FileManager, WriteFlags)
```

<a id="sym-1199655"></a>

## FFileHelper::GenerateNextBitmapFilename

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 861 · function

```
bool FFileHelper::GenerateNextBitmapFilename(const FString & Pattern,const FString & Extension,FString & OutFilename,IFileManager * FileManager)
```

AST · строки 861–896

```
863 Объявляет — FString File;
864 Записывает в OutFilename значение ""
865 Объявляет — bool bSuccess = false;
873 Объявляет — static int32 LastScreenShotIndex = 0;
874 Объявляет — int32 SearchIndex = 0;
876 Записывает в File значение FString::Printf(TEXT("%s%05i.%s"), *Pattern, LastScreenShotIndex, *Extension)
878 Если (FileManager->FileExists(*File))
880   Записывает в SearchIndex значение LastScreenShotIndex+1
883 Цикл — for( int32 TestBitmapIndex = SearchIndex; TestBitmapIndex < 100000; ++TestBitmapIndex )
885   Записывает в File значение FString::Printf(TEXT("%s%05i.%s"), *Pattern, TestBitmapIndex, *Extension)
886   Если ( FileManager->FileExists(*File) == false)
888     Записывает в LastScreenShotIndex значение TestBitmapIndex
889     Записывает в OutFilename значение File
890     Записывает в bSuccess значение true
891     Выходит из ближайшего цикла или switch — break;
895 Возвращает bSuccess
```

<a id="sym-1199656"></a>

## FFileHelper::GenerateDateTimeBasedBitmapFilename

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 907 · function

```
void FFileHelper::GenerateDateTimeBasedBitmapFilename(const FString & Pattern,const FString & Extension,FString & OutFilename)
```

AST · строки 907–918

```
912 Записывает в OutFilename значение ""
914 Объявляет — static int32 LastScreenShotIndex = 0;
915 Объявляет — int32 SearchIndex = 0;
917 Записывает в OutFilename значение FString::Printf(TEXT("%s_%s.%s"), *Pattern, *FDateTime::Now().ToString(), *Extension)
```

<a id="sym-1199657"></a>

## FFileHelper::CreateBitmap

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 920 · function

```
bool FFileHelper::CreateBitmap(const TCHAR * Pattern,int32 SourceWidth,int32 SourceHeight,const FColor * Data,FIntRect * SubRectangle,IFileManager * FileManager,FString * OutFilename,bool bInWriteAlpha,EColorChannel ColorChannel)
```

AST с фрагментами · строки 920–1123

```
922 Объявляет — FIntRect Src(0, 0, SourceWidth, SourceHeight);
923 Если (SubRectangle == NULL || SubRectangle->Area() == 0)
925   Записывает в SubRectangle значение &Src
928 Объявляет — FString File;
930 Если (FPaths::GetExtension(Pattern) == TEXT("bmp"))
932   Записывает в File значение Pattern
934 Иначе
936   Если (GenerateNextBitmapFilename(Pattern, TEXT("bmp"), File, FileManager))
938     Если ( OutFilename )
940       Записывает в *OutFilename значение File
943   Иначе
945     Возвращает false
949 Объявляет — FArchive* Ar = FileManager->CreateFileWriter( *File );
950 Если ( Ar )
953   Ветка препроцессора — #if PLATFORM_SUPPORTS_PRAGMA_PACK
954     Операция — #pragma pack (push,1)
956   Объявляет — struct BITMAPFILEHEADER { uint16 bfType GCC_PACK(1); uint32 bfSize GCC_PACK(1); uint16 bfReserved1 GCC_PACK(1); uint16 bfReserved2 GCC_PACK(1); uint32 bfOffBits GCC_PACK(1); } FH;
964   Объявляет — struct BITMAPINFOHEADER { uint32 biSize GCC_PACK(1); int32 biWidth GCC_PACK(1); int32 biHeight GCC_PACK(1); uint16 biPlanes GCC_PACK(1); uint16 biBitCount GCC_PACK(1); uint32 biCompression GCC_PACK(1); uint32 biSizeImage GCC_PACK(1); int32 biXPelsPerMeter GCC_PACK(1); int32 biYPelsPerMeter GCC_PACK(1); uint32 biClrUsed GCC_PACK(1); uint32 biClrImportant GCC_PACK(1); } IH;
978   Объявляет — struct BITMAPV4HEADER { uint32 bV4RedMask GCC_PACK(1); uint32 bV4GreenMask GCC_PACK(1); uint32 bV4BlueMask GCC_PACK(1); uint32 bV4AlphaMask GCC_PACK(1); uint32 bV4CSType GCC_PACK(1); uint32 bV4EndpointR[3] GCC_PACK(1); uint32 bV4EndpointG[3] GCC_PACK(1); uint32 bV4EndpointB[3] GCC_PACK(1); uint32 bV4GammaRed GCC_PACK(1); uint32 bV4GammaGreen GCC_PACK(1); uint32 bV4GammaBlue GCC_PACK(1); } IHV4;
992   Ветка препроцессора — #if PLATFORM_SUPPORTS_PRAGMA_PACK
993     Операция — #pragma pack (pop)
996   Объявляет — int32 Width = SubRectangle->Width();
997   Объявляет — int32 Height = SubRectangle->Height();
998   Объявляет — uint32 BytesPerPixel = bInWriteAlpha ? 4 : 3;
999   Объявляет — uint32 BytesPerLine = Align(Width * BytesPerPixel, 4);
1001   Объявляет — uint32 InfoHeaderSize = sizeof(BITMAPINFOHEADER) + (bInWriteAlpha ? sizeof(BITMAPV4HEADER) : 0);
1004   Записывает в FH.bfType значение INTEL_ORDER16((uint16) ('B' + 256*'M'))
1005   Записывает в FH.bfSize значение INTEL_ORDER32((uint32) (sizeof(BITMAPFILEHEADER) + InfoHeaderSize + BytesPerLine * Height))
1006   Записывает в FH.bfReserved1 значение INTEL_ORDER16((uint16) 0)
1007   Записывает в FH.bfReserved2 значение INTEL_ORDER16((uint16) 0)
1008   Записывает в FH.bfOffBits значение INTEL_ORDER32((uint32) (sizeof(BITMAPFILEHEADER) + InfoHeaderSize))
1009   Вызывает Ar->Serialize( &FH, sizeof(FH) )
1012   Записывает в IH.biSize значение INTEL_ORDER32((uint32) InfoHeaderSize)
1013   Записывает в IH.biWidth значение INTEL_ORDER32((uint32) Width)
1014   Записывает в IH.biHeight значение INTEL_ORDER32((uint32) Height)
1015   Записывает в IH.biPlanes значение INTEL_ORDER16((uint16) 1)
1016   Записывает в IH.biBitCount значение INTEL_ORDER16((uint16) BytesPerPixel * 8)
1017   Если (bInWriteAlpha)
1019     Записывает в IH.biCompression значение INTEL_ORDER32((uint32) 3)
1021   Иначе
1023     Записывает в IH.biCompression значение INTEL_ORDER32((uint32) 0)
1025   Записывает в IH.biSizeImage значение INTEL_ORDER32((uint32) BytesPerLine * Height)
1026   Записывает в IH.biXPelsPerMeter значение INTEL_ORDER32((uint32) 0)
1027   Записывает в IH.biYPelsPerMeter значение INTEL_ORDER32((uint32) 0)
1028   Записывает в IH.biClrUsed значение INTEL_ORDER32((uint32) 0)
1029   Записывает в IH.biClrImportant значение INTEL_ORDER32((uint32) 0)
1030   Вызывает Ar->Serialize( &IH, sizeof(IH) )
1033   Если (bInWriteAlpha)
1035     Записывает в IHV4.bV4RedMask значение INTEL_ORDER32((uint32) 0x00ff0000)
1036     Записывает в IHV4.bV4GreenMask значение INTEL_ORDER32((uint32) 0x0000ff00)
1037     Записывает в IHV4.bV4BlueMask значение INTEL_ORDER32((uint32) 0x000000ff)
1038     Записывает в IHV4.bV4AlphaMask значение INTEL_ORDER32((uint32) 0xff000000)
1039     Записывает в IHV4.bV4CSType значение INTEL_ORDER32((uint32) 'Win ')
1040     Записывает в IHV4.bV4GammaRed значение INTEL_ORDER32((uint32) 0)
1041     Записывает в IHV4.bV4GammaGreen значение INTEL_ORDER32((uint32) 0)
1042     Записывает в IHV4.bV4GammaBlue значение INTEL_ORDER32((uint32) 0)
1043     Вызывает Ar->Serialize( &IHV4, sizeof(IHV4) )
1049   Цикл — for( int32 i = SubRectangle->Max.Y - 1; i >= SubRectangle->Min.Y; i-- )
1051     Цикл — for( int32 j = SubRectangle->Min.X; j < SubRectangle->Max.X; j++ )
1053       Если (ColorChannel == EColorChannel::All)
1055         Вызывает Ar->Serialize((void*)&Data[i * SourceWidth + j].B, 1)
1056         Вызывает Ar->Serialize((void*)&Data[i * SourceWidth + j].G, 1)
1057         Вызывает Ar->Serialize((void*)&Data[i * SourceWidth + j].R, 1)
1059         Если (bInWriteAlpha)
1061           Вызывает Ar->Serialize((void*)&Data[i * SourceWidth + j].A, 1)
1064       Иначе
1066         Объявляет — const uint8 Max = 255;
1067         Объявляет — uint8 ChannelValue = 0;
1069         Выбор ветви — switch (ColorChannel)
1071           Ветка EColorChannel::B
1072             Записывает в ChannelValue значение Data[i * SourceWidth + j].B
1073             Выходит из ближайшего цикла или switch — break;
1074           Ветка EColorChannel::G
1075             Записывает в ChannelValue значение Data[i * SourceWidth + j].G
1076             Выходит из ближайшего цикла или switch — break;
1077           Ветка EColorChannel::R
1078             Записывает в ChannelValue значение Data[i * SourceWidth + j].R
1079             Выходит из ближайшего цикла или switch — break;
1080           Ветка EColorChannel::A
1081             Записывает в ChannelValue значение Data[i * SourceWidth + j].A
1082             Выходит из ближайшего цикла или switch — break;
1086         Вызывает Ar->Serialize((void*)&ChannelValue, 1)
1087         Вызывает Ar->Serialize((void*)&ChannelValue, 1)
1088         Вызывает Ar->Serialize((void*)&ChannelValue, 1)
1091         Если (bInWriteAlpha)
1093           Вызывает Ar->Serialize((void*)&Max, 1)
1102     Цикл — for(uint32 PadIndex = Width * BytesPerPixel; PadIndex < BytesPerLine; PadIndex++)
1104       Объявляет — uint8 B = 0;
1105       Вызывает Ar->Serialize(&B, 1)
1110   Операция — delete Ar
1111   Если (!GIsEditor)
1113     Вызывает SendDataToPCViaUnrealConsole( TEXT("UE_PROFILER!BUGIT:"), File )
1116 Иначе
1118   Возвращает false
1122 Возвращает true
```

<a id="sym-1199658"></a>

## FFileHelper::LoadANSITextFileToStrings

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 1135 · function

```
bool FFileHelper::LoadANSITextFileToStrings(const TCHAR * InFilename,IFileManager * InFileManager,TArray<FString> & OutStrings)
```

AST · строки 1135–1203

```
1137 Объявляет — FScopedLoadingState ScopedLoadingState(InFilename);
1139 Объявляет — IFileManager* FileManager = (InFileManager != NULL) ? InFileManager : &IFileManager::Get();
1141 Объявляет — FArchive* TextFile = FileManager->CreateFileReader(InFilename, 0);
1142 Если (TextFile != NULL)
1145   Объявляет — int32 Size = (int32)TextFile->TotalSize();
1147   Объявляет — TArray<uint8> Buffer;
1148   Вызывает Buffer.Empty(Size + 1)
1149   Вызывает Buffer.AddUninitialized(Size)
1150   Вызывает TextFile->Serialize(Buffer.GetData(), Size)
1152   Вызывает Buffer.Add(0)
1154   Операция — delete TextFile
1158   Объявляет — ANSICHAR* Ptr = (ANSICHAR*)Buffer.GetData();
1161   Объявляет — bool bIsDone = false;
1162   Цикл с условием — while (!bIsDone)
1165     Объявляет — ANSICHAR* Start = Ptr;
1168     Цикл с условием — while (*Ptr && *Ptr!='\r' && *Ptr!='\n')
1170       Операция — Ptr++
1174     Если (*Ptr == 0)
1176       Записывает в bIsDone значение 1
1180     Иначе
1180       Если ( *Ptr=='\r' && *(Ptr+1)=='\n' )
1183         Записывает в *Ptr++ значение 0
1184         Записывает в *Ptr++ значение 0
1186       Иначе
1189         Записывает в *Ptr++ значение 0
1192     Объявляет — FString CurrLine = ANSI_TO_TCHAR(Start);
1193     Вызывает OutStrings.Add(CurrLine)
1196   Возвращает true
1198 Иначе
1200   Вызывает UE_LOGF(LogStreaming, Warning, "Failed to open ANSI TEXT file %ls", InFilename)
1201   Возвращает false
```

<a id="sym-1199659"></a>

## FFileHelper::IsFilenameValidForSaving

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 1212 · function

```
bool FFileHelper::IsFilenameValidForSaving(const FString & Filename,FText & OutError)
```

AST · строки 1212–1279

```
1214 Объявляет — bool bFilenameIsValid = false;
1217 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(Filename);
1220 Если (BaseFilename.Len() > 0)
1222   Если (BaseFilename.Len() <= FPlatformMisc::GetMaxPathLength())
1224     Записывает в bFilenameIsValid значение true
1239     Перебор — for (const TCHAR* InvalidFilename : InvalidFilenames)
1241       Если (BaseFilename.Equals(InvalidFilename, ESearchCase::IgnoreCase))
1243         Записывает в OutError значение NSLOCTEXT("UnrealEd", "Error_InvalidFilename", "A file/folder may not match any of the following : \nCON, PRN, AUX, CLOCK$, NUL, NONE, \nCOM1, COM2, COM3, COM4, COM5, COM6, COM7, COM8, COM9, \nLPT1, LPT2, LPT3, LPT4, LPT5, LPT6, LPT7, LPT8, or LPT9.")
1244         Возвращает false
1248     Если (FName(*BaseFilename).IsNone())
1250       Записывает в OutError значение FText::Format(NSLOCTEXT("UnrealEd", "Error_NoneFilename", "Filename '{0}' resolves to 'None' and cannot be used"), FText::FromString(BaseFilename))
1251       Возвращает false
1255     Если (bFilenameIsValid && (BaseFilename.Contains(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromEnd) || BaseFilename.Contains(TEXT(":"), ESearchCase::CaseSensitive, ESearchDir::FromEnd)))
1259       Записывает в bFilenameIsValid значение false
1262     Если (!bFilenameIsValid)
1264       Записывает в OutError значение FText::Format(NSLOCTEXT("UnrealEd", "Error_FilenameDisallowed", "Filename '{0}' is disallowed."), FText::FromString(BaseFilename))
1267   Иначе
1269     Записывает в OutError значение FText::Format(NSLOCTEXT("UnrealEd", "Error_FilenameIsTooLongForCooking", "Filename is too long ({0} characters); this may interfere with cooking for consoles. Unreal filenames should be no longer than {1} characters. Filename value: {2}"), FText::AsNumber(BaseFilename.Len()), FText::AsNumber(FPlatformMisc::GetMaxPathLength()), FText::FromString(BaseFilename))
1273 Иначе
1275   Записывает в OutError значение LOCTEXT("Error_FilenameIsTooShort", "Please provide a filename for the asset.")
1278 Возвращает bFilenameIsValid
```

<a id="sym-1199660"></a>

## FMaintenance::DeleteOldLogs

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 1284 · function

```
void FMaintenance::DeleteOldLogs()
```

AST · строки 1284–1372

```
1286 Вызывает SCOPED_BOOT_TIMING("FMaintenance::DeleteOldLogs")
1287 Объявляет — int32 PurgeLogsDays = -1;
1288 Объявляет — int32 MaxLogFilesOnDisk = -1;
1290 Вызывает GConfig->GetInt(TEXT("LogFiles"), TEXT("PurgeLogsDays"), PurgeLogsDays, GEngineIni)
1291 Вызывает GConfig->GetInt(TEXT("LogFiles"), TEXT("MaxLogFilesOnDisk"), MaxLogFilesOnDisk, GEngineIni)
1293 Если (PurgeLogsDays >= 0 || MaxLogFilesOnDisk >= 0)
1296   Объявляет — TMap<FString, TArray<FString>> LogToPaths;
1298   Объявляет — TArray<FString> Files;
1299   Вызывает IFileManager::Get().FindFiles(Files, *FString::Printf(TEXT("%s*.*"), *FPaths::ProjectLogDir()), true, false)
1301   Перебор — for (FString& Filename : Files)
1303     Объявляет — const int32 BackupPostfixIndex = Filename.Find(BACKUP_LOG_FILENAME_POSTFIX);
1305     Если (BackupPostfixIndex >= 0)
1307       Объявляет — const FString LogName = Filename.Left(BackupPostfixIndex);
1308       Объявляет — TArray<FString>& FilePaths = LogToPaths.FindOrAdd(LogName);
1309       Вызывает FilePaths.Add(FPaths::ProjectLogDir() / Filename)
1315   Объявляет — double MaxFileAgeSeconds = 60.0 * 60.0 * 24.0 * double(PurgeLogsDays);
1317   Операция — struct FSortByDateNewestFirst { bool operator()(const FString& A, const FString& B) const { const FDateTime TimestampA = IFileManager::Get().GetTimeStamp(*A); const FDateTime TimestampB = IFileManager::Get().GetTimeStamp(*B); return TimestampB < TimestampA; } }
1327   Перебор — for (TPair<FString, TArray<FString>>& Pair : LogToPaths)
1329     Объявляет — TArray<FString>& FilePaths = Pair.Value;
1332     Вызывает FilePaths.Sort(FSortByDateNewestFirst())
1335     Цикл — for (int32 PathIndex = FilePaths.Num() - 1; PathIndex >= 0; --PathIndex)
1337       Объявляет — const FString& FilePath = FilePaths[PathIndex];
1339       Если (IFileManager::Get().GetFileAgeSeconds(*FilePath) > MaxFileAgeSeconds)
1341         Вызывает UE_LOGF(LogStreaming, Log, "Deleting old log file %ls", *FilePath)
1342         Вызывает IFileManager::Get().Delete(*FilePath)
1343         Вызывает FilePaths.RemoveAt(PathIndex)
1348     Если (MaxLogFilesOnDisk >= 0 && FilePaths.Num() > MaxLogFilesOnDisk)
1350       Цикл — for (int32 PathIndex = FilePaths.Num() - 1; PathIndex >= 0 && FilePaths.Num() > MaxLogFilesOnDisk; --PathIndex)
1352         Если (FOutputDeviceFile::IsBackupCopy(*FilePaths[PathIndex]))
1354           Вызывает IFileManager::Get().Delete(*FilePaths[PathIndex])
1355           Вызывает FilePaths.RemoveAt(PathIndex)
1363 Объявляет — TArray<FString> Directories;
1364 Вызывает IFileManager::Get().FindFiles(Directories, *FString::Printf(TEXT("%s/UE4CC*"), *FPaths::ProjectLogDir()), false, true)
1365 Вызывает IFileManager::Get().FindFiles(Directories, *FString::Printf(TEXT("%s/UECC*"), *FPaths::ProjectLogDir()), false, true)
1367 Перебор — for (const FString& Dir : Directories)
1369   Объявляет — const FString CrashConfigDirectory = FPaths::ProjectLogDir() / Dir;
1370   Вызывает IFileManager::Get().DeleteDirectory(*CrashConfigDirectory, false, true)
```

<a id="sym-1199661"></a>

## FMaintenance::DeleteOldLogs::FSortByDateNewestFirst::operator ()

Source/Runtime/Core/Private/Misc/FileHelper.cpp, строка 1319 · function

```
bool FMaintenance::DeleteOldLogs::FSortByDateNewestFirst::operator ()(const FString & A,const FString & B) const
```

AST · строки 1319–1324

```
1321 Объявляет — const FDateTime TimestampA = IFileManager::Get().GetTimeStamp(*A);
1322 Объявляет — const FDateTime TimestampB = IFileManager::Get().GetTimeStamp(*B);
1323 Возвращает TimestampB < TimestampA
```

<a id="sym-1199662"></a>

## FFnv::MemFnv32

Source/Runtime/Core/Private/Misc/Fnv.cpp, строка 7 · function

```
uint32 FFnv::MemFnv32(const void * InData,int32 Length,uint32 InOffset)
```

AST · строки 7–23

```
10 Объявляет — static const uint32 Offset = 0x811c9dc5;
11 Объявляет — static const uint32 Prime = 0x01000193;
13 Объявляет — const uint8* __restrict Data = (uint8*)InData;
15 Объявляет — uint32 Fnv = Offset+InOffset;
16 Цикл — for (; Length; --Length)
18   Обновляет Fnv операцией ^= с *Data++
19   Обновляет Fnv операцией *= с Prime
22 Возвращает Fnv
```

<a id="sym-1199663"></a>

## FFnv::MemFnv64

Source/Runtime/Core/Private/Misc/Fnv.cpp, строка 26 · function

```
uint64 FFnv::MemFnv64(const void * InData,int32 Length,uint64 InOffset)
```

AST · строки 26–42

```
29 Объявляет — static const uint64 Offset = 0xcbf29ce484222325;
30 Объявляет — static const uint64 Prime = 0x00000100000001b3;
32 Объявляет — const uint8* __restrict Data = (uint8*)InData;
34 Объявляет — uint64 Fnv = Offset+InOffset;
35 Цикл — for (; Length; --Length)
37   Обновляет Fnv операцией ^= с *Data++
38   Обновляет Fnv операцией *= с Prime
41 Возвращает Fnv
```

<a id="sym-1199664"></a>

## ForkInternal::IsRealForkRequested

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 25 · function

```
bool ForkInternal::IsRealForkRequested()
```

AST · строки 25–30

```
28 Объявляет — static const bool bRealForkRequested = FParse::Param(FCommandLine::IsInitialized() ? FCommandLine::Get() : TEXT(""), TEXT("WaitAndFork"));
29 Возвращает bRealForkRequested
```

<a id="sym-1199665"></a>

## ForkInternal::IsFakeForking

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 37 · function

```
bool ForkInternal::IsFakeForking()
```

AST · строки 37–61

```
40 Ветка препроцессора — #if !UE_SERVER
42   Возвращает false
43   Ветка препроцессора — #else
44     Объявляет — const bool bRealForkRequested = ForkInternal::IsRealForkRequested();
45     Если (bRealForkRequested)
47       Возвращает false
50     Ветка препроцессора — #if DEFAULT_SERVER_FAKE_FORKS
52       Объявляет — static const bool bNoFakeForking = FParse::Param(FCommandLine::Get(), TEXT("NoFakeForking"));
53       Возвращает !bNoFakeForking
54       Ветка препроцессора — #else
56         Объявляет — static const bool bDoFakeForking = FParse::Param(FCommandLine::Get(), TEXT("FakeForking"));
57         Возвращает bDoFakeForking
```

<a id="sym-1199666"></a>

## FForkProcessHelper::IsForkedChildProcess

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 64 · function

```
bool FForkProcessHelper::IsForkedChildProcess()
```

AST · строки 64–67

```
66 Возвращает ForkInternal::bIsForkedChildProcess
```

<a id="sym-1199667"></a>

## FForkProcessHelper::SetIsForkedChildProcess

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 69 · function

```
void FForkProcessHelper::SetIsForkedChildProcess(uint16 ChildIndex)
```

AST · строки 69–73

```
71 Записывает в ForkInternal::bIsForkedChildProcess значение true
72 Записывает в ForkInternal::ChildProcessIndex значение ChildIndex
```

<a id="sym-1199668"></a>

## FForkProcessHelper::GetForkedChildProcessIndex

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 75 · function

```
uint16 FForkProcessHelper::GetForkedChildProcessIndex()
```

AST · строки 75–78

```
77 Возвращает ForkInternal::ChildProcessIndex
```

<a id="sym-1199669"></a>

## FForkProcessHelper::IsForkRequested

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 80 · function

```
bool FForkProcessHelper::IsForkRequested()
```

AST · строки 80–83

```
82 Возвращает ForkInternal::IsRealForkRequested() || ForkInternal::IsFakeForking()
```

<a id="sym-1199670"></a>

## FForkProcessHelper::OnForkingOccured

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 86 · function

```
void FForkProcessHelper::OnForkingOccured()
```

AST · строки 86–101

```
88 Если (SupportsMultithreadingPostFork())
90   Вызывает ensureMsgf(UE::Private::GMalloc->IsInternallyThreadSafe(), TEXT("The BaseAllocator %s is not threadsafe. Switch to a multithread allocator or ensure the FMallocThreadSafeProxy wraps it."), UE::Private::GMalloc->GetDescriptiveName())
92   Записывает в ForkInternal::bIsForkedMultithreadInstance значение true
95   Объявляет — TArray<FRunnableThread*> ForkableThreads = FThreadManager::Get().GetForkableThreads();
96   Перебор — for (FRunnableThread* ForkableThread : ForkableThreads)
98     Вызывает ForkableThread->OnPostFork()
```

<a id="sym-1199671"></a>

## FForkProcessHelper::IsForkedMultithreadInstance

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 103 · function

```
bool FForkProcessHelper::IsForkedMultithreadInstance()
```

AST · строки 103–106

```
105 Возвращает ForkInternal::bIsForkedMultithreadInstance
```

<a id="sym-1199672"></a>

## FForkProcessHelper::SupportsMultithreadingPostFork

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 108 · function

```
bool FForkProcessHelper::SupportsMultithreadingPostFork()
```

AST · строки 108–125

```
110 Если (!FCommandLine::IsInitialized())
113   Возвращает DEFAULT_FORK_PROCESS_MULTITHREAD
116 Ветка препроцессора — #if DEFAULT_FORK_PROCESS_MULTITHREAD
118   Объявляет — static bool bSupportsMT = FParse::Param(FCommandLine::Get(), TEXT("DisablePostForkThreading")) == false;
119   Возвращает bSupportsMT
120   Ветка препроцессора — #else
122     Объявляет — static bool bSupportsMT = FParse::Param(FCommandLine::Get(), TEXT("PostForkThreading")) == true;
123     Возвращает bSupportsMT
```

<a id="sym-1199673"></a>

## FForkProcessHelper::LowLevelPreFork

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 127 · function

```
void FForkProcessHelper::LowLevelPreFork()
```

Передаёт управление UE::Private::GMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает UE::Private::GMalloc->OnPreFork()
```

<a id="sym-1199674"></a>

## FForkProcessHelper::LowLevelPostForkParent

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 132 · function

```
void FForkProcessHelper::LowLevelPostForkParent()
```

AST · строки 132–135

```
133 Пустое тело функции.
```

<a id="sym-1199675"></a>

## FForkProcessHelper::LowLevelPostForkChild

Source/Runtime/Core/Private/Misc/Fork.cpp, строка 137 · function

```
void FForkProcessHelper::LowLevelPostForkChild(uint16 ChildIndex)
```

AST · строки 137–141

```
139 Вызывает FForkProcessHelper::SetIsForkedChildProcess(ChildIndex)
140 Вызывает UE::Private::GMalloc->OnPostFork()
```

<a id="sym-1199676"></a>

## FFrameNumber::Serialize

Source/Runtime/Core/Private/Misc/FrameNumber.cpp, строка 11 · function

```
bool FFrameNumber::Serialize(FArchive & Ar)
```

AST · строки 11–15

```
13 Операция — Ar << Value
14 Возвращает true
```

<a id="sym-1199677"></a>

## operator <<

Source/Runtime/Core/Private/Misc/FrameNumber.cpp, строка 17 · function

```
FArchive & operator <<(FArchive & Ar,FFrameNumber & FrameNumber)
```

Границы Ctags · строки 17–20

```
19 Возвращает Ar << FrameNumber.Value
```

<a id="sym-1199678"></a>

## FFrameRateParser::FFrameRateParser

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 53 · function

```
FFrameRateParser::FFrameRateParser()
```

AST · строки 53–92

```
55 Объявляет — using namespace ExpressionParser;
57 Вызывает TokenDefinitions.IgnoreWhitespace()
58 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSeconds>)
59 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FFramesPerSecond>)
60 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FNonDropFrame>)
61 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FDropFrame>)
62 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FForwardSlash>)
63 Вызывает TokenDefinitions.DefineToken(&ConsumeLocalizedNumberWithAgnosticFallback)
65 Вызывает Grammar.DefineBinaryOperator<FForwardSlash>(1)
66 Вызывает Grammar.DefinePostUnaryOperator<FSeconds>()
67 Вызывает Grammar.DefinePostUnaryOperator<FFramesPerSecond>()
68 Вызывает Grammar.DefinePostUnaryOperator<FNonDropFrame>()
69 Вызывает Grammar.DefinePostUnaryOperator<FDropFrame>()
71 Вызывает JumpTable.MapPostUnary<FSeconds>( [](double In) -> FExpressionResult { if (FMath::RoundToDouble(In) == In && In > 0.0 && In < TNumericLimits<int32>::Max()) { return MakeValue(FFrameRate(1, static_cast<int32>(In))); } return MakeFrameRateFromInterval(In); } )
81 Вызывает JumpTable.MapPostUnary<FFramesPerSecond>([](double In) -> FExpressionResult { return MakeFrameRateFromFPS(In); })
82 Вызывает JumpTable.MapPostUnary<FNonDropFrame>([](double In) -> FExpressionResult { return MakeFrameRateFromFPS(In); })
83 Вызывает JumpTable.MapPostUnary<FDropFrame>([](double In) -> FExpressionResult { if (!FMath::IsNearlyEqual(In, NTSC_30_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER) && !FMath::IsNearlyEqual(In, NTSC_60_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER)) { return MakeError(FText::Format(LOCTEXT("InvalidDropFrameFPS", "Drop frame not supported for FPS specified: {0}.\nDrop frame timecode is only supported for NTSC_30 ({1}fps) and NTSC_60 ({2}fps) frame rates."), In, NTSC_30_FPS, NTSC_60_FPS)); } return MakeFrameRateFromFPS(In); })
91 Вызывает JumpTable.MapBinary<FForwardSlash>([](double A, double B) -> FExpressionResult { return MakeFrameRate(A, B); })
```

<a id="sym-1199679"></a>

## FFrameRateParser::FFrameRateParser::__anon92fcb41d0202

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 73 · function

```
FExpressionResult FFrameRateParser::FFrameRateParser::__anon92fcb41d0202(double In)
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — []
74 Если (FMath::RoundToDouble(In) == In && In > 0.0 && In < TNumericLimits<int32>::Max())
76   Возвращает MakeValue(FFrameRate(1, static_cast<int32>(In)))
78 Возвращает MakeFrameRateFromInterval(In)
```

<a id="sym-1199680"></a>

## FFrameRateParser::FFrameRateParser::__anon92fcb41d0302

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 81 · function

```
FExpressionResult FFrameRateParser::FFrameRateParser::__anon92fcb41d0302(double In)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Возвращает MakeFrameRateFromFPS(In)
```

<a id="sym-1199681"></a>

## FFrameRateParser::FFrameRateParser::__anon92fcb41d0402

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 82 · function

```
FExpressionResult FFrameRateParser::FFrameRateParser::__anon92fcb41d0402(double In)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает MakeFrameRateFromFPS(In)
```

<a id="sym-1199682"></a>

## FFrameRateParser::FFrameRateParser::__anon92fcb41d0502

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 83 · function

```
FExpressionResult FFrameRateParser::FFrameRateParser::__anon92fcb41d0502(double In)
```

Лямбда AST · строки 83–90

```
83 Захват лямбды — []
84 Если (!FMath::IsNearlyEqual(In, NTSC_30_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER) && !FMath::IsNearlyEqual(In, NTSC_60_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER))
86   Возвращает MakeError(FText::Format(LOCTEXT("InvalidDropFrameFPS", "Drop frame not supported for FPS specified: {0}.\nDrop frame timecode is only supported for NTSC_30 ({1}fps) and NTSC_60 ({2}fps) frame rates."), In, NTSC_30_FPS, NTSC_60_FPS))
89 Возвращает MakeFrameRateFromFPS(In)
```

<a id="sym-1199683"></a>

## FFrameRateParser::FFrameRateParser::__anon92fcb41d0602

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 91 · function

```
FExpressionResult FFrameRateParser::FFrameRateParser::__anon92fcb41d0602(double A, double B)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает MakeFrameRate(A, B)
```

<a id="sym-1199684"></a>

## FFrameRateParser::Evaluate

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 94 · function

```
TValueOrError<FFrameRate,FExpressionError> FFrameRateParser::Evaluate(const TCHAR * InExpression) const
```

AST · строки 94–137

```
96 Объявляет — using namespace ExpressionParser;
98 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TokenDefinitions);
99 Если (!LexResult.IsValid())
101   Возвращает MakeError(LexResult.StealError())
104 Объявляет — TValueOrError<TArray<FCompiledToken>, FExpressionError> CompilationResult = ExpressionParser::Compile(LexResult.StealValue(), Grammar);
105 Если (!CompilationResult.IsValid())
107   Возвращает MakeError(CompilationResult.StealError())
110 Объявляет — TOperatorEvaluationEnvironment<> Env(JumpTable, nullptr);
111 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(CompilationResult.GetValue(), Env);
112 Если (!Result.IsValid())
114   Возвращает MakeError(Result.GetError())
117 Объявляет — FExpressionNode& Node = Result.GetValue();
119 Если (const double* Number = Node.Cast<double>())
121   Объявляет — FExpressionResult ParseResult = (*Number > 1) ? MakeFrameRateFromFPS(*Number) : MakeFrameRateFromInterval(*Number);
122   Если (!ParseResult.IsValid())
124     Возвращает MakeError(ParseResult.StealError())
126   Иначе
126     Если (const FFrameRate* FrameRate = ParseResult.GetValue().Cast<FFrameRate>())
128       Возвращает MakeValue(*FrameRate)
131 Иначе
131   Если (const FFrameRate* FrameRate = Node.Cast<FFrameRate>())
133     Возвращает MakeValue(*FrameRate)
136 Возвращает MakeError(LOCTEXT("UnrecognizedResult", "Unrecognized result returned from expression"))
```

<a id="sym-1199685"></a>

## FFrameRateParser::Get

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 139 · function

```
FFrameRateParser & FFrameRateParser::Get()
```

Границы Ctags · строки 139–143

```
141 Объявляет — static FFrameRateParser StaticFrameRateParser;
142 Возвращает StaticFrameRateParser
```

<a id="sym-1199686"></a>

## FFrameRateParser::MakeFrameRate

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 147 · function

```
FExpressionResult FFrameRateParser::MakeFrameRate(double A,double B)
```

AST · строки 147–162

```
149 Объявляет — double MaxInteger = TNumericLimits<int32>::Max();
150 Объявляет — double IntPartA = 0.0, IntPartB = 0.0;
152 Если (A <= 0.0 || FMath::Modf(A, &IntPartA) != 0.0 || IntPartA > MaxInteger)
154   Возвращает MakeError(FText::Format(LOCTEXT("InvalidNumerator", "Invalid framerate numerator: {0}"), A))
156 Иначе
156   Если (B <= 0.0 || FMath::Modf(B, &IntPartB) != 0.0 || IntPartB > MaxInteger)
158     Возвращает MakeError(FText::Format(LOCTEXT("InvalidDenominator", "Invalid framerate denominator: {0}"), B))
161 Возвращает MakeValue(FFrameRate(static_cast<int32>(IntPartA), static_cast<int32>(IntPartB)))
```

<a id="sym-1199687"></a>

## FFrameRateParser::MakeFrameRateFromFPS

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 164 · function

```
FExpressionResult FFrameRateParser::MakeFrameRateFromFPS(double InFPS)
```

AST · строки 164–192

```
166 Если (InFPS <= 0.0 || InFPS >= TNumericLimits<int32>::Max())
168   Возвращает MakeError(FText::Format(LOCTEXT("OutOfBoundsFPS", "Invalid FPS specified: {0} (out of bounds)"), InFPS))
171 Объявляет — double RoundedFPS = FMath::RoundToDouble(InFPS);
172 Если (RoundedFPS != InFPS)
175   Если (FMath::IsNearlyEqual(InFPS, NTSC_24_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER))
177     Возвращает MakeValue(FFrameRate(NTSC_24_Numerator, NTSC_Denominator))
179   Иначе
179     Если (FMath::IsNearlyEqual(InFPS, NTSC_30_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER))
181       Возвращает MakeValue(FFrameRate(NTSC_30_Numerator, NTSC_Denominator))
183     Иначе
183       Если (FMath::IsNearlyEqual(InFPS, NTSC_60_FPS, UE_DOUBLE_KINDA_SMALL_NUMBER))
185         Возвращает MakeValue(FFrameRate(NTSC_60_Numerator, NTSC_Denominator))
188   Возвращает MakeError(FText::Format(LOCTEXT("FractionalFrameRate_Format", "Fractional FPS specified: {0}.\nPlease use x/y notation to define such framerates."), InFPS))
191 Возвращает MakeValue(FFrameRate(static_cast<int32>(RoundedFPS), 1))
```

<a id="sym-1199688"></a>

## FFrameRateParser::MakeFrameRateFromInterval

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 194 · function

```
FExpressionResult FFrameRateParser::MakeFrameRateFromInterval(double InSecondInterval)
```

AST · строки 194–202

```
196 Если (InSecondInterval <= 0.0)
198   Возвращает MakeError(FText::Format(LOCTEXT("InvalidInterval", "Invalid interval specified: {0}"), InSecondInterval))
201 Возвращает MakeFrameRateFromFPS(1.0 / InSecondInterval)
```

<a id="sym-1199689"></a>

## FFrameRate::MaxSeconds

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 210 · function

```
double FFrameRate::MaxSeconds() const
```

AST · строки 210–213

```
212 Возвращает FFrameNumber(TNumericLimits<int32>::Max()) / *this
```

<a id="sym-1199690"></a>

## FFrameRate::ToPrettyText

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 215 · function

```
FText FFrameRate::ToPrettyText() const
```

AST · строки 215–230

```
217 Объявляет — double FPS = AsDecimal();
218 Если (FPS > 1)
224   Возвращает FText::Format(NSLOCTEXT("FFrameRate", "FPS_Format", "{0} fps"), FText::AsNumber(FPS, &FNumberFormattingOptions::DefaultNoGrouping()))
226 Иначе
228   Возвращает FText::Format(NSLOCTEXT("FFrameRate", "Seconds_Format", "{0} s"), 1.0/FPS)
```

<a id="sym-1199691"></a>

## FFrameRate::ComputeGridSpacing

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 232 · function

```
bool FFrameRate::ComputeGridSpacing(float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx,float DesiredMajorTickPx) const
```

AST · строки 232–335

```
234 Если (PixelsPerSecond <= 0.f)
236   Возвращает false
239 Объявляет — const int32 RoundedFPS = static_cast<int32>(FMath::Clamp(FMath::RoundToDouble(AsDecimal()), 0.0, static_cast<double>(TNumericLimits<int32>::Max())));
242 Объявляет — static float TimeDisplayThresholdExponent = -0.169f;
243 Объявляет — const float TimeExponent = FMath::LogX(60.f, MinTickPx / PixelsPerSecond);
245 Если (TimeExponent >= TimeDisplayThresholdExponent)
247   Объявляет — const float TimeOrder = FMath::Pow(60.f, FMath::FloorToFloat(FMath::LogX(60.f, DesiredMajorTickPx / PixelsPerSecond)));
250   Объявляет — static const int32 DesirableBases[] = { 1, 2, 5, 10, 30, 60 };
251   Объявляет — static const int32 NumDesirableBases = UE_ARRAY_COUNT(DesirableBases);
253   Объявляет — const float ScaleFloat= FMath::CeilToFloat(DesiredMajorTickPx / PixelsPerSecond / TimeOrder);
254   Объявляет — const int32 Scale = FMath::TruncToInt(ScaleFloat);
255   Объявляет — const int32 BaseIndex = FMath::Min(static_cast<int32>(Algo::LowerBound(DesirableBases, Scale)), NumDesirableBases-1);
257   Объявляет — const int32 Base = DesirableBases[BaseIndex];
258   Объявляет — const float MajorIntervalSecondsFloat = FMath::RoundToFloat(FMath::Pow(static_cast<float>(Base), FMath::CeilToFloat(FMath::LogX(static_cast<float>(Base), ScaleFloat))));
259   Объявляет — const int32 MajorIntervalSeconds = FMath::TruncToInt(MajorIntervalSecondsFloat);
261   Записывает в OutMajorInterval значение TimeOrder * MajorIntervalSecondsFloat
262   Записывает в OutMinorDivisions значение static_cast<int32>(FMath::Min(FMath::RoundUpToPowerOfTwo(static_cast<uint32>(OutMajorInterval / (MinTickPx / PixelsPerSecond))), static_cast<uint32>(TNumericLimits<int32>::Max())))
265   Записывает в OutMinorDivisions значение 0
266   Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
268     Если (Base % DesirableBases[DivIndex] == 0)
270       Объявляет — int32 MinorDivisions = MajorIntervalSeconds/DesirableBases[DivIndex];
271       Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
273         Записывает в OutMinorDivisions значение MinorDivisions
274         Выходит из ближайшего цикла или switch — break;
279 Иначе
279   Если (RoundedFPS > 0)
282     Объявляет — TArray<int32, TInlineAllocator<10>> CommonBases;
286     Объявляет — int32 LowestBase = RoundedFPS;
287     Цикл — for (;;)
289       Вызывает CommonBases.Add(LowestBase)
291       Если (LowestBase % 2 == 0)
291         Записывает в LowestBase значение LowestBase / 2
292       Иначе
292         Если (LowestBase % 3 == 0)
292           Записывает в LowestBase значение LowestBase / 3
293         Иначе
293           Если (LowestBase % 5 == 0)
293             Записывает в LowestBase значение LowestBase / 5
294           Иначе
294             Выходит из ближайшего цикла или switch — break;
298     Вызывает Algo::Reverse(CommonBases)
300     Объявляет — const float ScaleFloat= FMath::CeilToFloat(static_cast<float>(DesiredMajorTickPx / PixelsPerSecond * AsDecimal()));
301     Объявляет — const int32 Scale = FMath::TruncToInt(ScaleFloat);
302     Объявляет — const int32 BaseIndex = FMath::Min(Algo::LowerBound(CommonBases, Scale), CommonBases.Num()-1);
303     Объявляет — const int32 Base = CommonBases[BaseIndex];
305     Объявляет — int32 MajorIntervalFrames = FMath::CeilToInt(ScaleFloat / float(Base)) * Base;
306     Записывает в OutMajorInterval значение MajorIntervalFrames * AsInterval()
309     Записывает в OutMinorDivisions значение 0
310     Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
312       Если (Base % CommonBases[DivIndex] == 0)
314         Объявляет — int32 MinorDivisions = MajorIntervalFrames/CommonBases[DivIndex];
315         Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
317           Записывает в OutMinorDivisions значение MinorDivisions
318           Выходит из ближайшего цикла или switch — break;
323   Иначе
326     Объявляет — const float TimeOrder = FMath::Pow(10.f, FMath::FloorToFloat(FMath::LogX(10.f, DesiredMajorTickPx / PixelsPerSecond)));
327     Объявляет — const float Scale = FMath::CeilToFloat(DesiredMajorTickPx / PixelsPerSecond / TimeOrder);
329     Объявляет — static float RoundToBase = 5.f;
330     Записывает в OutMajorInterval значение TimeOrder * FMath::Pow(RoundToBase, FMath::CeilToFloat(FMath::LogX(RoundToBase, Scale)))
331     Записывает в OutMinorDivisions значение FMath::RoundUpToPowerOfTwo(static_cast<uint32>(OutMajorInterval / (MinTickPx / PixelsPerSecond)))
334 Возвращает OutMajorInterval != 0
```

<a id="sym-1199692"></a>

## ParseFrameRate

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 337 · function

```
TValueOrError<FFrameRate,FExpressionError> ParseFrameRate(const TCHAR * FrameRateString)
```

AST · строки 337–341

```
339 Объявляет — FFrameRateParser& StaticFrameRateParser = FFrameRateParser::Get();
340 Возвращает StaticFrameRateParser.Evaluate(FrameRateString)
```

<a id="sym-1199693"></a>

## TryParseString

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 343 · function

```
bool TryParseString(FFrameRate & OutFrameRate,const TCHAR * InString)
```

AST · строки 343–354

```
345 Объявляет — FFrameRateParser& StaticFrameRateParser = FFrameRateParser::Get();
346 Объявляет — TValueOrError<FFrameRate, FExpressionError> ParseResult = StaticFrameRateParser.Evaluate(InString);
347 Если (ParseResult.IsValid())
349   Записывает в OutFrameRate значение ParseResult.GetValue()
350   Возвращает true
353 Возвращает false
```

<a id="sym-1199694"></a>

## operator <<

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 356 · function

```
FArchive & operator <<(FArchive & Ar,FFrameRate & FrameRate)
```

Границы Ctags · строки 356–362

```
358 Операция — Ar << FrameRate.Numerator
359 Операция — Ar << FrameRate.Denominator
361 Возвращает Ar
```

<a id="sym-1199695"></a>

## FFrameRate::Serialize

Source/Runtime/Core/Private/Misc/FrameRate.cpp, строка 364 · function

```
bool FFrameRate::Serialize(FArchive & Ar)
```

AST · строки 364–370

```
366 Операция — Ar << Numerator
367 Операция — Ar << Denominator
369 Возвращает true
```

<a id="sym-1199696"></a>

## FGuid::ExportTextItem

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 29 · function

```
bool FGuid::ExportTextItem(FString & ValueStr,FGuid const & DefaultValue,UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

AST · строки 29–34

```
31 Вызывает AppendString(ValueStr, EGuidFormats::Digits)
33 Возвращает true
```

<a id="sym-1199697"></a>

## FGuid::ImportTextItem

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 37 · function

```
bool FGuid::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,class UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 37–54

```
39 Объявляет — constexpr int32 GuidStrLen = 32;
41 Если (FPlatformString::Strnlen(Buffer, GuidStrLen) < GuidStrLen)
43   Возвращает false
46 Если (!ParseExact(FStringView(Buffer, GuidStrLen), EGuidFormats::Digits, *this))
48   Возвращает false
51 Обновляет Buffer операцией += с GuidStrLen
53 Возвращает true
```

<a id="sym-1199698"></a>

## FGuid::AppendString

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 57 · function

```
void FGuid::AppendString(FString & Out,EGuidFormats Format) const
```

AST · строки 57–137

```
59 Выбор ветви — switch (Format)
61   Ветка EGuidFormats::DigitsWithHyphens
62     Вызывает Out.Appendf(TEXT("%08X-%04X-%04X-%04X-%04X%08X"), A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
63     Завершает вызов без значения
65   Ветка EGuidFormats::DigitsWithHyphensLower
66     Вызывает Out.Appendf(TEXT("%08x-%04x-%04x-%04x-%04x%08x"), A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
67     Завершает вызов без значения
69   Ветка EGuidFormats::DigitsWithHyphensInBraces
70     Вызывает Out.Appendf(TEXT("{%08X-%04X-%04X-%04X-%04X%08X}"), A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
71     Завершает вызов без значения
73   Ветка EGuidFormats::DigitsWithHyphensInParentheses
74     Вызывает Out.Appendf(TEXT("(%08X-%04X-%04X-%04X-%04X%08X)"), A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
75     Завершает вызов без значения
77   Ветка EGuidFormats::HexValuesInBraces
78     Вызывает Out.Appendf(TEXT("{0x%08X,0x%04X,0x%04X,{0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X}}"), A, B >> 16, B & 0xFFFF, C >> 24, (C >> 16) & 0xFF, (C >> 8) & 0xFF, C & 0XFF, D >> 24, (D >> 16) & 0XFF, (D >> 8) & 0XFF, D & 0XFF)
79     Завершает вызов без значения
81   Ветка EGuidFormats::UniqueObjectGuid
82     Вызывает Out.Appendf(TEXT("%08X-%08X-%08X-%08X"), A, B, C, D)
83     Завершает вызов без значения
85   Ветка EGuidFormats::Short
87     Объявляет — uint32 Bytes[4] = { NETWORK_ORDER32(A), NETWORK_ORDER32(B), NETWORK_ORDER32(C), NETWORK_ORDER32(D) };
88     Объявляет — TCHAR Buffer[25];
89     Объявляет — int32 Len = FBase64::Encode(reinterpret_cast<const uint8*>(Bytes), sizeof(Bytes), Buffer);
90     Объявляет — TArrayView<TCHAR> Result(Buffer, Len);
92     Вызывает Algo::Replace(Result, '+', '-')
93     Вызывает Algo::Replace(Result, '/', '_')
96     Вызывает check(Len == 24)
97     Вызывает Result.LeftChopInline(2)
99     Вызывает Out.Append(Result)
100     Завершает вызов без значения
103   Ветка EGuidFormats::Base36Encoded
105     Объявляет — static const uint8 Alphabet[36] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z' };
112     Объявляет — FUInt128 Value(A, B, C, D);
114     Объявляет — TStaticArray<TCHAR, 25> Result;
115     Цикл — for (int32 I = 24; I >= 0; --I)
117       Объявляет — uint32 Remainder;
118       Записывает в Value значение Value.Divide(36, Remainder)
119       Записывает в Result[I] значение Alphabet[Remainder]
122     Вызывает Out.Append(Result)
123     Завершает вызов без значения
126   Ветка EGuidFormats::DigitsLower
127     Вызывает Out.Appendf(TEXT("%08x%08x%08x%08x"), A, B, C, D)
128     Завершает вызов без значения
130   Ветка default
132     Объявляет — uint32 Bytes[4] = { NETWORK_ORDER32(A), NETWORK_ORDER32(B), NETWORK_ORDER32(C), NETWORK_ORDER32(D) };
133     Вызывает BytesToHex(reinterpret_cast<const uint8*>(Bytes), sizeof(Bytes), Out)
134     Завершает вызов без значения
```

<a id="sym-1199699"></a>

## FGuid::AppendString

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 139 · function

```
void FGuid::AppendString(FAnsiStringBuilderBase & Builder,EGuidFormats Format) const
```

AST · строки 139–216

```
141 Выбор ветви — switch (Format)
143   Ветка EGuidFormats::DigitsWithHyphens
144     Вызывает Builder.Appendf("%08X-%04X-%04X-%04X-%04X%08X", A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
145     Завершает вызов без значения
147   Ветка EGuidFormats::DigitsWithHyphensLower
148     Вызывает Builder.Appendf("%08x-%04x-%04x-%04x-%04x%08x", A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
149     Завершает вызов без значения
151   Ветка EGuidFormats::DigitsWithHyphensInBraces
152     Вызывает Builder.Appendf("{%08X-%04X-%04X-%04X-%04X%08X}", A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
153     Завершает вызов без значения
155   Ветка EGuidFormats::DigitsWithHyphensInParentheses
156     Вызывает Builder.Appendf("(%08X-%04X-%04X-%04X-%04X%08X)", A, B >> 16, B & 0xFFFF, C >> 16, C & 0xFFFF, D)
157     Завершает вызов без значения
159   Ветка EGuidFormats::HexValuesInBraces
160     Вызывает Builder.Appendf("{0x%08X,0x%04X,0x%04X,{0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X}}", A, B >> 16, B & 0xFFFF, C >> 24, (C >> 16) & 0xFF, (C >> 8) & 0xFF, C & 0XFF, D >> 24, (D >> 16) & 0XFF, (D >> 8) & 0XFF, D & 0XFF)
162     Завершает вызов без значения
164   Ветка EGuidFormats::UniqueObjectGuid
165     Вызывает Builder.Appendf("%08X-%08X-%08X-%08X", A, B, C, D)
166     Завершает вызов без значения
168   Ветка EGuidFormats::Short
170     Объявляет — uint32 Bytes[4] = { NETWORK_ORDER32(A), NETWORK_ORDER32(B), NETWORK_ORDER32(C), NETWORK_ORDER32(D) };
171     Объявляет — int32 Index = Builder.AddUninitialized(24);
172     Объявляет — TArrayView<ANSICHAR> Result(Builder.GetData() + Index, 24);
173     Объявляет — int32 Len = FBase64::Encode(reinterpret_cast<const uint8*>(Bytes), sizeof(Bytes), Result.GetData());
175     Вызывает Algo::Replace(Result, '+', '-')
176     Вызывает Algo::Replace(Result, '/', '_')
179     Вызывает check(Len == 24)
180     Вызывает Builder.RemoveSuffix(2)
181     Завершает вызов без значения
184   Ветка EGuidFormats::Base36Encoded
186     Объявляет — static const uint8 Alphabet[36] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z' };
193     Объявляет — FUInt128 Value(A, B, C, D);
195     Объявляет — int32 Index = Builder.AddUninitialized(25);
196     Объявляет — TArrayView<ANSICHAR> Result(Builder.GetData() + Index, 25);
198     Цикл — for (int32 I = 24; I >= 0; --I)
200       Объявляет — uint32 Remainder;
201       Записывает в Value значение Value.Divide(36, Remainder)
202       Записывает в Result[I] значение Alphabet[Remainder]
205     Завершает вызов без значения
208   Ветка EGuidFormats::DigitsLower
209     Вызывает Builder.Appendf("%08x%08x%08x%08x", A, B, C, D)
210     Завершает вызов без значения
212   Ветка default
213     Вызывает Builder.Appendf("%08X%08X%08X%08X", A, B, C, D)
214     Завершает вызов без значения
```

<a id="sym-1199700"></a>

## FGuid::AppendString

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 218 · function

```
void FGuid::AppendString(FUtf8StringBuilderBase & Builder,EGuidFormats Format) const
```

AST · строки 218–223

```
220 Объявляет — TAnsiStringBuilder<70> AnsiBuilder;
221 Вызывает AppendString(AnsiBuilder, Format)
222 Вызывает Builder.Append(AnsiBuilder)
```

<a id="sym-1199701"></a>

## FGuid::AppendString

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 225 · function

```
void FGuid::AppendString(FWideStringBuilderBase & Builder,EGuidFormats Format) const
```

AST · строки 225–230

```
227 Объявляет — TAnsiStringBuilder<70> AnsiBuilder;
228 Вызывает AppendString(AnsiBuilder, Format)
229 Вызывает Builder.Append(AnsiBuilder)
```

<a id="sym-1199702"></a>

## FGuid::NewGuid

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 236 · function

```
FGuid FGuid::NewGuid()
```

AST · строки 236–242

```
238 Объявляет — FGuid Result(0, 0, 0, 0);
239 Вызывает FPlatformMisc::CreateGuid(Result)
241 Возвращает Result
```

<a id="sym-1199703"></a>

## FGuid::NewDeterministicGuid

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 244 · function

```
FGuid FGuid::NewDeterministicGuid(FStringView ObjectPath,uint64 Seed)
```

AST · строки 244–260

```
247 Объявляет — TUtf8StringBuilder<1024> Utf8ObjectPath(InPlace, ObjectPath);
249 Объявляет — FBlake3 Builder;
252 Объявляет — static FGuid BaseVersion(TEXT("182b8dd3-f963-477f-a57d-70a339d922d8"));
253 Вызывает Builder.Update(&BaseVersion, sizeof(FGuid))
254 Вызывает Builder.Update(&Seed, sizeof(Seed))
255 Вызывает Builder.Update(Utf8ObjectPath.GetData(), Utf8ObjectPath.Len() * sizeof(UTF8CHAR))
257 Объявляет — FBlake3Hash Hash = Builder.Finalize();
259 Возвращает NewGuidFromHash(Hash)
```

<a id="sym-1199704"></a>

## FGuid::NewGuidFromHash

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 262 · function

```
FGuid FGuid::NewGuidFromHash(const FBlake3Hash & Hash)
```

AST · строки 262–267

```
266 Возвращает NewGuidFromHashBytes(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
```

<a id="sym-1199705"></a>

## FGuid::NewGuidFromHashBytes

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 269 · function

```
FGuid FGuid::NewGuidFromHashBytes(const void * HashData,int64 DataLen)
```

AST · строки 269–295

```
271 Объявляет — alignas(uint32) uint8 Buffer[16];
272 Если (DataLen < 16 || !IsAligned(HashData, alignof(uint32)))
274   Вызывает FMemory::Memcpy(Buffer, HashData, FMath::Min(DataLen, 16))
275   Если (DataLen < 16)
277     Вызывает FMemory::Memzero(&Buffer[DataLen], 16 - DataLen)
279   Записывает в HashData значение Buffer
280   Записывает в DataLen значение 16
283 Объявляет — const uint32* HashInts = reinterpret_cast<const uint32*>(HashData);
284 Объявляет — uint32 A = uint32(HashInts[0]);
285 Объявляет — uint32 B = uint32(HashInts[1]);
286 Объявляет — uint32 C = uint32(HashInts[2]);
287 Объявляет — uint32 D = uint32(HashInts[3]);
292 Записывает в B значение (B & ~0x0000f000) | 0x00003000
293 Записывает в C значение (C & ~0xc0000000) | 0x80000000
294 Возвращает FGuid(A, B, C, D)
```

<a id="sym-1199706"></a>

## FGuid::Combine

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 297 · function

```
FGuid FGuid::Combine(const FGuid & GuidA,const FGuid & GuidB)
```

AST · строки 297–305

```
299 Возвращает FGuid( HashCombine(GuidA.A, GuidB.A), HashCombine(GuidA.B, GuidB.B), HashCombine(GuidA.C, GuidB.C), HashCombine(GuidA.D, GuidB.D) )
```

<a id="sym-1199707"></a>

## FGuid::CombineValid

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 307 · function

```
FGuid FGuid::CombineValid(const FGuid & GuidA,const FGuid & GuidB)
```

AST · строки 307–320

```
309 Если (GuidA.IsValid())
311   Если (GuidB.IsValid())
313     Возвращает Combine(GuidA, GuidB)
316   Возвращает GuidA
319 Возвращает GuidB
```

<a id="sym-1199708"></a>

## FGuid::Parse

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 322 · function

```
bool FGuid::Parse(const TCHAR * GuidString,FGuid & OutGuid)
```

AST · строки 322–325

```
324 Возвращает Parse(FStringView(GuidString), OutGuid)
```

<a id="sym-1199709"></a>

## FGuid::Parse

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 327 · function

```
bool FGuid::Parse(const FString & GuidString,FGuid & OutGuid)
```

AST · строки 327–330

```
329 Возвращает Parse(FStringView(GuidString), OutGuid)
```

<a id="sym-1199710"></a>

## FGuid::Parse

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 332 · function

```
bool FGuid::Parse(FStringView GuidString,FGuid & OutGuid)
```

AST · строки 332–375

```
334 Если (GuidString.Len() == 32)
336   Возвращает ParseExact(GuidString, EGuidFormats::Digits, OutGuid)
339 Если (GuidString.Len() == 36)
341   Возвращает ParseExact(GuidString, EGuidFormats::DigitsWithHyphens, OutGuid)
344 Если (GuidString.Len() == 38)
346   Если (GuidString[0] == TEXT('{'))
348     Возвращает ParseExact(GuidString, EGuidFormats::DigitsWithHyphensInBraces, OutGuid)
351   Возвращает ParseExact(GuidString, EGuidFormats::DigitsWithHyphensInParentheses, OutGuid)
354 Если (GuidString.Len() == 68)
356   Возвращает ParseExact(GuidString, EGuidFormats::HexValuesInBraces, OutGuid)
359 Если (GuidString.Len() == 35)
361   Возвращает ParseExact(GuidString, EGuidFormats::UniqueObjectGuid, OutGuid)
364 Если (GuidString.Len() == 22)
366   Возвращает ParseExact(GuidString, EGuidFormats::Short, OutGuid)
369 Если (GuidString.Len() == 25)
371   Возвращает ParseExact(GuidString, EGuidFormats::Base36Encoded, OutGuid)
374 Возвращает false
```

<a id="sym-1199711"></a>

## FGuid::ParseExact

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 377 · function

```
bool FGuid::ParseExact(const TCHAR * GuidString,EGuidFormats Format,FGuid & OutGuid)
```

AST · строки 377–380

```
379 Возвращает ParseExact(FStringView(GuidString), Format, OutGuid)
```

<a id="sym-1199712"></a>

## FGuid::ParseExact

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 382 · function

```
bool FGuid::ParseExact(const FString & GuidString,EGuidFormats Format,FGuid & OutGuid)
```

AST · строки 382–385

```
384 Возвращает ParseExact(FStringView(GuidString), Format, OutGuid)
```

<a id="sym-1199713"></a>

## FGuid::ParseExact

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 387 · function

```
bool FGuid::ParseExact(FStringView GuidString,EGuidFormats Format,FGuid & OutGuid)
```

AST · строки 387–635

```
390 Если (Format == EGuidFormats::Short)
392   Если (GuidString.Len() != 22)
394     Возвращает false
397   Объявляет — uint32 Data[4] = {};
400   Если (FBase64::GetDecodedDataSize(GuidString.GetData(), GuidString.Len()) != sizeof(Data))
403     Возвращает false
407   Объявляет — TStringBuilder<22> GuidCopy;
408   Обновляет GuidCopy операцией += с GuidString
409   Вызывает Algo::Replace(MakeArrayView(GuidCopy), TEXT('-'), TEXT('+'))
410   Вызывает Algo::Replace(MakeArrayView(GuidCopy), TEXT('_'), TEXT('/'))
413   Если (!FBase64::Decode(GuidCopy.GetData(), GuidCopy.Len(), reinterpret_cast<uint8*>(&Data)))
416     Возвращает false
419   Записывает в OutGuid значение FGuid(NETWORK_ORDER32(Data[0]), NETWORK_ORDER32(Data[1]), NETWORK_ORDER32(Data[2]), NETWORK_ORDER32(Data[3]))
423   Возвращает true
426 Если (Format == EGuidFormats::Base36Encoded)
428   Если (GuidString.Len() != 25)
430     Возвращает false
433   Объявляет — FUInt128 Value;
434   Перебор — for (const TCHAR GuidChar : GuidString)
436     Обновляет Value операцией *= с 36
437     Если (GuidChar >= '0' && GuidChar <= '9')
439       Обновляет Value операцией += с GuidChar - '0'
441     Иначе
441       Если (GuidChar >= 'A' && GuidChar <= 'Z')
443         Обновляет Value операцией += с GuidChar - 'A' + 10
445       Иначе
447         Возвращает false
451   Записывает в OutGuid значение FGuid( Value.GetQuadPart(3), Value.GetQuadPart(2), Value.GetQuadPart(1), Value.GetQuadPart(0) )
458   Возвращает true
461 Объявляет — TStringBuilder<32> NormalizedGuidString;
463 Если (Format == EGuidFormats::Digits || Format == EGuidFormats::DigitsLower)
465   Если (GuidString.Len() != 32)
467     Возвращает false
470   Записывает в NormalizedGuidString значение GuidString
472 Иначе
472   Если (Format == EGuidFormats::DigitsWithHyphens || Format == EGuidFormats::DigitsWithHyphensLower)
474     Если (GuidString.Len() != 36)
476       Возвращает false
479     Если ((GuidString[8] != TCHAR('-')) || (GuidString[13] != TCHAR('-')) || (GuidString[18] != TCHAR('-')) || (GuidString[23] != TCHAR('-')))
484       Возвращает false
487     Обновляет NormalizedGuidString операцией += с GuidString.Mid(0, 8)
488     Обновляет NormalizedGuidString операцией += с GuidString.Mid(9, 4)
489     Обновляет NormalizedGuidString операцией += с GuidString.Mid(14, 4)
490     Обновляет NormalizedGuidString операцией += с GuidString.Mid(19, 4)
491     Обновляет NormalizedGuidString операцией += с GuidString.Mid(24, 12)
493   Иначе
493     Если (Format == EGuidFormats::DigitsWithHyphensInBraces)
495       Если (GuidString.Len() != 38)
497         Возвращает false
500       Если ((GuidString[0] != TCHAR('{')) || (GuidString[9] != TCHAR('-')) || (GuidString[14] != TCHAR('-')) || (GuidString[19] != TCHAR('-')) || (GuidString[24] != TCHAR('-')) || (GuidString[37] != TCHAR('}')))
507         Возвращает false
510       Обновляет NormalizedGuidString операцией += с GuidString.Mid(1, 8)
511       Обновляет NormalizedGuidString операцией += с GuidString.Mid(10, 4)
512       Обновляет NormalizedGuidString операцией += с GuidString.Mid(15, 4)
513       Обновляет NormalizedGuidString операцией += с GuidString.Mid(20, 4)
514       Обновляет NormalizedGuidString операцией += с GuidString.Mid(25, 12)
516     Иначе
516       Если (Format == EGuidFormats::DigitsWithHyphensInParentheses)
518         Если (GuidString.Len() != 38)
520           Возвращает false
523         Если ((GuidString[0] != TCHAR('(')) || (GuidString[9] != TCHAR('-')) || (GuidString[14] != TCHAR('-')) || (GuidString[19] != TCHAR('-')) || (GuidString[24] != TCHAR('-')) || (GuidString[37] != TCHAR(')')))
530           Возвращает false
533         Обновляет NormalizedGuidString операцией += с GuidString.Mid(1, 8)
534         Обновляет NormalizedGuidString операцией += с GuidString.Mid(10, 4)
535         Обновляет NormalizedGuidString операцией += с GuidString.Mid(15, 4)
536         Обновляет NormalizedGuidString операцией += с GuidString.Mid(20, 4)
537         Обновляет NormalizedGuidString операцией += с GuidString.Mid(25, 12)
539       Иначе
539         Если (Format == EGuidFormats::HexValuesInBraces)
541           Если (GuidString.Len() != 68)
543             Возвращает false
546           Если ((GuidString[0] != TCHAR('{')) || (GuidString[1] != TCHAR('0')) || (GuidString[2] != TCHAR('x')) || (GuidString[11] != TCHAR(',')) || (GuidString[12] != TCHAR('0')) || (GuidString[13] != TCHAR('x')) || (GuidString[18] != TCHAR(',')) || (GuidString[19] != TCHAR('0')) || (GuidString[20] != TCHAR('x')) || (GuidString[25] != TCHAR(',')) || (GuidString[26] != TCHAR('{')) || (GuidString[27] != TCHAR('0')) || (GuidString[28] != TCHAR('x')) || (GuidString[31] != TCHAR(',')) || (GuidString[32] != TCHAR('0')) || (GuidString[33] != TCHAR('x')) || (GuidString[36] != TCHAR(',')) || (GuidString[37] != TCHAR('0')) || (GuidString[38] != TCHAR('x')) || (GuidString[41] != TCHAR(',')) || (GuidString[42] != TCHAR('0')) || (GuidString[43] != TCHAR('x')) || (GuidString[46] != TCHAR(',')) || (GuidString[47] != TCHAR('0')) || (GuidString[48] != TCHAR('x')) || (GuidString[51] != TCHAR(',')) || (GuidString[52] != TCHAR('0')) || (GuidString[53] != TCHAR('x')) || (GuidString[56] != TCHAR(',')) || (GuidString[57] != TCHAR('0')) || (GuidString[58] != TCHAR('x')) || (GuidString[61] != TCHAR(',')) || (GuidString[62] != TCHAR('0')) || (GuidString[63] != TCHAR('x')) || (GuidString[66] != TCHAR('}')) || (GuidString[67] != TCHAR('}')))
583             Возвращает false
586           Обновляет NormalizedGuidString операцией += с GuidString.Mid(3, 8)
587           Обновляет NormalizedGuidString операцией += с GuidString.Mid(14, 4)
588           Обновляет NormalizedGuidString операцией += с GuidString.Mid(21, 4)
589           Обновляет NormalizedGuidString операцией += с GuidString.Mid(29, 2)
590           Обновляет NormalizedGuidString операцией += с GuidString.Mid(34, 2)
591           Обновляет NormalizedGuidString операцией += с GuidString.Mid(39, 2)
592           Обновляет NormalizedGuidString операцией += с GuidString.Mid(44, 2)
593           Обновляет NormalizedGuidString операцией += с GuidString.Mid(49, 2)
594           Обновляет NormalizedGuidString операцией += с GuidString.Mid(54, 2)
595           Обновляет NormalizedGuidString операцией += с GuidString.Mid(59, 2)
596           Обновляет NormalizedGuidString операцией += с GuidString.Mid(64, 2)
598         Иначе
598           Если (Format == EGuidFormats::UniqueObjectGuid)
600             Если (GuidString.Len() != 35)
602               Возвращает false
605             Если ((GuidString[8] != TCHAR('-')) || (GuidString[17] != TCHAR('-')) || (GuidString[26] != TCHAR('-')))
609               Возвращает false
612             Обновляет NormalizedGuidString операцией += с GuidString.Mid(0, 8)
613             Обновляет NormalizedGuidString операцией += с GuidString.Mid(9, 8)
614             Обновляет NormalizedGuidString операцией += с GuidString.Mid(18, 8)
615             Обновляет NormalizedGuidString операцией += с GuidString.Mid(27, 8)
618 Объявляет — FStringView NormalizedGuidStringView = NormalizedGuidString.ToView();
619 Перебор — for (const TCHAR GuidChar : NormalizedGuidStringView)
621   Если (!FChar::IsHexDigit(GuidChar))
623     Возвращает false
627 Записывает в OutGuid значение FGuid( FParse::HexNumber(NormalizedGuidStringView.Mid(0, 8)), FParse::HexNumber(NormalizedGuidStringView.Mid(8, 8)), FParse::HexNumber(NormalizedGuidStringView.Mid(16, 8)), FParse::HexNumber(NormalizedGuidStringView.Mid(24, 8)) )
634 Возвращает true
```

<a id="sym-1199714"></a>

## operator <<

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 637 · function

```
FArchive & operator <<(FArchive & Ar,FGuid & G)
```

Границы Ctags · строки 637–640

```
639 Возвращает Ar << G.A << G.B << G.C << G.D
```

<a id="sym-1199715"></a>

## operator <<

Source/Runtime/Core/Private/Misc/Guid.cpp, строка 642 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FGuid & G)
```

AST · строки 642–664

```
644 Объявляет — const FArchiveState& State = Slot.GetArchiveState();
645 Если (State.IsTextFormat())
647   Если (State.IsLoading())
649     Объявляет — FString AsString;
650     Операция — Slot << AsString
651     Вызывает LexFromString(G, *AsString)
653   Иначе
655     Объявляет — FString AsString = LexToString(G);
656     Операция — Slot << AsString
659 Иначе
661   Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
662   Операция — Record << SA_VALUE(TEXT("A"), G.A) << SA_VALUE(TEXT("B"), G.B) << SA_VALUE(TEXT("C"), G.C) << SA_VALUE(TEXT("D"), G.D)
```

<a id="sym-1199716"></a>

## uuid_create

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 58 · prototype

```
void uuid_create(UUID_t * uuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199728)

Комментарий исходника

```
Forward declarations.
```

<a id="sym-1199717"></a>

## true_random

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 59 · prototype

```
unsigned16 true_random(void)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199724)

<a id="sym-1199718"></a>

## uuid_init

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 60 · prototype

```
void uuid_init(void)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199725)

<a id="sym-1199719"></a>

## appGetGUID

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 69 · function

```
void appGetGUID(void * GUID)
```

AST · строки 69–81

```
71 Объявляет — static int Init = 0;
73 Если ( !GUID )
74   Завершает вызов без значения
75 Если ( Init == 0 )
77   Вызывает uuid_init()
78   Записывает в Init значение 1
80 Вызывает uuid_create( (UUID_t*)GUID )
```

<a id="sym-1199720"></a>

## get_ieee_node_identifier

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 93 · function

```
void get_ieee_node_identifier(byte * nodeid)
```

AST · строки 93–104

```
95 Объявляет — unsigned32 ip32;
96 Объявляет — unsigned16 random16;
99 Записывает в ip32 значение (((unsigned32) true_random()) << 16) | ((unsigned32) true_random())
100 Записывает в random16 значение true_random()
102 Записывает в *(unsigned32*)(&nodeid[0]) значение ip32
103 Записывает в *(unsigned16*)(&nodeid[4]) значение random16
```

<a id="sym-1199721"></a>

## mult32

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 153 · function

```
void mult32(unsigned32 u,unsigned32 v,unsigned64_t * result)
```

AST · строки 153–169

```
156 Объявляет — unsigned32 uuid1, uuid2, v1, v2, temp;
158 Записывает в uuid1 значение u >> 16
159 Записывает в uuid2 значение u & 0xFFFF
160 Записывает в v1 значение v >> 16
161 Записывает в v2 значение v & 0xFFFF
162 Записывает в temp значение uuid2 * v2
163 Записывает в result->lo значение temp & 0xFFFF
164 Записывает в temp значение uuid1 * v2 + (temp >> 16)
165 Записывает в result->hi значение temp >> 16
166 Записывает в temp значение uuid2 * v1 + (temp & 0xFFFF)
167 Обновляет result->lo операцией += с (temp & 0xFFFF) << 16
168 Обновляет result->hi операцией += с uuid1 * v1 + (temp >> 16)
```

<a id="sym-1199722"></a>

## get_system_time

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 172 · function

```
void get_system_time(unsigned64_t * uuid_time)
```

AST · строки 172–187

```
174 Объявляет — struct timeval tp;
175 Объявляет — unsigned64_t utc, usecs, os_basetime_diff;
176 Вызывает gettimeofday(&tp, (struct timezone *)0)
177 Вызывает mult32((long)tp.tv_sec, 10000000, &utc)
178 Вызывает mult32((long)tp.tv_usec, 10, &usecs)
179 Вызывает ADD_64b_2_64b(&usecs, &utc, &utc)
184 Записывает в os_basetime_diff.lo значение 0x13814000
185 Записывает в os_basetime_diff.hi значение 0x01B21DD2
186 Вызывает ADD_64b_2_64b(&utc, &os_basetime_diff, uuid_time)
```

<a id="sym-1199723"></a>

## true_random_init

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 200 · function

```
void true_random_init(void)
```

AST · строки 200–224

```
202 Объявляет — unsigned64_t t;
203 Объявляет — unsigned16 seed;
214 Записывает в rand_m значение 971
215 Записывает в rand_ia значение 11113
216 Записывает в rand_ib значение 104322
217 Записывает в rand_irand значение 4181
218 Вызывает get_system_time(&t)
219 Записывает в seed значение t.lo & 0xFFFF
220 Обновляет seed операцией ^= с (t.lo >> 16) & 0xFFFF
221 Обновляет seed операцией ^= с t.hi & 0xFFFF
222 Обновляет seed операцией ^= с (t.hi >> 16) & 0xFFFF
223 Обновляет rand_irand операцией += с seed + getpid()
```

<a id="sym-1199724"></a>

## true_random

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 227 · function

```
unsigned16 true_random(void)
```

AST · строки 227–237

```
229 Если ((rand_m += 7) >= 9973)
230   Обновляет rand_m операцией -= с 9871
231 Если ((rand_ia += 1907) >= 99991)
232   Обновляет rand_ia операцией -= с 89989
233 Если ((rand_ib += 73939) >= 224729)
234   Обновляет rand_ib операцией -= с 96233
235 Записывает в rand_irand значение (rand_irand * rand_m) + rand_ia + rand_ib
236 Возвращает unsigned16((rand_irand >> 16) ^ (rand_irand & RAND_MASK))
```

<a id="sym-1199725"></a>

## uuid_init

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 243 · function

```
void uuid_init(void)
```

AST · строки 243–252

```
245 Вызывает true_random_init()
246 Вызывает get_system_time(&time_last)
247 Ветка препроцессора — #ifdef NONVOLATILE_CLOCK
248   Записывает в clock_seq значение read_clock()
249   Ветка препроцессора — #else
250     Записывает в clock_seq значение true_random()
```

<a id="sym-1199726"></a>

## time_cmp

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 255 · function

```
int time_cmp(unsigned64_t * time1,unsigned64_t * time2)
```

AST · строки 255–262

```
257 Если (time1->hi < time2->hi)
257   Возвращает -1
258 Если (time1->hi > time2->hi)
258   Возвращает 1
259 Если (time1->lo < time2->lo)
259   Возвращает -1
260 Если (time1->lo > time2->lo)
260   Возвращает 1
261 Возвращает 0
```

<a id="sym-1199727"></a>

## new_clock_seq

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 264 · function

```
void new_clock_seq(void)
```

AST · строки 264–271

```
266 Записывает в clock_seq значение (clock_seq + 1) % (CLOCK_SEQ_LAST + 1)
267 Если (clock_seq == 0)
267   Записывает в clock_seq значение 1
268 Ветка препроцессора — #ifdef NONVOLATILE_CLOCK
269   Вызывает write_clock(clock_seq)
```

<a id="sym-1199728"></a>

## uuid_create

Source/Runtime/Core/Private/Misc/GuidGenerator.cpp, строка 273 · function

```
void uuid_create(UUID_t * uuid)
```

AST · строки 273–320

```
275 Объявляет — static unsigned64_t time_now;
276 Объявляет — static unsigned16 time_adjust;
277 Объявляет — byte eaddr[6];
278 Объявляет — int got_no_time = 0;
280 Вызывает get_ieee_node_identifier(eaddr)
282 Тело цикла — do
283   Вызывает get_system_time(&time_now)
284   Выбор ветви — switch (time_cmp(&time_now, &time_last))
285     Ветка -1
287       Вызывает new_clock_seq()
288       Записывает в time_adjust значение 0
289       Выходит из ближайшего цикла или switch — break;
290     Ветка 1
291       Записывает в time_adjust значение 0
292       Выходит из ближайшего цикла или switch — break;
293     Ветка default
294       Если (time_adjust == 0x7FFF)
296         Записывает в got_no_time значение 1
297       Иначе
298         Операция — time_adjust++
299       Выходит из ближайшего цикла или switch — break;
282 Условие продолжения — (got_no_time)
303 Записывает в time_last.lo значение time_now.lo
304 Записывает в time_last.hi значение time_now.hi
306 Если (time_adjust != 0)
307   Вызывает ADD_16b_2_64b(&time_adjust, &time_now, &time_now)
312 Записывает в uuid->time_low значение time_now.lo
313 Записывает в uuid->time_mid значение time_now.hi & 0x0000FFFF
314 Записывает в uuid->time_hi_and_version значение (time_now.hi & 0x0FFF0000) >> 16
315 Обновляет uuid->time_hi_and_version операцией |= с (1 << 12)
316 Записывает в uuid->clock_seq_low значение clock_seq & 0xFF
317 Записывает в uuid->clock_seq_hi_and_reserved значение (clock_seq & 0x3F00) >> 8
318 Обновляет uuid->clock_seq_hi_and_reserved операцией |= с 0x80
319 Вызывает memcpy(uuid->node, &eaddr, sizeof uuid->node)
```

<a id="sym-1199729"></a>

## FHierarchicalLogArchive::FHierarchicalLogArchive

Source/Runtime/Core/Private/Misc/HierarchicalLogArchive.cpp, строка 7 · function

```
FHierarchicalLogArchive::FHierarchicalLogArchive(FArchive & InInnerArchive)
```

AST · строки 7–11

```
8 Инициализирует — : FArchiveProxy(InInnerArchive) , Indentation(0)
10 Пустое тело функции.
```

<a id="sym-1199730"></a>

## FHierarchicalLogArchive::WriteLine

Source/Runtime/Core/Private/Misc/HierarchicalLogArchive.cpp, строка 13 · function

```
void FHierarchicalLogArchive::WriteLine(const FString & InLine,bool bIndent)
```

AST · строки 13–45

```
15 Объявляет — TAnsiStringBuilder<512> Builder;
17 Если (Indentation > 0)
19   Цикл — for (int i = 0; i < Indentation - 1; ++i)
21     Операция — Builder << " |  "
24   Операция — Builder << " |-"
26   Если (bIndent)
28     Операция — Builder << "-"
30   Иначе
32     Операция — Builder << " "
36 Если (bIndent)
38   Операция — Builder << "[+] "
41 Операция — Builder << InLine
42 Операция — Builder << LINE_TERMINATOR_ANSI
44 Вызывает Serialize(Builder.GetData(), Builder.Len() * sizeof(ANSICHAR))
```

<a id="sym-1199731"></a>

## CreatePipeWrite

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 10 · function

```
bool CreatePipeWrite(void * & ReadPipe,void * & WritePipe)
```

AST · строки 10–29

```
12 Ветка препроцессора — #if PLATFORM_WINDOWS
13   Объявляет — SECURITY_ATTRIBUTES Attr = { sizeof(SECURITY_ATTRIBUTES), NULL, true };
15   Если (!::CreatePipe(&ReadPipe, &WritePipe, &Attr, 0))
17     Возвращает false
20   Если (!::SetHandleInformation(WritePipe, HANDLE_FLAG_INHERIT, 0))
22     Возвращает false
25   Возвращает true
26   Ветка препроцессора — #else
27     Возвращает FPlatformProcess::CreatePipe(ReadPipe, WritePipe, true)
```

<a id="sym-1199732"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogInteractiveProcess)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199733"></a>

## FInteractiveProcess::FInteractiveProcess

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 34 · function

```
FInteractiveProcess::FInteractiveProcess(const FString & InURL,const FString & InParams,bool InHidden,bool LongTime)
```

AST · строки 34–38

```
35 Инициализирует — : FInteractiveProcess(InURL, InParams, FString(), InHidden, LongTime)
36 Пустое тело функции.
```

<a id="sym-1199734"></a>

## FInteractiveProcess::FInteractiveProcess

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 40 · function

```
FInteractiveProcess::FInteractiveProcess(const FString & InURL,const FString & InParams,const FString & InWorkingDir,bool InHidden,bool LongTime)
```

AST · строки 40–64

```
41 Инициализирует — : bCanceling(false) , bHidden(InHidden) , bKillTree(false) , URL(InURL) , Params(InParams) , WorkingDir(InWorkingDir) , ReadPipeParent(nullptr) , WritePipeParent(nullptr) , ReadPipeChild(nullptr) , WritePipeChild(nullptr) , Thread(nullptr) , ReturnCode(0) , StartTime(0) , EndTime(0)
56 Если (LongTime == true)
58   Записывает в SleepTime значение 0.0010f
60 Иначе
62   Записывает в SleepTime значение 0.f
```

<a id="sym-1199735"></a>

## FInteractiveProcess::~FInteractiveProcess

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 66 · function

```
FInteractiveProcess::~FInteractiveProcess()
```

AST · строки 66–74

```
68 Если (IsRunning() == true)
70   Вызывает Cancel(false)
71   Вызывает Thread->WaitForCompletion()
72   Операция — delete Thread
```

<a id="sym-1199736"></a>

## FInteractiveProcess::GetDuration

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 76 · function

```
FTimespan FInteractiveProcess::GetDuration() const
```

AST · строки 76–84

```
78 Если (IsRunning() == true)
80   Возвращает (FDateTime::UtcNow() - StartTime)
83 Возвращает (EndTime - StartTime)
```

<a id="sym-1199737"></a>

## FInteractiveProcess::Launch

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 86 · function

```
bool FInteractiveProcess::Launch()
```

AST · строки 86–131

```
88 Если (IsRunning() == true)
90   Вызывает UE_LOGF(LogInteractiveProcess, Warning, "The process is already running")
91   Возвращает false
95 Если (FPlatformProcess::CreatePipe(ReadPipeParent, WritePipeChild) == false)
97   Вызывает UE_LOGF(LogInteractiveProcess, Error, "Failed to create pipes for parent process")
98   Возвращает false
102 Если (CreatePipeWrite(ReadPipeChild, WritePipeParent) == false)
104   Вызывает UE_LOGF(LogInteractiveProcess, Error, "Failed to create pipes for parent process")
105   Возвращает false
108 Записывает в ProcessHandle значение FPlatformProcess::CreateProc(*URL, *Params, false, bHidden, bHidden, nullptr, 0, WorkingDir.IsEmpty() ? nullptr : *WorkingDir, WritePipeChild, ReadPipeChild)
110 Если (ProcessHandle.IsValid() == false)
112   Вызывает UE_LOGF(LogInteractiveProcess, Error, "Failed to create process")
113   Возвращает false
117 Объявляет — static uint32 tempInteractiveProcessIndex = 0;
118 Записывает в ThreadName значение FString::Printf(TEXT("FInteractiveProcess %d"), tempInteractiveProcessIndex)
119 Операция — tempInteractiveProcessIndex++
121 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName)
122 Если (Thread == nullptr)
124   Вызывает UE_LOGF(LogInteractiveProcess, Error, "Failed to create process thread!")
125   Возвращает false
128 Вызывает UE_LOGF(LogInteractiveProcess, Log, "Process creation succesfull %ls", *ThreadName)
130 Возвращает true
```

<a id="sym-1199738"></a>

## FInteractiveProcess::ProcessOutput

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 133 · function

```
void FInteractiveProcess::ProcessOutput(const FString & Output)
```

AST · строки 133–148

```
135 Объявляет — TArray<FString> LogLines;
137 Вызывает Output.ParseIntoArray(LogLines, TEXT("\n"), false)
139 Цикл — for (int32 LogIndex = 0; LogIndex < LogLines.Num(); ++LogIndex)
142   Если (LogLines[LogIndex].IsEmpty() == false)
144     Вызывает OutputDelegate.ExecuteIfBound(LogLines[LogIndex])
145     Вызывает UE_LOGF(LogInteractiveProcess, Log, "Child Process  -> %ls", *LogLines[LogIndex])
```

<a id="sym-1199739"></a>

## FInteractiveProcess::SendMessageToProcessIf

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 150 · function

```
void FInteractiveProcess::SendMessageToProcessIf()
```

AST · строки 150–204

```
153 Если (StringMessagesToProcess.IsEmpty() == true && DataMessagesToProcess.IsEmpty() == true)
155   Завершает вызов без значения
158 Если (WritePipeParent == nullptr)
160   Вызывает UE_LOGF(LogInteractiveProcess, Warning, "WritePipe is not valid")
161   Завершает вызов без значения
164 Если (ProcessHandle.IsValid() == false)
166   Вызывает UE_LOGF(LogInteractiveProcess, Warning, "Process handle is not valid")
167   Завершает вызов без значения
170 Если (!StringMessagesToProcess.IsEmpty())
173   Объявляет — FString WrittenMessage, Message;
174   Вызывает StringMessagesToProcess.Dequeue(Message)
176   Вызывает FPlatformProcess::WritePipe(WritePipeParent, Message, &WrittenMessage)
178   Вызывает UE_LOGF(LogInteractiveProcess, Log, "Parent Process -> Original Message: %ls , Written Message: %ls", *Message, *WrittenMessage)
180   Если (WrittenMessage.Len() == 0)
182     Вызывает UE_LOGF(LogInteractiveProcess, Error, "Writing message through pipe failed")
183     Завершает вызов без значения
185   Иначе
185     Если (Message.Len() > WrittenMessage.Len())
187       Вызывает UE_LOGF(LogInteractiveProcess, Error, "Writing some part of the message through pipe failed")
188       Завершает вызов без значения
191 Иначе
191   Если (!DataMessagesToProcess.IsEmpty())
193     Объявляет — TArray<uint8> DataMessage;
194     Вызывает DataMessagesToProcess.Dequeue(DataMessage)
196     Объявляет — const bool bWritten = FPlatformProcess::WritePipe(WritePipeParent, DataMessage.GetData(), DataMessage.Num());
198     Если (!bWritten)
200       Вызывает UE_LOGF(LogInteractiveProcess, Error, "Writing message through pipe failed")
201       Завершает вызов без значения
```

<a id="sym-1199740"></a>

## FInteractiveProcess::SendWhenReady

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 206 · function

```
void FInteractiveProcess::SendWhenReady(const FString & Message)
```

Передаёт управление StringMessagesToProcess.Enqueue с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает StringMessagesToProcess.Enqueue(Message)
```

<a id="sym-1199741"></a>

## FInteractiveProcess::SendWhenReady

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 211 · function

```
void FInteractiveProcess::SendWhenReady(const TArray<uint8> & Data)
```

Передаёт управление DataMessagesToProcess.Enqueue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает DataMessagesToProcess.Enqueue(Data)
```

<a id="sym-1199742"></a>

## FInteractiveProcess::Run

Source/Runtime/Core/Private/Misc/InteractiveProcess.cpp, строка 217 · function

```
uint32 FInteractiveProcess::Run()
```

AST · строки 217–262

```
220 Записывает в StartTime значение FDateTime::UtcNow()
222 Тело цикла — do
224   Вызывает FPlatformProcess::Sleep(SleepTime)
227   Вызывает ProcessOutput(FPlatformProcess::ReadPipe(ReadPipeParent))
230   Вызывает SendMessageToProcessIf()
233   Если (bCanceling == true)
235     Вызывает FPlatformProcess::TerminateProc(ProcessHandle, bKillTree)
236     Вызывает CanceledDelegate.ExecuteIfBound()
238     Вызывает UE_LOGF(LogInteractiveProcess, Log, "The process is being canceled")
240     Возвращает 0
222 Условие продолжения — (FPlatformProcess::IsProcRunning(ProcessHandle) == true)
246 Вызывает FPlatformProcess::ClosePipe(ReadPipeParent, WritePipeChild)
247 Записывает в ReadPipeParent значение WritePipeChild = nullptr
248 Вызывает FPlatformProcess::ClosePipe(ReadPipeChild, WritePipeParent)
249 Записывает в ReadPipeChild значение WritePipeParent = nullptr
252 Если (FPlatformProcess::GetProcReturnCode(ProcessHandle, &ReturnCode) == false)
254   Записывает в ReturnCode значение -1
257 Записывает в EndTime значение FDateTime::UtcNow()
259 Вызывает CompletedDelegate.ExecuteIfBound(ReturnCode, bCanceling)
261 Возвращает 0
```

<a id="sym-1199743"></a>

## TLargeWorldRenderScalar::GetTileFor

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 26 · function

```
FVector3f TLargeWorldRenderScalar::GetTileFor(FVector InPosition)
```

AST · строки 26–40

```
28 Если (UE_LWC_RENDER_TILE_SIZE == 0)
30   Возвращает FVector3f::ZeroVector
32 Объявляет — FVector3f LWCTile = FVector3f(InPosition / UE_LWC_RENDER_TILE_SIZE + 0.5);
35 Записывает в LWCTile.X значение FMath::FloorToFloat(LWCTile.X)
36 Записывает в LWCTile.Y значение FMath::FloorToFloat(LWCTile.Y)
37 Записывает в LWCTile.Z значение FMath::FloorToFloat(LWCTile.Z)
39 Возвращает LWCTile
```

<a id="sym-1199744"></a>

## CheckMatrixInTileOffsetRange

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 42 · function

```
FMatrix CheckMatrixInTileOffsetRange(const FMatrix & Matrix)
```

AST · строки 42–55

```
44 Объявляет — const double OriginMax = UE_LWC_RENDER_MAX_OFFSET;
46 Объявляет — const FVector Origin = Matrix.GetOrigin();
47 Объявляет — const double OriginX = FMath::Abs(Origin.X);
48 Объявляет — const double OriginY = FMath::Abs(Origin.Y);
49 Объявляет — const double OriginZ = FMath::Abs(Origin.Z);
50 Если (OriginX > OriginMax || OriginY > OriginMax || OriginZ > OriginMax)
52   Вызывает ensure(false)
54 Возвращает Matrix
```

<a id="sym-1199745"></a>

## TLargeWorldRenderScalar::SafeCastMatrix

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 58 · function

```
FMatrix44f TLargeWorldRenderScalar::SafeCastMatrix(const FMatrix & Matrix)
```

AST · строки 58–61

```
60 Возвращает FMatrix44f(CheckMatrixInTileOffsetRange(Matrix))
```

<a id="sym-1199746"></a>

## TLargeWorldRenderScalar::MakeToRelativeWorldMatrix

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 64 · function

```
FMatrix44f TLargeWorldRenderScalar::MakeToRelativeWorldMatrix(const FVector Origin,const FMatrix & ToWorld)
```

AST · строки 64–67

```
66 Возвращает FMatrix44f(MakeToRelativeWorldMatrixDouble(Origin, ToWorld))
```

<a id="sym-1199747"></a>

## TLargeWorldRenderScalar::MakeToRelativeWorldMatrixDouble

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 70 · function

```
FMatrix TLargeWorldRenderScalar::MakeToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

AST · строки 70–73

```
72 Возвращает CheckMatrixInTileOffsetRange(ToWorld * FTranslationMatrix(-Origin))
```

<a id="sym-1199748"></a>

## TLargeWorldRenderScalar::MakeFromRelativeWorldMatrix

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 76 · function

```
FMatrix44f TLargeWorldRenderScalar::MakeFromRelativeWorldMatrix(const FVector Origin,const FMatrix & FromWorld)
```

AST · строки 76–79

```
78 Возвращает FMatrix44f(MakeFromRelativeWorldMatrixDouble(Origin, FromWorld))
```

<a id="sym-1199749"></a>

## TLargeWorldRenderScalar::MakeFromRelativeWorldMatrixDouble

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 82 · function

```
FMatrix TLargeWorldRenderScalar::MakeFromRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & FromWorld)
```

AST · строки 82–85

```
84 Возвращает CheckMatrixInTileOffsetRange(FTranslationMatrix(Origin) * FromWorld)
```

<a id="sym-1199750"></a>

## TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrix

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 88 · function

```
FMatrix44f TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrix(const FVector Origin,const FMatrix & ToWorld)
```

AST · строки 88–91

```
90 Возвращает FMatrix44f(MakeClampedToRelativeWorldMatrixDouble(Origin, ToWorld))
```

<a id="sym-1199751"></a>

## TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrixDouble

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 94 · function

```
FMatrix TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

AST · строки 94–108

```
96 Объявляет — const double OriginMax = UE_LWC_RENDER_MAX_OFFSET;
99 Объявляет — const FVector RelativeOrigin = ToWorld.GetOrigin() - Origin;
100 Объявляет — FVector ClampedRelativeOrigin = RelativeOrigin;
101 Записывает в ClampedRelativeOrigin.X значение FMath::Clamp(ClampedRelativeOrigin.X, -OriginMax, OriginMax)
102 Записывает в ClampedRelativeOrigin.Y значение FMath::Clamp(ClampedRelativeOrigin.Y, -OriginMax, OriginMax)
103 Записывает в ClampedRelativeOrigin.Z значение FMath::Clamp(ClampedRelativeOrigin.Z, -OriginMax, OriginMax)
105 Объявляет — FMatrix ClampedToRelativeWorld(ToWorld);
106 Вызывает ClampedToRelativeWorld.SetOrigin(ClampedRelativeOrigin)
107 Возвращает ClampedToRelativeWorld
```

<a id="sym-1199752"></a>

## TLargeWorldRenderScalar::Validate

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 117 · function

```
void TLargeWorldRenderScalar::Validate(double InAbsolute)
```

AST · строки 117–126

```
119 Объявляет — constexpr int FractionBitCount = 3;
120 Объявляет — constexpr double Tolerance = 1.0 / (1ULL << FractionBitCount);
121 Объявляет — const double CheckAbsolute = GetAbsolute();
122 Объявляет — const double Delta = FMath::Abs(CheckAbsolute - InAbsolute);
124 Вызывает ensureMsgf(Delta <= Tolerance, TEXT("Bad TLargeWorldRenderScalar<float> (%.15f) vs (%.15f)"), InAbsolute, CheckAbsolute)
```

<a id="sym-1199753"></a>

## TLargeWorldRenderScalar::Validate

Source/Runtime/Core/Private/Misc/LargeWorldRenderPosition.cpp, строка 129 · function

```
void TLargeWorldRenderScalar::Validate(double InAbsolute)
```

AST · строки 129–138

```
131 Объявляет — constexpr int FractionBitCount = 32;
132 Объявляет — constexpr double Tolerance = 1.0 / (1ULL << FractionBitCount);
133 Объявляет — const double CheckAbsolute = GetAbsolute();
134 Объявляет — const double Delta = FMath::Abs(CheckAbsolute - InAbsolute);
136 Вызывает ensureMsgf(Delta <= Tolerance, TEXT("Bad TLargeWorldRenderScalar<double> (%.15f) vs (%.15f)"), InAbsolute, CheckAbsolute)
```

<a id="sym-1199754"></a>

## FLocalTimestampDirectoryVisitor::FLocalTimestampDirectoryVisitor

Source/Runtime/Core/Private/Misc/LocalTimestampDirectoryVisitor.cpp, строка 12 · function

```
FLocalTimestampDirectoryVisitor::FLocalTimestampDirectoryVisitor(IPlatformFile & InFileInterface,const TArray<FString> & InDirectoriesToIgnore,const TArray<FString> & InDirectoriesToNotRecurse,bool bInCacheDirectories,bool bInMakeLowerCase)
```

AST · строки 12–31

```
13 Инициализирует — : bCacheDirectories(bInCacheDirectories) , bMakeLowerCase(bInMakeLowerCase) , FileInterface(InFileInterface)
18 Цикл — for (int32 DirIndex = 0; DirIndex < InDirectoriesToIgnore.Num(); DirIndex++)
20   Объявляет — FString DirToIgnore = InDirectoriesToIgnore[DirIndex];
21   Вызывает FPaths::MakeStandardFilename(DirToIgnore)
22   Вызывает DirectoriesToIgnore.Add(DirToIgnore)
25 Цикл — for (int32 DirIndex = 0; DirIndex < InDirectoriesToNotRecurse.Num(); DirIndex++)
27   Объявляет — FString DirToNotRecurse = InDirectoriesToNotRecurse[DirIndex];
28   Вызывает FPaths::MakeStandardFilename(DirToNotRecurse)
29   Вызывает DirectoriesToNotRecurse.Add(DirToNotRecurse)
```

<a id="sym-1199755"></a>

## FLocalTimestampDirectoryVisitor::~FLocalTimestampDirectoryVisitor

Source/Runtime/Core/Private/Misc/LocalTimestampDirectoryVisitor.cpp, строка 33 · prototype

```
FLocalTimestampDirectoryVisitor::~FLocalTimestampDirectoryVisitor()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1199756"></a>

## FLocalTimestampDirectoryVisitor::Visit

Source/Runtime/Core/Private/Misc/LocalTimestampDirectoryVisitor.cpp, строка 38 · function

```
bool FLocalTimestampDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 38–99

```
41 Объявляет — FString RelativeFilename = FilenameOrDirectory;
42 Вызывает FPaths::MakeStandardFilename(RelativeFilename)
44 Если (bMakeLowerCase)
46   Вызывает RelativeFilename.ToLowerInline()
50 Если (!bIsDirectory)
52   Вызывает FileTimes.Emplace(MoveTemp(RelativeFilename), FileInterface.GetTimeStamp(FilenameOrDirectory))
54 Иначе
57   Объявляет — bool bShouldRecurse = true;
59   Цикл — for (int32 DirIndex = 0; DirIndex < DirectoriesToIgnore.Num() && bShouldRecurse; DirIndex++)
61     Если (RelativeFilename.StartsWith(DirectoriesToIgnore[DirIndex]))
63       Записывает в bShouldRecurse значение false
67   Если (bShouldRecurse == true)
71     Цикл — for (int32 DirIndex = 0; DirIndex < DirectoriesToNotRecurse.Num() && bShouldRecurse; DirIndex++)
73       Если (RelativeFilename.StartsWith(DirectoriesToNotRecurse[DirIndex]))
76         Объявляет — FString CheckFilename = RelativeFilename.Right(RelativeFilename.Len() - DirectoriesToNotRecurse[DirIndex].Len());
77         Если (CheckFilename.Len() > 1)
79           Записывает в bShouldRecurse значение false
85   Если (bCacheDirectories)
88     Вызывает FileTimes.Emplace(MoveTemp(RelativeFilename), 0)
92   Если (bShouldRecurse)
94     Вызывает FileInterface.IterateDirectory(FilenameOrDirectory, *this)
98 Возвращает true
```

<a id="sym-1199757"></a>

## FMRSWRecursiveAccessDetector::GetReadersTls

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 10 · function

```
FMRSWRecursiveAccessDetector::FReadersTls & FMRSWRecursiveAccessDetector::GetReadersTls()
```

Границы Ctags · строки 10–14

```
12 Объявляет — thread_local FReadersTls ReadersTls;
13 Возвращает ReadersTls
```

<a id="sym-1199758"></a>

## FMRSWRecursiveAccessDetector::GetDestructionSentinelStackTls

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 16 · function

```
FMRSWRecursiveAccessDetector::FDestructionSentinelStackTls & FMRSWRecursiveAccessDetector::GetDestructionSentinelStackTls()
```

Границы Ctags · строки 16–20

```
18 Объявляет — thread_local FDestructionSentinelStackTls DestructionSentinelStackTls;
19 Возвращает DestructionSentinelStackTls
```

<a id="sym-1199759"></a>

## UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests::FMTAccessDetectorSuppressCheckFailuresForUnitTests

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 36 · function

```
UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests::FMTAccessDetectorSuppressCheckFailuresForUnitTests()
```

AST · строки 36–40

```
37 Инициализирует — : bOriginalValue(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure)
39 Записывает в UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure значение true
```

<a id="sym-1199760"></a>

## UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests::~FMTAccessDetectorSuppressCheckFailuresForUnitTests

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 42 · function

```
UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests::~FMTAccessDetectorSuppressCheckFailuresForUnitTests()
```

Выполняет присваивание UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure из bOriginalValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure значение bOriginalValue
```

<a id="sym-1199761"></a>

## FRWAccessDetector_ConcurentReadTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 55 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_ConcurentReadTest,"System.Core.Misc.MTAccessDetector.ConcurrentReadAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_ConcurentReadTest::RunTest(const FString & Parameters)
```

AST · строки 55–77

```
57 Объявляет — bool bReading1 = false;
58 Объявляет — bool bReading2 = false;
59 Вызывает UE_MT_DECLARE_RW_ACCESS_DETECTOR(MTAccessDetector)
61 Объявляет — bool bSuccess = true;
62 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Read Access 1"), MTAccessDetector.AcquireReadAccess()); bReading1 = true; while (!bReading2) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestTrue(TEXT("Releasing Read Access 1"), MTAccessDetector.ReleaseReadAccess()); return true; });
70 Цикл с условием — while (!bReading1)
70   Вызывает FPlatformProcess::SleepNoStats(0.01f)
71 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access 2"), MTAccessDetector.AcquireReadAccess())
72 Записывает в bReading2 значение true
73 Вызывает AccessThread.Join()
74 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access 2"), MTAccessDetector.ReleaseReadAccess())
76 Возвращает bSuccess
```

<a id="sym-1199762"></a>

## FRWAccessDetector_ConcurentReadTest::RunTest::__anonb1e33c130102

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 63 · function

```
FRWAccessDetector_ConcurentReadTest::RunTest::__anonb1e33c130102()
```

Лямбда AST · строки 63–69

```
62 Захват лямбды — [&]
64 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access 1"), MTAccessDetector.AcquireReadAccess())
65 Записывает в bReading1 значение true
66 Цикл с условием — while (!bReading2)
66   Вызывает FPlatformProcess::SleepNoStats(0.01f)
67 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access 1"), MTAccessDetector.ReleaseReadAccess())
68 Возвращает true
```

<a id="sym-1199763"></a>

## FRWAccessDetector_ConcurentWriteTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 80 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_ConcurentWriteTest,"System.Core.Misc.MTAccessDetector.ConcurrentWriteAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_ConcurentWriteTest::RunTest(const FString & Parameters)
```

AST · строки 80–104

```
82 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
84 Объявляет — bool bWriting1 = false;
85 Объявляет — bool bWriting2 = false;
86 Вызывает UE_MT_DECLARE_RW_ACCESS_DETECTOR(MTAccessDetector)
88 Объявляет — bool bSuccess = true;
89 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess()); bWriting1 = true; while (!bWriting2) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseWriteAccess()); return true; });
97 Цикл с условием — while (!bWriting1)
97   Вызывает FPlatformProcess::SleepNoStats(0.01f)
98 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
99 Записывает в bWriting2 значение true
100 Вызывает AccessThread.Join()
101 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
103 Возвращает bSuccess
```

<a id="sym-1199764"></a>

## FRWAccessDetector_ConcurentWriteTest::RunTest::__anonb1e33c130202

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 90 · function

```
FRWAccessDetector_ConcurentWriteTest::RunTest::__anonb1e33c130202()
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — [&]
91 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
92 Записывает в bWriting1 значение true
93 Цикл с условием — while (!bWriting2)
93   Вызывает FPlatformProcess::SleepNoStats(0.01f)
94 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseWriteAccess())
95 Возвращает true
```

<a id="sym-1199765"></a>

## FRWAccessDetector_ConcurentReadWriteTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 107 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_ConcurentReadWriteTest,"System.Core.Misc.MTAccessDetector.ConcurrentReadWriteAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_ConcurentReadWriteTest::RunTest(const FString & Parameters)
```

AST · строки 107–131

```
109 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
111 Объявляет — bool bReading = false;
112 Объявляет — bool bWriting = false;
113 Вызывает UE_MT_DECLARE_RW_ACCESS_DETECTOR(MTAccessDetector)
115 Объявляет — bool bSuccess = true;
116 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess()); bReading = true; while (!bWriting) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess()); return true; });
124 Цикл с условием — while (!bReading)
124   Вызывает FPlatformProcess::SleepNoStats(0.01f)
125 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
126 Записывает в bWriting значение true
127 Вызывает AccessThread.Join()
128 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
130 Возвращает bSuccess
```

<a id="sym-1199766"></a>

## FRWAccessDetector_ConcurentReadWriteTest::RunTest::__anonb1e33c130302

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 117 · function

```
FRWAccessDetector_ConcurentReadWriteTest::RunTest::__anonb1e33c130302()
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — [&]
118 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess())
119 Записывает в bReading значение true
120 Цикл с условием — while (!bWriting)
120   Вызывает FPlatformProcess::SleepNoStats(0.01f)
121 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess())
122 Возвращает true
```

<a id="sym-1199767"></a>

## FRWAccessDetector_WriteReentrance::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 134 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_WriteReentrance,"System.Core.Misc.MTAccessDetector.WriteReentrance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_WriteReentrance::RunTest(const FString & Parameters)
```

AST · строки 134–147

```
136 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
138 Вызывает UE_MT_DECLARE_RW_ACCESS_DETECTOR(MTAccessDetector)
140 Объявляет — bool bSuccess = true;
141 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring 1st Write Access"), MTAccessDetector.AcquireWriteAccess())
142 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring 2nd Write Access"), MTAccessDetector.AcquireWriteAccess())
143 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
144 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
146 Возвращает bSuccess
```

<a id="sym-1199768"></a>

## FRWAccessDetector_ReadReentrance::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 150 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_ReadReentrance,"System.Core.Misc.MTAccessDetector.ReadReentrance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_ReadReentrance::RunTest(const FString & Parameters)
```

AST · строки 150–163

```
152 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
154 Вызывает UE_MT_DECLARE_RW_ACCESS_DETECTOR(MTAccessDetector)
156 Объявляет — bool bSuccess = true;
157 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
158 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess())
159 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess())
160 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
162 Возвращает bSuccess
```

<a id="sym-1199769"></a>

## FRWAccessDetector_RecursiveConcurentReadTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 169 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_RecursiveConcurentReadTest,"System.Core.Misc.MTAccessDetector.RecursiveConcurrentReadAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_RecursiveConcurentReadTest::RunTest(const FString & Parameters)
```

AST · строки 169–191

```
171 Объявляет — bool bReading1 = false;
172 Объявляет — bool bReading2 = false;
173 Вызывает UE_MT_DECLARE_RW_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
175 Объявляет — bool bSuccess = true;
176 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Read Access 1"), MTAccessDetector.AcquireReadAccess()); bReading1 = true; while (!bReading2) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestTrue(TEXT("Releasing Read Access 1"), MTAccessDetector.ReleaseReadAccess()); return true; });
184 Цикл с условием — while (!bReading1)
184   Вызывает FPlatformProcess::SleepNoStats(0.01f)
185 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access 2"), MTAccessDetector.AcquireReadAccess())
186 Записывает в bReading2 значение true
187 Вызывает AccessThread.Join()
188 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access 2"), MTAccessDetector.ReleaseReadAccess())
190 Возвращает bSuccess
```

<a id="sym-1199770"></a>

## FRWAccessDetector_RecursiveConcurentReadTest::RunTest::__anonb1e33c130402

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 177 · function

```
FRWAccessDetector_RecursiveConcurentReadTest::RunTest::__anonb1e33c130402()
```

Лямбда AST · строки 177–183

```
176 Захват лямбды — [&]
178 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access 1"), MTAccessDetector.AcquireReadAccess())
179 Записывает в bReading1 значение true
180 Цикл с условием — while (!bReading2)
180   Вызывает FPlatformProcess::SleepNoStats(0.01f)
181 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access 1"), MTAccessDetector.ReleaseReadAccess())
182 Возвращает true
```

<a id="sym-1199771"></a>

## FRWAccessDetector_RecursiveConcurentWriteTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 194 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_RecursiveConcurentWriteTest,"System.Core.Misc.MTAccessDetector.RecursiveConcurrentWriteAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_RecursiveConcurentWriteTest::RunTest(const FString & Parameters)
```

AST · строки 194–218

```
196 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
198 Объявляет — bool bWriting1 = false;
199 Объявляет — bool bWriting2 = false;
200 Вызывает UE_MT_DECLARE_RW_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
202 Объявляет — bool bSuccess = true;
203 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess()); bWriting1 = true; while (!bWriting2) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseWriteAccess()); return true; });
211 Цикл с условием — while (!bWriting1)
211   Вызывает FPlatformProcess::SleepNoStats(0.01f)
212 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
213 Записывает в bWriting2 значение true
214 Вызывает AccessThread.Join()
215 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
217 Возвращает bSuccess
```

<a id="sym-1199772"></a>

## FRWAccessDetector_RecursiveConcurentWriteTest::RunTest::__anonb1e33c130502

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 204 · function

```
FRWAccessDetector_RecursiveConcurentWriteTest::RunTest::__anonb1e33c130502()
```

Лямбда AST · строки 204–210

```
203 Захват лямбды — [&]
205 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
206 Записывает в bWriting1 значение true
207 Цикл с условием — while (!bWriting2)
207   Вызывает FPlatformProcess::SleepNoStats(0.01f)
208 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseWriteAccess())
209 Возвращает true
```

<a id="sym-1199773"></a>

## FRWAccessDetector_RecursiveConcurentReadWriteTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 221 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_RecursiveConcurentReadWriteTest,"System.Core.Misc.MTAccessDetector.RecursiveConcurrentReadWriteAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_RecursiveConcurentReadWriteTest::RunTest(const FString & Parameters)
```

AST · строки 221–245

```
223 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
225 Объявляет — bool bReading = false;
226 Объявляет — bool bWriting = false;
227 Вызывает UE_MT_DECLARE_RW_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
229 Объявляет — bool bSuccess = true;
230 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess()); bReading = true; while (!bWriting) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess()); return true; });
238 Цикл с условием — while (!bReading)
238   Вызывает FPlatformProcess::SleepNoStats(0.01f)
239 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
240 Записывает в bWriting значение true
241 Вызывает AccessThread.Join()
242 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
244 Возвращает bSuccess
```

<a id="sym-1199774"></a>

## FRWAccessDetector_RecursiveConcurentReadWriteTest::RunTest::__anonb1e33c130602

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 231 · function

```
FRWAccessDetector_RecursiveConcurentReadWriteTest::RunTest::__anonb1e33c130602()
```

Лямбда AST · строки 231–237

```
230 Захват лямбды — [&]
232 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess())
233 Записывает в bReading значение true
234 Цикл с условием — while (!bWriting)
234   Вызывает FPlatformProcess::SleepNoStats(0.01f)
235 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess())
236 Возвращает true
```

<a id="sym-1199775"></a>

## FRWAccessDetector_RecursiveWriteReentrance::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 248 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_RecursiveWriteReentrance,"System.Core.Misc.MTAccessDetector.RecursiveWriteReentrance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_RecursiveWriteReentrance::RunTest(const FString & Parameters)
```

AST · строки 248–259

```
250 Вызывает UE_MT_DECLARE_RW_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
252 Объявляет — bool bSuccess = true;
253 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring 1st Write Access"), MTAccessDetector.AcquireWriteAccess())
254 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring 2nd Write Access"), MTAccessDetector.AcquireWriteAccess())
255 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
256 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
258 Возвращает bSuccess
```

<a id="sym-1199776"></a>

## FRWAccessDetector_RecursiveReadReentrance::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 262 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_RecursiveReadReentrance,"System.Core.Misc.MTAccessDetector.RecursiveReadReentrance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_RecursiveReadReentrance::RunTest(const FString & Parameters)
```

AST · строки 262–275

```
264 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
266 Вызывает UE_MT_DECLARE_RW_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
268 Объявляет — bool bSuccess = true;
269 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
270 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess())
271 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess())
272 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
274 Возвращает bSuccess
```

<a id="sym-1199777"></a>

## FRWAccessDetector_FullyRecursiveConcurentReadTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 281 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_FullyRecursiveConcurentReadTest,"System.Core.Misc.MTAccessDetector.FullyRecursiveConcurrentReadAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_FullyRecursiveConcurentReadTest::RunTest(const FString & Parameters)
```

AST · строки 281–303

```
283 Объявляет — bool bReading1 = false;
284 Объявляет — bool bReading2 = false;
285 Вызывает UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
287 Объявляет — bool bSuccess = true;
288 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Read Access 1"), MTAccessDetector.AcquireReadAccess()); bReading1 = true; while (!bReading2) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestTrue(TEXT("Releasing Read Access 1"), MTAccessDetector.ReleaseReadAccess()); return true; });
296 Цикл с условием — while (!bReading1)
296   Вызывает FPlatformProcess::SleepNoStats(0.01f)
297 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access 2"), MTAccessDetector.AcquireReadAccess())
298 Записывает в bReading2 значение true
299 Вызывает AccessThread.Join()
300 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access 2"), MTAccessDetector.ReleaseReadAccess())
302 Возвращает bSuccess
```

<a id="sym-1199778"></a>

## FRWAccessDetector_FullyRecursiveConcurentReadTest::RunTest::__anonb1e33c130702

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 289 · function

```
FRWAccessDetector_FullyRecursiveConcurentReadTest::RunTest::__anonb1e33c130702()
```

Лямбда AST · строки 289–295

```
288 Захват лямбды — [&]
290 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access 1"), MTAccessDetector.AcquireReadAccess())
291 Записывает в bReading1 значение true
292 Цикл с условием — while (!bReading2)
292   Вызывает FPlatformProcess::SleepNoStats(0.01f)
293 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access 1"), MTAccessDetector.ReleaseReadAccess())
294 Возвращает true
```

<a id="sym-1199779"></a>

## FRWAccessDetector_FullyRecursiveConcurentWriteTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 306 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_FullyRecursiveConcurentWriteTest,"System.Core.Misc.MTAccessDetector.FullyRecursiveConcurrentWriteAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_FullyRecursiveConcurentWriteTest::RunTest(const FString & Parameters)
```

AST · строки 306–330

```
308 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
310 Объявляет — bool bWriting1 = false;
311 Объявляет — bool bWriting2 = false;
312 Вызывает UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
314 Объявляет — bool bSuccess = true;
315 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess()); bWriting1 = true; while (!bWriting2) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseWriteAccess()); return true; });
323 Цикл с условием — while (!bWriting1)
323   Вызывает FPlatformProcess::SleepNoStats(0.01f)
324 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
325 Записывает в bWriting2 значение true
326 Вызывает AccessThread.Join()
327 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
329 Возвращает bSuccess
```

<a id="sym-1199780"></a>

## FRWAccessDetector_FullyRecursiveConcurentWriteTest::RunTest::__anonb1e33c130802

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 316 · function

```
FRWAccessDetector_FullyRecursiveConcurentWriteTest::RunTest::__anonb1e33c130802()
```

Лямбда AST · строки 316–322

```
315 Захват лямбды — [&]
317 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
318 Записывает в bWriting1 значение true
319 Цикл с условием — while (!bWriting2)
319   Вызывает FPlatformProcess::SleepNoStats(0.01f)
320 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseWriteAccess())
321 Возвращает true
```

<a id="sym-1199781"></a>

## FRWAccessDetector_FullyRecursiveConcurentReadWriteTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 333 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_FullyRecursiveConcurentReadWriteTest,"System.Core.Misc.MTAccessDetector.FullyRecursiveConcurrentReadWriteAccess",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_FullyRecursiveConcurentReadWriteTest::RunTest(const FString & Parameters)
```

AST · строки 333–357

```
335 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
337 Объявляет — bool bReading = false;
338 Объявляет — bool bWriting = false;
339 Вызывает UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
341 Объявляет — bool bSuccess = true;
342 Объявляет — FThread AccessThread = FThread(TEXT("AccessThread"), [&]() { bSuccess &= TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess()); bReading = true; while (!bWriting) { FPlatformProcess::SleepNoStats(0.01f); } bSuccess &= TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess()); return true; });
350 Цикл с условием — while (!bReading)
350   Вызывает FPlatformProcess::SleepNoStats(0.01f)
351 Обновляет bSuccess операцией &= с TestFalse(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
352 Записывает в bWriting значение true
353 Вызывает AccessThread.Join()
354 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
356 Возвращает bSuccess
```

<a id="sym-1199782"></a>

## FRWAccessDetector_FullyRecursiveConcurentReadWriteTest::RunTest::__anonb1e33c130902

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 343 · function

```
FRWAccessDetector_FullyRecursiveConcurentReadWriteTest::RunTest::__anonb1e33c130902()
```

Лямбда AST · строки 343–349

```
342 Захват лямбды — [&]
344 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess())
345 Записывает в bReading значение true
346 Цикл с условием — while (!bWriting)
346   Вызывает FPlatformProcess::SleepNoStats(0.01f)
347 Обновляет bSuccess операцией &= с TestFalse(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess())
348 Возвращает true
```

<a id="sym-1199783"></a>

## FRWAccessDetector_FullyRecursiveWriteReentrance::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 360 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_FullyRecursiveWriteReentrance,"System.Core.Misc.MTAccessDetector.FullyRecursiveWriteReentrance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_FullyRecursiveWriteReentrance::RunTest(const FString & Parameters)
```

AST · строки 360–371

```
362 Вызывает UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
364 Объявляет — bool bSuccess = true;
365 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring 1st Write Access"), MTAccessDetector.AcquireWriteAccess())
366 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring 2nd Write Access"), MTAccessDetector.AcquireWriteAccess())
367 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
368 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
370 Возвращает bSuccess
```

<a id="sym-1199784"></a>

## FRWAccessDetector_FullyRecursiveReadReentrance::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 374 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRWAccessDetector_FullyRecursiveReadReentrance,"System.Core.Misc.MTAccessDetector.FullyRecursiveReadReentrance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRWAccessDetector_FullyRecursiveReadReentrance::RunTest(const FString & Parameters)
```

AST · строки 374–385

```
376 Вызывает UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(MTAccessDetector)
378 Объявляет — bool bSuccess = true;
379 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Write Access"), MTAccessDetector.AcquireWriteAccess())
380 Обновляет bSuccess операцией &= с TestTrue(TEXT("Acquiring Read Access"), MTAccessDetector.AcquireReadAccess())
381 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Read Access"), MTAccessDetector.ReleaseReadAccess())
382 Обновляет bSuccess операцией &= с TestTrue(TEXT("Releasing Write Access"), MTAccessDetector.ReleaseWriteAccess())
384 Возвращает bSuccess
```

<a id="sym-1199785"></a>

## MTAccessDetector_Private::FParallel::FParallel

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 403 · function

```
MTAccessDetector_Private::FParallel::FParallel(PrologType && Prolog,EpilogType && Epilog)
```

AST · строки 403–416

```
405 Вызывает Task.Launch(UE_SOURCE_LOCATION, [this, Prolog = MoveTemp(Prolog), Epilog = MoveTemp(Epilog)] { Prolog(); TaskStarted.Trigger(); FinishTask.Wait(); Epilog(); })
415 Вызывает TaskStarted.Wait()
```

<a id="sym-1199786"></a>

## MTAccessDetector_Private::FParallel::FParallel::__anonb1e33c130a02

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 406 · function

```
MTAccessDetector_Private::FParallel::FParallel::__anonb1e33c130a02
```

Лямбда AST · строки 406–413

```
405 Захват лямбды — [this, Prolog = MoveTemp(Prolog), Epilog = MoveTemp(Epilog)]
407 Вызывает Prolog()
409 Вызывает TaskStarted.Trigger()
410 Вызывает FinishTask.Wait()
412 Вызывает Epilog()
```

<a id="sym-1199787"></a>

## MTAccessDetector_Private::FParallel::~FParallel

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 418 · function

```
MTAccessDetector_Private::FParallel::~FParallel()
```

AST · строки 418–422

```
420 Вызывает FinishTask.Trigger()
421 Вызывает Task.Wait()
```

<a id="sym-1199788"></a>

## FMRSWRecursiveAccessDetectorSingleThreadTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 428 · function

```
bool FMRSWRecursiveAccessDetectorSingleThreadTest::RunTest(const FString & Parameters)
```

AST · строки 428–474

```
430 Операция — #pragma warning(push)
431 Операция — #pragma warning(disable:6001) // "Using uninitialized memory" warning
434 Вызывает UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR(AD)
437 Вызывает UE_MT_SCOPED_READ_ACCESS(AD)
438 Вызывает UE_MT_SCOPED_READ_ACCESS(AD)
439 Вызывает UE_MT_SCOPED_WRITE_ACCESS(AD)
440 Вызывает UE_MT_SCOPED_WRITE_ACCESS(AD)
441 Вызывает UE_MT_SCOPED_READ_ACCESS(AD)
446 Вызывает UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR(Outer)
447 Вызывает UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR(Inner)
449 Вызывает UE_MT_SCOPED_READ_ACCESS(Outer)
450 Вызывает UE_MT_SCOPED_READ_ACCESS(Inner)
451 Вызывает UE_MT_SCOPED_WRITE_ACCESS(Outer)
452 Вызывает UE_MT_SCOPED_WRITE_ACCESS(Inner)
453 Вызывает UE_MT_SCOPED_WRITE_ACCESS(Outer)
454 Вызывает UE_MT_SCOPED_WRITE_ACCESS(Inner)
458 Объявляет — auto* AD = new FMRSWRecursiveAccessDetector;
460 Объявляет — FMRSWRecursiveAccessDetector::FDestructionSentinel DestructionSentinel{ FMRSWRecursiveAccessDetector::EAccessType::Reader };
461 Вызывает AD->AcquireReadAccess(DestructionSentinel)
463 Операция — delete AD
465 Если (!DestructionSentinel.bDestroyed)
467   Вызывает AD->ReleaseReadAccess(DestructionSentinel)
471 Возвращает true
473 Операция — #pragma warning(pop)
```

<a id="sym-1199789"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 478 · function

```
bool FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest(const FString & Parameters)
```

AST · строки 478–508

```
480 Объявляет — bool bSuccess = true;
483 Объявляет — FMRSWRecursiveAccessDetector AD;
484 Объявляет — MTAccessDetector_Private::FParallel ParallelReaderScope([&AD] { AD.AcquireReadAccess(); }, [&AD] { AD.ReleaseReadAccess(); });
485 Обновляет bSuccess операцией &= с TestTrueExpr(AD.AcquireReadAccess())
486 Обновляет bSuccess операцией &= с TestTrueExpr(AD.ReleaseReadAccess())
490 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
492 Объявляет — FMRSWRecursiveAccessDetector AD;
493 Объявляет — MTAccessDetector_Private::FParallel ParallelReaderScope([&AD] { AD.AcquireReadAccess(); }, [&AD] { AD.ReleaseReadAccess(); });
494 Обновляет bSuccess операцией &= с TestFalseExpr(AD.AcquireWriteAccess())
495 Обновляет bSuccess операцией &= с TestTrueExpr(AD.ReleaseWriteAccess())
499 Объявляет — UE::Private::FMTAccessDetectorSuppressCheckFailuresForUnitTests SuppressCheckFailures;
501 Объявляет — FMRSWRecursiveAccessDetector AD;
502 Объявляет — MTAccessDetector_Private::FParallel ParallelReaderScope([&AD] { AD.AcquireWriteAccess(); }, [&AD] { AD.ReleaseWriteAccess(); });
503 Обновляет bSuccess операцией &= с TestFalseExpr(AD.AcquireWriteAccess())
504 Обновляет bSuccess операцией &= с TestTrueExpr(AD.ReleaseWriteAccess())
507 Возвращает bSuccess
```

<a id="sym-1199790"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130b02

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 484 · function

```
FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130b02
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1199790)

<a id="sym-1199791"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130c02

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 484 · function

```
FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130c02
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1199791)

<a id="sym-1199792"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130d02

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 493 · function

```
FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130d02
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1199792)

<a id="sym-1199793"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130e02

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 493 · function

```
FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130e02
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1199793)

<a id="sym-1199794"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130f02

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 502 · function

```
FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c130f02
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1199794)

<a id="sym-1199795"></a>

## FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c131002

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 502 · function

```
FMRSWRecursiveAccessDetectorMultiThreadTest::RunTest::__anonb1e33c131002
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1199795)

<a id="sym-1199796"></a>

## FMRSWRecursiveAccessDetectorTrivialRelocationTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 512 · function

```
bool FMRSWRecursiveAccessDetectorTrivialRelocationTest::RunTest(const FString & Parameters)
```

AST · строки 512–552

```
514 Операция — #pragma warning(push)
515 Операция — #pragma warning(disable:6001) // "Using uninitialized memory" warning
517 Ветка препроцессора — #if 0
519   Объявляет — TArray<FMRSWRecursiveAccessDetector> Arr;
521   Вызывает Arr.AddDefaulted()
522   Вызывает Arr.AddDefaulted()
524   Вызывает Arr[1].AcquireReadAccess()
526   Вызывает Arr.RemoveAtSwap(0)
528   Вызывает Arr.Shrink()
530   Вызывает Arr[0].ReleaseReadAccess()
535 Объявляет — TArray<FMRSWRecursiveAccessDetector> Arr;
537 Вызывает Arr.AddDefaulted()
538 Вызывает Arr.AddDefaulted()
540 Вызывает Arr[1].AcquireWriteAccess()
542 Вызывает Arr.RemoveAtSwap(0)
544 Вызывает Arr.Shrink()
546 Вызывает Arr[0].ReleaseWriteAccess()
549 Возвращает true
551 Операция — #pragma warning(pop)
```

<a id="sym-1199797"></a>

## RWAccessDetectorPerfTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 555 · function

```
void RWAccessDetectorPerfTest()
```

AST · строки 555–568

```
557 Объявляет — AccessDetectorType AD;
558 Цикл — for (int i = 0; i != Num; ++i)
560   Вызывает AD.AcquireReadAccess()
561   Вызывает AD.ReleaseReadAccess()
563 Цикл — for (int i = 0; i != Num; ++i)
565   Вызывает AD.AcquireWriteAccess()
566   Вызывает AD.ReleaseWriteAccess()
```

<a id="sym-1199798"></a>

## RWAccessDetectorConcurrentReadersPerfTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 571 · function

```
void RWAccessDetectorConcurrentReadersPerfTest()
```

AST · строки 571–595

```
573 Объявляет — using namespace UE::Tasks;
575 Объявляет — AccessDetectorType AD;
576 Объявляет — auto Reader = [&AD] { for (uint64 i = 0; i != Num; ++i) { AD.AcquireReadAccess(); AD.ReleaseReadAccess(); } };
585 Объявляет — TArray<FTask> Tasks;
586 Цикл — for (int i = 0; i != 3; ++i)
588   Объявляет — auto TaskBody = Reader;
589   Вызывает Tasks.Add(Launch(UE_SOURCE_LOCATION, MoveTemp(TaskBody)))
592 Вызывает Reader()
594 Вызывает Wait(Tasks)
```

<a id="sym-1199799"></a>

## RWAccessDetectorConcurrentReadersPerfTest::__anonb1e33c131102

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 577 · function

```
RWAccessDetectorConcurrentReadersPerfTest::__anonb1e33c131102
```

Лямбда AST · строки 577–583

```
576 Захват лямбды — [&AD]
578 Цикл — for (uint64 i = 0; i != Num; ++i)
580   Вызывает AD.AcquireReadAccess()
581   Вызывает AD.ReleaseReadAccess()
```

<a id="sym-1199800"></a>

## FRWRecursiveAccessDetectorPerfTest::RunTest

Source/Runtime/Core/Private/Misc/MTAccessDetector.cpp, строка 599 · function

```
bool FRWRecursiveAccessDetectorPerfTest::RunTest(const FString & Parameters)
```

AST · строки 599–612

```
601 Вызывает UE_BENCHMARK(5, RWAccessDetectorPerfTest<1'000'000, FRWAccessDetector>)
602 Вызывает UE_BENCHMARK(5, RWAccessDetectorPerfTest<1'000'000, FRWRecursiveAccessDetector>)
603 Вызывает UE_BENCHMARK(5, RWAccessDetectorPerfTest<1'000'000, FRWFullyRecursiveAccessDetector>)
604 Вызывает UE_BENCHMARK(5, RWAccessDetectorPerfTest<1'000'000, FMRSWRecursiveAccessDetector>)
606 Вызывает UE_BENCHMARK(5, RWAccessDetectorConcurrentReadersPerfTest<1'000'000, FRWAccessDetector>)
607 Вызывает UE_BENCHMARK(5, RWAccessDetectorConcurrentReadersPerfTest<1'000'000, FRWRecursiveAccessDetector>)
608 Вызывает UE_BENCHMARK(5, RWAccessDetectorConcurrentReadersPerfTest<1'000'000, FRWFullyRecursiveAccessDetector>)
609 Вызывает UE_BENCHMARK(5, RWAccessDetectorConcurrentReadersPerfTest<1'000'000, FMRSWRecursiveAccessDetector>)
611 Возвращает true
```

<a id="sym-1199801"></a>

## FMapErrorToken::FMapErrorToken

Source/Runtime/Core/Private/Misc/MapErrors.cpp, строка 85 · function

```
FMapErrorToken::FMapErrorToken(const FName & InErrorName)
```

AST · строки 85–88

```
86 Инициализирует — : FDocumentationToken(MapErrorsURLPath, MapErrorsLocalPath, InErrorName.ToString())
87 Пустое тело функции.
```

<a id="sym-1199802"></a>

## FMapErrorToken::Create

Source/Runtime/Core/Private/Misc/MapErrors.cpp, строка 90 · function

```
TSharedRef<FMapErrorToken> FMapErrorToken::Create(const FName & InErrorName)
```

AST · строки 90–93

```
92 Возвращает MakeShareable(new FMapErrorToken(InErrorName))
```

<a id="sym-1199803"></a>

## LLM_DEFINE_BOOTSTRAP_TAG

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 12 · prototype

```
LLM_DEFINE_BOOTSTRAP_TAG(MemStack)
```

[Одноимённые определения макроса](macros.md#macro-1524)

<a id="sym-1199804"></a>

## FPageAllocator::FPageAllocator

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 20 · function

```
FPageAllocator::FPageAllocator()
```

Выполняет присваивание Instance из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Instance значение this
```

<a id="sym-1199805"></a>

## FPageAllocator::~FPageAllocator

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 25 · function

```
FPageAllocator::~FPageAllocator()
```

Выполняет присваивание Instance из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Instance значение nullptr
```

<a id="sym-1199806"></a>

## FPageAllocator::Get

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 30 · function

```
FPageAllocator & FPageAllocator::Get()
```

Границы Ctags · строки 30–38

```
32 Если (LIKELY(Instance != nullptr))
34   Возвращает *Instance
37 Возвращает Construct()
```

<a id="sym-1199807"></a>

## FPageAllocator::Construct

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 40 · function

```
FORCENOINLINE FPageAllocator & FPageAllocator::Construct()
```

Границы Ctags · строки 40–44

```
42 Объявляет — static FPageAllocator PageAllocator;
43 Возвращает *Instance
```

<a id="sym-1199808"></a>

## FrameIndex

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 86 · function

```
int32 FrameIndex()
```

AST · строки 86–120

```
88 Объявляет — static uint32 LastFrame = MAX_uint32;
89 Объявляет — uint32 LocalLastFrame = LastFrame;
90 Объявляет — uint32 CurrentFrame = GFrameNumber;
91 Если (CurrentFrame != LocalLastFrame && LocalLastFrame > FRAMES_TO_WAIT)
93   Объявляет — uint32 ToEmpty = (CurrentFrame - (FRAMES_TO_WAIT - 2)) % FRAMES_TO_WAIT;
94   Цикл с условием — while (1)
96     Объявляет — void *Block = TheAllocatorPurgatory[ToEmpty].Pop();
97     Если (!Block)
99       Выходит из ближайшего цикла или switch — break;
101     Объявляет — DWORD Old;
102     Вызывает VirtualProtect(Block, FPageAllocator::PageSize, PAGE_READWRITE, &Old)
103     Вызывает check(Old == PAGE_NOACCESS)
104     Вызывает TheAllocatorReady.Push(Block)
106   Цикл с условием — while (1)
108     Объявляет — void *Block = TheSmallAllocatorPurgatory[ToEmpty].Pop();
109     Если (!Block)
111       Выходит из ближайшего цикла или switch — break;
113     Объявляет — DWORD Old;
114     Вызывает VirtualProtect(Block, FPageAllocator::SmallPageSize, PAGE_READWRITE, &Old)
115     Вызывает check(Old == PAGE_NOACCESS)
116     Вызывает TheSmallAllocatorReady.Push(Block)
119 Возвращает int32(CurrentFrame % FRAMES_TO_WAIT)
```

<a id="sym-1199809"></a>

## FPageAllocator::Alloc

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 122 · function

```
void * FPageAllocator::Alloc(int32)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY
```

AST · строки 122–142

```
124 Вызывает check(GMemStackProtectionLatched)
125 Объявляет — void *Result;
126 Если (GMemStackProtection)
128   Записывает в Result значение TheAllocatorReady.Pop()
129   Если (!Result)
131     Записывает в Result значение VirtualAlloc(NULL, PageSize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
132     Вызывает BigBlocksOutstanding.Increment()
134   Вызывает BigBlocksInUse.Increment()
136 Иначе
138   Записывает в Result значение TheAllocator.Allocate()
140 Вызывает STAT(UpdateStats())
141 Возвращает Result
```

<a id="sym-1199810"></a>

## FPageAllocator::Free

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 144 · function

```
void FPageAllocator::Free(void * Mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY
```

AST · строки 144–168

```
146 Если (GMemStackProtection)
148   Вызывает BigBlocksInUse.Decrement()
149   Объявляет — DWORD Old;
150   Вызывает verify(VirtualProtect(Mem, PageSize, PAGE_NOACCESS, &Old))
151   Вызывает check(Old == PAGE_READWRITE)
152   Вызывает TheAllocatorPurgatory[FrameIndex()].Push(Mem)
154   Если (GMemStackProtectionTestWrite)
156     Записывает в *(uint8*)Mem значение 0
158   Если (GMemStackProtectionTestRead)
160     Обновляет SomethingWithExternalLinkage операцией += с *(int32*)Mem
163 Иначе
165   Вызывает TheAllocator.Free(Mem)
167 Вызывает STAT(UpdateStats())
```

<a id="sym-1199811"></a>

## FPageAllocator::AllocSmall

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 170 · function

```
void * FPageAllocator::AllocSmall()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY
```

AST · строки 170–190

```
172 Вызывает check(GMemStackProtectionLatched)
173 Объявляет — void *Result;
174 Если (GMemStackProtection)
176   Записывает в Result значение TheSmallAllocatorReady.Pop()
177   Если (!Result)
179     Записывает в Result значение VirtualAlloc(NULL, SmallPageSize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
180     Вызывает SmallBlocksOutstanding.Increment()
182   Вызывает SmallBlocksInUse.Increment()
184 Иначе
186   Записывает в Result значение FMemory::Malloc(SmallPageSize)
188 Вызывает STAT(UpdateStats())
189 Возвращает Result
```

<a id="sym-1199812"></a>

## FPageAllocator::FreeSmall

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 192 · function

```
void FPageAllocator::FreeSmall(void * Mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY
```

AST · строки 192–216

```
194 Если (GMemStackProtection)
196   Вызывает SmallBlocksInUse.Decrement()
197   Объявляет — DWORD Old;
198   Вызывает verify(VirtualProtect(Mem, SmallPageSize, PAGE_NOACCESS, &Old))
199   Вызывает check(Old == PAGE_READWRITE)
200   Вызывает TheSmallAllocatorPurgatory[FrameIndex()].Push(Mem)
202   Если (GMemStackProtectionTestWrite)
204     Записывает в *(uint8*)Mem значение 0
206   Если (GMemStackProtectionTestRead)
208     Обновляет SomethingWithExternalLinkage операцией += с *(int32*)Mem
211 Иначе
213   Вызывает FMemory::Free(Mem)
215 Вызывает STAT(UpdateStats())
```

<a id="sym-1199813"></a>

## FPageAllocator::BytesUsed

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 218 · function

```
uint64 FPageAllocator::BytesUsed()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY
```

AST · строки 218–222

```
220 Возвращает uint64(BigBlocksInUse.GetValue()) * PageSize + uint64(SmallBlocksInUse.GetValue()) * SmallPageSize + uint64(TheAllocator.GetNumUsed()) * PageSize
```

<a id="sym-1199814"></a>

## FPageAllocator::BytesFree

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 224 · function

```
uint64 FPageAllocator::BytesFree()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY
```

AST · строки 224–228

```
226 Возвращает uint64(BigBlocksOutstanding.GetValue() - BigBlocksInUse.GetValue()) * PageSize + uint64(SmallBlocksOutstanding.GetValue() - SmallBlocksInUse.GetValue()) * SmallPageSize + uint64(TheAllocator.GetNumFree()) * PageSize
```

<a id="sym-1199815"></a>

## FPageAllocator::Alloc

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 236 · function

```
void * FPageAllocator::Alloc(int32 Alignment)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY → #else
```

AST · строки 236–246

```
238 Ветка препроцессора — #if USING_ADDRESS_SANITISER
239   Возвращает FMemory::Malloc(FPageAllocator::PageSize, Alignment)
240   Ветка препроцессора — #else
241     Вызывает LLM_SCOPE_BY_BOOTSTRAP_TAG(MemStack)
242     Объявляет — void *Result = TheAllocator.Allocate(Alignment);
243     Вызывает STAT(UpdateStats())
244     Возвращает Result
```

<a id="sym-1199816"></a>

## FPageAllocator::Free

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 248 · function

```
void FPageAllocator::Free(void * Mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY → #else
```

AST · строки 248–256

```
250 Ветка препроцессора — #if USING_ADDRESS_SANITISER
251   Вызывает FMemory::Free(Mem)
252   Ветка препроцессора — #else
253     Вызывает TheAllocator.Free(Mem)
254     Вызывает STAT(UpdateStats())
```

<a id="sym-1199817"></a>

## FPageAllocator::AllocSmall

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 258 · function

```
void * FPageAllocator::AllocSmall()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY → #else
```

Возвращает результат FMemory::Malloc с аргументами SmallPageSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает FMemory::Malloc(SmallPageSize)
```

<a id="sym-1199818"></a>

## FPageAllocator::FreeSmall

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 263 · function

```
void FPageAllocator::FreeSmall(void * Mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY → #else
```

Передаёт управление FMemory::Free с аргументами Mem. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает FMemory::Free(Mem)
```

<a id="sym-1199819"></a>

## FPageAllocator::BytesUsed

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 268 · function

```
uint64 FPageAllocator::BytesUsed()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY → #else
```

AST · строки 268–271

```
270 Возвращает uint64(TheAllocator.GetNumUsed()) * PageSize
```

<a id="sym-1199820"></a>

## FPageAllocator::BytesFree

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 273 · function

```
uint64 FPageAllocator::BytesFree()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS && USE_MEMSTACK_PURGATORY → #else
```

AST · строки 273–276

```
275 Возвращает uint64(TheAllocator.GetNumFree()) * PageSize
```

<a id="sym-1199821"></a>

## FPageAllocator::LatchProtectedMode

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 280 · function

```
void FPageAllocator::LatchProtectedMode()
```

AST · строки 280–297

```
282 Вызывает FCoreDelegates::GetMemoryTrimDelegate().AddLambda([]() { Get().TheAllocator.Trim(); })
287 Ветка препроцессора — #if MEMSTACK_PURGATORY_COMPILED_IN
288   Объявляет — const bool bNoProtection = FParse::Param(FCommandLine::Get(), TEXT("NoProtectMemStack"));
289   Записывает в GMemStackProtection значение 1
290   Если (bNoProtection)
292     Вызывает UE_LOGF(LogTemp, Display, "Enabling purgatory and virtual memory protection to catch stale pointers to mem stacks items (and other users of the page allocator).")
293     Записывает в GMemStackProtection значение 0
295   Записывает в GMemStackProtectionLatched значение 1
```

<a id="sym-1199822"></a>

## FPageAllocator::LatchProtectedMode::__anon386b565b0102

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 283 · function

```
FPageAllocator::LatchProtectedMode::__anon386b565b0102()
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Вызывает Get().TheAllocator.Trim()
```

<a id="sym-1199823"></a>

## FPageAllocator::UpdateStats

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 300 · function

```
void FPageAllocator::UpdateStats()
```

AST · строки 300–304

```
302 Вызывает SET_MEMORY_STAT(STAT_PageAllocatorFree, BytesFree())
303 Вызывает SET_MEMORY_STAT(STAT_PageAllocatorUsed, BytesUsed())
```

<a id="sym-1199824"></a>

## FMemStackBase::FMemStackBase

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 312 · function

```
FMemStackBase::FMemStackBase(EPageSize InPageSize)
```

Передаёт управление FPageAllocator::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–317

```
316 Вызывает FPageAllocator::Get()
```

<a id="sym-1199825"></a>

## FMemStackBase::GetByteCount

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 319 · function

```
int32 FMemStackBase::GetByteCount() const
```

AST · строки 319–334

```
321 Объявляет — int32 Count = 0;
322 Цикл — for( FTaggedMemory* Chunk=TopChunk; Chunk; Chunk=Chunk->Next )
324   Если ( Chunk!=TopChunk )
326     Обновляет Count операцией += с Chunk->DataSize
328   Иначе
330     Обновляет Count операцией += с UE_PTRDIFF_TO_INT32(Top - Chunk->Data())
333 Возвращает Count
```

<a id="sym-1199826"></a>

## FMemStackBase::AllocateNewChunk

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 336 · function

```
void FMemStackBase::AllocateNewChunk(int32 MinSize)
```

AST · строки 336–367

```
338 Объявляет — FTaggedMemory* Chunk=nullptr;
340 Объявляет — int32 TotalSize = MinSize + (int32)sizeof(FTaggedMemory);
341 Объявляет — uint32 AllocSize;
342 Если (TopChunk || TotalSize > FPageAllocator::SmallPageSize || PageSize == EPageSize::Large)
344   Записывает в AllocSize значение AlignArbitrary<int32>(TotalSize, FPageAllocator::PageSize)
345   Если (AllocSize == FPageAllocator::PageSize)
347     Записывает в Chunk значение (FTaggedMemory*)FPageAllocator::Get().Alloc()
349   Иначе
351     Записывает в Chunk значение (FTaggedMemory*)FMemory::Malloc(AllocSize)
352     Вызывает INC_MEMORY_STAT_BY(STAT_MemStackLargeBLock, AllocSize)
354   Вызывает check(AllocSize != FPageAllocator::SmallPageSize)
356 Иначе
358   Записывает в AllocSize значение FPageAllocator::SmallPageSize
359   Записывает в Chunk значение (FTaggedMemory*)FPageAllocator::Get().AllocSmall()
361 Записывает в Chunk->DataSize значение AllocSize - sizeof(FTaggedMemory)
363 Записывает в Chunk->Next значение TopChunk
364 Записывает в TopChunk значение Chunk
365 Записывает в Top значение Chunk->Data()
366 Записывает в End значение Top + Chunk->DataSize
```

<a id="sym-1199827"></a>

## FMemStackBase::FreeChunks

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 369 · function

```
void FMemStackBase::FreeChunks(FTaggedMemory * NewTopChunk)
```

AST · строки 369–396

```
371 Цикл с условием — while( TopChunk!=NewTopChunk )
373   Объявляет — FTaggedMemory* RemoveChunk = TopChunk;
374   Записывает в TopChunk значение TopChunk->Next
375   Если (RemoveChunk->DataSize + sizeof(FTaggedMemory) == FPageAllocator::PageSize)
377     Вызывает FPageAllocator::Get().Free(RemoveChunk)
379   Иначе
379     Если (RemoveChunk->DataSize + sizeof(FTaggedMemory) == FPageAllocator::SmallPageSize)
381       Вызывает FPageAllocator::Get().FreeSmall(RemoveChunk)
383     Иначе
385       Вызывает DEC_MEMORY_STAT_BY(STAT_MemStackLargeBLock, RemoveChunk->DataSize + sizeof(FTaggedMemory))
386       Вызывает FMemory::Free(RemoveChunk)
389 Записывает в Top значение nullptr
390 Записывает в End значение nullptr
391 Если ( TopChunk )
393   Записывает в Top значение TopChunk->Data()
394   Записывает в End значение Top + TopChunk->DataSize
```

<a id="sym-1199828"></a>

## FMemStackBase::ContainsPointer

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 398 · function

```
bool FMemStackBase::ContainsPointer(const void * Pointer) const
```

AST · строки 398–410

```
400 Объявляет — const uint8* Ptr = (const uint8*)Pointer;
401 Цикл — for (const FTaggedMemory* Chunk = TopChunk; Chunk; Chunk = Chunk->Next)
403   Если (Ptr >= Chunk->Data() && Ptr < Chunk->Data() + Chunk->DataSize)
405     Возвращает true
409 Возвращает false
```

<a id="sym-1199829"></a>

## UE::Core::Private::OnInvalidMemStackAllocatorNum

Source/Runtime/Core/Private/Misc/MemStack.cpp, строка 415 · function

```
UE::Core::Private::OnInvalidMemStackAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 415–419

```
417 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize TMemStackAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
418 Цикл — for (;;)
418   Операция — ;
```

<a id="sym-1199830"></a>

## FMemoryReadStreamBuffer::FMemoryReadStreamBuffer

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 11 · function

```
FMemoryReadStreamBuffer::FMemoryReadStreamBuffer(void * InMemory,int64 InSize,bool InOwnsPointer)
```

AST · строки 11–11

```
11 Инициализирует — : Memory(InMemory), Size(InSize), OwnsPointer(InOwnsPointer)
11 Пустое тело функции.
```

<a id="sym-1199831"></a>

## FMemoryReadStreamBuffer::Read

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 13 · function

```
const void * FMemoryReadStreamBuffer::Read(int64 & OutSize,int64 InOffset,int64 InSize)
```

AST · строки 13–18

```
15 Объявляет — const int64 Offset = FMath::Min(InOffset, Size);
16 Записывает в OutSize значение FMath::Min(InSize, Size - Offset)
17 Возвращает (int8*)Memory + Offset
```

<a id="sym-1199832"></a>

## FMemoryReadStreamBuffer::GetSize

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 20 · function

```
int64 FMemoryReadStreamBuffer::GetSize()
```

AST · строки 20–23

```
22 Возвращает Size
```

<a id="sym-1199833"></a>

## FMemoryReadStreamBuffer::~FMemoryReadStreamBuffer

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 25 · function

```
FMemoryReadStreamBuffer::~FMemoryReadStreamBuffer()
```

AST · строки 25–31

```
27 Если (OwnsPointer)
29   Вызывает FMemory::Free(Memory)
```

<a id="sym-1199834"></a>

## IMemoryReadStream::CopyTo

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 38 · function

```
void IMemoryReadStream::CopyTo(void * Buffer,int64 InOffset,int64 InSize)
```

AST · строки 38–48

```
40 Объявляет — int64 ChunkSize = 0;
41 Объявляет — int64 ChunkOffset = 0;
42 Цикл с условием — while (ChunkOffset < InSize)
44   Объявляет — const void* ChunkMemory = Read(ChunkSize, InOffset + ChunkOffset, InSize - ChunkOffset);
45   Вызывает FMemory::Memcpy((uint8*)Buffer + ChunkOffset, ChunkMemory, ChunkSize)
46   Обновляет ChunkOffset операцией += с ChunkSize
```

<a id="sym-1199835"></a>

## IMemoryReadStream::CreateFromCopy

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 50 · function

```
IMemoryReadStreamRef IMemoryReadStream::CreateFromCopy(const void * InMemory,int64 InSize)
```

AST · строки 50–55

```
52 Объявляет — void* Memory = FMemory::Malloc(InSize);
53 Вызывает FMemory::Memcpy(Memory, InMemory, InSize)
54 Возвращает new FMemoryReadStreamBuffer(Memory, InSize, true)
```

<a id="sym-1199836"></a>

## IMemoryReadStream::CreateFromCopy

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 57 · function

```
TRefCountPtr<IMemoryReadStream> IMemoryReadStream::CreateFromCopy(IMemoryReadStream * InStream)
```

AST · строки 57–67

```
59 Если (InStream)
61   Объявляет — const int64 Size = InStream->GetSize();
62   Объявляет — void* Memory = FMemory::Malloc(Size);
63   Вызывает InStream->CopyTo(Memory, 0u, Size)
64   Возвращает new FMemoryReadStreamBuffer(Memory, Size, true)
66 Возвращает nullptr
```

<a id="sym-1199837"></a>

## IMemoryReadStream::CreateFromBuffer

Source/Runtime/Core/Private/Misc/MemoryReadStream.cpp, строка 69 · function

```
TRefCountPtr<IMemoryReadStream> IMemoryReadStream::CreateFromBuffer(void * InMemory,int64 InSize,bool bOwnPointer)
```

AST · строки 69–72

```
71 Возвращает new FMemoryReadStreamBuffer(InMemory, InSize, bOwnPointer)
```

<a id="sym-1199838"></a>

## __anon5efd273b0111::GetDefaultMessageTitle

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 26 · function

```
const FText & __anon5efd273b0111::GetDefaultMessageTitle()
```

Границы Ctags · строки 26–31

```
29 Объявляет — static FText DefaultMessageTitle(NSLOCTEXT("MessageDialog", "DefaultMessageTitle", "Message"));
30 Возвращает DefaultMessageTitle
```

<a id="sym-1199839"></a>

## FMessageDialog::Debugf

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 34 · function

```
void FMessageDialog::Debugf(const FText & Message)
```

AST · строки 34–37

```
36 Вызывает Debugf(Message, GetDefaultMessageTitle())
```

<a id="sym-1199840"></a>

## FMessageDialog::Debugf

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 39 · function

```
void FMessageDialog::Debugf(const FText & Message,const FText & Title)
```

AST · строки 39–56

```
41 Если ( FApp::IsUnattended() == true )
43   Вызывает GLog->Logf( TEXT("%s"), *Message.ToString() )
45 Иначе
47   Если ( GIsEditor && FCoreDelegates::ModalMessageDialog.IsBound() )
49     Вызывает FCoreDelegates::ModalMessageDialog.Execute(EAppMsgCategory::Warning, EAppMsgType::Ok, Message, Title)
51   Иначе
53     Вызывает FPlatformMisc::MessageBoxExt( EAppMsgType::Ok, *Message.ToString(), *NSLOCTEXT("MessageDialog", "DefaultDebugMessageTitle", "ShowDebugMessagef").ToString() )
```

<a id="sym-1199841"></a>

## FMessageDialog::ShowLastError

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 58 · function

```
void FMessageDialog::ShowLastError()
```

AST · строки 58–72

```
60 Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
61 Объявляет — TCHAR ErrorBuffer[1024];
62 Если (FApp::IsUnattended())
64   Вызывает UE_LOGF(LogOutputDevice, Fatal, "GetLastError : %d\n\n%ls", LastError, FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError))
66 Иначе
68   Объявляет — TCHAR TempStr[MAX_SPRINTF] = {};
69   Вызывает FCString::Sprintf(TempStr, TEXT("GetLastError : %d\n\n%s"), LastError, FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError))
70   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TempStr, *NSLOCTEXT("MessageDialog", "DefaultSystemErrorTitle", "System Error").ToString())
```

<a id="sym-1199842"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 74 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,const FText & Message)
```

AST · строки 74–77

```
76 Возвращает Open(EAppMsgCategory::Warning, MessageType, Message, GetDefaultMessageTitle())
```

<a id="sym-1199843"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 79 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,const FText & Message,const FText & Title)
```

Возвращает результат Open с аргументами EAppMsgCategory::Warning, MessageType, Message, Title. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Open(EAppMsgCategory::Warning, MessageType, Message, Title)
```

<a id="sym-1199844"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 84 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,const FText & Message)
```

AST · строки 84–87

```
86 Возвращает Open(MessageCategory, MessageType, Message, GetDefaultMessageTitle())
```

<a id="sym-1199845"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 89 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,const FText & Message,const FText & Title)
```

AST · строки 89–136

```
91 Объявляет — EAppReturnType::Type DefaultValue = EAppReturnType::Yes;
92 Выбор ветви — switch(MessageType)
94   Ветка EAppMsgType::Ok
95     Записывает в DefaultValue значение EAppReturnType::Ok
96     Выходит из ближайшего цикла или switch — break;
97   Ветка EAppMsgType::YesNo
98     Записывает в DefaultValue значение EAppReturnType::No
99     Выходит из ближайшего цикла или switch — break;
100   Ветка EAppMsgType::OkCancel
101     Записывает в DefaultValue значение EAppReturnType::Cancel
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EAppMsgType::YesNoCancel
104     Записывает в DefaultValue значение EAppReturnType::Cancel
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EAppMsgType::CancelRetryContinue
107     Записывает в DefaultValue значение EAppReturnType::Cancel
108     Выходит из ближайшего цикла или switch — break;
109   Ветка EAppMsgType::YesNoYesAllNoAll
110     Записывает в DefaultValue значение EAppReturnType::No
111     Выходит из ближайшего цикла или switch — break;
112   Ветка EAppMsgType::YesNoYesAllNoAllCancel
113   Ветка default
114     Записывает в DefaultValue значение EAppReturnType::Yes
115     Выходит из ближайшего цикла или switch — break;
118 Если (GIsRunningUnattendedScript && MessageType != EAppMsgType::Ok)
120   Если (GWarn)
122     Вызывает GWarn->Logf(TEXT("Message Dialog was triggered in unattended script mode without a default value. %d will be used."), (int32)DefaultValue)
125   Если (FPlatformMisc::IsDebuggerPresent())
127     Вызывает UE_DEBUG_BREAK()
129   Иначе
131     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Error)
135 Возвращает Open(MessageCategory, MessageType, DefaultValue, Message, Title)
```

<a id="sym-1199846"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 138 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message)
```

AST · строки 138–141

```
140 Возвращает Open(EAppMsgCategory::Warning, MessageType, DefaultValue, Message, GetDefaultMessageTitle())
```

<a id="sym-1199847"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 143 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message,const FText & Title)
```

Возвращает результат Open с аргументами EAppMsgCategory::Warning, MessageType, DefaultValue, Message, Title. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Open(EAppMsgCategory::Warning, MessageType, DefaultValue, Message, Title)
```

<a id="sym-1199848"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 148 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message)
```

AST · строки 148–151

```
150 Возвращает Open(MessageCategory, MessageType, DefaultValue, Message, GetDefaultMessageTitle())
```

<a id="sym-1199849"></a>

## FMessageDialog::Open

Source/Runtime/Core/Private/Misc/MessageDialog.cpp, строка 153 · function

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message,const FText & Title)
```

AST · строки 153–175

```
155 Объявляет — EAppReturnType::Type Result = DefaultValue;
157 Если (!FApp::IsUnattended() && !GIsRunningUnattendedScript)
159   Если ( GIsEditor && !IsRunningCommandlet() && FCoreDelegates::ModalMessageDialog.IsBound() )
161     Записывает в Result значение FCoreDelegates::ModalMessageDialog.Execute( MessageCategory, MessageType, Message, Title )
163   Иначе
165     Записывает в Result значение FPlatformMisc::MessageBoxExt( MessageType, *Message.ToString(), *Title.ToString() )
169 Если (GWarn)
171   Вызывает GWarn->Logf(TEXT("Message dialog closed, result: %s, title: %s, text: %s"), LexToString(Result), *Title.ToString(), *Message.ToString())
174 Возвращает Result
```

<a id="sym-1199850"></a>

## TestMessageDialog

Source/Runtime/Core/Private/Misc/MessageDialogTesting.cpp, строка 9 · function

```
void TestMessageDialog()
```

AST · строки 9–49

```
11 Объявляет — auto ShouldContinueTest = [](EAppReturnType::Type RetVal) { return RetVal == EAppReturnType::Yes || RetVal == EAppReturnType::YesAll || RetVal == EAppReturnType::Ok || RetVal == EAppReturnType::Retry || RetVal == EAppReturnType::Continue; };
20 Объявляет — int32 CurrentMsgCategory = 0;
21 Объявляет — const EAppMsgCategory MsgCategories[] = { EAppMsgCategory::Warning, EAppMsgCategory::Error, EAppMsgCategory::Success, EAppMsgCategory::Info, };
28 Объявляет — int32 CurrentMsgType = 0;
29 Объявляет — const EAppMsgType::Type MsgTypes[] = { EAppMsgType::Ok, EAppMsgType::YesNo, EAppMsgType::OkCancel, EAppMsgType::YesNoCancel, EAppMsgType::CancelRetryContinue, EAppMsgType::YesNoYesAllNoAll, EAppMsgType::YesNoYesAllNoAllCancel, EAppMsgType::YesNoYesAll, };
40 Объявляет — FText Message = FText::FromString("This is an important message.");
41 Объявляет — FText LongMessage = FText::FromString("This is a really long important message. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Pellentesque nisi lectus, accumsan in ex a, varius ullamcorper turpis. Sed elementum eleifend nisl vitae pellentesque. Ut ac laoreet augue. Interdum et malesuada fames ac ante ipsum primis in faucibus. Nam ut lacus tortor. Fusce ante purus, ultricies sed rhoncus accumsan, egestas sed leo. Nam sed odio diam. Nullam ac ex consequat, viverra ante id, sodales dui. Suspendisse cursus urna vel arcu pulvinar fermentum. Vivamus et maximus nunc, sed dictum nibh. Ut ex nisl, iaculis et convallis ut, viverra a ligula. Donec nisl sapien, consectetur ut porttitor a, laoreet non ante. Quisque.  Lorem ipsum dolor sit amet, consectetur adipiscing elit. Pellentesque nisi lectus, accumsan in ex a, varius ullamcorper turpis. Sed elementum eleifend nisl vitae pellentesque. Ut ac laoreet augue. Interdum et malesuada fames ac ante ipsum primis in faucibus. Nam ut lacus tortor. Fusce ante purus, ultricies sed rhoncus accumsan, egestas sed leo. Nam sed odio diam. Nullam ac ex consequat, viverra ante id, sodales dui. Suspendisse cursus urna vel arcu pulvinar fermentum. Vivamus et maximus nunc, sed dictum nibh. Ut ex nisl, iaculis et convallis ut, viverra a ligula. Donec nisl sapien, consectetur ut porttitor a, laoreet non ante. Quisque.");
42 Объявляет — FText DialogTitle = FText::FromString("Message Title");
44 Цикл с условием — while (ShouldContinueTest(FMessageDialog::Open(MsgCategories[CurrentMsgCategory], MsgTypes[CurrentMsgType], Message, DialogTitle)))
46   Записывает в CurrentMsgCategory значение (CurrentMsgCategory + 1) % UE_ARRAY_COUNT(MsgCategories)
47   Записывает в CurrentMsgType значение (CurrentMsgType + 1) % UE_ARRAY_COUNT(MsgTypes)
```

<a id="sym-1199851"></a>

## TestMessageDialog::__anonf7e930f90102

Source/Runtime/Core/Private/Misc/MessageDialogTesting.cpp, строка 12 · function

```
TestMessageDialog::__anonf7e930f90102(EAppReturnType::Type RetVal)
```

Лямбда AST · строки 12–18

```
11 Захват лямбды — []
13 Возвращает RetVal == EAppReturnType::Yes || RetVal == EAppReturnType::YesAll || RetVal == EAppReturnType::Ok || RetVal == EAppReturnType::Retry || RetVal == EAppReturnType::Continue
```

<a id="sym-1199852"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMonitoredProcess,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1199853"></a>

## FMonitoredProcess::FMonitoredProcess

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 16 · function

```
FMonitoredProcess::FMonitoredProcess(const FString & InURL,const FString & InParams,bool InHidden,bool InCreatePipes)
```

AST · строки 16–19

```
17 Инициализирует — : FMonitoredProcess(InURL, InParams, FPaths::RootDir(), InHidden, InCreatePipes)
18 Пустое тело функции.
```

<a id="sym-1199854"></a>

## FMonitoredProcess::FMonitoredProcess

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 21 · function

```
FMonitoredProcess::FMonitoredProcess(const FString & InURL,const FString & InParams,const FString & InWorkingDir,bool InHidden,bool InCreatePipes)
```

AST · строки 21–29

```
22 Инициализирует — : Hidden(InHidden) , Params(InParams) , bIsRunning(false) , URL(InURL) , WorkingDir(InWorkingDir) , bCreatePipes(InCreatePipes)
28 Пустое тело функции.
```

<a id="sym-1199855"></a>

## FMonitoredProcess::RunProcessSynchronous

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 31 · function

```
bool FMonitoredProcess::RunProcessSynchronous(const FString & InURL,const FString & InParams,TArray<FString> & OutOutput,float Timeout)
```

AST · строки 31–67

```
33 Объявляет — FMonitoredProcess MonitoredProcess(InURL, InParams, /*InHidden=*/true);
35 Вызывает MonitoredProcess.OnOutput().BindLambda([&OutOutput](const FString& Output) { OutOutput.Add(Output); })
40 Если (!MonitoredProcess.Launch())
42   Возвращает false
45 Объявляет — double StartTime = FPlatformTime::Seconds();
46 Цикл с условием — while (MonitoredProcess.Update())
48   Если (Timeout > 0.f)
50     Если ((FPlatformTime::Seconds() - StartTime) >= Timeout)
52       Вызывает MonitoredProcess.Cancel(true)
53       Возвращает false
56   Вызывает FPlatformProcess::Sleep(0.01f)
60 Объявляет — const FString& RemainingBuffer = MonitoredProcess.GetFullOutputWithoutDelegate();
61 Если (RemainingBuffer.Len() > 0)
63   Вызывает OutOutput.Add(RemainingBuffer)
66 Возвращает MonitoredProcess.GetReturnCode() == 0
```

<a id="sym-1199856"></a>

## FMonitoredProcess::RunProcessSynchronous::__anon7b1fa0d60102

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 36 · function

```
FMonitoredProcess::RunProcessSynchronous::__anon7b1fa0d60102(const FString& Output)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&OutOutput]
37 Вызывает OutOutput.Add(Output)
```

<a id="sym-1199857"></a>

## FMonitoredProcess::~FMonitoredProcess

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 69 · function

```
FMonitoredProcess::~FMonitoredProcess()
```

AST · строки 69–81

```
71 Если (bIsRunning)
73   Вызывает Cancel(true)
76 Если (Thread != nullptr)
78   Вызывает Thread->WaitForCompletion()
79   Операция — delete Thread
```

<a id="sym-1199858"></a>

## FMonitoredProcess::GetDuration

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 86 · function

```
FTimespan FMonitoredProcess::GetDuration() const
```

AST · строки 86–99

```
88 Если (StartTime.Load() == 0)
91   Возвращает 0
93 Если (bIsRunning)
95   Возвращает (FDateTime::UtcNow() - StartTime.Load())
98 Возвращает (EndTime.Load() - StartTime.Load())
```

<a id="sym-1199859"></a>

## FMonitoredProcess::Launch

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 102 · function

```
bool FMonitoredProcess::Launch()
```

AST · строки 102–134

```
104 Если (bIsRunning)
106   Возвращает false
109 Вызывает check (Thread == nullptr)
111 Если (bCreatePipes && !FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
113   Возвращает false
116 Записывает в ProcessHandle значение FPlatformProcess::CreateProc(*URL, *Params, false, Hidden, Hidden, nullptr, 0, *WorkingDir, WritePipe, nullptr)
118 Если (!ProcessHandle.IsValid())
120   Возвращает false
123 Объявляет — static std::atomic<uint32> MonitoredProcessIndex { 0 };
124 Объявляет — const FString MonitoredProcessName = FString::Printf( TEXT( "FMonitoredProcess %d" ), MonitoredProcessIndex.fetch_add(1) );
126 Записывает в bIsRunning значение true
127 Записывает в Thread значение FRunnableThread::Create(this, *MonitoredProcessName, 128 * 1024, TPri_AboveNormal)
128 Если ( !FPlatformProcess::SupportsMultithreading() )
130   Вызывает StartTime.Store(FDateTime::UtcNow())
133 Возвращает true
```

<a id="sym-1199860"></a>

## FMonitoredProcess::GetReturnCode

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 136 · function

```
int FMonitoredProcess::GetReturnCode() const
```

AST · строки 136–140

```
138 Вызывает check(!bIsRunning)
139 Возвращает ReturnCode
```

<a id="sym-1199861"></a>

## FMonitoredProcess::GetFullOutputWithoutDelegate

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 142 · function

```
const FString & FMonitoredProcess::GetFullOutputWithoutDelegate() const
```

Границы Ctags · строки 142–146

```
144 Вызывает check((!FPlatformProcess::SupportsMultithreading()) || (!bIsRunning))
145 Возвращает OutputBuffer
```

<a id="sym-1199862"></a>

## FMonitoredProcess::ProcessOutput

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 151 · function

```
void FMonitoredProcess::ProcessOutput(const FString & Output)
```

AST · строки 151–179

```
154 Обновляет OutputBuffer операцией += с Output
157 Если (OutputDelegate.IsBound())
160   Объявляет — int32 LineStartIdx = 0;
161   Цикл — for (int32 Idx = 0; Idx < OutputBuffer.Len(); Idx++)
163     Если (OutputBuffer[Idx] == '\r' || OutputBuffer[Idx] == '\n')
165       Вызывает OutputDelegate.ExecuteIfBound(OutputBuffer.Mid(LineStartIdx, Idx - LineStartIdx))
167       Если (OutputBuffer[Idx] == '\r' && Idx + 1 < OutputBuffer.Len() && OutputBuffer[Idx + 1] == '\n')
169         Операция — Idx++
172       Записывает в LineStartIdx значение Idx + 1
177   Вызывает OutputBuffer.MidInline(LineStartIdx, MAX_int32, EAllowShrinking::No)
```

<a id="sym-1199863"></a>

## FMonitoredProcess::TickInternal

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 181 · function

```
void FMonitoredProcess::TickInternal()
```

AST · строки 181–234

```
186 Если (Canceling)
188   Вызывает FPlatformProcess::TerminateProc(ProcessHandle, KillTree)
190   Вызывает EndTime.Store(FDateTime::UtcNow())
193   Вызывает ProcessOutput(FPlatformProcess::ReadPipe(ReadPipe))
196   Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
197   Записывает в ReadPipe значение WritePipe = nullptr
200   Вызывает ReturnCode.Store(-1)
202   Записывает в bIsRunning значение false
203   Вызывает CanceledDelegate.ExecuteIfBound()
205 Иначе
205   Если (!FPlatformProcess::IsProcRunning(ProcessHandle))
207     Вызывает EndTime.Store(FDateTime::UtcNow())
210     Вызывает ProcessOutput(FPlatformProcess::ReadPipe(ReadPipe))
213     Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
214     Записывает в ReadPipe значение WritePipe = nullptr
216     Объявляет — int ProcessReturnCode = 0;
218     Если (FPlatformProcess::GetProcReturnCode(ProcessHandle, &ProcessReturnCode))
220       Вызывает ReturnCode.Store(ProcessReturnCode)
222     Иначе
224       Вызывает ReturnCode.Store(-1)
227     Записывает в bIsRunning значение false
228     Вызывает CompletedDelegate.ExecuteIfBound(ReturnCode)
230   Иначе
232     Вызывает ProcessOutput(FPlatformProcess::ReadPipe(ReadPipe))
```

<a id="sym-1199864"></a>

## FMonitoredProcess::Update

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 237 · function

```
bool FMonitoredProcess::Update()
```

AST · строки 237–245

```
239 Если (!FPlatformProcess::SupportsMultithreading())
241   Вызывает FPlatformProcess::Sleep(SleepInterval)
242   Вызывает Tick()
244 Возвращает bIsRunning
```

<a id="sym-1199865"></a>

## FMonitoredProcess::Run

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 251 · function

```
uint32 FMonitoredProcess::Run()
```

AST · строки 251–261

```
253 Вызывает StartTime.Store(FDateTime::UtcNow())
254 Цикл с условием — while (bIsRunning)
256   Вызывает FPlatformProcess::Sleep(SleepInterval)
257   Вызывает TickInternal()
260 Возвращает 0
```

<a id="sym-1199866"></a>

## FMonitoredProcess::Tick

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 265 · function

```
void FMonitoredProcess::Tick()
```

AST · строки 265–271

```
267 Если (bIsRunning)
269   Вызывает TickInternal()
```

<a id="sym-1199867"></a>

## FSerializedUATProcess::CancelQueue

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 281 · function

```
void FSerializedUATProcess::CancelQueue()
```

AST · строки 281–303

```
283 Объявляет — FScopeLock Lock(&Serializer);
284 Если (HeadProcess)
287   Объявляет — FSerializedUATProcess* Travel = HeadProcess->NextProcessToRun;
288   Цикл с условием — while (Travel != nullptr)
290     Объявляет — FSerializedUATProcess* Delete = Travel;
291     Записывает в Travel значение Travel->NextProcessToRun
292     Операция — delete Delete
296   Записывает в Travel значение HeadProcess
297   Записывает в HeadProcess значение nullptr
298   Записывает в Travel->NextProcessToRun значение nullptr
299   Вызывает Travel->Cancel(true)
```

<a id="sym-1199868"></a>

## FSerializedUATProcess::FSerializedUATProcess

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 305 · function

```
FSerializedUATProcess::FSerializedUATProcess(const FString & RunUATCommandline)
```

AST · строки 305–326

```
307 Инициализирует — : FMonitoredProcess("", "", true, true)
311 Ветка препроцессора — #if PLATFORM_WINDOWS
312   Записывает в URL значение TEXT("cmd.exe")
313   Записывает в Params значение FString::Printf(TEXT("/c \"\"%s\" %s\""), *GetUATPath(), *RunUATCommandline)
314   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
315     Записывает в URL значение TEXT("/usr/bin/env")
316     Записывает в Params значение FString::Printf(TEXT(" -- \"%s\" %s"), *GetUATPath(), *RunUATCommandline)
319 Объявляет — static bool bHasSetupDelegate = false;
320 Если (!bHasSetupDelegate)
322   Записывает в bHasSetupDelegate значение true
323   Вызывает FCoreDelegates::OnShutdownAfterError.AddStatic(&CancelQueue)
324   Вызывает FCoreDelegates::OnExit.AddStatic(&CancelQueue)
```

<a id="sym-1199869"></a>

## FSerializedUATProcess::Launch

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 328 · function

```
bool FSerializedUATProcess::Launch()
```

AST · строки 328–354

```
330 Объявляет — FScopeLock Lock(&Serializer);
333 Если (HeadProcess == nullptr)
335   Записывает в HeadProcess значение this
337   Возвращает LaunchInternal()
339 Иначе
342   Цикл — for (FSerializedUATProcess* Travel = HeadProcess; Travel; Travel = Travel->NextProcessToRun)
344     Если (Travel->NextProcessToRun == nullptr)
346       Записывает в Travel->NextProcessToRun значение this
347       Выходит из ближайшего цикла или switch — break;
352   Возвращает true
```

<a id="sym-1199870"></a>

## FSerializedUATProcess::LaunchNext

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 356 · function

```
bool FSerializedUATProcess::LaunchNext()
```

AST · строки 356–376

```
358 Объявляет — FScopeLock Lock(&Serializer);
359 Если (HeadProcess == nullptr)
362   Возвращает false
365 Вызывает check(this == HeadProcess)
367 Объявляет — FSerializedUATProcess* FinishedTask = HeadProcess;
368 Записывает в HeadProcess значение HeadProcess->NextProcessToRun
371 Если (HeadProcess != nullptr)
373   Возвращает HeadProcess->LaunchInternal()
375 Возвращает false
```

<a id="sym-1199871"></a>

## FSerializedUATProcess::LaunchInternal

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 378 · function

```
bool FSerializedUATProcess::LaunchInternal()
```

AST · строки 378–416

```
380 Если (bHasSucceededOnce)
382   Обновляет Params операцией += с TEXT(" -nocompile -nocompileuat")
386 Объявляет — FOnMonitoredProcessCompleted OriginalCompletedDelegate = CompletedDelegate;
387 Объявляет — FSimpleDelegate OriginalCanceledDelegate = CanceledDelegate;
389 Вызывает CompletedDelegate.BindLambda([this, OriginalCompletedDelegate](int32 ExitCode) { if (ExitCode == 0 || ExitCode == 10) { bHasSucceededOnce = true; } OriginalCompletedDelegate.ExecuteIfBound(ExitCode); LaunchNext(); })
399 Вызывает CanceledDelegate.BindLambda([this, OriginalCanceledDelegate]() { OriginalCanceledDelegate.ExecuteIfBound(); LaunchNext(); })
406 Вызывает UE_LOGF(LogMonitoredProcess, Log, "Running Serialized UAT: [ %ls %ls ]", *URL, *Params)
408 Если (FMonitoredProcess::Launch() == false)
410   Вызывает LaunchFailedDelegate.ExecuteIfBound()
412   Вызывает LaunchNext()
415 Возвращает true
```

<a id="sym-1199872"></a>

## FSerializedUATProcess::LaunchInternal::__anon7b1fa0d60202

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 390 · function

```
FSerializedUATProcess::LaunchInternal::__anon7b1fa0d60202(int32 ExitCode)
```

Лямбда AST · строки 390–398

```
389 Захват лямбды — [this, OriginalCompletedDelegate]
391 Если (ExitCode == 0 || ExitCode == 10)
393   Записывает в bHasSucceededOnce значение true
395 Вызывает OriginalCompletedDelegate.ExecuteIfBound(ExitCode)
397 Вызывает LaunchNext()
```

<a id="sym-1199873"></a>

## FSerializedUATProcess::LaunchInternal::__anon7b1fa0d60302

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 400 · function

```
FSerializedUATProcess::LaunchInternal::__anon7b1fa0d60302()
```

Лямбда AST · строки 400–404

```
399 Захват лямбды — [this, OriginalCanceledDelegate]
401 Вызывает OriginalCanceledDelegate.ExecuteIfBound()
403 Вызывает LaunchNext()
```

<a id="sym-1199874"></a>

## FSerializedUATProcess::GetUATPath

Source/Runtime/Core/Private/Misc/MonitoredProcess.cpp, строка 418 · function

```
FString FSerializedUATProcess::GetUATPath()
```

AST · строки 418–429

```
420 Ветка препроцессора — #if PLATFORM_WINDOWS
421   Объявляет — FString RunUATScriptName = "RunUAT.bat";
422   Ветка препроцессора — #elif PLATFORM_LINUX
423     Объявляет — FString RunUATScriptName = "RunUAT.sh";
424     Ветка препроцессора — #else
425       Объявляет — FString RunUATScriptName = "RunUAT.command";
428 Возвращает FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles") / RunUATScriptName)
```

<a id="sym-1199875"></a>

## UE::FMonotonicTimePoint::Now

Source/Runtime/Core/Private/Misc/MonotonicTime.cpp, строка 10 · function

```
FMonotonicTimePoint UE::FMonotonicTimePoint::Now()
```

AST · строки 10–13

```
12 Возвращает FromSeconds(FPlatformTime::Seconds())
```

<a id="sym-1199876"></a>

## FNamePermissionList::PassesFilter

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 9 · function

```
bool FNamePermissionList::PassesFilter(const FName Item) const
```

AST · строки 9–27

```
11 Если (DenyListAll.Num() > 0)
13   Возвращает false
16 Если (AllowList.Num() > 0 && !AllowList.Contains(Item))
18   Возвращает false
21 Если (DenyList.Contains(Item))
23   Возвращает false
26 Возвращает true
```

<a id="sym-1199877"></a>

## FNamePermissionList::AddDenyListItem

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 29 · function

```
bool FNamePermissionList::AddDenyListItem(const FName OwnerName,const FName Item)
```

AST · строки 29–41

```
31 Объявляет — const int32 OldNum = DenyList.Num();
32 Вызывает DenyList.FindOrAdd(Item).AddUnique(OwnerName)
34 Объявляет — const bool bFilterChanged = OldNum != DenyList.Num();
35 Если (bFilterChanged && !bSuppressOnFilterChanged)
37   Вызывает OnFilterChanged().Broadcast()
40 Возвращает bFilterChanged
```

<a id="sym-1199878"></a>

## FNamePermissionList::AddAllowListItem

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 43 · function

```
bool FNamePermissionList::AddAllowListItem(const FName OwnerName,const FName Item)
```

AST · строки 43–55

```
45 Объявляет — const int32 OldNum = AllowList.Num();
46 Вызывает AllowList.FindOrAdd(Item).AddUnique(OwnerName)
48 Объявляет — const bool bFilterChanged = OldNum != AllowList.Num();
49 Если (bFilterChanged && !bSuppressOnFilterChanged)
51   Вызывает OnFilterChanged().Broadcast()
54 Возвращает bFilterChanged
```

<a id="sym-1199879"></a>

## FNamePermissionList::RemoveDenyListItem

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 57 · function

```
bool FNamePermissionList::RemoveDenyListItem(const FName OwnerName,const FName Item)
```

AST · строки 57–74

```
59 Объявляет — FPermissionListOwners* Owners = DenyList.Find(Item);
60 Если (Owners && Owners->Remove(OwnerName) == 1)
62   Если (Owners->Num() == 0)
64     Вызывает DenyList.Remove(Item)
66   Если (!bSuppressOnFilterChanged)
68     Вызывает OnFilterChanged().Broadcast()
70   Возвращает true
73 Возвращает false
```

<a id="sym-1199880"></a>

## FNamePermissionList::RemoveAllowListItem

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 76 · function

```
bool FNamePermissionList::RemoveAllowListItem(const FName OwnerName,const FName Item)
```

AST · строки 76–93

```
78 Объявляет — FPermissionListOwners* Owners = AllowList.Find(Item);
79 Если (Owners && Owners->Remove(OwnerName) == 1)
81   Если (Owners->Num() == 0)
83     Вызывает AllowList.Remove(Item)
85   Если (!bSuppressOnFilterChanged)
87     Вызывает OnFilterChanged().Broadcast()
89   Возвращает true
92 Возвращает false
```

<a id="sym-1199881"></a>

## FNamePermissionList::AddDenyListAll

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 95 · function

```
bool FNamePermissionList::AddDenyListAll(const FName OwnerName)
```

AST · строки 95–107

```
97 Объявляет — const int32 OldNum = DenyListAll.Num();
98 Вызывает DenyListAll.AddUnique(OwnerName)
100 Объявляет — const bool bFilterChanged = OldNum != DenyListAll.Num();
101 Если (bFilterChanged && !bSuppressOnFilterChanged)
103   Вызывает OnFilterChanged().Broadcast()
106 Возвращает bFilterChanged
```

<a id="sym-1199882"></a>

## FNamePermissionList::HasFiltering

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 109 · function

```
bool FNamePermissionList::HasFiltering() const
```

AST · строки 109–112

```
111 Возвращает DenyList.Num() > 0 || AllowList.Num() > 0 || DenyListAll.Num() > 0
```

<a id="sym-1199883"></a>

## FNamePermissionList::GetOwnerNames

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 114 · function

```
TArray<FName> FNamePermissionList::GetOwnerNames() const
```

AST · строки 114–140

```
116 Объявляет — TArray<FName> OwnerNames;
118 Перебор — for (const auto& It : DenyList)
120   Перебор — for (const auto& OwnerName : It.Value)
122     Вызывает OwnerNames.AddUnique(OwnerName)
126 Перебор — for (const auto& It : AllowList)
128   Перебор — for (const auto& OwnerName : It.Value)
130     Вызывает OwnerNames.AddUnique(OwnerName)
134 Перебор — for (const auto& OwnerName : DenyListAll)
136   Вызывает OwnerNames.AddUnique(OwnerName)
139 Возвращает OwnerNames
```

<a id="sym-1199884"></a>

## FNamePermissionList::UnregisterOwner

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 142 · function

```
bool FNamePermissionList::UnregisterOwner(const FName OwnerName)
```

AST · строки 142–174

```
144 Объявляет — bool bFilterChanged = false;
146 Цикл — for (auto It = DenyList.CreateIterator(); It; ++It)
148   Вызывает It->Value.Remove(OwnerName)
149   Если (It->Value.Num() == 0)
151     Вызывает It.RemoveCurrent()
152     Записывает в bFilterChanged значение true
156 Цикл — for (auto It = AllowList.CreateIterator(); It; ++It)
158   Вызывает It->Value.Remove(OwnerName)
159   Если (It->Value.Num() == 0)
161     Вызывает It.RemoveCurrent()
162     Записывает в bFilterChanged значение true
166 Обновляет bFilterChanged операцией |= с (DenyListAll.Remove(OwnerName) > 0)
168 Если (bFilterChanged && !bSuppressOnFilterChanged)
170   Вызывает OnFilterChanged().Broadcast()
173 Возвращает bFilterChanged
```

<a id="sym-1199885"></a>

## FNamePermissionList::UnregisterOwners

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 176 · function

```
bool FNamePermissionList::UnregisterOwners(const TArray<FName> & OwnerNames)
```

AST · строки 176–194

```
178 Объявляет — bool bFilterChanged = false;
180 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
182 Перебор — for (FName OwnerName : OwnerNames)
184   Обновляет bFilterChanged операцией |= с UnregisterOwner(OwnerName)
188 Если (bFilterChanged && !bSuppressOnFilterChanged)
190   Вызывает OnFilterChanged().Broadcast()
193 Возвращает bFilterChanged
```

<a id="sym-1199886"></a>

## FNamePermissionList::Append

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 196 · function

```
bool FNamePermissionList::Append(const FNamePermissionList & Other)
```

AST · строки 196–230

```
198 Объявляет — bool bFilterChanged = false;
200 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
202 Перебор — for (const auto& It : Other.DenyList)
204   Перебор — for (const auto& OwnerName : It.Value)
206     Обновляет bFilterChanged операцией |= с AddDenyListItem(OwnerName, It.Key)
210 Перебор — for (const auto& It : Other.AllowList)
212   Перебор — for (const auto& OwnerName : It.Value)
214     Обновляет bFilterChanged операцией |= с AddAllowListItem(OwnerName, It.Key)
218 Перебор — for (const auto& OwnerName : Other.DenyListAll)
220   Обновляет bFilterChanged операцией |= с AddDenyListAll(OwnerName)
224 Если (bFilterChanged && !bSuppressOnFilterChanged)
226   Вызывает OnFilterChanged().Broadcast()
229 Возвращает bFilterChanged
```

<a id="sym-1199887"></a>

## FNamePermissionList::UnregisterOwnersAndAppend

Source/Runtime/Core/Private/Misc/NamePermissionList.cpp, строка 232 · function

```
bool FNamePermissionList::UnregisterOwnersAndAppend(const TArray<FName> & OwnerNamesToRemove,const FNamePermissionList & FiltersToAdd)
```

AST · строки 232–248

```
234 Объявляет — bool bFilterChanged = false;
236 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
238 Обновляет bFilterChanged операцией |= с UnregisterOwners(OwnerNamesToRemove)
239 Обновляет bFilterChanged операцией |= с Append(FiltersToAdd)
242 Если (bFilterChanged && !bSuppressOnFilterChanged)
244   Вызывает OnFilterChanged().Broadcast()
247 Возвращает bFilterChanged
```

<a id="sym-1199888"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogNetVersion)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199889"></a>

## UE::Net::Private::GetEngineNetworkVersionGuid

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 29 · function

```
FGuid UE::Net::Private::GetEngineNetworkVersionGuid()
```

AST · строки 29–33

```
31 Объявляет — static FGuid Guid = FGuid(0x62915CA3, 0x1C8E4BF7, 0xA30E12C7, 0xC8219DF7);
32 Возвращает Guid
```

<a id="sym-1199890"></a>

## UE::Net::Private::GetGameNetworkVersionGuid

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 35 · function

```
FGuid UE::Net::Private::GetGameNetworkVersionGuid()
```

AST · строки 35–39

```
37 Объявляет — static FGuid Guid = FGuid(0xCC400D24, 0xE0E94E7B, 0x9BF9A283, 0xDCC0C027);
38 Возвращает Guid
```

<a id="sym-1199891"></a>

## UE::Net::Private::GetNetworkCustomVersions

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 41 · function

```
FCustomVersionContainer & UE::Net::Private::GetNetworkCustomVersions()
```

Границы Ctags · строки 41–59

```
43 Объявляет — static FCustomVersionContainer NetworkCustomVersions;
45 Объявляет — static bool bInitialized = false;
47 Если (!bInitialized)
49   Объявляет — const FGuid EngineNetworkGuid = UE::Net::Private::GetEngineNetworkVersionGuid();
50   Объявляет — const FGuid GameNetworkGuid = UE::Net::Private::GetGameNetworkVersionGuid();
52   Вызывает NetworkCustomVersions.SetVersion(EngineNetworkGuid, FEngineNetworkCustomVersion::LatestVersion, TEXT("EngineNetworkVersion"))
53   Вызывает NetworkCustomVersions.SetVersion(GameNetworkGuid, FGameNetworkCustomVersion::LatestVersion, TEXT("GameNetworkVersion"))
55   Записывает в bInitialized значение true
58 Возвращает NetworkCustomVersions
```

<a id="sym-1199892"></a>

## UE::Net::Private::GetCompatibleNetworkCustomVersions

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 61 · function

```
FCustomVersionContainer & UE::Net::Private::GetCompatibleNetworkCustomVersions()
```

Границы Ctags · строки 61–79

```
63 Объявляет — static FCustomVersionContainer CompatibleNetworkCustomVersions;
65 Объявляет — static bool bInitialized = false;
67 Если (!bInitialized)
69   Объявляет — const FGuid EngineNetworkGuid = UE::Net::Private::GetEngineNetworkVersionGuid();
70   Объявляет — const FGuid GameNetworkGuid = UE::Net::Private::GetGameNetworkVersionGuid();
72   Вызывает CompatibleNetworkCustomVersions.SetVersion(EngineNetworkGuid, FEngineNetworkCustomVersion::ReplayBackwardsCompat, TEXT("EngineNetworkVersion"))
73   Вызывает CompatibleNetworkCustomVersions.SetVersion(GameNetworkGuid, FGameNetworkCustomVersion::LatestVersion, TEXT("GameNetworkVersion"))
75   Записывает в bInitialized значение true
78 Возвращает CompatibleNetworkCustomVersions
```

<a id="sym-1199893"></a>

## FNetworkVersion::GetProjectVersion_Internal

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 88 · function

```
FString & FNetworkVersion::GetProjectVersion_Internal()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static FString ProjectVersion = "1.0.0";
91 Возвращает ProjectVersion
```

<a id="sym-1199894"></a>

## FNetworkVersion::SetProjectVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 100 · function

```
void FNetworkVersion::SetProjectVersion(const TCHAR * InVersion)
```

AST · строки 100–111

```
102 Если (ensureMsgf(InVersion != nullptr && FCString::Strlen(InVersion), TEXT("ProjectVersion used for network version must be a valid string!")))
104   Объявляет — FString& ProjectVersion = GetProjectVersion_Internal();
106   Записывает в ProjectVersion значение InVersion
107   Записывает в bHasCachedNetworkChecksum значение false
109   Вызывает UE_LOGF(LogNetVersion, Log, "Set ProjectVersion to %ls. Version Checksum will be recalculated on next use.", *ProjectVersion)
```

<a id="sym-1199895"></a>

## FNetworkVersion::SetGameNetworkProtocolVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 113 · function

```
void FNetworkVersion::SetGameNetworkProtocolVersion(const uint32 InGameNetworkProtocolVersion)
```

AST · строки 113–121

```
115 Объявляет — FCustomVersionContainer& NetworkCustomVersions = UE::Net::Private::GetNetworkCustomVersions();
117 Вызывает NetworkCustomVersions.SetVersion(FGameNetworkCustomVersion::Guid, InGameNetworkProtocolVersion, TEXT("GameNetworkVersion"))
118 Записывает в bHasCachedNetworkChecksum значение false
120 Вызывает UE_LOGF(LogNetVersion, Log, "Set GameNetworkProtocolVersion to %ud. Version Checksum will be recalculated on next use.", InGameNetworkProtocolVersion)
```

<a id="sym-1199896"></a>

## FNetworkVersion::SetGameCompatibleNetworkProtocolVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 123 · function

```
void FNetworkVersion::SetGameCompatibleNetworkProtocolVersion(const uint32 InGameCompatibleNetworkProtocolVersion)
```

AST · строки 123–133

```
125 Объявляет — FCustomVersionContainer& CompatibleNetworkCustomVersions = UE::Net::Private::GetCompatibleNetworkCustomVersions();
127 Вызывает CompatibleNetworkCustomVersions.SetVersion(FGameNetworkCustomVersion::Guid, InGameCompatibleNetworkProtocolVersion, TEXT("GameNetworkVersion"))
129 Записывает в bHasCachedNetworkChecksum значение false
130 Записывает в bHasCachedReplayChecksum значение false
132 Вызывает UE_LOGF(LogNetVersion, Log, "Set GameCompatibleNetworkProtocolVersion to %ud. Version Checksum will be recalculated on next use.", InGameCompatibleNetworkProtocolVersion)
```

<a id="sym-1199897"></a>

## FNetworkVersion::GetNetworkCompatibleChangelist

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 135 · function

```
uint32 FNetworkVersion::GetNetworkCompatibleChangelist()
```

AST · строки 135–159

```
137 Объявляет — static int32 ReturnedVersion = ENGINE_NET_VERSION;
138 Объявляет — static bool bStaticCheck = false;
141 Объявляет — static FAutoConsoleVariableRef CVarNetworkVersionOverride( TEXT("networkversionoverride"), ReturnedVersion, TEXT("Sets network version used for multiplayer "), ECVF_Default);
146 Если (!bStaticCheck)
148   Записывает в bStaticCheck значение true
149   Вызывает FParse::Value(FCommandLine::Get(), TEXT("networkversionoverride="), ReturnedVersion)
153 Если (ReturnedVersion == 0)
155   Возвращает ENGINE_NET_VERSION ? ENGINE_NET_VERSION : BuildSettings::GetCompatibleChangelist()
158 Возвращает (uint32)ReturnedVersion
```

<a id="sym-1199898"></a>

## FNetworkVersion::GetReplayCompatibleChangelist

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 161 · function

```
uint32 FNetworkVersion::GetReplayCompatibleChangelist()
```

AST · строки 161–173

```
164 Если (GetReplayCompatibleChangeListOverride.IsBound())
166   Объявляет — const uint32 Changelist = GetReplayCompatibleChangeListOverride.Execute();
168   Вызывает UE_LOGF(LogNetVersion, Log, "Replay changelist override: %d", Changelist)
169   Возвращает Changelist
172 Возвращает FEngineVersion::CompatibleWith().GetChangelist()
```

<a id="sym-1199899"></a>

## FNetworkVersion::GetNetworkProtocolVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 175 · function

```
uint32 FNetworkVersion::GetNetworkProtocolVersion(const FGuid & VersionGuid)
```

AST · строки 175–180

```
177 Объявляет — const FCustomVersionContainer& NetworkCustomVersions = UE::Net::Private::GetNetworkCustomVersions();
178 Объявляет — const FCustomVersion* CustomVersion = NetworkCustomVersions.GetVersion(VersionGuid);
179 Возвращает CustomVersion ? CustomVersion->Version : 0
```

<a id="sym-1199900"></a>

## FNetworkVersion::GetCompatibleNetworkProtocolVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 182 · function

```
uint32 FNetworkVersion::GetCompatibleNetworkProtocolVersion(const FGuid & VersionGuid)
```

AST · строки 182–187

```
184 Объявляет — const FCustomVersionContainer& CompatibleNetworkCustomVersions = UE::Net::Private::GetCompatibleNetworkCustomVersions();
185 Объявляет — const FCustomVersion* CustomVersion = CompatibleNetworkCustomVersions.GetVersion(VersionGuid);
186 Возвращает CustomVersion ? CustomVersion->Version : 0
```

<a id="sym-1199901"></a>

## FNetworkVersion::GetNetworkCustomVersions

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 189 · function

```
const FCustomVersionContainer & FNetworkVersion::GetNetworkCustomVersions()
```

Возвращает результат UE::Net::Private::GetNetworkCustomVersions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189–192

```
191 Возвращает UE::Net::Private::GetNetworkCustomVersions()
```

<a id="sym-1199902"></a>

## FNetworkVersion::RegisterNetworkCustomVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 194 · function

```
void FNetworkVersion::RegisterNetworkCustomVersion(const FGuid & VersionGuid,int32 Version,int32 CompatibleVersion,const FName & FriendlyName)
```

AST · строки 194–221

```
196 Объявляет — FCustomVersionContainer& NetworkCustomVersions = UE::Net::Private::GetNetworkCustomVersions();
197 Объявляет — FCustomVersionContainer& CompatibleNetworkCustomVersions = UE::Net::Private::GetCompatibleNetworkCustomVersions();
199 Если (const FCustomVersion* ExistingVersion = NetworkCustomVersions.GetVersion(VersionGuid))
201   Если (ExistingVersion->Version != Version)
203     Вызывает UE_LOGF(LogNetVersion, Warning, "RegisterNetworkCustomVersion: Overwriting previous version %d with %d for %ls", ExistingVersion->Version, Version, *FriendlyName.ToString())
207 Вызывает NetworkCustomVersions.SetVersion(VersionGuid, Version, FriendlyName)
209 Если (const FCustomVersion* ExistingVersion = CompatibleNetworkCustomVersions.GetVersion(VersionGuid))
211   Если (ExistingVersion->Version != CompatibleVersion)
213     Вызывает UE_LOGF(LogNetVersion, Warning, "RegisterNetworkCustomVersion: Overwriting previous compatible version %d with %d for %ls", ExistingVersion->Version, CompatibleVersion, *FriendlyName.ToString())
217 Вызывает CompatibleNetworkCustomVersions.SetVersion(VersionGuid, CompatibleVersion, FriendlyName)
219 Записывает в bHasCachedNetworkChecksum значение false
220 Записывает в bHasCachedReplayChecksum значение false
```

<a id="sym-1199903"></a>

## FNetworkVersion::GetLocalNetworkVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 223 · function

```
uint32 FNetworkVersion::GetLocalNetworkVersion(bool AllowOverrideDelegate)
```

AST · строки 223–261

```
225 Если ( bHasCachedNetworkChecksum )
227   Возвращает CachedNetworkChecksum
230 Если ( AllowOverrideDelegate && GetLocalNetworkVersionOverride.IsBound() )
232   Записывает в CachedNetworkChecksum значение GetLocalNetworkVersionOverride.Execute()
234   Вызывает UE_LOGF( LogNetVersion, Log, "Checksum from delegate: %u", CachedNetworkChecksum )
236   Записывает в bHasCachedNetworkChecksum значение true
238   Возвращает CachedNetworkChecksum
241 Объявляет — FString VersionString = FString::Printf(TEXT("%s %s, NetCL: %d"), FApp::GetProjectName(), *FNetworkVersion::GetProjectVersion(), GetNetworkCompatibleChangelist());
246 Объявляет — const FCustomVersionContainer& NetworkCustomVersions = UE::Net::Private::GetNetworkCustomVersions();
248 Объявляет — const FCustomVersionArray& CustomVers = NetworkCustomVersions.GetAllVersions();
249 Перебор — for (const FCustomVersion& CustomVer : CustomVers)
251   Обновляет VersionString операцией += с FString::Printf(TEXT(", %s: %d"), *CustomVer.GetFriendlyName().ToString(), CustomVer.Version)
254 Записывает в CachedNetworkChecksum значение FCrc::StrCrc32(*VersionString.ToLower())
256 Вызывает UE_LOGF(LogNetVersion, Log, "%ls (Checksum: %u)", *VersionString, CachedNetworkChecksum)
258 Записывает в bHasCachedNetworkChecksum значение true
260 Возвращает CachedNetworkChecksum
```

<a id="sym-1199904"></a>

## FNetworkVersion::IsNetworkCompatible

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 263 · function

```
bool FNetworkVersion::IsNetworkCompatible(const uint32 LocalNetworkVersion,const uint32 RemoteNetworkVersion)
```

AST · строки 263–271

```
265 Если ( IsNetworkCompatibleOverride.IsBound() )
267   Возвращает IsNetworkCompatibleOverride.Execute( LocalNetworkVersion, RemoteNetworkVersion )
270 Возвращает LocalNetworkVersion == RemoteNetworkVersion
```

<a id="sym-1199905"></a>

## FNetworkVersion::GetReplayVersion

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 273 · function

```
FNetworkReplayVersion FNetworkVersion::GetReplayVersion()
```

AST · строки 273–293

```
275 Если (!bHasCachedReplayChecksum)
277   Объявляет — FString VersionString = FApp::GetProjectName();
279   Объявляет — const FCustomVersionContainer& CompatibleNetworkCustomVersions = UE::Net::Private::GetCompatibleNetworkCustomVersions();
281   Объявляет — const FCustomVersionArray& CustomVers = CompatibleNetworkCustomVersions.GetAllVersions();
282   Перебор — for (const FCustomVersion& CustomVer : CustomVers)
284     Обновляет VersionString операцией += с FString::Printf(TEXT(", %s: %d"), *CustomVer.GetFriendlyName().ToString(), CustomVer.Version)
287   Записывает в CachedReplayChecksum значение FCrc::StrCrc32(*VersionString.ToLower())
289   Записывает в bHasCachedReplayChecksum значение true
292 Возвращает FNetworkReplayVersion(FApp::GetProjectName(), CachedReplayChecksum, GetReplayCompatibleChangelist())
```

<a id="sym-1199906"></a>

## FNetworkVersion::AreNetworkRuntimeFeaturesCompatible

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 295 · function

```
bool FNetworkVersion::AreNetworkRuntimeFeaturesCompatible(EEngineNetworkRuntimeFeatures LocalFeatures,EEngineNetworkRuntimeFeatures RemoteFeatures)
```

Результат определяет оператор == для левого операнда LocalFeatures и правого операнда RemoteFeatures.

AST · строки 295–298

```
297 Возвращает LocalFeatures == RemoteFeatures
```

<a id="sym-1199907"></a>

## FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset

Source/Runtime/Core/Private/Misc/NetworkVersion.cpp, строка 300 · function

```
void FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(EEngineNetworkRuntimeFeatures FeaturesBitflag,FStringBuilderBase & OutVerboseDescription)
```

AST · строки 300–314

```
302 Если (EnumHasAnyFlags(FeaturesBitflag, EEngineNetworkRuntimeFeatures::IrisEnabled))
304   Вызывает OutVerboseDescription.Append(TEXT("IrisReplication"))
306 Иначе
308   Вызывает OutVerboseDescription.Append(TEXT("GenericReplication"))
310 Если (EnumHasAnyFlags(FeaturesBitflag, EEngineNetworkRuntimeFeatures::UseRemoteObjectReferences))
312   Вызывает OutVerboseDescription.Append(TEXT(", UseRemoteObjectReferences"))
```

<a id="sym-1199908"></a>

## UE::Core::Private::ReportNotNullPtr

Source/Runtime/Core/Private/Misc/NotNull.cpp, строка 10 · function

```
FORCENOINLINE void UE::Core::Private::ReportNotNullPtr()
```

Границы Ctags · строки 10–14

```
12 Вызывает UE_LOGF(LogCore, Fatal, "Null assigned to TNotNull")
13 Цикл — for (;;)
13   Операция — ;
```

<a id="sym-1199909"></a>

## UE::Core::Private::CheckLoadingNotNullPtr

Source/Runtime/Core/Private/Misc/NotNull.cpp, строка 16 · function

```
FORCENOINLINE void UE::Core::Private::CheckLoadingNotNullPtr(FArchive & Ar)
```

Границы Ctags · строки 16–22

```
18 Если (Ar.IsLoading())
20   Вызывает UE_LOGF(LogCore, Fatal, "Null assigned to TNotNull while reading from archive '%ls'", *Ar.GetArchiveName())
```

<a id="sym-1199910"></a>

## FObjectThumbnail::FObjectThumbnail

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 16 · function

```
FObjectThumbnail::FObjectThumbnail()
```

AST · строки 16–23

```
17 Инициализирует — : ImageWidth( 0 ), ImageHeight( 0 ), bIsDirty( false ), bLoadedFromDisk(false), bIsJPEG(false), bCreatedAfterCustomThumbForSharedTypesEnabled(false)
23 Пустое тело функции.
```

<a id="sym-1199911"></a>

## FObjectThumbnail::GetUncompressedImageData

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 26 · function

```
const TArray<uint8> & FObjectThumbnail::GetUncompressedImageData() const
```

Границы Ctags · строки 26–35

```
28 Если ( ImageData.Num() == 0 )
31   Объявляет — FObjectThumbnail* MutableThis = const_cast< FObjectThumbnail* >( this );
32   Вызывает MutableThis->DecompressImageData()
34 Возвращает ImageData
```

<a id="sym-1199912"></a>

## FObjectThumbnail::Serialize

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 37 · function

```
void FObjectThumbnail::Serialize(FArchive & Ar)
```

AST · строки 37–40

```
39 Вызывает Serialize(FStructuredArchiveFromArchive(Ar).GetSlot())
```

<a id="sym-1199913"></a>

## FObjectThumbnail::Serialize

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 42 · function

```
void FObjectThumbnail::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 42–98

```
45 Если ((ImageWidth == 0) || (ImageHeight == 0))
47   Вызывает CompressedImageData.Reset()
51 Если (CompressedImageData.Num() == 0 && (Slot.GetUnderlyingArchive().IsSaving() || Slot.GetUnderlyingArchive().IsCountingMemory()))
54   Вызывает CompressImageData()
57 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
58 Операция — Record << SA_VALUE(TEXT("ImageWidth"), ImageWidth)
61 Если (Slot.GetArchiveState().IsLoading())
63   Операция — Record << SA_VALUE(TEXT("ImageHeight"), ImageHeight)
64   Записывает в bIsJPEG значение false
65   Если ( ImageHeight < 0 )
67     Записывает в bIsJPEG значение true
68     Записывает в ImageHeight значение -ImageHeight
71 Иначе
73   Объявляет — int32 ImageHeightToSerialize = bIsJPEG ? -ImageHeight : ImageHeight;
75   Операция — Record << SA_VALUE(TEXT("ImageHeight"), ImageHeightToSerialize)
78 Если (Slot.GetArchiveState().IsLoading())
80   Записывает в bLoadedFromDisk значение true
81   Записывает в bCreatedAfterCustomThumbForSharedTypesEnabled значение true
83   Если ((ImageWidth == 0) || (ImageHeight == 0))
87     Записывает в bIsDirty значение true
88     Завершает вызов без значения
92 Операция — Record << SA_VALUE(TEXT("CompressedImageData"), CompressedImageData)
94 Если (Slot.GetUnderlyingArchive().IsCountingMemory())
96   Операция — Record << SA_VALUE(TEXT("ImageData"), ImageData) << SA_VALUE(TEXT("bIsDirty"), bIsDirty)
```

<a id="sym-1199914"></a>

## FObjectThumbnail::CompressImageData

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 101 · function

```
void FObjectThumbnail::CompressImageData()
```

AST · строки 101–118

```
103 Вызывает CompressedImageData.Reset()
104 Записывает в bIsJPEG значение false
106 Если (ImageData.Num() > 0)
108   Если (FThumbnailCompressionInterface* Compressor = ChooseNewCompressor())
110     Вызывает Compressor->CompressImage(ImageData, ImageWidth, ImageHeight, CompressedImageData)
112     Если (Compressor == JPEGThumbnailCompressor)
114       Записывает в bIsJPEG значение true
```

<a id="sym-1199915"></a>

## FObjectThumbnail::DecompressImageData

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 120 · function

```
void FObjectThumbnail::DecompressImageData()
```

AST · строки 120–128

```
122 Вызывает ImageData.Reset()
124 Если (FThumbnailCompressionInterface* Compressor = GetCompressor())
126   Вызывает Compressor->DecompressImage(CompressedImageData, ImageWidth, ImageHeight, ImageData)
```

<a id="sym-1199916"></a>

## FObjectThumbnail::EmptyUncompressedImageData

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 130 · function

```
void FObjectThumbnail::EmptyUncompressedImageData()
```

Передаёт управление ImageData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает ImageData.Empty()
```

<a id="sym-1199917"></a>

## FObjectThumbnail::GetCompressor

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 135 · function

```
FThumbnailCompressionInterface * FObjectThumbnail::GetCompressor() const
```

AST · строки 135–150

```
137 Если (!CompressedImageData.IsEmpty() && ImageWidth > 0 && ImageHeight > 0)
139   Если (bIsJPEG)
141     Возвращает JPEGThumbnailCompressor
143   Иначе
145     Возвращает PNGThumbnailCompressor
149 Возвращает nullptr
```

<a id="sym-1199918"></a>

## FObjectThumbnail::ChooseNewCompressor

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 152 · function

```
FThumbnailCompressionInterface * FObjectThumbnail::ChooseNewCompressor() const
```

AST · строки 152–171

```
154 Если (ImageWidth > 0 && ImageHeight > 0)
156   Ветка препроцессора — #if USE_JPEG_FOR_THUMBNAILS
158     Если (JPEGThumbnailCompressor && ImageWidth >= 8 && ImageHeight >= 8)
160       Возвращает JPEGThumbnailCompressor
164   Если (PNGThumbnailCompressor)
166     Возвращает PNGThumbnailCompressor
170 Возвращает nullptr
```

<a id="sym-1199919"></a>

## FObjectThumbnail::CountBytes

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 173 · function

```
void FObjectThumbnail::CountBytes(FArchive & Ar) const
```

AST · строки 173–181

```
175 Объявляет — SIZE_T StaticSize = sizeof(FObjectThumbnail);
176 Вызывает Ar.CountBytes(StaticSize, Align(StaticSize, alignof(FObjectThumbnail)))
178 Объявляет — FObjectThumbnail* UnconstThis = const_cast<FObjectThumbnail*>(this);
179 Вызывает UnconstThis->CompressedImageData.CountBytes(Ar)
180 Вызывает UnconstThis->ImageData.CountBytes(Ar)
```

<a id="sym-1199920"></a>

## FObjectThumbnail::CountImageBytes_Compressed

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 184 · function

```
void FObjectThumbnail::CountImageBytes_Compressed(FArchive & Ar) const
```

AST · строки 184–187

```
186 Вызывает const_cast<FObjectThumbnail*>(this)->CompressedImageData.CountBytes(Ar)
```

<a id="sym-1199921"></a>

## FObjectThumbnail::CountImageBytes_Uncompressed

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 190 · function

```
void FObjectThumbnail::CountImageBytes_Uncompressed(FArchive & Ar) const
```

AST · строки 190–193

```
192 Вызывает const_cast<FObjectThumbnail*>(this)->ImageData.CountBytes(Ar)
```

<a id="sym-1199922"></a>

## FObjectFullNameAndThumbnail::CountBytes

Source/Runtime/Core/Private/Misc/ObjectThumbnail.cpp, строка 196 · function

```
void FObjectFullNameAndThumbnail::CountBytes(FArchive & Ar) const
```

AST · строки 196–205

```
198 Объявляет — SIZE_T StaticSize = sizeof(FObjectFullNameAndThumbnail);
199 Вызывает Ar.CountBytes(StaticSize, Align(StaticSize, alignof(FObjectFullNameAndThumbnail)))
201 Если ( ObjectThumbnail != NULL )
203   Вызывает ObjectThumbnail->CountBytes(Ar)
```

<a id="sym-1199923"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogOutputDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1199924"></a>

## FOutputDevice::FOutputDevice

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 22 · function

```
FOutputDevice::FOutputDevice()
```

AST · строки 22–25

```
23 Инициализирует — : bSuppressEventTag (false) , bAutoEmitLineTerminator(true)
25 Пустое тело функции.
```

<a id="sym-1199925"></a>

## FOutputDevice::FOutputDevice

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 27 · prototype

```
FOutputDevice::FOutputDevice(FOutputDevice &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1199926"></a>

## FOutputDevice::FOutputDevice

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 28 · prototype

```
FOutputDevice::FOutputDevice(const FOutputDevice &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1199927"></a>

## FOutputDevice::operator =

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 29 · prototype

```
FOutputDevice & FOutputDevice::operator =(FOutputDevice &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1199928"></a>

## FOutputDevice::operator =

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 30 · prototype

```
FOutputDevice & FOutputDevice::operator =(const FOutputDevice &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1199929"></a>

## FOutputDevice::~FOutputDevice

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 31 · prototype

```
FOutputDevice::~FOutputDevice()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1199930"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 33 · function

```
void FOutputDevice::Log(ELogVerbosity::Type Verbosity,const TCHAR * Str)
```

Передаёт управление Serialize с аргументами  Str, Verbosity, NAME_None . Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Serialize( Str, Verbosity, NAME_None )
```

<a id="sym-1199931"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 37 · function

```
void FOutputDevice::Log(ELogVerbosity::Type Verbosity,const FString & S)
```

Передаёт управление Serialize с аргументами  *S, Verbosity, NAME_None . Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Serialize( *S, Verbosity, NAME_None )
```

<a id="sym-1199932"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 41 · function

```
void FOutputDevice::Log(const class FName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Str)
```

Передаёт управление Serialize с аргументами  Str, Verbosity, Category . Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Serialize( Str, Verbosity, Category )
```

<a id="sym-1199933"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 45 · function

```
void FOutputDevice::Log(const class FName & Category,ELogVerbosity::Type Verbosity,const FString & S)
```

Передаёт управление Serialize с аргументами  *S, Verbosity, Category . Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Serialize( *S, Verbosity, Category )
```

<a id="sym-1199934"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 49 · function

```
void FOutputDevice::Log(const TCHAR * Str)
```

AST · строки 49–53

```
51 Объявляет — FScopedCategoryAndVerbosityOverride::FOverride* TLS = FScopedCategoryAndVerbosityOverride::GetTLSCurrent();
52 Вызывает Serialize( Str, TLS->Verbosity, TLS->Category )
```

<a id="sym-1199935"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 54 · function

```
void FOutputDevice::Log(const FString & S)
```

AST · строки 54–58

```
56 Объявляет — FScopedCategoryAndVerbosityOverride::FOverride* TLS = FScopedCategoryAndVerbosityOverride::GetTLSCurrent();
57 Вызывает Serialize( *S, TLS->Verbosity, TLS->Category )
```

<a id="sym-1199936"></a>

## FOutputDevice::Log

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 59 · function

```
void FOutputDevice::Log(const FText & T)
```

AST · строки 59–63

```
61 Объявляет — FScopedCategoryAndVerbosityOverride::FOverride* TLS = FScopedCategoryAndVerbosityOverride::GetTLSCurrent();
62 Вызывает Serialize( *T.ToString(), TLS->Verbosity, TLS->Category )
```

<a id="sym-1199937"></a>

## FOutputDevice::CategorizedLogfImpl

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 69 · function

```
FORCENOINLINE void FOutputDevice::CategorizedLogfImpl(const FName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

Текст тела в диапазоне Ctags · строки 69–72

```
71 Строка реализации — GROWABLE_LOGF(Serialize(Buffer, Verbosity, Category))
```

<a id="sym-1199938"></a>

## FOutputDevice::LogfImpl

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 73 · function

```
FORCENOINLINE void FOutputDevice::LogfImpl(ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

Текст тела в диапазоне Ctags · строки 73–77

```
76 Строка реализации — GROWABLE_LOGF(Serialize(Buffer, Verbosity, NAME_None))
```

<a id="sym-1199939"></a>

## FOutputDevice::LogfImpl

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 78 · function

```
FORCENOINLINE void FOutputDevice::LogfImpl(const TCHAR * Fmt,...)
```

AST с фрагментами · строки 78–82

```
80 Объявляет — FScopedCategoryAndVerbosityOverride::FOverride* TLS = FScopedCategoryAndVerbosityOverride::GetTLSCurrent();
81 Вызывает GROWABLE_LOGF(Serialize(Buffer, TLS->Verbosity, TLS->Category))
```

<a id="sym-1199940"></a>

## FOutputDevice::SerializeRecord

Source/Runtime/Core/Private/Misc/OutputDevice.cpp, строка 84 · function

```
void FOutputDevice::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 84–89

```
86 Объявляет — TStringBuilder<512> Text;
87 Вызывает Record.FormatMessageTo(Text)
88 Вызывает Serialize(*Text, Record.GetVerbosity(), Record.GetCategory())
```

<a id="sym-1199941"></a>

## FOutputDeviceAnsiError::FOutputDeviceAnsiError

Source/Runtime/Core/Private/Misc/OutputDeviceAnsiError.cpp, строка 12 · function

```
FOutputDeviceAnsiError::FOutputDeviceAnsiError()
```

AST · строки 12–14

```
13 Инициализирует — : ErrorPos(0)
14 Пустое тело функции.
```

<a id="sym-1199942"></a>

## FOutputDeviceAnsiError::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceAnsiError.cpp, строка 22 · function

```
void FOutputDeviceAnsiError::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 22–67

```
25 Вызывает FPlatformMisc::LocalPrint( TEXT("\nappError called: \n") )
26 Вызывает FPlatformMisc::LocalPrint( Msg )
27 Вызывает FPlatformMisc::LocalPrint( TEXT("\n") )
29 Если ( !GIsCriticalError )
32   Записывает в GIsCriticalError значение 1
33   Вызывает UE_LOGF(LogHAL, Error, "appError called: %ls", Msg )
34   Вызывает FCString::Strncpy( GErrorHist, Msg, UE_ARRAY_COUNT(GErrorHist) )
35   Вызывает FCString::StrncatTruncateDest( GErrorHist, UE_ARRAY_COUNT(GErrorHist), TEXT("\r\n\r\n") )
36   Записывает в ErrorPos значение FCString::Strlen(GErrorHist)
38 Иначе
40   Вызывает UE_LOGF(LogHAL, Error, "Error reentered: %ls", Msg )
43 Вызывает UE_DEBUG_BREAK()
45 Если ( GIsGuarded )
48   Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
49     Вызывает UE_DEBUG_BREAK()
51   Вызывает FPlatformMisc::RaiseException( 1 )
53 Иначе
56   Вызывает HandleError()
58   Если ( FApp::IsUnattended() == false )
60     Вызывает FPlatformMisc::RequestExit( true, TEXT("FOutputDeviceAnsiError::Serialize.!GIsGuarded"))
62   Иначе
64     Вызывает UE_LOGF(LogHAL, Error, "%ls", Msg )
```

<a id="sym-1199943"></a>

## FOutputDeviceAnsiError::HandleError

Source/Runtime/Core/Private/Misc/OutputDeviceAnsiError.cpp, строка 73 · function

```
void FOutputDeviceAnsiError::HandleError()
```

AST с фрагментами · строки 73–97

```
75 Записывает в GIsGuarded значение 0
76 Записывает в GIsRunning значение 0
77 Записывает в GIsCriticalError значение 1
78 Записывает в GLogConsole значение NULL
79 Записывает в GErrorHist[UE_ARRAY_COUNT(GErrorHist)-1] значение TCHAR('\0')
81 Если (GLog)
84   Вызывает UE_LOG( LogHAL, Log, TEXT( "=== Critical error: ===" LINE_TERMINATOR_ANSI LINE_TERMINATOR_ANSI "%s" LINE_TERMINATOR_ANSI), GErrorExceptionDescription )
85   Вызывает UE_LOGF(LogHAL, Log, "%ls", GErrorHist)
87   Вызывает GLog->Panic()
89 Иначе
91   Вызывает FPlatformMisc::LocalPrint( GErrorHist )
94 Вызывает FPlatformMisc::LocalPrint( TEXT("\n\nExiting due to error\n") )
96 Вызывает FCoreDelegates::OnShutdownAfterError.Broadcast()
```

<a id="sym-1199944"></a>

## FOutputDeviceArchiveWrapper::Flush

Source/Runtime/Core/Private/Misc/OutputDeviceArchiveWrapper.cpp, строка 7 · function

```
void FOutputDeviceArchiveWrapper::Flush()
```

Передаёт управление LogAr->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает LogAr->Flush()
```

<a id="sym-1199945"></a>

## FOutputDeviceArchiveWrapper::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceArchiveWrapper.cpp, строка 12 · function

```
void FOutputDeviceArchiveWrapper::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 12–18

```
14 Если (Verbosity != ELogVerbosity::SetColor)
16   Вызывает FOutputDeviceHelper::FormatCastAndSerializeLine(*LogAr, Data, Verbosity, Category, -1.0, true, bAutoEmitLineTerminator)
```

<a id="sym-1199946"></a>

## FOutputDeviceDebug::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceDebug.cpp, строка 21 · function

```
void FOutputDeviceDebug::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 21–60

```
23 Если (Verbosity == ELogVerbosity::SetColor)
25   Завершает вызов без значения
28 Вызывает ConditionalTickAsync(Time >= 0.0 ? Time : FPlatformTime::Seconds() - GStartTime)
30 Если (bSerializeAsJson.load(std::memory_order_relaxed))
32   Объявляет — TVariant<TCbWriter<1024>, TStringBuilder<512>> WriterMemory;
34   Вызывает WriterMemory.Emplace<TCbWriter<1024>>()
35   Объявляет — TCbWriter<1024>& Writer = WriterMemory.Get<TCbWriter<1024>>();
36   Вызывает Writer.BeginObject()
37   Вызывает Writer.AddDateTime(ANSITEXTVIEW("Time"), FDateTime::UtcNow())
38   Вызывает Writer.AddString(ANSITEXTVIEW("Category"), WriteToUtf8String<64>(Category))
39   Вызывает Writer.AddString(ANSITEXTVIEW("Verbosity"), ToString(Verbosity))
40   Вызывает Writer.AddString(ANSITEXTVIEW("Message"), Data)
41   Вызывает Writer.EndObject()
43   Объявляет — TArray<uint8, TInlineAllocator64<1024>> Buffer;
44   Вызывает Buffer.AddUninitialized((int64)Writer.GetSaveSize())
45   Объявляет — FCbFieldView Object = Writer.Save(MakeMemoryView(Buffer));
47   Вызывает WriterMemory.Emplace<TStringBuilder<512>>()
48   Объявляет — TStringBuilder<512>& Json = WriterMemory.Get<TStringBuilder<512>>();
49   Вызывает CompactBinaryToCompactJson(Object, Json)
50   Вызывает Json.Append(LINE_TERMINATOR)
51   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Json)
53 Иначе
55   Объявляет — TStringBuilder<512> Line;
56   Вызывает FOutputDeviceHelper::AppendFormatLogLine(Line, Verbosity, Category, Data, GPrintLogTimes, Time)
57   Вызывает Line.Append(LINE_TERMINATOR)
58   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Line)
```

<a id="sym-1199947"></a>

## FOutputDeviceDebug::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceDebug.cpp, строка 62 · function

```
void FOutputDeviceDebug::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1199948"></a>

## FOutputDeviceDebug::SerializeRecord

Source/Runtime/Core/Private/Misc/OutputDeviceDebug.cpp, строка 67 · function

```
void FOutputDeviceDebug::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 67–135

```
69 Если (Record.GetVerbosity() == ELogVerbosity::SetColor)
71   Завершает вызов без значения
74 Вызывает ConditionalTickAsync(FPlatformTime::Seconds() - GStartTime)
76 Если (bSerializeAsJson.load(std::memory_order_relaxed))
78   Объявляет — TVariant<TUtf8StringBuilder<1024>, TArray<uint8, TInlineAllocator64<1024>>> ScratchMemory;
79   Объявляет — TVariant<TCbWriter<1024>, TStringBuilder<512>> WriterMemory;
81   Вызывает ScratchMemory.Emplace<TUtf8StringBuilder<1024>>()
82   Объявляет — TUtf8StringBuilder<1024>& Message = ScratchMemory.Get<TUtf8StringBuilder<1024>>();
83   Вызывает Record.FormatMessageTo(Message)
85   Вызывает WriterMemory.Emplace<TCbWriter<1024>>()
86   Объявляет — TCbWriter<1024>& Writer = WriterMemory.Get<TCbWriter<1024>>();
87   Вызывает Writer.BeginObject()
88   Вызывает Writer.AddDateTime(ANSITEXTVIEW("Time"), Record.GetTime().GetUtcTime())
89   Вызывает Writer.AddString(ANSITEXTVIEW("Category"), WriteToUtf8String<64>(Record.GetCategory()))
90   Вызывает Writer.AddString(ANSITEXTVIEW("Verbosity"), ToString(Record.GetVerbosity()))
91   Вызывает Writer.AddString(ANSITEXTVIEW("Message"), Message)
92   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
93   Если (const UTF8CHAR* Utf8Format = Record.GetUtf8Format())
95     Вызывает Writer.AddString(ANSITEXTVIEW("Format"), Utf8Format)
97   Иначе
97     Если (const TCHAR* Format = Record.GetFormat())
99       Вызывает Writer.AddString(ANSITEXTVIEW("Format"), Format)
101   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
102   Если (const ANSICHAR* File = Record.GetFile())
104     Вызывает Writer.AddString(ANSITEXTVIEW("File"), File)
106   Если (int32 Line = Record.GetLine())
108     Вызывает Writer.AddInteger(ANSITEXTVIEW("Line"), Line)
110   Если (const FCbObject& Fields = Record.GetFields())
112     Вызывает Writer.AddObject(ANSITEXTVIEW("Fields"), Fields)
114   Вызывает Writer.EndObject()
116   Вызывает ScratchMemory.Emplace<TArray<uint8, TInlineAllocator64<1024>>>()
117   Объявляет — TArray<uint8, TInlineAllocator64<1024>>& Buffer = ScratchMemory.Get<TArray<uint8, TInlineAllocator64<1024>>>();
118   Вызывает Buffer.AddUninitialized((int64)Writer.GetSaveSize())
119   Объявляет — FCbFieldView Object = Writer.Save(MakeMemoryView(Buffer));
121   Вызывает WriterMemory.Emplace<TStringBuilder<512>>()
122   Объявляет — TStringBuilder<512>& Json = WriterMemory.Get<TStringBuilder<512>>();
123   Вызывает CompactBinaryToCompactJson(Object, Json)
124   Вызывает Json.Append(LINE_TERMINATOR)
125   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Json)
127 Иначе
129   Объявляет — TStringBuilder<512> Line;
130   Вызывает FOutputDeviceHelper::AppendFormatLogLine(Line, Record.GetVerbosity(), Record.GetCategory(), nullptr, GPrintLogTimes)
131   Вызывает Record.FormatMessageTo(Line)
132   Вызывает Line.Append(LINE_TERMINATOR)
133   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Line)
```

<a id="sym-1199949"></a>

## FOutputDeviceDebug::CanBeUsedOnMultipleThreads

Source/Runtime/Core/Private/Misc/OutputDeviceDebug.cpp, строка 137 · function

```
bool FOutputDeviceDebug::CanBeUsedOnMultipleThreads() const
```

Возвращает результат FPlatformMisc::IsLocalPrintThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FPlatformMisc::IsLocalPrintThreadSafe()
```

<a id="sym-1199950"></a>

## FOutputDeviceDebug::ConditionalTickAsync

Source/Runtime/Core/Private/Misc/OutputDeviceDebug.cpp, строка 142 · function

```
void FOutputDeviceDebug::ConditionalTickAsync(double Time)
```

AST · строки 142–150

```
144 Объявляет — double LocalLastTickTime = LastTickTime.load(std::memory_order_relaxed);
145 Если ((LocalLastTickTime == 0.0 || Time >= LocalLastTickTime + GOutputDeviceDebugTickPeriod) && LastTickTime.compare_exchange_strong(LocalLastTickTime, Time))
148   Вызывает TickAsync()
```

<a id="sym-1199951"></a>

## FOutputDeviceDebug::TickAsync

Source/Runtime/Core/Private/Misc/OutputDeviceDebug.cpp, строка 152 · function

```
void FOutputDeviceDebug::TickAsync()
```

AST · строки 152–155

```
154 Записывает в bSerializeAsJson значение FPlatformMisc::IsLowLevelOutputDebugStringStructured()
```

<a id="sym-1199952"></a>

## GetLogFlushIntervalSec

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 63 · function

```
double GetLogFlushIntervalSec()
```

AST · строки 63–70

```
65 Ветка препроцессора — #if UE_BUILD_SHIPPING
66   Возвращает double((GLogFlushIntervalSec_Shipping>0.0f) ? GLogFlushIntervalSec_Shipping : GLogFlushIntervalSec)
67   Ветка препроцессора — #else
68     Возвращает double(GLogFlushIntervalSec)
```

<a id="sym-1199953"></a>

## FAsyncWriter::FlushArchiveAndResetTimer

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 74 · function

```
void FAsyncWriter::FlushArchiveAndResetTimer()
```

AST · строки 74–80

```
78 Вызывает Ar.Flush()
79 Записывает в LastArchiveFlushTime значение FPlatformTime::Seconds()
```

<a id="sym-1199954"></a>

## FAsyncWriter::SerializeBufferToArchive

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 83 · function

```
void FAsyncWriter::SerializeBufferToArchive()
```

AST · строки 83–136

```
88 Ветка препроцессора — #if PLATFORM_ALLOW_ALLOCATIONS_IN_FASYNCWRITER_SERIALIZEBUFFERTOARCHIVE
89   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAsyncWriter_SerializeBufferToArchive)
90   Вызывает SCOPED_NAMED_EVENT(FAsyncWriter_SerializeBufferToArchive, FColor::Cyan)
92 Цикл с условием — while (SerializeRequestCounter.GetValue() > 0)
97   Объявляет — int32 ThisThreadStartPos = BufferStartPos.Load(EMemoryOrder::Relaxed);
98   Объявляет — int32 ThisThreadEndPos = BufferEndPos.Load(EMemoryOrder::SequentiallyConsistent);
100   Если (ThisThreadEndPos >= ThisThreadStartPos)
102     Вызывает Ar.Serialize(Buffer.GetData() + ThisThreadStartPos, ThisThreadEndPos - ThisThreadStartPos)
104   Иначе
107     Вызывает Ar.Serialize(Buffer.GetData() + ThisThreadStartPos, Buffer.Num() - ThisThreadStartPos)
108     Вызывает Ar.Serialize(Buffer.GetData(), ThisThreadEndPos)
112   Вызывает BufferStartPos.Store(ThisThreadEndPos, EMemoryOrder::Relaxed)
116   Вызывает SerializeRequestCounter.Decrement()
119   Если (Thread)
121     Если ((FPlatformTime::Seconds() - LastArchiveFlushTime) > GetLogFlushIntervalSec() )
123       Вызывает FlushArchiveAndResetTimer()
129   Если (WantsArchiveFlush.GetValue() > 0)
131     Вызывает FlushArchiveAndResetTimer()
132     Объявляет — int32 FlushCount = WantsArchiveFlush.Decrement();
133     Вызывает check(FlushCount >= 0)
```

<a id="sym-1199955"></a>

## FAsyncWriter::FlushBuffer

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 139 · function

```
void FAsyncWriter::FlushBuffer()
```

AST · строки 139–158

```
141 Вызывает SerializeRequestCounter.Increment()
142 Если (!Thread)
144   Вызывает SerializeBufferToArchive()
146 Иначе
146   Если (RunCritical.TryLock())
149     Вызывает SerializeBufferToArchive()
150     Вызывает RunCritical.Unlock()
152 Цикл с условием — while (SerializeRequestCounter.GetValue() != 0)
154   Вызывает FPlatformProcess::SleepNoStats(0)
157 Вызывает check(SerializeRequestCounter.GetValue() == 0)
```

<a id="sym-1199956"></a>

## FAsyncWriter::FAsyncWriter

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 160 · function

```
FAsyncWriter::FAsyncWriter(FArchive & InAr,FAsyncWriter::EThreadNameOption NameOption)
```

AST · строки 160–198

```
161 Инициализирует — : Thread(nullptr) , Ar(InAr) , BufferStartPos(0) , BufferEndPos(0) , LastArchiveFlushTime(0.0)
167 Объявляет — constexpr int32 InitialBufferSize = 128 * 1024;
168 Вызывает Buffer.AddUninitialized(InitialBufferSize)
170 Объявляет — float CommandLineInterval = 0.0;
171 Если (FParse::Value(FCommandLine::Get(), TEXT("LOGFLUSHINTERVAL="), CommandLineInterval))
173   Записывает в GLogFlushIntervalSec значение CommandLineInterval
176 Объявляет — const bool bDisableForkedOutputThread = FParse::Param(FCommandLine::Get(), TEXT("DisableForkedOutputThread"));
178 Если (!bDisableForkedOutputThread)
180   Если (FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::SupportsMultithreadingPostFork())
182     Объявляет — FString WriterName;
184     Если (NameOption == EThreadNameOption::FileName)
186       Записывает в WriterName значение FString::Printf(TEXT("FAsyncWriter_%s"), *FPaths::GetBaseFilename(Ar.GetArchiveName()))
188     Иначе
188       Если (NameOption == EThreadNameOption::Sequential)
190         Объявляет — static std::atomic<uint64> AsyncWriterCount(0);
191         Записывает в WriterName значение FString::Printf(TEXT("FAsyncWriter_%llu"), ++AsyncWriterCount)
194     Объявляет — int32 StackSize = 32 * 1024;
195     Вызывает FPlatformAtomics::InterlockedExchangePtr((void**)&Thread, FForkProcessHelper::CreateForkableThread(this, *WriterName, StackSize, TPri_BelowNormal))
```

<a id="sym-1199957"></a>

## FAsyncWriter::~FAsyncWriter

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 200 · function

```
FAsyncWriter::~FAsyncWriter()
```

AST · строки 200–205

```
202 Вызывает Flush()
203 Операция — delete Thread
204 Записывает в Thread значение nullptr
```

<a id="sym-1199958"></a>

## FAsyncWriter::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 208 · function

```
void FAsyncWriter::Serialize(void * InData,int64 Length)
```

AST · строки 208–267

```
210 Если (!InData || Length <= 0)
212   Завершает вызов без значения
215 Объявляет — const uint8* Data = (uint8*)InData;
217 Объявляет — FScopeLock WriteLock(&BufferPosCritical);
219 Объявляет — const int32 ThisThreadEndPos = BufferEndPos.Load(EMemoryOrder::Relaxed);
225 Объявляет — const int32 ThisThreadStartPos = BufferStartPos.Load(EMemoryOrder::Relaxed);
227 Объявляет — const int32 BufferFreeSize = ThisThreadStartPos <= ThisThreadEndPos ? (Buffer.Num() - ThisThreadEndPos + ThisThreadStartPos) : (ThisThreadStartPos - ThisThreadEndPos);
229 Если (BufferFreeSize <= Length)
232   Вызывает FlushBuffer()
235   Если (Length >= Buffer.Num())
238     Вызывает Buffer.SetNumUninitialized((int32)(Length + 1))
244 Объявляет — const int32 WritePos = ThisThreadEndPos;
245 Если ((WritePos + Length) <= Buffer.Num())
248   Вызывает FMemory::Memcpy(Buffer.GetData() + WritePos, Data, Length)
250 Иначе
253   Объявляет — int32 BufferSizeToEnd = Buffer.Num() - WritePos;
254   Вызывает FMemory::Memcpy(Buffer.GetData() + WritePos, Data, BufferSizeToEnd)
255   Вызывает FMemory::Memcpy(Buffer.GetData(), Data + BufferSizeToEnd, Length - BufferSizeToEnd)
259 Вызывает BufferEndPos.Store((ThisThreadEndPos + Length) % Buffer.Num(), EMemoryOrder::SequentiallyConsistent)
260 Вызывает SerializeRequestCounter.Increment()
263 Если (!Thread)
265   Вызывает SerializeBufferToArchive()
```

<a id="sym-1199959"></a>

## FAsyncWriter::Flush

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 270 · function

```
void FAsyncWriter::Flush()
```

AST · строки 270–275

```
272 Объявляет — FScopeLock WriteLock(&BufferPosCritical);
273 Вызывает WantsArchiveFlush.Increment()
274 Вызывает FlushBuffer()
```

<a id="sym-1199960"></a>

## FAsyncWriter::Init

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 278 · function

```
bool FAsyncWriter::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 278–281

```
280 Возвращает true
```

<a id="sym-1199961"></a>

## FAsyncWriter::Run

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 283 · function

```
uint32 FAsyncWriter::Run()
```

AST · строки 283–303

```
285 Объявляет — FScopeLock RunLock(&RunCritical);
287 Цикл с условием — while (StopTaskCounter.GetValue() == 0)
289   Если (SerializeRequestCounter.GetValue() > 0)
291     Вызывает SerializeBufferToArchive()
293   Иначе
293     Если ((FPlatformTime::Seconds() - LastArchiveFlushTime) > GetLogFlushIntervalSec() )
295       Вызывает FlushArchiveAndResetTimer()
297     Иначе
299       Вызывает FPlatformProcess::SleepNoStats(0.01f)
302 Возвращает 0
```

<a id="sym-1199962"></a>

## FAsyncWriter::Stop

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 305 · function

```
void FAsyncWriter::Stop()
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает StopTaskCounter.Increment()
```

<a id="sym-1199963"></a>

## FAsyncWriter::Tick

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 310 · function

```
void FAsyncWriter::Tick()
```

AST · строки 310–322

```
312 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAsyncWriter_Tick)
314 Если (SerializeRequestCounter.GetValue() > 0)
316   Вызывает SerializeBufferToArchive()
318 Иначе
318   Если ((FPlatformTime::Seconds() - LastArchiveFlushTime) > GetLogFlushIntervalSec())
320     Вызывает FlushArchiveAndResetTimer()
```

<a id="sym-1199964"></a>

## FOutputDeviceFile::FOutputDeviceFile

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 339 · function

```
FOutputDeviceFile::FOutputDeviceFile(const TCHAR * InFilename,bool bInDisableBackup,bool bInAppendIfExists,bool bCreateWriterLazily,TFunction<void (const TCHAR *)> FileOpenedCallback)
```

AST · строки 339–364

```
340 Инициализирует — : AsyncWriter(nullptr) , WriterArchive(nullptr) , OnFileOpenedFn(MoveTemp(FileOpenedCallback)) , AppendIfExists(bInAppendIfExists) , Dead(false) , bCreatingWriter(false) , bDisableBackup(bInDisableBackup) , CategoryInclusionInternal(nullptr)
349 Если ( InFilename )
351   Вызывает FCString::Strncpy( Filename, InFilename, UE_ARRAY_COUNT(Filename) )
353 Иначе
355   Записывает в Filename[0] значение TCHAR('\0')
358 Ветка препроцессора — #if ALLOW_LOG_FILE && !NO_LOGGING
359   Если (!bCreateWriterLazily)
361     Вызывает CreateWriter()
```

<a id="sym-1199965"></a>

## FOutputDeviceFile::~FOutputDeviceFile

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 370 · function

```
FOutputDeviceFile::~FOutputDeviceFile()
```

Передаёт управление TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает TearDown()
```

<a id="sym-1199966"></a>

## FOutputDeviceFile::SetFilename

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 375 · function

```
void FOutputDeviceFile::SetFilename(const TCHAR * InFilename)
```

AST · строки 375–381

```
378 Вызывает TearDown()
380 Вызывает FCString::Strncpy( Filename, InFilename, UE_ARRAY_COUNT(Filename) )
```

<a id="sym-1199967"></a>

## FOutputDeviceFile::TearDown

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 388 · function

```
void FOutputDeviceFile::TearDown()
```

AST · строки 388–403

```
390 Если (AsyncWriter)
392   Если (!bSuppressEventTag)
394     Вызывает Logf(TEXT("Log file closed, %s"), FPlatformTime::StrTimestamp())
396   Операция — delete AsyncWriter
397   Записывает в AsyncWriter значение nullptr
399 Операция — delete WriterArchive
400 Записывает в WriterArchive значение nullptr
402 Записывает в Filename[0] значение TCHAR('\0')
```

<a id="sym-1199968"></a>

## FOutputDeviceFile::Flush

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 409 · function

```
void FOutputDeviceFile::Flush()
```

AST · строки 409–415

```
411 Если (AsyncWriter)
413   Вызывает AsyncWriter->Flush()
```

<a id="sym-1199969"></a>

## FOutputDeviceFile::CreateBackupCopy

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 420 · function

```
void FOutputDeviceFile::CreateBackupCopy(const TCHAR * Filename)
```

AST · строки 420–435

```
422 Объявляет — IFileManager& FileManager = IFileManager::Get();
423 Если (FileManager.FileSize(Filename) > 0)
425   Объявляет — FString Name, Extension;
426   Вызывает FString(Filename).Split(TEXT("."), &Name, &Extension, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
427   Объявляет — FDateTime OriginalTime = FileManager.GetTimeStamp(Filename);
428   Объявляет — FString BackupFilename = FString::Printf(TEXT("%s%s%s.%s"), *Name, BACKUP_LOG_FILENAME_POSTFIX, *OriginalTime.ToString(), *Extension);
429   Если (FileManager.Copy(*BackupFilename, Filename, false) == COPY_OK)
431     Вызывает FileManager.SetTimeStamp(*BackupFilename, OriginalTime)
```

<a id="sym-1199970"></a>

## FOutputDeviceFile::IsBackupCopy

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 437 · function

```
bool FOutputDeviceFile::IsBackupCopy(const TCHAR * Filename)
```

AST · строки 437–440

```
439 Возвращает Filename != nullptr && FCString::Stristr(const_cast<TCHAR*>(Filename), BACKUP_LOG_FILENAME_POSTFIX) != nullptr
```

<a id="sym-1199971"></a>

## FOutputDeviceFile::WriteByteOrderMarkToArchive

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 442 · function

```
void FOutputDeviceFile::WriteByteOrderMarkToArchive(EByteOrderMark ByteOrderMark)
```

AST · строки 442–455

```
444 Выбор ветви — switch (ByteOrderMark)
446   Ветка EByteOrderMark::UTF8
447     Вызывает AsyncWriter->Serialize(UTF8BOM, sizeof(UTF8BOM))
448     Выходит из ближайшего цикла или switch — break;
450   Ветка EByteOrderMark::Unspecified
451   Ветка default
452     Вызывает check(false)
453     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1199972"></a>

## FOutputDeviceFile::IsOpened

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 457 · function

```
bool FOutputDeviceFile::IsOpened() const
```

Результат определяет оператор != для левого операнда AsyncWriter и правого операнда nullptr.

AST · строки 457–460

```
459 Возвращает AsyncWriter != nullptr
```

<a id="sym-1199973"></a>

## FOutputDeviceFile::CreateWriter

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 462 · function

```
bool FOutputDeviceFile::CreateWriter(uint32 MaxAttempts)
```

AST · строки 462–537

```
464 Если (IsOpened())
466   Возвращает true
470 Если (bCreatingWriter)
472   Возвращает true
474 Объявляет — TGuardValue<bool> SerializingScope(bCreatingWriter, true);
477 Если (!Filename[0])
479   Вызывает FCString::Strcpy(Filename, *FPlatformOutputDevices::GetAbsoluteLogFilename())
483 Если (!bDisableBackup)
485   Вызывает CreateBackupCopy(Filename)
489 Объявляет — uint32 WriteFlags = FILEWRITE_Silent | FILEWRITE_AllowRead | (AppendIfExists ? FILEWRITE_Append : 0);
492 Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(Filename, WriteFlags);
496 Если (!bDisableBackup && !Ar)
498   Объявляет — FString FilenamePart = FPaths::GetBaseFilename(Filename, false) + "_";
499   Объявляет — FString ExtensionPart = FPaths::GetExtension(Filename, true);
500   Объявляет — FString FinalFilename;
501   Объявляет — uint32 FileIndex = 2;
502   Тело цикла — do
505     Записывает в FinalFilename значение FilenamePart + FString::FromInt(FileIndex++) + ExtensionPart
506     Вызывает CreateBackupCopy(*FinalFilename)
507     Вызывает FCString::Strncpy(Filename, *FinalFilename, UE_ARRAY_COUNT(Filename))
508     Записывает в Ar значение IFileManager::Get().CreateFileWriter(*FinalFilename, WriteFlags)
502   Условие продолжения — (!Ar && FileIndex < MaxAttempts)
512 Если (Ar)
514   Объявляет — const FAsyncWriter::EThreadNameOption NameOption = OUTPUTDEVICE_DEFAULT_ASYNC_WRITER_THREAD_NAME_OPTION;
516   Записывает в WriterArchive значение Ar
517   Записывает в AsyncWriter значение new FAsyncWriter(*WriterArchive, NameOption)
518   Вызывает WriteByteOrderMarkToArchive(EByteOrderMark::UTF8)
519   Если (OnFileOpenedFn)
521     Вызывает OnFileOpenedFn(Filename)
524   Если (!bSuppressEventTag)
526     Вызывает Logf(TEXT("Log file open, %s"), FPlatformTime::StrTimestamp())
529   Вызывает IFileManager::Get().SetTimeStamp(Filename, FDateTime::UtcNow())
531   Возвращает true
533 Иначе
535   Возвращает false
```

<a id="sym-1199974"></a>

## FOutputDeviceFile::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 545 · function

```
void FOutputDeviceFile::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 545–590

```
547 Ветка препроцессора — #if ALLOW_LOG_FILE && !NO_LOGGING
548   Если (CategoryInclusionInternal && !CategoryInclusionInternal->IncludedCategories.Contains(Category))
550     Завершает вызов без значения
553   Объявляет — static bool Entry = false;
554   Если ( !GIsCriticalError || Entry )
556     Если (!AsyncWriter && !Dead)
559       Если (!CreateWriter())
561         Записывает в Dead значение true
565     Если (AsyncWriter && Verbosity != ELogVerbosity::SetColor)
567       Вызывает FOutputDeviceHelper::FormatCastAndSerializeLine(*AsyncWriter, Data, Verbosity, Category, Time, bSuppressEventTag, bAutoEmitLineTerminator)
569       Объявляет — static bool GForceLogFlush = false;
570       Объявляет — static bool GTestedCmdLine = false;
571       Если (!GTestedCmdLine)
573         Записывает в GTestedCmdLine значение true
575         Записывает в GForceLogFlush значение FParse::Param( FCommandLine::Get(), TEXT("FORCELOGFLUSH") )
577       Если (GForceLogFlush)
579         Вызывает AsyncWriter->Flush()
583   Иначе
585     Записывает в Entry значение true
586     Вызывает Serialize(Data, Verbosity, Category, Time)
587     Записывает в Entry значение false
```

<a id="sym-1199975"></a>

## FOutputDeviceFile::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 592 · function

```
void FOutputDeviceFile::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1199976"></a>

## FOutputDeviceFile::WriteRaw

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 598 · function

```
void FOutputDeviceFile::WriteRaw(const TCHAR * C)
```

AST · строки 598–601

```
600 Вызывает AsyncWriter->Serialize((uint8*)const_cast<TCHAR*>(C), FCString::Strlen(C)*sizeof(TCHAR))
```

<a id="sym-1199977"></a>

## FOutputDeviceFile::IncludeCategory

Source/Runtime/Core/Private/Misc/OutputDeviceFile.cpp, строка 603 · function

```
void FOutputDeviceFile::IncludeCategory(const FName & InCategoryName)
```

AST · строки 603–611

```
605 Если (!CategoryInclusionInternal.IsValid())
607   Записывает в CategoryInclusionInternal значение MakeUnique<FCategoryInclusionInternal>()
610 Вызывает CategoryInclusionInternal->IncludedCategories.Add(InCategoryName)
```

<a id="sym-1199978"></a>

## FOutputDeviceHelper::AppendFormatLogLine

Source/Runtime/Core/Private/Misc/OutputDeviceHelper.cpp, строка 10 · function

```
void FOutputDeviceHelper::AppendFormatLogLine(FWideStringBuilderBase & Format,const ELogVerbosity::Type Verbosity,const FName & Category,const TCHAR * const Message,const ELogTimes::Type LogTime,const double Time,int32 * const OutCategoryIndex)
```

AST · строки 10–74

```
19 Выбор ветви — switch (LogTime)
21   Ветка ELogTimes::SinceGStartTime
23     Объявляет — const double RealTime = (Time < 0.0) ? (FPlatformTime::Seconds() - GStartTime) : Time;
24     Вызывает Format.Appendf(WIDETEXT("[%07.2f][%3llu]"), RealTime, GFrameCounter % 1000)
25     Выходит из ближайшего цикла или switch — break;
28   Ветка ELogTimes::UTC
29     Вызывает FDateTime::UtcNow().ToString(TEXT("[%Y.%m.%d-%H.%M.%S:%s]"), Format)
30     Вызывает Format.Appendf(WIDETEXT("[%3llu]"), GFrameCounter % 1000)
31     Выходит из ближайшего цикла или switch — break;
33   Ветка ELogTimes::Local
34     Вызывает FDateTime::Now().ToString(TEXT("[%Y.%m.%d-%H.%M.%S:%s]"), Format)
35     Вызывает Format.Appendf(WIDETEXT("[%3llu]"), GFrameCounter % 1000)
36     Выходит из ближайшего цикла или switch — break;
38   Ветка ELogTimes::Timecode
39     Вызывает Format.Appendf(WIDETEXT("[%s][%3llu]"), *FApp::GetTimecode().ToString(), GFrameCounter % 1000)
40     Выходит из ближайшего цикла или switch — break;
42   Ветка default
43     Выходит из ближайшего цикла или switch — break;
46 Объявляет — const bool bShowCategory = GPrintLogCategory && !Category.IsNone();
48 Если (OutCategoryIndex)
50   Записывает в *OutCategoryIndex значение bShowCategory ? Format.Len() : INDEX_NONE
53 Если (bShowCategory)
55   Вызывает Category.AppendString(Format)
56   Вызывает Format.Append(WIDETEXT(": "))
58   Если (GPrintLogVerbosity && Verbosity != ELogVerbosity::Log)
60     Вызывает Format.Append(ToString(Verbosity))
61     Вызывает Format.Append(WIDETEXT(": "))
64 Иначе
64   Если (GPrintLogVerbosity && Verbosity != ELogVerbosity::Log)
66     Вызывает Format.Append(ToString(Verbosity))
67     Вызывает Format.Append(WIDETEXT(": "))
70 Если (Message)
72   Вызывает Format.Append(Message)
```

<a id="sym-1199979"></a>

## FOutputDeviceHelper::AppendFormatLogLine

Source/Runtime/Core/Private/Misc/OutputDeviceHelper.cpp, строка 76 · function

```
void FOutputDeviceHelper::AppendFormatLogLine(FUtf8StringBuilderBase & Format,const ELogVerbosity::Type Verbosity,const FName & Category,const TCHAR * const Message,const ELogTimes::Type LogTime,const double Time,int32 * const OutCategoryIndex)
```

AST · строки 76–93

```
85 Объявляет — TWideStringBuilder<128> Prefix;
86 Вызывает AppendFormatLogLine(Prefix, Verbosity, Category, nullptr, LogTime, Time, OutCategoryIndex)
87 Вызывает Format.Append(Prefix)
89 Если (Message)
91   Вызывает Format.Append(Message)
```

<a id="sym-1199980"></a>

## FOutputDeviceHelper::FormatLogLine

Source/Runtime/Core/Private/Misc/OutputDeviceHelper.cpp, строка 95 · function

```
FString FOutputDeviceHelper::FormatLogLine(const ELogVerbosity::Type Verbosity,const FName & Category,const TCHAR * const Message,const ELogTimes::Type LogTime,const double Time,int32 * const OutCategoryIndex)
```

AST · строки 95–106

```
103 Объявляет — TStringBuilder<512> Format;
104 Вызывает AppendFormatLogLine(Format, Verbosity, Category, Message, LogTime, Time, OutCategoryIndex)
105 Возвращает FString(Format)
```

<a id="sym-1199981"></a>

## FOutputDeviceHelper::FormatCastAndSerializeLine

Source/Runtime/Core/Private/Misc/OutputDeviceHelper.cpp, строка 108 · function

```
void FOutputDeviceHelper::FormatCastAndSerializeLine(FArchive & Output,const TCHAR * const Message,const ELogVerbosity::Type Verbosity,const FName & Category,const double Time,const bool bSuppressEventTag,const bool bAutoEmitLineTerminator)
```

AST · строки 108–139

```
117 Объявляет — TUtf8StringBuilder<512> Format;
119 Если (!bSuppressEventTag)
121   Вызывает AppendFormatLogLine(Format, Verbosity, Category, Message, GPrintLogTimes, Time)
123 Иначе
125   Вызывает Format.Append(Message)
128 Если (bAutoEmitLineTerminator)
130   Ветка препроцессора — #if PLATFORM_UNIX
132     Вызывает Format.Append("\r\n")
133     Ветка препроцессора — #else
134       Вызывает Format.Append(LINE_TERMINATOR_ANSI)
138 Вызывает Output.Serialize(Format.GetData(), Format.Len() * sizeof(UTF8CHAR))
```

<a id="sym-1199982"></a>

## FOutputDeviceMemory::FOutputDeviceMemory

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 21 · function

```
FOutputDeviceMemory::FOutputDeviceMemory(int32 InPreserveSize,int32 InBufferSize,bool bInSuppressEventTag)
```

AST · строки 21–41

```
22 Инициализирует — : ArchiveProxy(*this) , BufferStartPos(0) , BufferLength(0) , PreserveSize(InPreserveSize)
27 Записывает в bSuppressEventTag значение bInSuppressEventTag
28 Ветка препроцессора — #if DUMP_LOG_ON_EXIT
29   Объявляет — const FString LogFileName = FPlatformOutputDevices::GetAbsoluteLogFilename();
30   Вызывает FOutputDeviceFile::CreateBackupCopy(*LogFileName)
31   Вызывает IFileManager::Get().Delete(*LogFileName)
34 Вызывает checkf(InBufferSize >= InPreserveSize * 2, TEXT("FOutputDeviceMemory buffer size should be >= 2x PreserveSize"))
36 Вызывает Buffer.AddUninitialized(InBufferSize)
37 Если (!bSuppressEventTag)
39   Вызывает Logf(TEXT("Log file open, %s"), FPlatformTime::StrTimestamp())
```

<a id="sym-1199983"></a>

## FOutputDeviceMemory::~FOutputDeviceMemory

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 43 · prototype

```
FOutputDeviceMemory::~FOutputDeviceMemory()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1199984"></a>

## FOutputDeviceMemory::TearDown

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 45 · function

```
void FOutputDeviceMemory::TearDown()
```

AST · строки 45–66

```
47 Если (!bSuppressEventTag)
49   Вызывает Logf(TEXT("Log file closed, %s"), FPlatformTime::StrTimestamp())
52 Ветка препроцессора — #if DUMP_LOG_ON_EXIT
53   Объявляет — const bool bDumpLogOnCrashOnly = FParse::Param(FCommandLine::Get(), TEXT("DumpLogOnExitCrashOnly"));
54   Если (GIsCriticalError || !bDumpLogOnCrashOnly)
56     Объявляет — const FString LogFileName = FPlatformOutputDevices::GetAbsoluteLogFilename();
57     Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter(*LogFileName, FILEWRITE_AllowRead);
58     Если (LogFile)
60       Вызывает Dump(*LogFile)
61       Вызывает LogFile->Flush()
62       Операция — delete LogFile
```

<a id="sym-1199985"></a>

## FOutputDeviceMemory::Flush

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 68 · function

```
void FOutputDeviceMemory::Flush()
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-1199986"></a>

## FOutputDeviceMemory::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 73 · function

```
void FOutputDeviceMemory::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 73–78

```
75 Ветка препроцессора — #if !NO_LOGGING
76   Вызывает FOutputDeviceHelper::FormatCastAndSerializeLine(ArchiveProxy, Data, Verbosity, Category, Time, bSuppressEventTag, bAutoEmitLineTerminator)
```

<a id="sym-1199987"></a>

## FOutputDeviceMemory::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 80 · function

```
void FOutputDeviceMemory::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1199988"></a>

## FOutputDeviceMemory::SerializeToBuffer

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 85 · function

```
void FOutputDeviceMemory::SerializeToBuffer(ANSICHAR * Data,int32 Length)
```

AST · строки 85–122

```
87 Объявляет — const int32 BufferCapacity = Buffer.Num();
90 Вызывает ensure(Length <= BufferCapacity)
92 Цикл с условием — while (Length)
94   Объявляет — int32 WritePos = 0;
95   Объявляет — int32 WriteLength = 0;
99   Объявляет — FScopeLock WriteLock(&BufferPosCritical);
101   Записывает в WritePos значение BufferStartPos
104   Если (BufferStartPos + Length > BufferCapacity)
106     Записывает в WriteLength значение BufferCapacity - BufferStartPos
107     Записывает в BufferStartPos значение PreserveSize
109   Иначе
111     Записывает в WriteLength значение Length
112     Обновляет BufferStartPos операцией += с WriteLength
115   Записывает в BufferLength значение FMath::Min(BufferLength + WriteLength, BufferCapacity)
118   Вызывает FMemory::Memcpy(Buffer.GetData() + WritePos, Data, WriteLength * sizeof(ANSICHAR))
119   Обновляет Data операцией += с WriteLength
120   Обновляет Length операцией -= с WriteLength
```

<a id="sym-1199989"></a>

## FOutputDeviceMemory::Dump

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 124 · function

```
void FOutputDeviceMemory::Dump(FArchive & Ar)
```

AST · строки 124–146

```
126 Объявляет — const int32 BufferCapacity = Buffer.Num();
129 Вызывает Ar.Serialize(Buffer.GetData(), FMath::Min(PreserveSize, BufferLength) * sizeof(ANSICHAR))
132 Если (BufferLength == BufferCapacity)
134   Объявляет — ANSICHAR* BufferStartPosPtr = Buffer.GetData() + BufferStartPos * sizeof(ANSICHAR);
135   Объявляет — const int32 PreWrapLength = BufferCapacity - BufferStartPos;
136   Вызывает Ar.Serialize(BufferStartPosPtr, PreWrapLength * sizeof(ANSICHAR))
140 Если (BufferLength > PreserveSize)
142   Объявляет — ANSICHAR* PreservePosPtr = Buffer.GetData() + PreserveSize * sizeof(ANSICHAR);
143   Объявляет — const int32 AfterPreserveLength = BufferStartPos - PreserveSize;
144   Вызывает Ar.Serialize(PreservePosPtr, AfterPreserveLength * sizeof(ANSICHAR))
```

<a id="sym-1199990"></a>

## FOutputDeviceMemory::DeserializeToBuffer

Source/Runtime/Core/Private/Misc/OutputDeviceMemory.cpp, строка 148 · function

```
bool FOutputDeviceMemory::DeserializeToBuffer(TArrayView<ANSICHAR> OutBuffer,int32 InOffsetInBytes) const
```

AST · строки 148–204

```
150 Объявляет — const int32 PreservedSectionSize = FMath::Min(PreserveSize, BufferLength);
151 Объявляет — const int32 BufferCapacity = Buffer.Num();
153 Объявляет — ANSICHAR* DataDest = OutBuffer.GetData();
154 Объявляет — int32 SizeToCopy = OutBuffer.Num();
156 Объявляет — int32 BytesCopied = 0;
157 Объявляет — int32 BytesToSkip = InOffsetInBytes;
160 Если (BytesToSkip < PreservedSectionSize)
162   Объявляет — int32 ChunkSizeToCopy = FMath::Min(PreservedSectionSize - BytesToSkip, SizeToCopy);
163   Объявляет — const ANSICHAR* PreservedSectionPosPtr = Buffer.GetData() + BytesToSkip * sizeof(ANSICHAR);
164   Вызывает FMemory::Memcpy(DataDest, PreservedSectionPosPtr, ChunkSizeToCopy)
165   Обновляет BytesCopied операцией += с ChunkSizeToCopy
166   Обновляет DataDest операцией += с ChunkSizeToCopy
167   Записывает в BytesToSkip значение 0
169 Иначе
171   Записывает в BytesToSkip значение FMath::Max(BytesToSkip - PreservedSectionSize, 0)
175 Если (BufferLength == BufferCapacity && BytesCopied < SizeToCopy)
177   Объявляет — const int32 PreWrapLength = BufferCapacity - BufferStartPos;
178   Если (BytesToSkip < PreWrapLength)
180     Объявляет — int32 ChunkSizeToCopy = FMath::Min(PreWrapLength - BytesToSkip, SizeToCopy - BytesCopied);
181     Объявляет — const ANSICHAR* BufferStartPosPtr = Buffer.GetData() + BufferStartPos + BytesToSkip * sizeof(ANSICHAR);
182     Вызывает FMemory::Memcpy(DataDest, BufferStartPosPtr, ChunkSizeToCopy)
183     Обновляет BytesCopied операцией += с ChunkSizeToCopy
184     Обновляет DataDest операцией += с ChunkSizeToCopy
185     Записывает в BytesToSkip значение 0
187   Иначе
189     Записывает в BytesToSkip значение FMath::Max(BytesToSkip - PreWrapLength, 0)
194 Если (BufferLength > PreserveSize && BytesCopied < SizeToCopy && BytesToSkip < BufferStartPos - PreserveSize)
196   Объявляет — int32 ChunkSizeToCopy = FMath::Min(BufferStartPos - PreserveSize - BytesToSkip, SizeToCopy - BytesCopied);
197   Объявляет — const ANSICHAR* PreservePosPtr = Buffer.GetData() + PreserveSize + BytesToSkip * sizeof(ANSICHAR);
198   Вызывает FMemory::Memcpy(DataDest, PreservePosPtr, ChunkSizeToCopy)
199   Обновляет BytesCopied операцией += с ChunkSizeToCopy
200   Обновляет DataDest операцией += с ChunkSizeToCopy
203 Возвращает BytesCopied != 0
```

<a id="sym-1199991"></a>

## FOutputDeviceNull::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceNull.cpp, строка 5 · function

```
void FOutputDeviceNull::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1199992"></a>

## FBufferedLine::FBufferedLine

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 27 · function

```
FBufferedLine::FBufferedLine(const TCHAR * InData,const FName & InCategory,ELogVerbosity::Type InVerbosity,double InTime)
```

AST · строки 27–35

```
28 Инициализирует — : Category(InCategory) , Time(InTime) , Verbosity(InVerbosity)
32 Объявляет — int32 NumChars = FCString::Strlen(InData) + 1;
33 Записывает в Data значение MakeUniqueForOverwrite<TCHAR[]>(sizeof(TCHAR) * NumChars)
34 Вызывает FMemory::Memcpy(Data.Get(), InData, sizeof(TCHAR) * NumChars)
```

<a id="sym-1199993"></a>

## UE::Private::FOutputDeviceLinearAllocator::Malloc

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 49 · function

```
void * UE::Private::FOutputDeviceLinearAllocator::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 49–52

```
51 Возвращает TConcurrentLinearAllocator<FOutputDeviceBlockAllocationTag>::Malloc(Size, Alignment)
```

<a id="sym-1199994"></a>

## UE::Private::FOutputDeviceLinearAllocator::Free

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 54 · function

```
void UE::Private::FOutputDeviceLinearAllocator::Free(void * Pointer)
```

AST · строки 54–57

```
56 Вызывает TConcurrentLinearAllocator<FOutputDeviceBlockAllocationTag>::Free(Pointer)
```

<a id="sym-1199995"></a>

## UE::Private::FOutputDeviceLine::FOutputDeviceLine

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 67 · prototype

```
UE::Private::FOutputDeviceLine::FOutputDeviceLine(const FOutputDeviceLine &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1199996"></a>

## UE::Private::FOutputDeviceLine::operator =

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 68 · prototype

```
FOutputDeviceLine & UE::Private::FOutputDeviceLine::operator =(const FOutputDeviceLine &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1199997"></a>

## UE::Private::FOutputDeviceLine::FOutputDeviceLine

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 70 · function

```
UE::Private::FOutputDeviceLine::FOutputDeviceLine(FOutputDeviceLine && Other)
```

AST · строки 70–77

```
71 Инициализирует — : Time(Other.Time) , Data(Other.Data) , Category(Other.Category) , Verbosity(Other.Verbosity)
76 Записывает в Other.Data значение nullptr
```

<a id="sym-1199998"></a>

## UE::Private::FOutputDeviceLine::FOutputDeviceLine

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 79 · function

```
UE::Private::FOutputDeviceLine::FOutputDeviceLine(const TCHAR * const InData,const FName & InCategory,const ELogVerbosity::Type InVerbosity,const double InTime)
```

AST · строки 79–85

```
80 Инициализирует — : Time(InTime) , Data(CopyData(InData)) , Category(InCategory) , Verbosity(InVerbosity)
84 Пустое тело функции.
```

<a id="sym-1199999"></a>

## UE::Private::FOutputDeviceLine::~FOutputDeviceLine

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 87 · function

```
UE::Private::FOutputDeviceLine::~FOutputDeviceLine()
```

AST · строки 87–93

```
89 Если (Data)
91   Вызывает FOutputDeviceLinearAllocator::Free(const_cast<TCHAR*>(Data))
```

<a id="sym-1200000"></a>

## UE::Private::FOutputDeviceLine::CopyData

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 96 · function

```
const TCHAR * UE::Private::FOutputDeviceLine::CopyData(const TCHAR * const InData)
```

AST · строки 96–101

```
98 Объявляет — const int32 Len = FCString::Strlen(InData) + 1;
99 Объявляет — void* const Dest = FOutputDeviceLinearAllocator::Malloc(sizeof(TCHAR) * Len, alignof(TCHAR));
100 Возвращает static_cast<TCHAR*>(FMemory::Memcpy(Dest, InData, sizeof(TCHAR) * Len))
```

